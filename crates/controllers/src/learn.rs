//! Map mode's learning: what a hardware control sent while an on-screen
//! control was picked, and the row of the DJ's own mapping that binds the
//! two. Like the editor's changes (see [`crate::edit`]), a learned control
//! is a row put over the Mixxx mapping the own mapping is based on.

use std::collections::{HashMap, HashSet};
use std::path::Path;

use crate::catalog::describe;
use crate::format::{Action, Light, LightSource, Midi, OpenDjMapping, Row};
use crate::mapping::{Mapping, Options, When};

/// What a hardware control sent, read as a binding: its message and how
/// its value is to be read.
#[derive(Clone, Debug, PartialEq)]
pub struct Heard {
    pub midi: Midi,
    /// Mixxx option names: `diff` or `rot64` for an endless encoder.
    pub options: Vec<String>,
}

/// Whether `msg` starts a control's message: a press, a turn or a move
/// (not a let-go, which follows every press).
pub fn starts(msg: &[u8]) -> bool {
    match msg {
        [s, _, v, ..] if s & 0xF0 == 0x90 => *v > 0,
        [s, _, _, ..] => matches!(s & 0xF0, 0xB0 | 0xE0),
        _ => false,
    }
}

/// Whether `msgs` (from one controller, oldest first) say enough to learn
/// from: a press does at once, a knob or fader after a few moves.
pub fn enough(msgs: &[Vec<u8>]) -> bool {
    match msgs.first() {
        Some(m) if m[0] & 0xF0 == 0x90 => true,
        Some(_) => msgs.len() >= 6,
        None => false,
    }
}

/// Reads what a control sent, oldest first: the first message that starts
/// one, the other half of a 14-bit pair if the next messages carry it, and
/// for a knob that keeps sending the same small steps, the endless mode.
pub fn hear(msgs: &[Vec<u8>]) -> Option<Heard> {
    let first = msgs.iter().find(|m| starts(m))?;
    let (status, number) = (first[0], first[1]);
    let mut midi = Midi::new(status, number);
    let mut options = Vec::new();
    if status & 0xF0 == 0xB0 {
        // Faders sending 14 bits: CC n with its fine half on CC n + 32.
        if number < 0x20
            && msgs
                .iter()
                .any(|m| m.len() >= 3 && m[0] == status && m[1] == number + 0x20)
        {
            midi.lsb = Some((status, number + 0x20));
        } else {
            let values: Vec<u8> = msgs
                .iter()
                .filter(|m| m.len() >= 3 && m[0] == status && m[1] == number)
                .map(|m| m[2])
                .collect();
            let distinct: HashSet<u8> = values.iter().copied().collect();
            // An absolute knob passes through values; an endless one sends
            // the same step again and again.
            if values.len() >= 3 && distinct.len() <= 2 {
                if values.iter().all(|&v| v <= 8 || v >= 120) {
                    options.push("diff".into());
                } else if values.iter().all(|&v| (56..=72).contains(&v) && v != 64) {
                    options.push("rot64".into());
                }
            }
        }
    }
    Some(Heard { midi, options })
}

/// Like [`hear`], for binding to `control` (`[Channel1],jog`). A control
/// that takes steps rather than positions (a jog wheel, the browse knob)
/// always gets an endless encoder's reading, so it turns both ways: `hear`
/// alone takes a wheel turned one way quickly, whose values keep changing,
/// for a knob, and the binding then only ever moves forward.
pub fn hear_for(msgs: &[Vec<u8>], control: &str) -> Option<Heard> {
    let mut heard = hear(msgs)?;
    let key = control.split_once(',').map_or(control, |(_, k)| k);
    if crate::host::is_relative(key) && heard.midi.status & 0xF0 == 0xB0 && heard.midi.lsb.is_none()
    {
        let (status, number) = (heard.midi.status, heard.midi.number);
        let values: Vec<u8> = msgs
            .iter()
            .filter(|m| m.len() >= 3 && m[0] == status && m[1] == number)
            .map(|m| m[2])
            .collect();
        // Steps around 64 (63 back, 65 on), or around 0 (127 back, 1 on).
        let centred = !values.is_empty() && values.iter().all(|v| (33..=95).contains(v));
        heard.options = vec![if centred { "spread64" } else { "selectknob" }.into()];
    }
    Some(heard)
}

/// What a control on screen that has no control of its own (a pad mode
/// tab) does instead, as `script:` and an openDJscript line:
/// `script:deck 1 set 'pad_tab' 2`.
pub const SCRIPT: &str = "script:";

/// The Mixxx control that shows whether `control` is active, or `None`
/// when that control has no known visual indicator. Used to add a LED
/// light automatically when a button is learned via Map mode.
///
/// For example, `[Channel1],play` → `[Channel1],play_indicator`;
/// `[Channel1],hotcue_3_activate` → `[Channel1],hotcue_3_enabled`.
pub fn light_for_bind(control: &str) -> Option<String> {
    let (group, key) = control.split_once(',')?;
    // Strip note-off suffix if present (shouldn't be, but guard anyway).
    let indicator = if key == "play" {
        "play_indicator".to_string()
    } else if key == "cue_default" {
        "cue_indicator".to_string()
    } else if key == "sync_enabled" {
        "sync_enabled".to_string()
    } else if key == "pfl" {
        "pfl".to_string()
    } else if key == "talkover" || key == "talkover_hold" {
        // The mic's buttons light while it is on.
        key.to_string()
    } else if let Some(n) = key.strip_prefix("hotcue_").and_then(|s| s.strip_suffix("_activate")) {
        format!("hotcue_{n}_enabled")
    } else {
        return None;
    };
    Some(format!("{group},{indicator}"))
}

/// Where and how bright a learned button's LED lights for `indicator`: the
/// button's own note at full velocity, except on the APC Key 25 mk2, whose
/// pads take their brightness from the channel (10 % on channel 1) and their
/// colour from the velocity: those light at full brightness in a colour for
/// what they do, as on a CDJ.
fn led_for(mapping: &str, midi: Midi, indicator: &str) -> (Midi, u8) {
    let apc_pad = mapping.contains("APC Key 25 mk2")
        && midi.status & 0xF0 == 0x90
        && midi.number <= 0x27;
    if !apc_pad {
        return (midi, 0x7f);
    }
    let key = indicator.split_once(',').map_or(indicator, |(_, k)| k);
    // The channel sets how: 0x96 full brightness, 0x9E blinking (1/4).
    let (status, colour) = match key {
        "play_indicator" => (0x96, 21),          // green
        "cue_indicator" => (0x96, 9),            // orange
        "sync_enabled" => (0x96, 45),            // blue
        "pfl" => (0x96, 13),                     // yellow
        "talkover_hold" => (0x96, 5),            // red while talking
        "talkover" => (0x9E, 5),                 // red blinking while the mic is on
        k if k.starts_with("hotcue_") => (0x96, 5), // red
        _ => (0x96, 3),                          // white
    };
    (Midi::new(status, midi.number), colour)
}

/// Whether `control` acts while held and stops when let go, so a button
/// mapped to it needs its release heard as well.
fn held(control: &str) -> bool {
    let Some((_, key)) = control.split_once(',') else {
        return false;
    };
    matches!(
        key,
        "cue_default"
            | "cue_preview"
            | "cue_play"
            | "rate_temp_up"
            | "rate_temp_down"
            | "rate_temp_up_small"
            | "rate_temp_down_small"
            | "fwd"
            | "back"
            | "reverseroll"
    ) || key.ends_with("_activate")
        || key.starts_with("beats_")
        || (key.starts_with("beatjump_") && key.ends_with("ward"))
        || key == "bpm_tap"
        || key == "talkover_hold"
}

/// The control that makes a button the mapping's SHIFT: held, it turns the
/// `shift` layer on (rows learned with [`SHIFT_LAYER`] act only then).
pub const SHIFT_BUTTON: &str = "script:set_var 'shift' 1";
/// The layer of a control learned to need SHIFT held.
pub const SHIFT_LAYER: &str = "shift";

/// Binds what was heard to `control` (`[Channel1],play`, or
/// [`SCRIPT`] and a line) in the own mapping,
/// pressing on no layer. What that message did there before goes, unless
/// `keep`, when it carries on doing it too. Returns what it did before, in
/// words ("Cue · Deck 1").
pub fn learn(
    own: &mut OpenDjMapping,
    base: Option<&Mapping>,
    heard: &Heard,
    control: &str,
    name: &str,
    keep: bool,
) -> Vec<String> {
    learn_on(own, base, heard, control, name, keep, "")
}

/// [`learn`] on `layer` ("" for none, [`SHIFT_LAYER`] for a control that
/// acts only while SHIFT is held). The same button keeps what it does on
/// other layers.
pub fn learn_on(
    own: &mut OpenDjMapping,
    base: Option<&Mapping>,
    heard: &Heard,
    control: &str,
    name: &str,
    keep: bool,
    layer: &str,
) -> Vec<String> {
    let key = (heard.midi.status, heard.midi.number);
    let built = own.build(base, Path::new(""));
    let wanted = crate::format::parse_layer(layer);
    let before: Vec<_> = built
        .inputs
        .get(&key)
        .map(|list| {
            list.iter()
                .filter(|i| i.layer == wanted && i.when == When::Press)
                .cloned()
                .collect()
        })
        .unwrap_or_default();
    let on_layer = |r: &Row| r.layer.trim() == layer;
    let same = |r: &Row| {
        (r.midi.status, r.midi.number) == key
            && on_layer(r)
            && r.when == When::Press
            && !r.off
    };
    let mine = own.rows.iter().any(same);
    if !keep {
        own.rows.retain(|r| !same(r));
        // Mapping a control again moves it to the new button: the button it
        // had lets it go (its release row and LED too), or the old button
        // would go on doing it and lighting for it.
        let moved: Vec<(u8, u8)> = own
            .rows
            .iter()
            .filter(|r| {
                on_layer(r)
                    && matches!(&r.action, Action::Bind { control: c, .. } if c == control)
            })
            .map(|r| (r.midi.status, r.midi.number))
            .collect();
        if !moved.is_empty() {
            own.rows.retain(|r| {
                !(on_layer(r)
                    && matches!(&r.action, Action::Bind { control: c, .. } if c == control))
            });
            let indicator = light_for_bind(control);
            own.lights.retain(|l| {
                let on_moved = moved.iter().any(|&(_, n)| n == l.midi.number);
                let shows = matches!(&l.source, LightSource::Bind { control: c, .. }
                    if Some(c) == indicator.as_ref());
                !(on_moved && shows)
            });
        }
    } else if !mine && !before.is_empty() {
        // The base's bindings become rows of the file, so the new row
        // doesn't push them out.
        let mut only = Mapping {
            name: String::new(),
            author: String::new(),
            path: Default::default(),
            scripts: Vec::new(),
            settings: Vec::new(),
            setting_defs: Vec::new(),
            inputs: HashMap::new(),
            outputs: Vec::new(),
            products: Vec::new(),
            variables: Vec::new(),
        };
        only.inputs.insert(key, before.clone());
        own.rows.extend(OpenDjMapping::from_mixxx(&only).rows);
    }
    let option_names: Vec<&str> = heard.options.iter().map(String::as_str).collect();
    let mut row = match control.strip_prefix(SCRIPT) {
        Some(line) => Row::script(heard.midi, line),
        None => Row::bind(heard.midi, control, &option_names),
    };
    row.name = name.to_string();
    row.layer = layer.to_string();
    own.rows.push(row);
    // The SHIFT button turns the layer off again when let go.
    if control == SHIFT_BUTTON {
        own.rows.retain(|r| {
            !((r.midi.status, r.midi.number) == key
                && r.when == When::Release
                && matches!(&r.action, Action::Script(l) if l.contains("'shift'")))
        });
        let mut up = Row::script(heard.midi, "set_var 'shift' 0");
        up.when = When::Release;
        up.name = format!("{name} (release)");
        own.rows.push(up);
    }
    // A button held for a push control (CUE, bend, a hot cue) must be heard
    // let go too. Without a base mapping nothing else listens for its Note
    // Off, so CUE would stay in preview and bend stay on.
    if heard.midi.status & 0xF0 == 0x90 && control.strip_prefix(SCRIPT).is_none() && held(control)
    {
        let off = Midi::new(0x80 | (heard.midi.status & 0x0F), heard.midi.number);
        own.rows.retain(|r| {
            !((r.midi.status, r.midi.number) == (off.status, off.number)
                && on_layer(r)
                && r.when == When::Press)
        });
        let mut release = Row::bind(off, control, &option_names);
        release.name = format!("{name} (release)");
        release.layer = layer.to_string();
        own.rows.push(release);
    }
    // Add a light for button controls that have a known visual indicator,
    // so the controller's LED follows the control's state automatically.
    // A button that does something else now no longer lights for what it
    // did (a note's lights on any channel: some devices set the brightness
    // by the channel).
    // The LED shows what the button does without SHIFT.
    if !layer.is_empty() {
        return said_before(before, control);
    }
    if !keep && heard.midi.status & 0xF0 == 0x90 {
        own.lights.retain(|l| {
            !(l.midi.status & 0xF0 == 0x90
                && l.midi.number == heard.midi.number
                && matches!(l.source, LightSource::Bind { .. }))
        });
    }
    if let Some(light_control) = light_for_bind(control) {
        let (midi, on) = led_for(&own.name, heard.midi, &light_control);
        let already = own
            .lights
            .iter()
            .any(|l| (l.midi.status, l.midi.number) == (midi.status, midi.number));
        if !already {
            let mut light = Light::new(
                midi,
                LightSource::Bind {
                    control: light_control.to_string(),
                    min: 0.5,
                    max: 1.0,
                    on,
                    off: 0x00,
                },
            );
            light.name = name.to_string();
            own.lights.push(light);
        }
    }
    said_before(before, control)
}

/// What the message did before, in words, leaving out `control` itself.
fn said_before(before: Vec<crate::mapping::Input>, control: &str) -> Vec<String> {
    let mut said: Vec<String> = Vec::new();
    for i in before {
        if format!("{},{}", i.group, i.key) == control
            || i.action
                .as_deref()
                .map(|a| format!("{SCRIPT}{a}"))
                .as_deref()
                == Some(control)
        {
            continue;
        }
        let what = if i.action.is_some() || i.options.has(Options::SCRIPT) {
            "what the mapping's script did".to_string()
        } else {
            let f = describe(&i.group, &i.key);
            if f.target.is_empty() {
                f.name
            } else {
                format!("{} · {}", f.name, f.target)
            }
        };
        if !said.contains(&what) {
            said.push(what);
        }
    }
    said
}

/// The controls `mapping` binds a message to directly (`[Channel1],play`),
/// and its openDJscript lines (`script:deck 1 set 'pad_tab' 2`), for
/// marking the ones already mapped.
pub fn bound_controls(mapping: &Mapping) -> HashSet<String> {
    mapping
        .inputs
        .values()
        .flatten()
        .filter(|i| !i.options.has(Options::SCRIPT))
        .map(|i| match &i.action {
            Some(line) => format!("{SCRIPT}{line}"),
            None => format!("{},{}", i.group, i.key),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_jog_wheel_turns_both_ways() {
        // Turned one way quickly: the steps grow, so `hear` takes it for a knob.
        let fast: Vec<Vec<u8>> = (1..=7).map(|v| vec![0xB0, 0x22, v]).collect();
        assert!(hear(&fast).unwrap().options.is_empty());
        assert_eq!(
            hear_for(&fast, "[Channel1],jog").unwrap().options,
            ["selectknob"]
        );
        let centred: Vec<Vec<u8>> = (65..=70).map(|v| vec![0xB0, 0x22, v]).collect();
        assert_eq!(
            hear_for(&centred, "[Channel1],jog").unwrap().options,
            ["spread64"]
        );
        assert_eq!(
            hear_for(&fast, "[Library],MoveVertical").unwrap().options,
            ["selectknob"]
        );
        // A knob for a position keeps what `hear` made of it.
        assert!(hear_for(&fast, "[Channel1],rate")
            .unwrap()
            .options
            .is_empty());
    }

    #[test]
    fn hears_buttons_knobs_and_encoders() {
        let press = hear(&[vec![0x90, 0x0B, 0x7F], vec![0x80, 0x0B, 0]]).unwrap();
        assert_eq!(press.midi, Midi::new(0x90, 0x0B));
        assert!(press.options.is_empty());
        // A let-go alone starts nothing.
        assert!(hear(&[vec![0x90, 0x0B, 0]]).is_none());
        let knob: Vec<Vec<u8>> = (40..46).map(|v| vec![0xB0, 0x13, v]).collect();
        assert!(hear(&knob).unwrap().options.is_empty());
        let fourteen = [vec![0xB0, 0x13, 40], vec![0xB0, 0x33, 2]];
        assert_eq!(hear(&fourteen).unwrap().midi.lsb, Some((0xB0, 0x33)));
        let endless: Vec<Vec<u8>> = (0..5).map(|_| vec![0xB1, 0x10, 1]).collect();
        assert_eq!(hear(&endless).unwrap().options, ["diff"]);
        let rot: Vec<Vec<u8>> = (0..5).map(|_| vec![0xB1, 0x10, 65]).collect();
        assert_eq!(hear(&rot).unwrap().options, ["rot64"]);
        assert!(enough(&[vec![0x90, 1, 1]]));
        assert!(!enough(&[vec![0xB0, 1, 1]]));
    }

    #[test]
    fn learning_replaces_or_keeps_what_was_there() {
        let dir = crate::default_mappings_dir().expect("bundled mappings");
        let base = Mapping::load(&dir.join("Pioneer-DDJ-FLX4.midi.xml")).unwrap();
        let play = Heard {
            midi: Midi::new(0x90, 0x0B),
            options: Vec::new(),
        };
        let mut own = OpenDjMapping::new("Mine");
        let was = learn(
            &mut own,
            Some(&base),
            &play,
            "[Channel1],sync_enabled",
            "PLAY",
            false,
        );
        assert!(!was.is_empty());
        let built = own.build(Some(&base), &dir);
        let inputs = &built.inputs[&(0x90, 0x0B)];
        assert_eq!(inputs.len(), 1);
        assert_eq!(inputs[0].key, "sync_enabled");
        assert!(bound_controls(&built).contains("[Channel1],sync_enabled"));
        // Learning it again keeps one row.
        learn(
            &mut own,
            Some(&base),
            &play,
            "[Channel1],cue_default",
            "PLAY",
            false,
        );
        // (CUE also gets its release row, on the Note Off.)
        assert_eq!(own.rows.iter().filter(|r| r.midi.status == 0x90).count(), 1);

        let mut both = OpenDjMapping::new("Both");
        learn(
            &mut both,
            Some(&base),
            &play,
            "[Channel1],sync_enabled",
            "PLAY",
            true,
        );
        let built = both.build(Some(&base), &dir);
        let inputs = &built.inputs[&(0x90, 0x0B)];
        assert_eq!(inputs.len(), base.inputs[&(0x90, 0x0B)].len() + 1);
    }

    #[test]
    fn the_talk_pads_light_red() {
        let pad = Heard {
            midi: Midi::new(0x90, 0x07),
            options: Vec::new(),
        };
        let mut own = OpenDjMapping::new("My APC Key 25 mk2 Control");
        learn(&mut own, None, &pad, "[Microphone],talkover_hold", "Pad", false);
        let on = |n: u8| {
            let l = own.lights.iter().find(|l| l.midi.number == n).unwrap();
            match &l.source {
                LightSource::Bind { on, .. } => (l.midi.status, *on),
                _ => panic!("a bind"),
            }
        };
        assert_eq!(on(0x07), (0x96, 5));
        let toggle = Heard {
            midi: Midi::new(0x90, 0x06),
            options: Vec::new(),
        };
        learn(&mut own, None, &toggle, "[Microphone],talkover", "Pad", false);
        let on = |n: u8| {
            let l = own.lights.iter().find(|l| l.midi.number == n).unwrap();
            match &l.source {
                LightSource::Bind { on, .. } => (l.midi.status, *on),
                _ => panic!("a bind"),
            }
        };
        assert_eq!(on(0x06), (0x9E, 5));
    }

    #[test]
    fn shift_and_a_pad_do_another_thing() {
        let pad = Heard {
            midi: Midi::new(0x90, 0x10),
            options: Vec::new(),
        };
        let shift = Heard {
            midi: Midi::new(0x90, 0x62),
            options: Vec::new(),
        };
        let mut own = OpenDjMapping::new("Mine");
        learn(&mut own, None, &shift, SHIFT_BUTTON, "SHIFT", false);
        learn(&mut own, None, &pad, "[Library],MoveFocusForward", "Pad", false);
        learn_on(
            &mut own,
            None,
            &pad,
            "[Library],MoveFocusBackward",
            "Pad",
            false,
            SHIFT_LAYER,
        );
        // SHIFT: down sets the layer, up clears it.
        let lines: Vec<_> = own
            .rows
            .iter()
            .filter(|r| r.midi.number == 0x62)
            .filter_map(|r| match &r.action {
                Action::Script(l) => Some((l.clone(), r.when)),
                _ => None,
            })
            .collect();
        assert_eq!(
            lines,
            [
                ("set_var 'shift' 1".to_string(), When::Press),
                ("set_var 'shift' 0".to_string(), When::Release),
            ]
        );
        // The pad keeps its plain action and gains the shifted one.
        let pad_rows: Vec<_> = own
            .rows
            .iter()
            .filter(|r| r.midi.number == 0x10)
            .map(|r| (r.layer.clone(), r.action.clone()))
            .collect();
        assert_eq!(pad_rows.len(), 2);
        assert!(pad_rows.iter().any(|(l, _)| l.is_empty()));
        assert!(pad_rows.iter().any(|(l, _)| l == SHIFT_LAYER));
        // Learning the shifted one again replaces only it.
        learn_on(&mut own, None, &pad, "[Library],GoToItem", "Pad", false, SHIFT_LAYER);
        assert_eq!(own.rows.iter().filter(|r| r.midi.number == 0x10).count(), 2);
    }

    #[test]
    fn learns_a_pad_mode_tab_as_a_script_row() {
        let tab = Heard {
            midi: Midi::new(0x90, 0x1B),
            options: Vec::new(),
        };
        let mut own = OpenDjMapping::new("Mine");
        let key = "script:deck 1 set 'pad_tab' 2";
        learn(&mut own, None, &tab, key, "BEAT JUMP", false);
        assert_eq!(own.rows.len(), 1);
        assert!(matches!(
            &own.rows[0].action,
            crate::format::Action::Script(l) if l == "deck 1 set 'pad_tab' 2"
        ));
        let built = own.build(None, Path::new(""));
        assert!(bound_controls(&built).contains(key));
    }
}
