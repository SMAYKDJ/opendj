# Histórico de ajustes

Tudo o que mudou nesta edição em relação ao openDJ original, do mais novo
para o mais antigo. As datas seguem o horário de Belém (UTC−3).

## Próxima versão

### Adicionado
- **Mixer novo no 2-Deck, desenhado a partir de um painel de hardware (918 × 1374):** GRID, BROWSE, TAG LIST, PLAY LIST, BUSCAR e MENU no topo; LEVEL com CLIP, HI/MID/LOW com kill (luz azul), FILTER | FX e ON em cada canal; seletor de efeitos do Beat FX, medidor master L/R real e CUE A/B no meio; LOAD A/B, roda BROWSER e faders embaixo. A arte é a do desenho de referência (placa + ponteiros, caps e luzes como imagens), gerada por `tools/panel_mixer/build.py`. Funciona com mouse, toque e teclado. O mixer ocupa a altura toda: os efeitos e o editor de grid de cada deck ficam debaixo do próprio deck.
- **Mover arquivos arrastando para uma pasta (aba Folders):** selecione faixas na lista e solte numa pasta da árvore; os arquivos mudam de lugar em qualquer disco (Drive, HD, SSD, pendrive), com análise e cues junto e Desfazer.
- **Progresso por faixa na análise:** cada faixa sendo analisada tem a sua barra enchendo com a % em cima, de forma independente; cada vaga pega a próxima faixa assim que termina.
- **Mixer com knobs estilo Pioneer DJM** e nomes impressos em branco (HIGH, MID, LOW, FILTER, GAIN).

## v0.9.5-smaykdj.1 — 2026-12-01

### Adicionado
- **Checar antes de entrar ao vivo:** mede o envio da internet (e recomenda 720p ou 1080p), o microfone, se o master estoura e as câmeras, com ✔ / ⚠ / ✖ em cada linha.
- **"Combinam com o que toca":** um clique no cabeçalho da lista mostra só faixas com BPM perto e tom harmônico com a música tocando.
- **Coluna ativa visível:** barra lilás no topo da coluna onde o knob está e o nome dela (FONTES / PASTAS / MÚSICAS) sob o seletor redondo.
- **Pads do microfone acesos na APC:** vermelho enquanto fala (segurando) e vermelho piscando com o mic ligado.
- **`scripts/opendj-atualizar.sh`:** traz as novidades, envia para a sua cópia e abre o openDJ num comando.
- **Manual completo em português:** [MANUAL.md](MANUAL.md).

## 2026-11-30

### Adicionado
- **Navegação pela controladora em duas teclas (APC Key 25 mk2):**
  - `[Library],BrowseLeft` / `BrowseRight`: ◀ / ▶ fazem o que cabe na coluna — na lista de músicas, load no Deck 1 / Deck 2; nas pastas, sair / entrar na pasta; nas fontes, ▶ abre a fonte.
  - `[Library],ColumnLeft` / `ColumnRight` (pensados para SHIFT + ◀ / ▶): troca de coluna (fontes ↔ pastas ↔ músicas). O knob do browse sobe e desce na coluna ativa.
  - `[Library],FolderEnter` / `FolderLeave`, `SourceKnob`/`SourceNext`/`SourcePrev`/`SourceOpen`, `ToggleSidebar` (puxador do painel de pastas).
  - Luzes: ◀ / ▶ acesos na lista, piscando nas pastas, ▶ piscando nas fontes; com SHIFT segurado, acendem para onde dá para mudar de coluna.
- **SHIFT no Map MIDI:** "Definir botão SHIFT" e "Usar SHIFT +" na barra lateral; a lista mostra "SHIFT + Pad".
- **Puxador ‹ › para recolher o painel de pastas**, mapeável.
- **Microfone para live:** botão de falar segurando (`[Microphone],talkover_hold`) com redução imediata da música; modo "Só na live" (as caixas seguem normais); redução "Dinâmica" que sobe a música nas pausas entre frases. O botão Mic mostra "🎙 FALANDO".
- **Live:** "Só a tela" (sem câmera, tela inteira sem cortes), recorte "Só os decks" e qualidade 1080p · 6 Mb/s.
- **Análise:** até 5 faixas ao mesmo tempo (Ajustes › Análise), uma por vez enquanto um deck toca; faixas da aba Folders entram na coleção e são analisadas de verdade; o botão "Analisar X faixas" usa toda a seleção.
- **Google Drive e outras nuvens:** índice por pasta (`.opendj-index.json`) e análise guardada em `openDJ/analysis` no topo do drive, para listar sem baixar; `_tracklist.md` opcional para o Obsidian; pré-carregamento da faixa selecionada.
- **Waveform:** zoom − / + e knob de zoom mapeáveis; ajuste fino de grid mapeável.

- **Live:** caixa "Tocando agora" no vídeo com artista e título da faixa no ar (troca sozinha quando outro deck fica mais alto por alguns segundos); tracklist com horários ao terminar a live, pronta para colar na descrição do YouTube (capítulos), guardada também em `live-tracklists`.
- **Celular Android como câmera:** instruções no painel (aviso do Chrome, Wi-Fi, firewall) e mensagens de erro claras na página da câmera; a câmera volta sozinha ao reabrir o app.
- **Mapeamentos:** cópia automática em `Documentos/openDJ/Mapeamentos` a cada mudança, e botão **Exportar** na barra do Map MIDI (salva em Downloads).

### Mudado
- Tradução pt-BR de boa parte da interface, incluindo as descrições dos Ajustes: decks, mixer, lista de músicas, menus, tarefas em segundo plano e títulos dos Ajustes.

### Corrigido
- Zoom da waveform ignorava pressões repetidas.
- Trocar o formato ou a qualidade com a live no ar podia corromper o vídeo; agora vale na próxima transmissão.

## 2026-11-28

### Adicionado
- **Integração com o openDJ v0.9.5** (veja `plano-migracao-v0.9.5.md`), mantendo Map MIDI, APC Key 25, Battle Live e o seletor CDJ.

## 2026-11-27

### Adicionado
- **Barra de Progresso por Faixa e Menu Rápido de Análise (50, 100, 150 faixas) estilo Traktor:**
  - **Barra de Progresso Animada por Linha da Lista:**
    - Enquanto uma faixa está na fila de análise (`analysing == 1`), exibe uma barra de progresso suave indicando o aguardo.
    - Quando a faixa está sendo analisada ativamente no momento (`analysing == 2`), exibe um scanner iluminado animado em lilás/destaque varrendo a barra em tempo real, informando visualmente o processamento de cada música diretamente na linha da biblioteca.
  - **Menu de Contexto com Opções de Quantidade Rápida (50, 100, 150 faixas):**
    - Ao clicar com o botão direito em qualquer faixa, se houver faixas não analisadas na visualização atual, são exibidas opções rápidas para:
      - "Analisar próximas 50"
      - "Analisar próximas 100"
      - "Analisar próximas 150"
    - Seleciona e enfileira automaticamente as primeiras 50, 100 ou 150 faixas sem BPM/tom da lista atual para análise em segundo plano.
  - **Detalhamento dos Metadados Analisados Estilo Traktor:**
    - Exibe dica clara no menu de contexto especificando exatamente o que está sendo computado: `BPM · Chave · Waveform`.

## 2026-11-26

### Adicionado
- **Seleção Múltipla de Músicas na Biblioteca (Teclado Shift+Seta e Mouse) e Análise em Lote:**
  - **Navegação e Seleção por Teclado:**
    - `Shift + ↓` e `Shift + ↑`: estendem a seleção contínua de faixas a partir de um ponto âncora (tanto para baixo quanto para cima).
    - `↓` e `↑` (sem Shift): movem o cursor selecionando apenas a faixa atual e mantendo-a visível com rolagem automática.
    - `PageDown` e `PageUp` (com e sem Shift): avanço rápido de página de faixas.
    - `Enter` / `Return`: carrega a faixa selecionada no deck ativo.
  - **Seleção por Mouse (compatível com macOS e Windows):**
    - Clique simples: seleciona a faixa individual.
    - `Shift + Clique`: seleciona instantaneamente todo o intervalo de faixas entre o clique anterior e a faixa clicada.
    - `⌘ + Clique` (macOS) / `Ctrl + Clique` (Windows/Linux): adiciona ou remove faixas avulsas da seleção.
    - `⌘ + Shift + Clique`: combina seleção por intervalo mantendo faixas previamente selecionadas.
  - **Análise em Lote de Faixas Selecionadas (Agrupadas por BPM):**
    - Ao ordenar por BPM na biblioteca para agrupar as faixas sem análise (BPM vazio/0), o usuário pode selecionar todas usando `Shift + ↓` ou mouse.
    - **Botão Direto no Cabeçalho:** ao selecionar faixas, surge imediatamente o botão `[⚡ Analisar X faixas]` ao lado do contador de faixas selecionadas no topo da lista.
    - **Menu de Contexto (Botão Direito):** clicar com o botão direito em qualquer faixa da seleção abre o menu com a opção `Analisar X Faixas` em português.
    - **Comando openDJscript / Atalho de Teclado:** adicionado o verbo `analyze` executável via atalho de teclado ou script para analisar em lote todas as faixas selecionadas no navegador.
- **Armazenamento Portátil de Análise em Pendrives e Dispositivos Externos (Padrão Virtual DJ / Serato):**
  - Implementado suporte inteligente no motor de cache (`crates/engine/src/cache.rs`) para detectar se a música está em um volume removível ou pendrive (ex: `/Volumes/...` no Mac ou `D:\`, `E:\` no Windows).
  - Ao analisar uma faixa em dispositivo externo, a análise completa (waveform detalhada, BPM, beatgrid, tonalidade, loudness) e overviews são gravados diretamente na raiz do dispositivo em `openDJ/analysis/` e `openDJ/overviews/` usando hashes relativos universais.
  - O pendrive se torna 100% plug-and-play: ao conectar o pendrive em outro Mac, PC Windows ou notebook de backup com openDJ, as faixas carregam instantaneamente com todas as formas de onda e grids pré-calculados, sem necessidade de reanálise.
  - Gravação espelhada automática no cache local do computador e fallback seguro caso o pendrive seja somente leitura.
- **Seletor de Formato de Transmissão (📱 9:16 Vertical vs 🖥 16:9 Horizontal):**
  - Seletor simples e intuitivo `FORMATO: [📱 9:16 (Vertical), 🖥 16:9 (Horizontal)]` no painel Battle Live.
  - Suporte completo a filmagem do DJ com celular na horizontal (landscape).
  - Composição 16:9 dedicada (`crates/live/src/compose.rs`):
    - Metade superior: câmeras dos smartphones em proporção 16:9 widescreen lado a lado com badge "VS" no centro (ou câmera solo com picture-in-picture).
    - Metade inferior: captura da tela do openDJ em widescreen com decks, formas de onda e biblioteca.
    - Indicador de "PRÓXIMO: DJ X" perfeitamente posicionado e dimensionado na transição central.
    - Barra de votação da audiência adaptada para a largura do formato 16:9.
  - Redimensionamento e troca dinâmica de resolução em tempo real no compositor sem interrupção do servidor de câmeras.
  - Prévia de vídeo na interface ajustada dinamicamente: 200×355px em 9:16 e 200×112px em 16:9.
- **Suporte Nativo ao YouTube no DESTINO:**
  - Opção **YouTube** adicionada ao seletor de destinos (`[TikTok, Instagram, YouTube]`).
  - Preenchimento automático do servidor oficial do YouTube: `rtmp://a.rtmp.youtube.com/live2/`.
  - Ao selecionar YouTube, a interface ajusta automaticamente o formato para 16:9 Horizontal para máxima conveniência.
  - Chave de transmissão do YouTube salva com segurança no Keychain do macOS (`rtmp_key_youtube`).
  - Detecção e preenchimento automático de chave de transmissão do YouTube via monitor de clipboard.

### Alterado
- **Remoção de Marca D'água/Texto na Base do Vídeo:**
  - Removido o texto "openDJ" e o subtítulo "B2B BATTLE" / "LIVE SET" renderizados na base da imagem da transmissão (`crates/live/src/compose.rs`), deixando a tela 100% limpa para a audiência.
- **Otimização de Fluidez e Ultrabaixa Latência (Instagram / TikTok):**
  - Desativação completa de B-frames (`-bf 0`) no codificador H.264 VideoToolbox e libx264, eliminando o atraso de reordenação de quadros no player e nos servidores do Instagram.
  - Ativação de prioridade máxima de velocidade em tempo real (`-prio_speed 1`).
  - Redução do intervalo de keyframes para 1 segundo (`-g 30`) para sincronização e recuperação imediata no Instagram Live Producer.
  - Buffer de vídeo VBV reduzido para 1 segundo (`-bufsize {kbps}k`), evitando acúmulo de atraso e oscilações de bitrate.
  - Ativação de descarte de buffer de entrada (`-fflags +nobuffer+flush_packets`) e envio imediato de pacotes RTMP (`-flush_packets 1`) sem reter dados em buffer local.
  - Alinhamento da taxa de captura dos celulares para 30 FPS cravados em `camera.html` (era 24 FPS), eliminando engasgos (judder) decorrentes da conversão 24→30 FPS.

## 2026-11-25

### Adicionado
- **Design Compacto e Otimizado do Painel Battle Live (Correção de Altura de Janela):**
  - Redução de mais de 300px na altura total do painel para caber perfeitamente na tela de MacBooks sem cortar botões na parte inferior.
  - Seção "Licença & Produto" transformada em colapsável com visualização elegante de 1 linha por padrão (`LICENÇA: [PRO ATIVADO]`), expansível sob demanda para configurar chaves.
  - QR codes redimensionados para 100×100px (tamanho ideal para leitura instantânea por câmeras de celular, economizando espaço vertical).
  - Prévia de vídeo ajustada para proporção 9:16 compacta (200×355px).
  - Espaçamentos verticais e botões compactados (30px), mantendo os botões vitais "Entrar ao vivo", "Desligar câmeras" e "Ocultar painel" 100% visíveis em qualquer resolução de tela.
- **Detecção e Preenchimento Automático de Chaves de Transmissão (Clipboard Monitor):**
  - Monitor contínuo e inteligente da área de transferência (clipboard) em background rodando a cada 500ms no openDJ via `arboard`.
  - Ao entrar em `instagram.com/live/producer` ou TikTok e clicar em "Copiar" na chave de transmissão (ou na URL RTMP), o openDJ detecta o padrão automaticamente e preenche o campo na hora, sem necessidade de extensões no navegador ou comandos manuais.
  - Armazenamento automático e seguro no Keychain do macOS para a plataforma ativa (`rtmp_key_instagram` ou `rtmp_key_tiktok`).
  - Feedback visual imediato com banner verde de status (`✅ Chave do Instagram/TikTok detectada automaticamente!`), com auto-ocultação após 6 segundos.
  - Botão de conveniência `📋 Colar` ao lado do campo de chave para colar com 1 clique se desejado.
- **Suporte a Transmissão Direta para Instagram (Live Producer):**
  - Seletor de plataforma `DESTINO: [TikTok, Instagram]` no painel Battle Live.
  - Pré-preenchimento automático da URL oficial do Instagram (`rtmps://live-upload.instagram.com:443/rtmp/`).
  - Armazenamento independente de servidores e chaves de transmissão no Keychain para cada plataforma (`rtmp_key_tiktok` e `rtmp_key_instagram`).
  - Texto explicativo dinâmico orientando o uso do Instagram Live Producer (sem limite de 1.000 seguidores para contas Profissional/Criador).
- **Melhorias de Usabilidade no Painel Battle Live:**
  - Botão de fechar superior renomeado para "✕ Fechar painel".
  - Botão inferior renomeado para "Ocultar painel" com nota explicativa de que a transmissão e as câmeras continuam rodando normalmente.
  - Botão de abertura de janela renomeado para "Abrir janela (Projetor / OBS)".
- **Transmissão RTMP direta (sem TikTok LIVE Studio):**
  - URL do servidor TikTok (`rtmp://push.tiktok.com/live/`) pré-preenchida
    automaticamente ao abrir o painel LIVE pela primeira vez.
  - Instrução simplificada na UI: "TikTok → + → Live → Stream de PC".
  - Aviso de ffmpeg faltando mais claro: "⚠ ffmpeg não encontrado. Cole no Terminal: brew install ffmpeg".
- **Documentação completa (3 novos documentos em `docs/smaykdj/`):**
  - [`guia-transmissao-rtmp.md`](guia-transmissao-rtmp.md) — Guia de RTMP para
    TikTok, YouTube, Instagram, configuração de qualidade, troubleshooting e
    tabela de servidores de todas as plataformas.
  - [`guia-solo-modo.md`](guia-solo-modo.md) — Modo Solo com câmeras de mesmo
    tamanho: layout da tela 9:16 detalhado, como configurar celulares, cenas
    disponíveis, diretor automático e transmissão ao vivo.
  - [`arquitetura-tecnica.md`](arquitetura-tecnica.md) — Referência técnica
    completa: crates, pipeline de codificação, sistema de câmeras, compositor
    tiny-skia, B2B Online, licenciamento Ed25519, anti-tamper, perfis de
    compilação, diagrama de dependências e comandos de desenvolvimento.
- **README atualizado** com links para os novos documentos.

### Verificado
- `cargo check -p opendj` passou (exit 0) após todas as mudanças.
  Apenas warnings pré-existentes do Slint (binding loop / `viewport-height`
  deprecation) — nenhum erro novo introduzido.

---

## 2026-11-24 (noite)

### Adicionado
- **Arquitetura Comercial, Anti-Pirataria e Licenciamento Criptográfico:**
  - **Perfil de Compilação Blindado (`[profile.release]`):** ativado `strip = true` (elimina todos os símbolos e caminhos de debug do binário compilado), `lto = "fat"`, `codegen-units = 1` e `panic = "abort"` para máxima proteção contra engenharia reversa e desmontagem por IDA Pro / Ghidra.
  - **Módulo de Segurança e Anti-Tampering (`crates/app/src/security.rs`):**
    - Detecção de depuradores ativos (`is_debugger_present`): monitora processos pais e injeção de dylibs (`DYLD_INSERT_LIBRARIES`, Frida, Cycript).
    - Proteção `PT_DENY_ATTACH` do kernel macOS para impedir a anexação de depuradores ao executável.
    - Decodificador ofuscado de strings em memória (`ObfStr`) para evitar strings sensíveis em texto puro no binário (.rodata).
  - **Hardware Fingerprint — Machine ID Único (`crates/app/src/license.rs`):**
    - Identificador persistente baseado no serial do hardware (`IOPlatformSerialNumber` / UUID) com hash SHA-256 no formato `MACH-XXXX-XXXX-XXXX-XXXX`.
    - Comando CLI embutido `./target/release/opendj --machine-id` para consulta rápida no terminal.
  - **Validador Criptográfico de Licença com Curva Elíptica Ed25519:**
    - Criptografia assimétrica padrão bancário (via crate `ring`): validação matemática offline de licenças digitais sem depender de conexão com internet.
    - Suporte a licenças assinadas no formato `ODJ1.<PAYLOAD_B64>.<ASSINATURA_B64>`.
    - Persistência automática em `~/Library/Application Support/openDJ/license.json`.
    - Comandos administrativos embutidos: `--keygen` (geração de par de chaves) e `--create-license` (geração de licença para clientes).
  - **Interface no Painel LIVE:**
    - Seção "LICENÇA & PRODUTO" com exibição do Hardware ID e botão "Copiar ID".
    - Campo de teste e ativação de licença com feedback em tempo real.
  - **Modo Soft / Testes Livres (`ENFORCE_LICENSE = false`):**
    - Todas as funcionalidades do openDJ (Battle Live vertical, projetor TikTok, B2B Online) permanecem 100% liberadas e operacionais durante a fase de testes, exibindo a pílula "TESTES LIBERADOS".
    - A obrigatoriedade da licença fica pendente até a conclusão dos testes pelo usuário, bastando mudar a flag para iniciar a comercialização estrita.
  - **Documentação e Webhook Serverless de Pagamento Automático:**
    - Criado [licensing-commercial.md](licensing-commercial.md) com especificação completa e código de webhook pronto para Cloudflare Workers / Node.js integrando Mercado Pago (PIX instantâneo) e Stripe com envio automático de chave por e-mail em menos de 10 segundos.

## 2026-11-24 (tarde)

### Adicionado
- **B2B Online Remoto (Signaling e NAT Traversal via STUN RFC 5389):**
  - Implementado cliente STUN nativo em `live_b2b::discover_public_endpoint`: descobre automaticamente o IP público e mapeamento de porta externa via servidores STUN do Google e Cloudflare sem bibliotecas externas.
  - Ao criar a sala, o anfitrião consulta o STUN em segundo plano e exibe o IP público na UI para conexão remota através da internet.
  - O botão "Copiar" gera uma mensagem completa contendo o código de sala e o IP público da internet para compartilhamento via WhatsApp/chat.
  - O DJ convidado pode digitar ou colar diretamente o IP ou IP:Porta (ex: `201.86.12.34:7498`), conectando instantaneamente pela internet sem esperar o timeout de descoberta local.
- **B2B Online Remoto (Transmissão de Áudio Estéreo com Codec Opus):**
  - Implementado streaming de áudio contínuo de ultrabaixa latência (20 ms por pacote @ 128 kbps) utilizando o codec Opus (`B2bMessage::AudioOpus`).
  - Cada instância extrai o áudio estéreo do master feed local em tempo real, comprime via `opus::Encoder` e transmite pela rede.
  - O receptor descomprime via `opus::Decoder` e alimenta o buffer de áudio do compositor vertical (`Session::push_remote_audio`), que mescla perfeitamente os dois DJs tanto para a live no TikTok LIVE Studio quanto para as gravações em MP4.
- **B2B Online Remoto (Waveforms e Metadados Compartilhados via Rede):**
  - Implementado `RemoteTrackMessage` e variantes `B2bMessage::TrackLoaded` e `B2bMessage::TrackUnloaded`.
  - Ao carregar uma faixa no deck próprio, o openDJ extrai os metadados (Título, Artista, BPM, Tom, Duração, Primeiro Beat) e os dados de waveform (nível 3 da pirâmide em ~125 bins/s e o resumo de 256 fatias de overview).
  - O DJ remoto reconstrói a `Track` com `Waveform::from_finest` e insere no `LoadedTracks` do engine, permitindo que a GPU renderize tanto o overview completo quanto a forma de onda contínua rolante (*scrolling waveform*) sem necessidade do arquivo de áudio físico estar no disco.
  - Buffer de rede expandido para 1 MB em `live_b2b.rs` para acomodar pacotes de waveform e frames de vídeo JPEG.
- **B2B Online Remoto (Auto-Descoberta UDP na Rede Local):**
  - Implementado sistema de auto-descoberta via UDP broadcast na porta `7499` (`live_b2b::B2bBroadcaster` e `live_b2b::B2bDiscoveryHandle`): o anfitrião anuncia seu código de sala e o convidado localiza o IP do host automaticamente sem precisar digitá-lo manualmente.
  - Estado 4 adicionado na UI do Slint ("Procurando na rede…") com timeout de 15 segundos e cancelamento a qualquer momento.
  - Fallback automático: caso a rede bloqueie UDP broadcast ou não encontre o anfitrião, a interface exibe o campo manual de IP para conexão direta (`b2b-join-direct`).
- **B2B Online Remoto (Suporte a Câmera Remota no Compositor Vertical):**
  - Implementado `Session::set_remote_camera` em `crates/live/src/session.rs` para permitir alimentação direta do slot de câmera 1 (DJ B / convidado) a partir da rede.
  - Adicionado `B2bMessage::CameraFrame { width, height, jpeg }` em `live_b2b.rs` com buffer expandido (512 KB) para transmissão contínua de frames comprimidos da webcam do parceiro.
  - Decodificação de imagem em `live.rs` integrada à cena vertical 9:16 do TikTok (as câmeras do DJ 1 e DJ 2 aparecem lado a lado no topo da transmissão).
- **B2B Online Remoto (Sincronização de Rede e Espelhamento em Tempo Real):**
  - Implementado motor de rede `live_b2b::B2bNetworkSession` com suporte nativo a Host TCP e Convidado TCP de baixa latência (porta `7498` por padrão, TCP_NODELAY ativado).
  - Protocolo de mensagens `B2bMessage` e `DeckStateMessage` codificado em JSON compacto (~40 bytes por frame): transmite Play/Pause, posição da agulha (`playposition`), BPM, volume, pitch slider (`rate`), equalizadores (`eq_low`, `eq_mid`, `eq_high`) e medidor de VU (`vu_meter`).
  - Sincronização automática contínua em 30 Hz integrada ao loop de polling do LIVE: o deck do anfitrião envia seu estado e espelha em tempo real os faders, agulha e ondas do DJ convidado, e vice-versa.
- **B2B Online Remoto (Modo Colaborativo sem Trava Engessada):**
  - Ambos os decks (controles de transporte, EQs, graves, médios, agudos, faders e jog/pitch bend) permanecem **100% liberados** para ambos os DJs, permitindo transições completas e ajustes finos de beatmatching durante o set/batalha.
  - Indicador visual em cada deck (`deck.slint`): exibe uma pílula informativa no topo do deck identificando a posse de cada faixa ("B2B · <Nome do DJ>").
- **B2B Online Remoto (Fase 1 - Interface e Código de Sala):**
  - Seção "B2B ONLINE" adicionada ao painel LIVE com indicador de status em tempo real.
  - Botões para "Criar Sala" (modo anfitrião) e "Entrar com Código" (modo convidado).
  - Geração de código numérico de 4 dígitos (1000–9999) via `live_b2b::generate_room_code`.
  - Botão "Copiar" que transfere o código diretamente para a área de transferência do macOS via `pbcopy`.
  - Seletor de posse de deck ("MEU DECK: Deck A / Deck B") para definir qual deck cada DJ opera.
  - Campo de entrada com botão "Conectar" para o DJ convidado inserir o código de 4 dígitos.
  - Opções para cancelar ou encerrar a sessão B2B a qualquer momento.
- **Janela de Projetor TikTok LIVE Studio:**
  - Janela nativa 9:16 (`LiveProjectorWindow`) com suporte a tela cheia e captura direta de janela sem drivers virtuais.

## 2026-11-18 (tarde)

### Adicionado
- **Battle Live: live vertical no TikTok, sem OBS.** Botão **LIVE** na barra
  superior (fora do modo Player). O painel tem:
  - modo **Solo · 1 DJ** ou **B2B · 2 DJs** e o nome de cada DJ;
  - um QR code para cada celular. O celular abre uma página do próprio
    openDJ (HTTPS na rede Wi-Fi) e manda a câmera, sem instalar aplicativo.
    Na primeira vez o celular avisa que a conexão "não é particular", porque
    o certificado foi feito pelo próprio notebook: é só seguir para o site;
  - a prévia do que o público vê (720 × 1280);
  - troca de câmera a cada 8, 16 ou 32 compassos e escolha de cena na mão;
  - URL do servidor e chave de transmissão do TikTok (a chave fica nas
    Chaves do macOS, não no arquivo de configurações) e gravação em MP4
    na pasta das gravações.
- **Diretor de cenas** que segue o que está soando, não o crossfader: o
  nível de cada canal com o fader e o crossfader aplicados, acima de −30 dB.
  A faixa com menos tempo restante é a que sai; o outro DJ é o próximo.
  Testado com 12 casos (fader do canal baixo, mixagem pelos dois, faixa
  acabando, troca a cada 16 compassos, mínimo de 4 compassos por cena, cena
  na mão, Solo com uma ou duas câmeras).
- **Segunda cópia do master no motor** (`take_live_feed`), para a live
  poder rodar junto com a rádio pela internet.
- Arquivos: novo crate `crates/live` (`phones`, `compose`, `director`,
  `output`, `session`, página `camera.html`), `crates/app/src/live.rs`,
  `crates/app/ui/live.slint`, `crates/engine/src/engine.rs`,
  `crates/engine/src/lib.rs`; plano em
  `openspec/changes/add-battle-live/`.

### Verificado na nuvem
- 26 testes do crate `opendj-live`, incluindo um celular falso mandando
  imagem pelo HTTPS e uma gravação real com o ffmpeg: 3,02 s de imagem para
  2,99 s de som (imagem e som juntos).

### Falta testar no Mac
- Celulares de verdade (iPhone e Android), o custo de copiar a tela do
  openDJ no MacBook Air e a transmissão no TikTok com a chave.
- A votação #A/#B no chat ainda não conta votos: o TikTok não tem uma forma
  oficial de um aplicativo ler o chat. A barra existe no desenho e aparece
  quando houver votos.

## 2026-11-18

### Verificado
- Branch `smaykdj` compilado no MacBook Air (release, 11m52s) sem erros,
  incluindo o MAP MIDI completo e o progresso dos stems.
- Para abrir: `cargo run --release -p opendj --bin opendj` (o projeto tem mais de um
  programa; sem `--bin` o `cargo run` não abre nada).

### Adicionado
- **Progresso da separação de stems em alta qualidade.** Enquanto o HTDemucs
  separa uma faixa, aparece uma pílula lilás embaixo do título do deck que se
  enche conforme avança ("STEMS 42%"). Se outra faixa estiver sendo separada
  antes, mostra "STEMS · QUEUED". O canto do pad STEMS passa a mostrar
  "HQ 42%" em vez de "HQ…".
  - Motor: o HTDemucs já avisava cada trecho processado; agora o openDJ guarda
    esse avanço por arquivo (`stems::separation_progress`).
  - Divisão do progresso: decodificar o áudio vai até 5%, o modelo até 90%,
    gravar os quatro stems o restante.
  - Arquivos: `crates/separation/src/htdemucs.rs`,
    `crates/engine/src/separation.rs`, `crates/engine/src/stems.rs`,
    `crates/app/src/main.rs`, `crates/app/ui/deck.slint`.
- **Documentação desta edição** em `docs/smaykdj/`, com a especificação da
  transmissão Battle Live para o TikTok.

### Corrigido
- **MAP MIDI não aparecia na tela.** Os componentes existiam em
  `mapmark.slint`, mas o botão não estava na barra superior, a barra lateral
  não era exibida e a lista de controles mapeados nunca era preenchida.
  Agora:
  - o botão MAP MIDI fica na barra superior, antes do REMOTE (fora do modo
    Player);
  - a barra lateral aparece à direita enquanto o modo de mapeamento está
    ligado;
  - `map_mode.rs` monta a lista a cada mudança: o que cada controle faz
    ("Play · Deck 1") e qual botão da controladora faz isso, pelo nome da
    peça no desenho da controladora ou, sem desenho, pela mensagem MIDI.
- Os comentários originais de `mapmark.slint` tinham sido apagados no Mac;
  foram mantidos nesta versão.

### Observado (já existia no openDJ 0.6.0)
- Mute por stem (pads STEMS, com ACAPELLA e INSTRUMENTAL), volume por stem
  (knobs do mixer no modo stems) e preparação de stems HQ em lote pela
  biblioteca (clique direito em várias faixas), com cache e limite de tamanho
  em Settings › Storage.

## 2026-11-15

### Adicionado
- **MAP MIDI (primeira versão).** Em `mapmark.slint`: o tipo `MappingEntry`
  (controle da controladora + função), as propriedades `entries` e
  `sidebar-open` em `MapMode`, o botão `MapMidiButton` e a barra lateral
  `MappingSidebar` ("CONTROLES MAPEADOS", com "Concluir mapeamento").

### Corrigido durante a compilação
- `viewport-height` está obsoleto no Slint 1.18: trocado por
  `content-height` na lista da barra lateral.
- `Theme.n-ffffff05` não existe no tema: trocado por `Theme.n-ffffff0a`
  (o menor tom transparente disponível é `n-ffffff08`).

### Ambiente
- Rust instalado e `source "$HOME/.cargo/env"` acrescentado ao `~/.zshrc`
  para o `cargo` funcionar em qualquer terminal novo.
