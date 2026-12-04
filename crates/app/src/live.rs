//! Battle Live in the app: LIVE in the top bar opens the panel, which
//! starts the camera server (the phones' QR codes) and the picture. The
//! window's own picture is handed to the session a few times a second; the
//! session draws the vertical picture, picks the shot and runs ffmpeg.
//!
//! Settings: the names, the mode and where it goes are in settings.json;
//! the stream key is in the system keychain.

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use opendj_control::ControlRegistry;
use opendj_engine::{AudioEngine, MasterFeed, NUM_DECKS};
use opendj_live::compose::Look;
use opendj_live::director::{self, Interval, Mode, Scene};
use opendj_live::output::{self, Destinations};
use opendj_live::session::{AudioSource, Decks, Session, Settings};
use opendj_live::Frame;
use serde_json::json;
use slint::winit_030::winit::window::Fullscreen;
use slint::winit_030::WinitWindowAccessor;
use slint::{
    CloseRequestResponse, ComponentHandle, Image, Rgba8Pixel, SharedPixelBuffer, Timer, TimerMode,
};

use crate::{live_b2b, settings, AppWindow, LiveProjectorWindow, LiveUi};

const MODE: &str = "live_b2b";
const DJ_A: &str = "live_dj_a";
const DJ_B: &str = "live_dj_b";
const ROTATE: &str = "live_rotate_bars";
const STREAM: &str = "live_stream";
const PLATFORM: &str = "live_platform"; // 0 = TikTok, 1 = Instagram, 2 = YouTube
const ORIENTATION: &str = "live_orientation"; // 0 = 9:16 (Vertical), 1 = 16:9 (Horizontal)
const RECORD: &str = "live_record";
const SCREEN_ONLY: &str = "live_screen_only";
const DECKS_ONLY: &str = "live_decks_only";
const NOW_PLAYING: &str = "live_now_playing";
const QUALITY: &str = "live_quality";
const TALK_LIVE_ONLY: &str = "live_talk_live_only";
const TALK_DYNAMIC: &str = "live_talk_dynamic";
const SERVER: &str = "live_rtmp_server";
const SERVER_TIKTOK: &str = "live_rtmp_server_tiktok";
const SERVER_INSTAGRAM: &str = "live_rtmp_server_instagram";
const SERVER_YOUTUBE: &str = "live_rtmp_server_youtube";
const DEFAULT_TIKTOK_SERVER: &str = "rtmp://push.tiktok.com/live/";
const DEFAULT_INSTAGRAM_SERVER: &str = "rtmps://live-upload.instagram.com:443/rtmp/";
const DEFAULT_YOUTUBE_SERVER: &str = "rtmp://a.rtmp.youtube.com/live2/";
const KEYCHAIN_SERVICE: &str = "openDJ live";
const KEYCHAIN_ID: &str = "rtmp_key";
const KEYCHAIN_TIKTOK: &str = "rtmp_key_tiktok";
const KEYCHAIN_INSTAGRAM: &str = "rtmp_key_instagram";
const KEYCHAIN_YOUTUBE: &str = "rtmp_key_youtube";

/// Picture resolution: 720p or 1080p (`quality` 0 or 1), vertical (9:16)
/// or horizontal (16:9, `orient` 1), at 30 fps.
fn size_for(orient: i32, quality: i32) -> (u32, u32) {
    let (long, short) = if quality == 1 { (1920, 1080) } else { (1280, 720) };
    if orient == 1 {
        (long, short)
    } else {
        (short, long)
    }
}
const FPS: u32 = 30;
/// How often the window is copied for the stream, and for the preview only.
const SCREEN_ON_AIR: Duration = Duration::from_millis(100);
const SCREEN_PREVIEW: Duration = Duration::from_millis(400);

/// The engine's second master copy, shared so a new session can take it
/// up after the cameras were switched off.
#[derive(Clone)]
struct Master(Arc<Mutex<MasterFeed>>);

impl AudioSource for Master {
    fn drain_into(&mut self, out: &mut Vec<f32>) {
        if let Ok(mut f) = self.0.lock() {
            f.drain_into(out);
        }
    }
    fn set_active(&self, on: bool) {
        if let Ok(f) = self.0.lock() {
            f.set_active(on);
        }
    }
}

/// Copying nothing, when the engine has no master copy to give.
struct Silence;

impl AudioSource for Silence {
    fn drain_into(&mut self, _: &mut Vec<f32>) {}
    fn set_active(&self, _: bool) {}
}

pub struct Live {
    registry: Arc<ControlRegistry>,
    master: Option<Master>,
    rate: u32,
    session: Option<Session>,
    timer: Timer,
    last_screen: Instant,
    last_preview: Instant,
    key: String,
    projector: Option<LiveProjectorWindow>,
    b2b_room_code: String,
    b2b_public_ip: String,
    b2b_net: Option<live_b2b::B2bNetworkSession>,
    b2b_broadcaster: Option<live_b2b::B2bBroadcaster>,
    b2b_discovery: Option<live_b2b::B2bDiscoveryHandle>,
    loaded_tracks: opendj_engine::LoadedTracks,
    last_sent_track: [Option<(usize, usize)>; NUM_DECKS],
    opus_encoder: Option<opus::Encoder>,
    opus_decoder: Option<opus::Decoder>,
    audio_pending: Vec<f32>,
    stun_rx: Option<std::sync::mpsc::Receiver<std::net::SocketAddr>>,
    license_mgr: crate::license::LicenseManager,
    clipboard_timer: Timer,
    last_clipboard_text: String,
    clipboard_status_time: Option<Instant>,
    /// The deck on air and its "Artist – Title", and since when it is.
    on_air_track: Option<(usize, String, Instant)>,
    /// This broadcast's tracks: seconds into it, and "Artist – Title".
    tracklist: Vec<(f64, String)>,
    was_on_air: bool,
    /// Another deck louder than the one on air, and since when.
    candidate: Option<(usize, String, Instant)>,
    /// The check before going live, while it runs.
    check: Option<PreLiveCheck>,
}

/// "Checar antes de entrar": the internet's upload speed, the mic's level
/// while the DJ talks, the master's level and clipping, and the cameras,
/// gathered for a few seconds, then said in a list.
struct PreLiveCheck {
    started: Instant,
    mic_max: f64,
    master_max: f64,
    clipped: bool,
    /// Mb/s, or why it couldn't be measured; None while measuring.
    upload: Arc<std::sync::Mutex<Option<Result<f64, String>>>>,
}

/// How long the levels are watched.
const CHECK_FOR: Duration = Duration::from_secs(8);

/// The internet's upload speed, in Mb/s: 4 MB sent to Cloudflare's speed
/// test, timed.
fn measure_upload() -> Result<f64, String> {
    const BYTES: usize = 4 * 1024 * 1024;
    let body = vec![0u8; BYTES];
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(30)))
        .build()
        .into();
    let started = Instant::now();
    agent
        .post("https://speed.cloudflare.com/__up")
        .header("Content-Type", "application/octet-stream")
        .send(&body[..])
        .map_err(|e| e.to_string())?;
    let secs = started.elapsed().as_secs_f64().max(0.05);
    Ok(BYTES as f64 * 8.0 / secs / 1_000_000.0)
}

/// The check's findings, a line each: ✔ fine, ⚠ worth a look, ✖ fix it.
fn check_report(
    upload: &Result<f64, String>,
    quality_1080: bool,
    mic_configured: bool,
    mic_max: f64,
    master_max: f64,
    clipped: bool,
    cameras_needed: bool,
    cameras_live: usize,
) -> String {
    let mut lines = Vec::new();
    match upload {
        Ok(mbps) => {
            let need = if quality_1080 { 9.0 } else { 4.5 };
            let line = if *mbps >= need {
                format!("✔ Internet: {mbps:.1} Mb/s de envio, dá para a qualidade escolhida.")
            } else if *mbps >= 4.5 {
                format!("⚠ Internet: {mbps:.1} Mb/s de envio. Use 720p; 1080p pede uns 9 Mb/s.")
            } else {
                format!("✖ Internet: {mbps:.1} Mb/s de envio. Pouco para live; use cabo ou chegue perto do roteador.")
            };
            lines.push(line);
        }
        Err(_) => lines.push("⚠ Internet: não consegui medir o envio. Confira a conexão.".into()),
    }
    lines.push(if !mic_configured {
        "⚠ Microfone: nenhuma entrada escolhida (Ajustes › Áudio).".into()
    } else if mic_max < 0.05 {
        "⚠ Microfone: nada chegou. Ligue o mic (botão Mic), fale durante a checagem e confira o ganho da Scarlett.".into()
    } else if mic_max > 0.97 {
        "⚠ Microfone: estourando. Baixe o ganho na Scarlett.".into()
    } else {
        "✔ Microfone: sinal chegando.".into()
    });
    lines.push(if clipped || master_max > 0.99 {
        "✖ Áudio: o master estourou. Baixe os ganhos ou o master.".into()
    } else if master_max < 0.02 {
        "⚠ Áudio: nada tocando no master durante a checagem.".into()
    } else {
        "✔ Áudio: master sem estourar.".into()
    });
    if cameras_needed {
        lines.push(if cameras_live > 0 {
            format!("✔ Câmera: {cameras_live} conectada(s).")
        } else {
            "⚠ Câmera: nenhum celular conectado. Leia o QR code ou escolha Só a tela.".into()
        });
    }
    lines.join("\n")
}

impl Live {
    pub fn install(
        app: &AppWindow,
        registry: &Arc<ControlRegistry>,
        engine: &AudioEngine,
    ) -> Rc<RefCell<Self>> {
        let master = engine
            .take_live_feed()
            .map(|f| Master(Arc::new(Mutex::new(f))));
        let platform = settings::number(PLATFORM, 0.0) as i32;
        let key = keychain_for(platform)
            .and_then(|e| e.get_password().ok())
            .unwrap_or_default();
        let live = Rc::new(RefCell::new(Self {
            registry: registry.clone(),
            master,
            rate: engine.sample_rate().round() as u32,
            session: None,
            timer: Timer::default(),
            last_screen: Instant::now(),
            last_preview: Instant::now(),
            key: key.clone(),
            projector: None,
            b2b_room_code: String::new(),
            b2b_public_ip: String::new(),
            b2b_net: None,
            b2b_broadcaster: None,
            b2b_discovery: None,
            loaded_tracks: engine.loaded_tracks(),
            last_sent_track: [None; NUM_DECKS],
            opus_encoder: live_b2b::create_opus_encoder(engine.sample_rate().round() as u32),
            opus_decoder: live_b2b::create_opus_decoder(engine.sample_rate().round() as u32),
            audio_pending: Vec::new(),
            stun_rx: None,
            license_mgr: crate::license::LicenseManager::new(),
            clipboard_timer: Timer::default(),
            last_clipboard_text: String::new(),
            clipboard_status_time: None,
            on_air_track: None,
            tracklist: Vec::new(),
            was_on_air: false,
            candidate: None,
            check: None,
        }));

        {
            let weak = app.as_weak();
            let live_cb = live.clone();
            live.borrow().clipboard_timer.start(
                TimerMode::Repeated,
                Duration::from_millis(500),
                move || {
                    if let Some(app) = weak.upgrade() {
                        live_cb.borrow_mut().check_clipboard(&app);
                    }
                },
            );
        }

        let ui = app.global::<LiveUi>();
        let machine_id = crate::license::get_machine_id();
        let lic_init = crate::license::LicenseManager::new();
        ui.set_license_machine_id(machine_id.clone().into());
        ui.set_license_active(lic_init.is_unlocked());
        ui.set_license_status_text(lic_init.status_text().into());
        ui.set_license_feedback_msg(if crate::license::ENFORCE_LICENSE {
            "".into()
        } else {
            "Modo de testes ativo: todas as funções liberadas sem bloqueio.".into()
        });
        ui.set_b2b(settings::flag(MODE, true));
        ui.set_screen_only(settings::flag(SCREEN_ONLY, false));
        ui.set_decks_only(settings::flag(DECKS_ONLY, false));
        ui.set_now_playing(settings::flag(NOW_PLAYING, true));
        let talk_dynamic = settings::flag(TALK_DYNAMIC, false);
        ui.set_talk_dynamic(talk_dynamic);
        if let Some(c) = registry.get("[Master]", "duck_dynamic") {
            c.set_bool(talk_dynamic);
        }
        let talk_live_only = settings::flag(TALK_LIVE_ONLY, false);
        ui.set_talk_live_only(talk_live_only);
        if let Some(c) = registry.get("[Master]", "talkover_live_only") {
            c.set_bool(talk_live_only);
        }
        ui.set_dj_a(name_or(DJ_A, "DJ A").into());
        ui.set_dj_b(name_or(DJ_B, "DJ B").into());
        ui.set_rotate_bars(settings::number(ROTATE, 16.0) as i32);
        ui.set_stream(settings::flag(STREAM, true));
        ui.set_platform(platform);
        let orient = settings::number(ORIENTATION, 0.0) as i32;
        ui.set_orientation(orient);
        ui.set_quality(settings::number(QUALITY, 0.0) as i32);
        ui.set_record(settings::flag(RECORD, true));
        let server_val = load_server_for(platform);
        ui.set_server(server_val.into());
        ui.set_key(key.into());
        ui.set_record_folder(recordings_dir().display().to_string().into());

        let weak = app.as_weak();
        {
            let live = live.clone();
            let weak = weak.clone();
            ui.on_opened(move || {
                if let Some(app) = weak.upgrade() {
                    Self::open(&live, &app);
                }
            });
        }
        ui.on_set_b2b({
            let live = live.clone();
            let weak = weak.clone();
            move |b2b| {
                settings::set(MODE, json!(b2b));
                if let Some(app) = weak.upgrade() {
                    app.global::<LiveUi>().set_b2b(b2b);
                    app.global::<LiveUi>().set_manual(-1);
                }
                live.borrow().apply(&weak);
            }
        });
        ui.on_set_talk_dynamic({
            let weak = weak.clone();
            let registry = registry.clone();
            move |on| {
                settings::set(TALK_DYNAMIC, json!(on));
                if let Some(c) = registry.get("[Master]", "duck_dynamic") {
                    c.set_bool(on);
                }
                if let Some(app) = weak.upgrade() {
                    app.global::<LiveUi>().set_talk_dynamic(on);
                }
            }
        });
        ui.on_set_talk_live_only({
            let weak = weak.clone();
            let registry = registry.clone();
            move |on| {
                settings::set(TALK_LIVE_ONLY, json!(on));
                if let Some(c) = registry.get("[Master]", "talkover_live_only") {
                    c.set_bool(on);
                }
                if let Some(app) = weak.upgrade() {
                    app.global::<LiveUi>().set_talk_live_only(on);
                }
            }
        });
        ui.on_set_now_playing({
            let live = live.clone();
            let weak = weak.clone();
            move |on| {
                settings::set(NOW_PLAYING, json!(on));
                if let Some(app) = weak.upgrade() {
                    app.global::<LiveUi>().set_now_playing(on);
                }
                live.borrow().apply(&weak);
            }
        });
        ui.on_check({
            let live = live.clone();
            let weak = weak.clone();
            move || {
                if let Some(app) = weak.upgrade() {
                    live.borrow_mut().start_check(&app);
                }
            }
        });
        ui.on_copy_tracklist({
            let weak = weak.clone();
            move || {
                if let Some(app) = weak.upgrade() {
                    let text = app.global::<LiveUi>().get_tracklist().to_string();
                    if !text.is_empty() {
                        live_b2b::copy_to_clipboard(&text);
                    }
                }
            }
        });
        ui.on_set_decks_only({
            let weak = weak.clone();
            move |on| {
                settings::set(DECKS_ONLY, json!(on));
                if let Some(app) = weak.upgrade() {
                    app.global::<LiveUi>().set_decks_only(on);
                }
            }
        });
        ui.on_set_screen_only({
            let live = live.clone();
            let weak = weak.clone();
            move |on| {
                settings::set(SCREEN_ONLY, json!(on));
                if let Some(app) = weak.upgrade() {
                    app.global::<LiveUi>().set_screen_only(on);
                }
                live.borrow().apply(&weak);
            }
        });
        ui.on_set_names({
            let live = live.clone();
            let weak = weak.clone();
            move |a, b| {
                settings::set(DJ_A, json!(a.as_str()));
                settings::set(DJ_B, json!(b.as_str()));
                if let Some(app) = weak.upgrade() {
                    app.global::<LiveUi>().set_dj_a(a);
                    app.global::<LiveUi>().set_dj_b(b);
                }
                live.borrow().apply(&weak);
            }
        });
        ui.on_set_rotate({
            let live = live.clone();
            let weak = weak.clone();
            move |bars| {
                settings::set(ROTATE, json!(bars));
                if let Some(app) = weak.upgrade() {
                    app.global::<LiveUi>().set_rotate_bars(bars);
                }
                live.borrow().apply(&weak);
            }
        });
        ui.on_set_stream({
            let weak = weak.clone();
            move |on| {
                settings::set(STREAM, json!(on));
                if let Some(app) = weak.upgrade() {
                    app.global::<LiveUi>().set_stream(on);
                }
            }
        });
        ui.on_set_record({
            let weak = weak.clone();
            move |on| {
                settings::set(RECORD, json!(on));
                if let Some(app) = weak.upgrade() {
                    app.global::<LiveUi>().set_record(on);
                }
            }
        });
        ui.on_set_platform({
            let live = live.clone();
            let weak = weak.clone();
            move |p| {
                settings::set(PLATFORM, json!(p));
                let server_val = load_server_for(p);
                let key_val = keychain_for(p)
                    .and_then(|e| e.get_password().ok())
                    .unwrap_or_default();
                live.borrow_mut().key = key_val.clone();
                live.borrow_mut().last_clipboard_text = String::new();
                if let Some(app) = weak.upgrade() {
                    let ui = app.global::<LiveUi>();
                    ui.set_platform(p);
                    ui.set_server(server_val.into());
                    ui.set_key(key_val.into());
                    ui.set_key_status("".into());

                    // Ao selecionar YouTube, se ainda estava em vertical, ajusta para horizontal automaticamente
                    if p == 2 && ui.get_orientation() == 0 {
                        ui.set_orientation(1);
                        settings::set(ORIENTATION, json!(1));
                        if let Some(session) = &live.borrow().session {
                            session.set_size(size_for(1, ui.get_quality()));
                        }
                    }
                }
            }
        });
        ui.on_set_orientation({
            let live = live.clone();
            let weak = weak.clone();
            move |orient| {
                settings::set(ORIENTATION, json!(orient));
                let Some(app) = weak.upgrade() else { return };
                let ui = app.global::<LiveUi>();
                ui.set_orientation(orient);
                if let Some(session) = &live.borrow().session {
                    session.set_size(size_for(orient, ui.get_quality()));
                }
            }
        });
        ui.on_set_quality({
            let live = live.clone();
            let weak = weak.clone();
            move |q| {
                settings::set(QUALITY, json!(q));
                let Some(app) = weak.upgrade() else { return };
                let ui = app.global::<LiveUi>();
                ui.set_quality(q);
                if let Some(session) = &live.borrow().session {
                    session.set_size(size_for(ui.get_orientation(), q));
                }
            }
        });
        ui.on_set_server({
            let weak = weak.clone();
            move |s| {
                let s = s.trim();
                let p = weak.upgrade().map(|app| app.global::<LiveUi>().get_platform()).unwrap_or(0);
                let key = match p {
                    2 => SERVER_YOUTUBE,
                    1 => SERVER_INSTAGRAM,
                    _ => SERVER_TIKTOK,
                };
                settings::set(key, json!(s));
            }
        });
        ui.on_set_key({
            let live = live.clone();
            let weak = weak.clone();
            move |k| {
                let k = k.trim().to_string();
                let p = weak.upgrade().map(|app| app.global::<LiveUi>().get_platform()).unwrap_or(0);
                if let Some(e) = keychain_for(p) {
                    let _ = if k.is_empty() {
                        e.delete_credential()
                    } else {
                        e.set_password(&k)
                    };
                }
                live.borrow_mut().key = k;
            }
        });
        ui.on_paste_key({
            let live = live.clone();
            let weak = weak.clone();
            move || {
                if let Some(app) = weak.upgrade() {
                    live.borrow_mut().paste_key_manual(&app);
                }
            }
        });
        ui.on_pick({
            let live = live.clone();
            let weak = weak.clone();
            move |i| {
                if let Some(app) = weak.upgrade() {
                    app.global::<LiveUi>().set_manual(i);
                }
                live.borrow().apply(&weak);
            }
        });
        ui.on_go({
            let live = live.clone();
            let weak = weak.clone();
            move || {
                if let Some(app) = weak.upgrade() {
                    live.borrow().go(&app);
                }
            }
        });
        ui.on_stop({
            let live = live.clone();
            move || {
                if let Some(s) = &live.borrow().session {
                    s.stop_live();
                }
            }
        });
        ui.on_toggle_projector({
            let live = live.clone();
            let weak = weak.clone();
            move || {
                if let Some(app) = weak.upgrade() {
                    Self::toggle_projector(&live, &app);
                }
            }
        });
        // ── B2B Online Remote — Fase 1 callbacks ────────────────────────────
        ui.on_b2b_create_room({
            let live = live.clone();
            let weak = weak.clone();
            move || {
                let code = live_b2b::generate_room_code();
                let net = live_b2b::B2bNetworkSession::start_host(live_b2b::DEFAULT_B2B_PORT);
                let broadcaster = live_b2b::B2bBroadcaster::start(code.clone(), live_b2b::DEFAULT_B2B_PORT);
                let mut l = live.borrow_mut();
                l.b2b_room_code = code.clone();
                l.b2b_public_ip.clear();
                l.b2b_net = Some(net);
                l.b2b_broadcaster = Some(broadcaster);
                if let Some(app) = weak.upgrade() {
                    let ui = app.global::<LiveUi>();
                    ui.set_b2b_room_code(code.into());
                    ui.set_b2b_public_ip("".into());
                    ui.set_b2b_online_state(1);
                }

                // Descobre o IP público via STUN em segundo plano
                let (tx, rx) = std::sync::mpsc::channel();
                l.stun_rx = Some(rx);
                std::thread::spawn(move || {
                    if let Some(endpoint) = live_b2b::discover_public_endpoint() {
                        let _ = tx.send(endpoint);
                    }
                });
            }
        });
        ui.on_b2b_copy_code({
            let live = live.clone();
            move || {
                let l = live.borrow();
                let text = if l.b2b_public_ip.is_empty() {
                    l.b2b_room_code.clone()
                } else {
                    format!("Código: {} (IP internet: {})", l.b2b_room_code, l.b2b_public_ip)
                };
                live_b2b::copy_to_clipboard(&text);
            }
        });
        ui.on_b2b_join_room({
            let live = live.clone();
            let weak = weak.clone();
            move |code| {
                let code = code.trim().to_string();
                if code.len() < 4 {
                    return;
                }

                // Se o usuário digitou ou colou um IP/Host (contém '.' ou ':'), conecta diretamente pela Internet
                if code.contains('.') || code.contains(':') {
                    let (host, port) = if let Some((h, p)) = code.split_once(':') {
                        (h.to_string(), p.parse::<u16>().unwrap_or(live_b2b::DEFAULT_B2B_PORT))
                    } else {
                        (code.clone(), live_b2b::DEFAULT_B2B_PORT)
                    };
                    let net = live_b2b::B2bNetworkSession::start_guest(&host, port);
                    net.send(live_b2b::B2bMessage::Handshake {
                        guest_name: "DJ Convidado".into(),
                        code: code.clone(),
                    });
                    live.borrow_mut().b2b_net = Some(net);
                    if let Some(app) = weak.upgrade() {
                        let ui = app.global::<LiveUi>();
                        ui.set_b2b_online_state(3);
                        ui.set_b2b_guest_name("DJ Convidado".into());
                        let own_deck = ui.get_b2b_own_deck();
                        let l = live.borrow();
                        live_b2b::apply_deck_lock(&l.registry, true, own_deck);
                    }
                    return;
                }

                let discovery = live_b2b::B2bDiscoveryHandle::start(
                    code.clone(),
                    Duration::from_secs(15),
                );
                let mut l = live.borrow_mut();
                if let Some(disc) = l.b2b_discovery.take() {
                    disc.cancel();
                }
                l.b2b_room_code = code;
                l.b2b_discovery = Some(discovery);
                if let Some(app) = weak.upgrade() {
                    let ui = app.global::<LiveUi>();
                    ui.set_b2b_online_state(4);
                    ui.set_b2b_discovery_failed(false);
                    ui.set_error("".into());
                }
            }
        });
        ui.on_b2b_cancel({
            let live = live.clone();
            let weak = weak.clone();
            move || {
                let mut l = live.borrow_mut();
                if let Some(net) = l.b2b_net.take() {
                    net.close();
                }
                if let Some(bc) = l.b2b_broadcaster.take() {
                    bc.stop();
                }
                if let Some(disc) = l.b2b_discovery.take() {
                    disc.cancel();
                }
                live_b2b::apply_deck_lock(&l.registry, false, 0);
                if let Some(app) = weak.upgrade() {
                    let ui = app.global::<LiveUi>();
                    ui.set_b2b_online_state(0);
                    ui.set_b2b_room_code("".into());
                    ui.set_b2b_public_ip("".into());
                    ui.set_b2b_join_code("".into());
                    ui.set_b2b_guest_name("".into());
                    ui.set_b2b_host_ip("".into());
                    ui.set_b2b_discovery_failed(false);
                    ui.set_error("".into());
                }
            }
        });
        ui.on_b2b_join_direct({
            let live = live.clone();
            let weak = weak.clone();
            move |ip| {
                let ip = ip.trim().to_string();
                if ip.is_empty() {
                    return;
                }
                let net = live_b2b::B2bNetworkSession::start_guest(&ip, live_b2b::DEFAULT_B2B_PORT);
                net.send(live_b2b::B2bMessage::Handshake {
                    guest_name: "DJ Convidado".into(),
                    code: String::new(),
                });
                live.borrow_mut().b2b_net = Some(net);
                if let Some(app) = weak.upgrade() {
                    let ui = app.global::<LiveUi>();
                    ui.set_b2b_online_state(3);
                    ui.set_b2b_guest_name("DJ Convidado".into());
                    let own_deck = ui.get_b2b_own_deck();
                    let l = live.borrow();
                    live_b2b::apply_deck_lock(&l.registry, true, own_deck);
                }
            }
        });
        ui.on_b2b_set_own_deck({
            let live = live.clone();
            let weak = weak.clone();
            move |deck| {
                if let Some(app) = weak.upgrade() {
                    let ui = app.global::<LiveUi>();
                    ui.set_b2b_own_deck(deck);
                    let connected = ui.get_b2b_online_state() == 3;
                    if connected {
                        let l = live.borrow();
                        live_b2b::apply_deck_lock(&l.registry, true, deck);
                    }
                }
            }
        });
        ui.on_license_copy_machine_id({
            let mid = machine_id.clone();
            move || {
                live_b2b::copy_to_clipboard(&mid);
            }
        });
        ui.on_license_validate_key({
            let live = live.clone();
            let weak = weak.clone();
            move |key| {
                let mut l = live.borrow_mut();
                let res = l.license_mgr.activate_key(&key);
                if let Some(app) = weak.upgrade() {
                    let ui = app.global::<LiveUi>();
                    match res {
                        Ok(payload) => {
                            ui.set_license_active(true);
                            ui.set_license_status_text(format!("Ativado para {} ({})", payload.email, payload.tier).into());
                            ui.set_license_feedback_msg(format!("Sucesso! Licença comercial validada para {}", payload.email).into());
                        }
                        Err(err) => {
                            ui.set_license_feedback_msg(format!("Erro ao ativar: {err}").into());
                        }
                    }
                }
            }
        });
        // ────────────────────────────────────────────────────────────────────
        ui.on_finish({
            let live = live.clone();
            let weak = weak.clone();
            move || {
                let mut l = live.borrow_mut();
                l.timer.stop();
                if let Some(w) = l.projector.take() {
                    let _ = w.hide();
                }
                l.session = None;
                if let Some(app) = weak.upgrade() {
                    let ui = app.global::<LiveUi>();
                    ui.set_started(false);
                    ui.set_on_air(false);
                    ui.set_projector_open(false);
                    ui.set_qr1(Image::default());
                    ui.set_qr2(Image::default());
                    ui.set_preview(Image::default());
                }
            }
        });
        live
    }

    /// The panel opened: start the cameras and the picture, once.
    fn open(live: &Rc<RefCell<Self>>, app: &AppWindow) {
        let ui = app.global::<LiveUi>();
        if live.borrow().session.is_none() {
            let started = {
                let l = live.borrow();
                let reg = l.registry.clone();
                let decks: Decks = Box::new(move || director::read_decks(&reg, NUM_DECKS));
                let audio: Box<dyn AudioSource> = match &l.master {
                    Some(m) => Box::new(m.clone()),
                    None => Box::new(Silence),
                };
                let dir = settings::config_dir()
                    .unwrap_or_else(std::env::temp_dir)
                    .join("live");
                let size = size_for(ui.get_orientation(), ui.get_quality());
                Session::start(&dir, size, FPS, l.rate, decks, audio, settings_from(&ui))
            };
            match started {
                Ok(session) => {
                    for slot in 0..2 {
                        let qr = session.phones().qr(slot, 4).map(|(side, px)| {
                            Image::from_rgba8(SharedPixelBuffer::<Rgba8Pixel>::clone_from_slice(
                                &px,
                                side as u32,
                                side as u32,
                            ))
                        });
                        let url = session.phones().url(slot).unwrap_or_default();
                        if slot == 0 {
                            ui.set_qr1(qr.unwrap_or_default());
                            ui.set_url1(url.into());
                        } else {
                            ui.set_qr2(qr.unwrap_or_default());
                            ui.set_url2(url.into());
                        }
                    }
                    ui.set_ffmpeg_missing(session.ffmpeg().is_none());
                    ui.set_error(if live.borrow().master.is_none() {
                        "Sem cópia do master: a transmissão sai sem som.".into()
                    } else {
                        "".into()
                    });
                    ui.set_started(true);
                    live.borrow_mut().session = Some(session);
                }
                Err(e) => {
                    ui.set_error(format!("As câmeras não ligaram: {e}").into());
                    return;
                }
            }
            let weak = app.as_weak();
            let l2 = live.clone();
            live.borrow()
                .timer
                .start(TimerMode::Repeated, Duration::from_millis(30), move || {
                    if let Some(app) = weak.upgrade() {
                        l2.borrow_mut().poll(&app);
                    }
                });
        }
    }

    fn toggle_projector(live: &Rc<RefCell<Self>>, app: &AppWindow) {
        let is_open = live.borrow().projector.is_some();
        if is_open {
            live.borrow_mut().close_projector(app);
        } else {
            Self::open(live, app);
            live.borrow_mut().open_projector(app);
        }
    }

    fn open_projector(&mut self, app: &AppWindow) {
        if self.projector.is_some() {
            return;
        }
        let ui = app.global::<LiveUi>();
        let Ok(window) = LiveProjectorWindow::new() else {
            ui.set_projector_open(false);
            return;
        };
        window.on_toggle_full_screen({
            let weak = window.as_weak();
            move || {
                if let Some(p) = weak.upgrade() {
                    p.window().with_winit_window(|w| {
                        if w.fullscreen().is_some() {
                            w.set_fullscreen(None);
                        } else {
                            w.set_fullscreen(Some(Fullscreen::Borderless(w.current_monitor())));
                        }
                    });
                }
            }
        });
        window.on_leave_full_screen({
            let weak = window.as_weak();
            move || {
                if let Some(p) = weak.upgrade() {
                    p.window().with_winit_window(|w| w.set_fullscreen(None));
                }
            }
        });
        let weak_app = app.as_weak();
        window.window().on_close_requested(move || {
            if let Some(app) = weak_app.upgrade() {
                app.global::<LiveUi>().set_projector_open(false);
            }
            CloseRequestResponse::HideWindow
        });
        if window.show().is_ok() {
            ui.set_projector_open(true);
            if let Some(s) = &self.session {
                s.set_fast_preview(true);
            }
            self.projector = Some(window);
        } else {
            ui.set_projector_open(false);
        }
    }

    fn close_projector(&mut self, app: &AppWindow) {
        if let Some(w) = self.projector.take() {
            let _ = w.hide();
        }
        app.global::<LiveUi>().set_projector_open(false);
        if let Some(s) = &self.session {
            s.set_fast_preview(false);
        }
    }

    /// Hands the session what the panel says.
    fn apply(&self, weak: &slint::Weak<AppWindow>) {
        let (Some(s), Some(app)) = (&self.session, weak.upgrade()) else {
            return;
        };
        let mut new = settings_from(&app.global::<LiveUi>());
        new.look.now_playing = self.now_playing_shown(&app.global::<LiveUi>());
        s.update(|cur| {
            *cur = Settings {
                votes: cur.votes,
                ..new
            }
        });
    }

    /// The track the audience hears: of the decks playing a track, the one
    /// with its volume fader highest. A new deck takes over once it has
    /// been louder for a few seconds, so a mix's overlap doesn't flicker.
    fn on_air_deck(&self, app: &AppWindow) -> Option<(usize, String)> {
        use slint::Model as _;
        let decks = app.get_decks();
        let mut best: Option<(usize, f64, String)> = None;
        for d in 0..NUM_DECKS.min(decks.row_count()) {
            let group = format!("[Channel{}]", d + 1);
            let get = |k: &str| self.registry.get(&group, k).map_or(0.0, |c| c.get());
            if get("play") < 0.5 {
                continue;
            }
            let info = decks.row_data(d).unwrap_or_default();
            let (artist, title) = (info.artist.trim().to_string(), info.title.trim().to_string());
            if title.is_empty() {
                continue;
            }
            let text = if artist.is_empty() { title } else { format!("{artist} – {title}") };
            let volume = get("volume");
            if best.as_ref().is_none_or(|(_, v, _)| volume > *v) {
                best = Some((d, volume, text));
            }
        }
        best.map(|(d, _, t)| (d, t))
    }

    /// What the picture shows as "now playing", if switched on.
    fn now_playing_shown(&self, ui: &LiveUi) -> Option<String> {
        if !ui.get_now_playing() {
            return None;
        }
        self.on_air_track.as_ref().map(|(_, t, _)| t.clone())
    }

    /// Follows the track on air: the picture's "now playing", and while on
    /// air the tracklist, which is shown when the broadcast ends.
    fn follow_on_air_track(&mut self, app: &AppWindow, on_air: bool, seconds: f64) {
        const TAKE_OVER: Duration = Duration::from_secs(6);
        let ui = app.global::<LiveUi>();
        if on_air && !self.was_on_air {
            self.tracklist.clear();
            ui.set_tracklist("".into());
            // The track already playing opens the list at 00:00.
            if let Some((_, t, _)) = &self.on_air_track {
                self.tracklist.push((0.0, t.clone()));
            }
        }
        if !on_air && self.was_on_air && !self.tracklist.is_empty() {
            let text = tracklist_text(&self.tracklist);
            ui.set_tracklist(text.clone().into());
            save_tracklist(&text);
        }
        self.was_on_air = on_air;
        let now = Instant::now();
        let heard = self.on_air_deck(app);
        let changed = match (&self.on_air_track, heard) {
            (_, None) => {
                self.candidate = None;
                None
            }
            (None, Some((d, t))) => Some((d, t)),
            (Some((cd, ct, _)), Some((d, t))) if (*cd, ct.as_str()) == (d, t.as_str()) => {
                self.candidate = None;
                None
            }
            // The same deck with a new track: at once.
            (Some((cd, _, _)), Some((d, t))) if *cd == d => Some((d, t)),
            // Another deck: once it has been the loudest for a while, so a
            // mix's overlap doesn't flicker.
            (Some(_), Some((d, t))) => match &self.candidate {
                Some((pd, pt, since)) if (*pd, pt.as_str()) == (d, t.as_str()) => {
                    (now.duration_since(*since) >= TAKE_OVER).then_some((d, t))
                }
                _ => {
                    self.candidate = Some((d, t, now));
                    None
                }
            },
        };
        if let Some((d, t)) = changed {
            self.candidate = None;
            self.on_air_track = Some((d, t.clone(), now));
            if on_air && self.tracklist.last().is_none_or(|(_, last)| *last != t) {
                self.tracklist.push((seconds.max(0.0), t));
            }
            let shown = self.now_playing_shown(&ui);
            if let Some(s) = &self.session {
                s.update(|cur| cur.look.now_playing = shown.clone());
            }
            ui.set_now_playing_text(
                self.on_air_track.as_ref().map(|(_, t, _)| t.as_str()).unwrap_or("").into(),
            );
        }
    }

    fn start_check(&mut self, app: &AppWindow) {
        let ui = app.global::<LiveUi>();
        ui.set_checking(true);
        ui.set_check_report("".into());
        let upload = Arc::new(std::sync::Mutex::new(None));
        let out = upload.clone();
        std::thread::spawn(move || {
            let r = measure_upload();
            *out.lock().unwrap_or_else(|e| e.into_inner()) = Some(r);
        });
        self.check = Some(PreLiveCheck {
            started: Instant::now(),
            mic_max: 0.0,
            master_max: 0.0,
            clipped: false,
            upload,
        });
    }

    /// Watches the levels while the check runs, then says what it found.
    fn follow_check(&mut self, app: &AppWindow, cameras_live: usize) {
        let Some(c) = &mut self.check else { return };
        let get = |g: &str, k: &str| self.registry.get(g, k).map_or(0.0, |c| c.get());
        c.mic_max = c.mic_max.max(get("[Microphone]", "VuMeter"));
        c.master_max = c.master_max.max(get("[Master]", "VuMeter"));
        c.clipped |= get("[Master]", "PeakIndicator") > 0.5;
        let upload = c.upload.lock().unwrap_or_else(|e| e.into_inner()).clone();
        let (Some(upload), true) = (upload, c.started.elapsed() >= CHECK_FOR) else {
            return;
        };
        let ui = app.global::<LiveUi>();
        let report = check_report(
            &upload,
            ui.get_quality() == 1,
            get("[Microphone]", "input_configured") > 0.5,
            c.mic_max,
            c.master_max,
            c.clipped,
            !ui.get_screen_only(),
            cameras_live,
        );
        ui.set_check_report(report.into());
        ui.set_checking(false);
        self.check = None;
    }

    fn go(&self, app: &AppWindow) {
        let ui = app.global::<LiveUi>();
        let Some(s) = &self.session else {
            return;
        };
        let rtmp = if ui.get_stream() {
            match output::rtmp_url(&ui.get_server(), &self.key) {
                Some(u) => Some(u),
                None => {
                    let plat = if ui.get_platform() == 1 { "do Instagram" } else { "do TikTok" };
                    ui.set_error(
                        format!(
                            "Cole a URL do servidor (rtmp://… ou rtmps://…) e a chave de transmissão {plat}."
                        )
                        .into(),
                    );
                    return;
                }
            }
        } else {
            None
        };
        let record = ui.get_record().then(|| {
            let dir = recordings_dir();
            let _ = std::fs::create_dir_all(&dir);
            dir.join(format!("Battle Live {}.mp4", stamp()))
        });
        match s.go_live(Destinations { rtmp, record }) {
            Ok(()) => ui.set_error("".into()),
            Err(e) => ui.set_error(e.into()),
        }
    }

    fn poll(&mut self, app: &AppWindow) {
        let Some(s) = &self.session else {
            return;
        };
        let ui = app.global::<LiveUi>();
        let st = s.state();

        let has_projector = self.projector.is_some();
        if !ui.get_projector_open() && has_projector {
            self.close_projector(app);
            return;
        }

        // The window's picture, for the screen part of the stream.
        let every = if st.on_air || has_projector {
            SCREEN_ON_AIR
        } else {
            SCREEN_PREVIEW
        };
        if self.last_screen.elapsed() >= every {
            self.last_screen = Instant::now();
            if let Ok(shot) = app.window().take_snapshot() {
                let (w, h) = (shot.width(), shot.height());
                // "Decks only": the window cut where the browser starts.
                let top = (app.get_browser_top() * app.window().scale_factor()).round() as u32;
                let h = if ui.get_decks_only() && top > 40 && top < h {
                    top
                } else {
                    h
                };
                let bytes = &shot.as_bytes()[..(w * h * 4) as usize];
                if let Some(f) = Frame::new(w, h, bytes.to_vec()) {
                    s.set_screen(f);
                }
            }
        }
        if has_projector {
            if let Some(p) = s.preview() {
                let img = Image::from_rgba8(
                    SharedPixelBuffer::<Rgba8Pixel>::clone_from_slice(&p.rgba, p.width, p.height),
                );
                if let Some(proj) = &self.projector {
                    proj.set_frame(img.clone());
                }
                if self.last_preview.elapsed() >= Duration::from_millis(150) {
                    self.last_preview = Instant::now();
                    ui.set_preview(img);
                }
            }
        } else if self.last_preview.elapsed() >= Duration::from_millis(200) {
            self.last_preview = Instant::now();
            if let Some(p) = s.preview() {
                ui.set_preview(Image::from_rgba8(
                    SharedPixelBuffer::<Rgba8Pixel>::clone_from_slice(&p.rgba, p.width, p.height),
                ));
            }
        }
        let cams = &st.cameras;
        ui.set_cam1_live(cams[0].live);
        ui.set_cam2_live(cams[1].live);
        ui.set_cam1_status(camera_text(&cams[0]).into());
        ui.set_cam2_status(camera_text(&cams[1]).into());
        ui.set_on_air(st.on_air);
        ui.set_time(clock(st.seconds).into());
        self.follow_on_air_track(app, st.on_air, st.seconds as f64);
        let cameras_live = st.cameras.iter().filter(|c| c.live).count();
        self.follow_check(app, cameras_live);
        ui.set_health(
            if st.output.fps > 0.0 {
                format!(
                    "{:.0} quadros/s · {:.0} kbit/s · velocidade {:.2}×",
                    st.output.fps, st.output.kbps, st.output.speed
                )
            } else {
                "Conectando…".into()
            }
            .into(),
        );
        if let Some(e) = &st.error {
            ui.set_error(e.as_str().into());
        }
        if let Some(shot) = st.shot {
            let names = [ui.get_dj_a().to_string(), ui.get_dj_b().to_string()];
            ui.set_shot(shot_text(&shot, &names).into());
        }

        // ── B2B Online: Resolução de IP Público (STUN) ──────────────────────
        if let Some(rx) = &self.stun_rx {
            if let Ok(endpoint) = rx.try_recv() {
                let ip_str = format!("{endpoint}");
                self.b2b_public_ip = ip_str.clone();
                ui.set_b2b_public_ip(ip_str.into());
                self.stun_rx = None;
            }
        }

        // ── B2B Online: Auto-descoberta na rede local ───────────────────────
        if let Some(result) = self.b2b_discovery.as_ref().and_then(|d| d.try_result()) {
            self.b2b_discovery = None;
            match result {
                Some((host_ip, port)) => {
                    let net = live_b2b::B2bNetworkSession::start_guest(&host_ip, port);
                    net.send(live_b2b::B2bMessage::Handshake {
                        guest_name: "DJ Convidado".into(),
                        code: self.b2b_room_code.clone(),
                    });
                    self.b2b_net = Some(net);
                    ui.set_b2b_online_state(3);
                    ui.set_b2b_guest_name("DJ Convidado".into());
                    live_b2b::apply_deck_lock(&self.registry, true, ui.get_b2b_own_deck());
                }
                None => {
                    ui.set_b2b_online_state(2);
                    ui.set_b2b_discovery_failed(true);
                }
            }
        }

        // ── B2B Online: Sincronização de Rede em 30 Hz ──────────────────────
        if let Some(net) = &self.b2b_net {
            // Se o host detectou a chegada do convidado, atualiza o status na UI
            if ui.get_b2b_online_state() == 1 && net.is_connected() {
                ui.set_b2b_online_state(3);
                ui.set_b2b_guest_name("DJ Convidado".into());
            }

            // Processa mensagens recebidas do DJ remoto
            while let Some(msg) = net.try_recv() {
                match msg {
                    live_b2b::B2bMessage::Handshake { guest_name, .. } => {
                        ui.set_b2b_online_state(3);
                        ui.set_b2b_guest_name(guest_name.into());
                        self.last_sent_track = [None; NUM_DECKS];
                    }
                    live_b2b::B2bMessage::DeckUpdate(remote_state) => {
                        live_b2b::apply_remote_deck(&self.registry, &remote_state);
                    }
                    live_b2b::B2bMessage::TrackLoaded(track_msg) => {
                        live_b2b::apply_remote_track(&self.loaded_tracks, &track_msg);
                    }
                    live_b2b::B2bMessage::TrackUnloaded { deck_index } => {
                        if let Ok(mut l) = self.loaded_tracks.write() {
                            if deck_index < l.len() {
                                l[deck_index] = None;
                            }
                        }
                    }
                    live_b2b::B2bMessage::CameraFrame { width, height, jpeg } => {
                        if let Some(s) = &self.session {
                            // Decodifica JPEG remoto e alimenta o compositor (slot 1)
                            if let Ok(img) = image::load_from_memory(&jpeg) {
                                let rgba = img.to_rgba8().into_raw();
                                if let Some(frame) = Frame::new(width, height, rgba) {
                                    s.set_remote_camera(Some(frame));
                                    ui.set_cam2_live(true);
                                }
                            }
                        }
                    }
                    live_b2b::B2bMessage::AudioOpus { data } => {
                        if let Some(dec) = &mut self.opus_decoder {
                            let mut decoded = vec![0.0f32; 960 * 2];
                            if let Ok(len) = dec.decode_float(&data, &mut decoded, false) {
                                if let Some(s) = &self.session {
                                    s.push_remote_audio(&decoded[..len * 2]);
                                }
                            }
                        }
                    }
                    live_b2b::B2bMessage::CueTrigger { deck_index, position } => {
                        let g = format!("[Channel{}]", deck_index + 1);
                        if let Some(c) = self.registry.get(&g, "playposition") {
                            c.force(position as f64);
                        }
                    }
                    live_b2b::B2bMessage::Heartbeat => {}
                }
            }

            // Transmite o estado do deck local para o DJ remoto
            if net.is_connected() {
                let own_deck = ui.get_b2b_own_deck() as usize;

                // Verifica se a faixa carregada no deck local mudou ou foi carregada
                if let Ok(tracks) = self.loaded_tracks.read() {
                    if own_deck < tracks.len() {
                        let cur_id = tracks[own_deck].as_ref().map(|t| (t.id, t.waveform.levels.len()));
                        if self.last_sent_track[own_deck] != cur_id {
                            self.last_sent_track[own_deck] = cur_id;
                            if let Some(t) = &tracks[own_deck] {
                                if !t.waveform.is_empty() {
                                    let track_msg = live_b2b::prepare_remote_track(own_deck, t);
                                    net.send(live_b2b::B2bMessage::TrackLoaded(track_msg));
                                }
                            } else {
                                net.send(live_b2b::B2bMessage::TrackUnloaded { deck_index: own_deck });
                            }
                        }
                    }
                }

                let local_state = live_b2b::capture_local_deck(&self.registry, own_deck);
                net.send(live_b2b::B2bMessage::DeckUpdate(local_state));

                // Transmite áudio do master local codificado em Opus para o DJ parceiro
                if let Some(m) = &mut self.master {
                    m.set_active(true);
                    let mut chunk = Vec::new();
                    m.drain_into(&mut chunk);
                    self.audio_pending.extend_from_slice(&chunk);

                    let frame_samples = 960 * 2; // 20 ms @ 48 kHz stereo
                    while self.audio_pending.len() >= frame_samples {
                        let samples: Vec<f32> = self.audio_pending.drain(..frame_samples).collect();
                        if let Some(enc) = &mut self.opus_encoder {
                            let mut out_buf = [0u8; 1000];
                            if let Ok(len) = enc.encode_float(&samples, &mut out_buf) {
                                net.send(live_b2b::B2bMessage::AudioOpus {
                                    data: out_buf[..len].to_vec(),
                                });
                            }
                        }
                    }
                }
            }
        }
        // ────────────────────────────────────────────────────────────────────
    }

    /// Verifica a área de transferência do sistema em busca de chaves de transmissão ou URLs RTMP.
    /// Chamado periodicamente a cada ~500ms pelo timer do openDJ.
    fn check_clipboard(&mut self, app: &AppWindow) {
        let ui = app.global::<LiveUi>();

        // Limpa a mensagem temporária de status após 6 segundos
        if let Some(time) = self.clipboard_status_time {
            if time.elapsed() >= Duration::from_secs(6) {
                self.clipboard_status_time = None;
                ui.set_key_status("".into());
            }
        }

        if !ui.get_stream() {
            return;
        }

        let mut clipboard = match arboard::Clipboard::new() {
            Ok(c) => c,
            Err(_) => return,
        };
        let text = match clipboard.get_text() {
            Ok(t) => t.trim().to_string(),
            Err(_) => return,
        };

        if text.is_empty() || text == self.last_clipboard_text {
            return;
        }

        // 1. Detecção automática de URL de servidor RTMP / RTMPS
        if (text.starts_with("rtmp://") || text.starts_with("rtmps://"))
            && !text.contains(' ')
            && text.len() >= 15
            && text.len() <= 250
        {
            self.last_clipboard_text = text.clone();
            let current_server = ui.get_server().to_string();
            if text != current_server {
                ui.set_server(text.clone().into());
                let p = ui.get_platform();
                let key = match p {
                    2 => SERVER_YOUTUBE,
                    1 => SERVER_INSTAGRAM,
                    _ => SERVER_TIKTOK,
                };
                settings::set(key, json!(text));
                self.clipboard_status_time = Some(Instant::now());
                ui.set_key_status("✅ URL do servidor detectada e preenchida!".into());
            }
            return;
        }

        // 2. Detecção automática de chave de transmissão (Instagram / TikTok / YouTube)
        // Chaves de stream nunca contêm espaços, não começam com http/rtmp, têm comprimento >= 16 e <= 350
        if !text.contains(' ')
            && !text.contains('\n')
            && !text.contains('\r')
            && !text.starts_with("http://")
            && !text.starts_with("https://")
            && !text.starts_with("rtmp://")
            && !text.starts_with("rtmps://")
            && text.len() >= 16
            && text.len() <= 350
        {
            self.last_clipboard_text = text.clone();
            if text != self.key {
                self.key = text.clone();
                let p = ui.get_platform();
                if let Some(e) = keychain_for(p) {
                    let _ = e.set_password(&text);
                }
                ui.set_key(text.into());
                let platform_name = match p {
                    2 => "YouTube",
                    1 => "Instagram",
                    _ => "TikTok",
                };
                self.clipboard_status_time = Some(Instant::now());
                ui.set_key_status(format!("✅ Chave do {platform_name} detectada automaticamente!").into());
            }
        }
    }

    /// Cola manualmente a chave ou URL da área de transferência ao clicar no botão "Colar".
    fn paste_key_manual(&mut self, app: &AppWindow) {
        let ui = app.global::<LiveUi>();
        let mut clipboard = match arboard::Clipboard::new() {
            Ok(c) => c,
            Err(e) => {
                ui.set_key_status(format!("❌ Erro ao acessar área de transferência: {e}").into());
                self.clipboard_status_time = Some(Instant::now());
                return;
            }
        };
        let text = match clipboard.get_text() {
            Ok(t) => t.trim().to_string(),
            Err(_) => {
                ui.set_key_status("❌ Nenhum texto na área de transferência.".into());
                self.clipboard_status_time = Some(Instant::now());
                return;
            }
        };

        if text.is_empty() {
            ui.set_key_status("❌ A área de transferência está vazia.".into());
            self.clipboard_status_time = Some(Instant::now());
            return;
        }

        if text.starts_with("rtmp://") || text.starts_with("rtmps://") {
            ui.set_server(text.clone().into());
            let p = ui.get_platform();
            let key = if p == 1 { SERVER_INSTAGRAM } else { SERVER_TIKTOK };
            settings::set(key, json!(text));
            self.last_clipboard_text = text.clone();
            self.clipboard_status_time = Some(Instant::now());
            ui.set_key_status("✅ URL RTMP colada com sucesso!".into());
            return;
        }

        self.key = text.clone();
        self.last_clipboard_text = text.clone();
        let p = ui.get_platform();
        if let Some(e) = keychain_for(p) {
            let _ = e.set_password(&text);
        }
        ui.set_key(text.into());
        let platform_name = if p == 1 { "Instagram" } else { "TikTok" };
        self.clipboard_status_time = Some(Instant::now());
        ui.set_key_status(format!("✅ Chave do {platform_name} colada com sucesso!").into());
    }
}

/// The tracklist as YouTube reads chapters: "00:00 Artist – Title", one a
/// line, the first at 00:00 (YouTube needs that), hours when the set is
/// longer than one.
fn tracklist_text(list: &[(f64, String)]) -> String {
    let long = list.last().is_some_and(|(s, _)| *s >= 3600.0);
    list.iter()
        .enumerate()
        .map(|(i, (secs, track))| {
            let t = if i == 0 { 0 } else { secs.round() as u64 };
            let stamp = if long {
                format!("{}:{:02}:{:02}", t / 3600, t / 60 % 60, t % 60)
            } else {
                format!("{:02}:{:02}", t / 60, t % 60)
            };
            format!("{stamp} {track}")
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Keeps the tracklist in openDJ's folder (`live-tracklists`), named by
/// when the broadcast ended.
fn save_tracklist(text: &str) {
    let Some(dir) = settings::config_dir().map(|d| d.join("live-tracklists")) else {
        return;
    };
    let name = chrono_name();
    let _ = std::fs::create_dir_all(&dir).and_then(|_| std::fs::write(dir.join(name), text));
}

/// "live-<seconds since 1970>.txt": sortable, and needs no clock crate.
fn chrono_name() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    format!("live-{secs}.txt")
}

fn settings_from(ui: &LiveUi) -> Settings {
    let b2b = ui.get_b2b();
    let manual = match (b2b, ui.get_manual()) {
        (_, -1) => None,
        (true, 0) => Some(Scene::Only(0)),
        (true, 1) => Some(Scene::Only(1)),
        (true, _) => Some(Scene::Both),
        (false, i) => Some(Scene::Solo {
            main: (i.clamp(0, 1)) as usize,
        }),
    };
    let rotate = ui.get_rotate_bars().clamp(4, 64) as u32;
    Settings {
        mode: if b2b { Mode::B2b } else { Mode::Solo },
        look: Look {
            names: [ui.get_dj_a().to_string(), ui.get_dj_b().to_string()],
            tagline: if b2b {
                "B2B BATTLE".into()
            } else {
                "LIVE SET".into()
            },
            screen_only: ui.get_screen_only(),
            ..Look::default()
        },
        director: director::Config {
            rotate: Interval::Bars(rotate),
            ..director::Config::default()
        },
        votes: None,
        manual,
    }
}

fn camera_text(c: &opendj_live::phones::SlotStatus) -> String {
    if c.live {
        format!("{} · {:.0} quadros/s", c.device, c.fps)
    } else {
        "Aguardando o celular".into()
    }
}

fn shot_text(shot: &director::Shot, names: &[String; 2]) -> String {
    let what = match shot.scene {
        Scene::Only(d) => format!("Câmera: só {}", names[d.min(1)]),
        Scene::Both => "Câmera: os dois".into(),
        Scene::Solo { main: 0 } => "Câmera: rosto".into(),
        Scene::Solo { .. } => "Câmera: mãos".into(),
    };
    let how = if shot.manual {
        " (na mão)"
    } else {
        " (automático)"
    };
    match shot.next {
        Some(n) => format!(
            "{what}{how} · próximo: {} em {}",
            names[n.dj.min(1)],
            opendj_live::compose::clock(n.remaining)
        ),
        None => format!("{what}{how}"),
    }
}

fn name_or(key: &str, default: &str) -> String {
    let s = settings::string(key);
    if s.trim().is_empty() {
        default.into()
    } else {
        s
    }
}

/// Where recordings go: beside the mix recordings.
fn recordings_dir() -> PathBuf {
    settings::recording().dir
}

fn keychain_for(platform: i32) -> Option<keyring::Entry> {
    let id = match platform {
        2 => KEYCHAIN_YOUTUBE,
        1 => KEYCHAIN_INSTAGRAM,
        _ => KEYCHAIN_TIKTOK,
    };
    if let Ok(entry) = keyring::Entry::new(KEYCHAIN_SERVICE, id) {
        if platform == 0 && entry.get_password().is_err() {
            // Fallback para chave legada do TikTok salva anteriormente
            if let Ok(legacy) = keyring::Entry::new(KEYCHAIN_SERVICE, KEYCHAIN_ID) {
                if let Ok(pwd) = legacy.get_password() {
                    let _ = entry.set_password(&pwd);
                }
            }
        }
        Some(entry)
    } else {
        None
    }
}

fn load_server_for(platform: i32) -> String {
    match platform {
        2 => {
            let s = settings::string(SERVER_YOUTUBE);
            if s.trim().is_empty() {
                DEFAULT_YOUTUBE_SERVER.to_string()
            } else {
                s
            }
        }
        1 => {
            let s = settings::string(SERVER_INSTAGRAM);
            if s.trim().is_empty() {
                DEFAULT_INSTAGRAM_SERVER.to_string()
            } else {
                s
            }
        }
        _ => {
            let s = settings::string(SERVER_TIKTOK);
            if s.trim().is_empty() {
                let legacy = settings::string(SERVER);
                if legacy.trim().is_empty() {
                    DEFAULT_TIKTOK_SERVER.to_string()
                } else {
                    legacy
                }
            } else {
                s
            }
        }
    }
}

fn clock(seconds: f64) -> String {
    let s = seconds.max(0.0) as u64;
    if s >= 3600 {
        format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
    } else {
        format!("{}:{:02}", s / 60, s % 60)
    }
}

/// Now as a name for a file: 2026-11-18 21.04.05 (UTC).
fn stamp() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let days = (secs / 86_400) as i64;
    let (y, m, d) = civil(days);
    let t = secs % 86_400;
    format!(
        "{y:04}-{m:02}-{d:02} {:02}.{:02}.{:02}",
        t / 3600,
        t / 60 % 60,
        t % 60
    )
}

/// Days since 1970-01-01 as a date (Howard Hinnant's algorithm).
fn civil(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (yoe + era * 400 + i64::from(m <= 2), m, d)
}

#[cfg(test)]
mod tracklist_tests {
    use super::tracklist_text;

    #[test]
    fn reads_as_youtube_chapters() {
        let list = vec![(12.0, "A – One".to_string()), (330.4, "B – Two".to_string())];
        assert_eq!(tracklist_text(&list), "00:00 A – One\n05:30 B – Two");
        let long = vec![(0.0, "A".to_string()), (3725.0, "B".to_string())];
        assert_eq!(tracklist_text(&long), "0:00:00 A\n1:02:05 B");
    }
}

#[cfg(test)]
mod check_tests {
    use super::check_report;

    #[test]
    fn says_what_to_fix() {
        let r = check_report(&Ok(5.0), true, true, 0.4, 0.6, false, true, 1);
        assert!(r.starts_with("⚠ Internet: 5.0 Mb/s"), "{r}");
        assert!(r.contains("✔ Microfone") && r.contains("✔ Áudio") && r.contains("✔ Câmera"));
        let r = check_report(&Err("x".into()), false, false, 0.0, 1.0, true, false, 0);
        assert!(r.contains("✖ Áudio") && r.contains("nenhuma entrada") && !r.contains("Câmera"));
    }
}
