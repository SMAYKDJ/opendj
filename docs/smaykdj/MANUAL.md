# Manual do openDJ — edição SMAYKDJ

Este manual cobre o openDJ inteiro: os recursos do openDJ original e o que
a edição SMAYKDJ acrescenta (controladora APC Key 25, Map MIDI com SHIFT,
live para YouTube e TikTok, microfone, nuvem, tradução). Onde um assunto do
openDJ original tem mais detalhes no guia oficial em inglês, há um link
para ele no fim da seção.

**Sumário**

1. [Instalar, compilar e atualizar](#1-instalar-compilar-e-atualizar)
2. [A tela: layouts e aparência](#2-a-tela-layouts-e-aparência)
3. [Decks e mixer](#3-decks-e-mixer)
4. [Pads, loops e sampler](#4-pads-loops-e-sampler)
5. [Efeitos e stems](#5-efeitos-e-stems)
6. [A coleção de músicas](#6-a-coleção-de-músicas)
7. [Análise: BPM, tom e waveform](#7-análise-bpm-tom-e-waveform)
8. [Buscar, filtrar e "Combinam com o que toca"](#8-buscar-filtrar-e-combinam-com-o-que-toca)
9. [Pastas na nuvem (Google Drive, Dropbox, iCloud)](#9-pastas-na-nuvem-google-drive-dropbox-icloud)
10. [Controladoras e Map MIDI](#10-controladoras-e-map-midi)
11. [AKAI APC Key 25 mk2](#11-akai-apc-key-25-mk2)
12. [Microfone e "falar por cima"](#12-microfone-e-falar-por-cima)
13. [Live: YouTube, TikTok e Instagram](#13-live-youtube-tiktok-e-instagram)
14. [Automix, Groove Box, letras e outros recursos](#14-automix-groove-box-letras-e-outros-recursos)
15. [Atalhos de teclado](#15-atalhos-de-teclado)
16. [Ajustes](#16-ajustes)
17. [Backup, arquivos e onde as coisas ficam](#17-backup-arquivos-e-onde-as-coisas-ficam)
18. [Problemas comuns](#18-problemas-comuns)

---

## 1. Instalar, compilar e atualizar

A edição SMAYKDJ é compilada a partir do código, no Mac.

**Primeira vez**

```bash
git clone https://github.com/SMAYKDJ/opendj.git ~/dev/opendj
cd ~/dev/opendj
git checkout smaykdj
git remote add smaykdj https://github.com/SMAYKDJ/opendj.git
brew install ffmpeg          # necessário para a live
cargo run --profile fast -p opendj --bin opendj
```

Se aparecer `cargo: command not found`, rode `source "$HOME/.cargo/env"`.

**Perfis de compilação**

| Comando | Para quê |
|---|---|
| `cargo run --profile fast -p opendj --bin opendj` | Dia a dia e testes: compila mais rápido |
| `cargo run --release -p opendj --bin opendj` | Versão final para tocar: mais otimizada, compila mais devagar |
| `./target/release/opendj` | Abre a última versão final sem compilar nada |

A compilação demora vários minutos quando muda o motor de áudio
(`crates/engine`) ou a interface (arquivos `.slint`). Deixe o Mac na
tomada: na bateria o macOS reduz a velocidade.

**Atualizar com um comando só**

O script `scripts/opendj-atualizar.sh` traz as novidades do GitHub, envia
para a sua cópia e abre o openDJ. Instale uma vez:

```bash
chmod +x ~/dev/opendj/scripts/opendj-atualizar.sh
echo 'alias opendj-atualizar="~/dev/opendj/scripts/opendj-atualizar.sh"' >> ~/.zshrc
source ~/.zshrc
```

Depois, sempre que quiser atualizar:

```bash
opendj-atualizar             # perfil rápido
opendj-atualizar --release   # versão final
```

Por padrão ele traz o branch em que você está. Para trazer outro:
`OPENDJ_BRANCH=grid-mapeavel-e-ptbr opendj-atualizar`.

Guia oficial (inglês): [Install](../../website/docs/src/content/docs/guide/install.md).

---

## 2. A tela: layouts e aparência

O menu no canto superior esquerdo troca o **layout**:

- **Player**: funciona como um tocador de música e mixa sozinho.
- **2-Deck**: dois decks completos com mixer no meio. É o layout principal.
- **4-Deck**: quatro decks em faixas.
- **Prep**: um deck só, sem mixer, para preparar faixas (tags, capa, nota,
  andamento, tom).

O lápis no topo do menu deixa escolher e ordenar os seus layouts.

**Aparência**: em Ajustes › Aparência, Escuro, Claro ou Seguir o sistema.
**Escala da interface** deixa tudo maior ou menor.

**Barra de cima**: botão **MAPEAR MIDI**, botão **LIVE**, botão **Mic**, FX,
waveforms, master e relógio. Na **barra de baixo** (rodapé), à direita,
fica o anel das **tarefas em segundo plano** (ex.: "Analisando 3 de 12");
clique nele para ver o andamento, pausar ou parar.

Guia oficial: [Layouts](../../website/docs/src/content/docs/guide/layouts.md).

---

## 3. Decks e mixer

**Carregar uma faixa**: arraste do browser para o deck, dê dois cliques para
carregar num deck livre, use os botões de load do **seletor redondo** do
browser, ou um botão mapeado na controladora.

**Cada deck tem**: coluna de andamento (fader de tempo, % e BPM), waveform
grande com a agulha, jog, PLAY, CUE, SYNC, loop, pads e informações da
faixa.

- **CUE** funciona como num CDJ Pioneer: com o deck parado, aperta e marca
  o cue; tocando, aperta e volta ao cue; **segurando**, toca uma prévia e
  volta ao soltar.
- **SYNC** acompanha o andamento do deck master e alinha as batidas.
- **Trava de tom** (linha lilás no fader de tempo): mudar o andamento mantém
  o tom. Clique com o botão direito no fader para ligar ou desligar.
- **Slip, bend e censor**: no menu do botão direito do jog.
- **Mover a waveform**: arraste com o mouse, use o jog, ou um knob mapeado.
  Os botões **−** e **+** na waveform mudam o **zoom**; o número em % zera o
  zoom ao ser clicado. O zoom pode ser mapeado num knob (um knob só faz os
  dois sentidos) ou em dois botões.

**Mixer** (2-Deck): um painel de dois canais (A e B) de 300 px de largura,
montado com as peças separadas do design (knobs, escalas, legendas, LEDs,
faders…) no layout do print de referência, sobre a chapa na cor de painel do
openDJ; veja `tools/panel_mixer/README.md`. Tudo funciona com mouse, toque e
teclado: Tab chega ao controle; as setas giram ou movem (Shift para passos
finos); Home volta ao padrão; Espaço ou Enter apertam.

| Controle | O que faz de verdade |
|---|---|
| GRID | Abre e fecha o editor de grid (mapeável) |
| BROWSE | Põe o foco na lista de músicas |
| TAG LIST / PLAY LIST | Abrem as abas Shortlist e Playlist da lateral |
| BUSCAR | Põe o cursor na busca |
| MENU | Abre os Ajustes |
| LEVEL | Ganho do canal |
| CLIP | Acende quando o canal passa do volume máximo |
| HI / MID / LOW | EQ do canal |
| Luzes azuis | Corte de cada banda: acesa = banda tocando; clicar corta (a luz apaga), clicar de novo volta; mapeáveis na controladora |
| COLOR | Color FX do canal (botão direito escolhe qual) |
| CUE (laranja) | Liga e desliga o COLOR; aceso enquanto ligado |
| Seletor do meio | Escolhe o efeito do Beat FX; cada posição impressa carrega um efeito real: DELAY = Tape Echo, ECHO = Echo, PING PONG = Echo Out, SPIRAL = Spiral, REVERB = Reverb, TRANS = Gate, FLANGER = Flanger, PITCH = Phaser, ROLL = Roll, VINYL BRAKE = Brake, HELIX = Rev Roll |
| LEVEL (medidor) | Saída master real, L e R, em LEDs; o 15 da escala é o máximo (0 dBFS) |
| A / B | CUE do fone de cada canal (a letra acende); dá para ligar os dois |
| LOAD A ◀ / LOAD B ▶ | Carregam a música selecionada no deck A ou B; respeitam "Proteger decks tocando" |
| BROWSER | Girar percorre a coluna ativa; apertar abre ou entra |
| Faders | Volume de cada canal |

O liga/desliga, a quantidade e a rota do Beat FX continuam na faixa de
efeitos, ao lado dos efeitos do Deck 2. Crossfader, volume e mix do fone
ficam no mixer de hardware (Traktor Z1) e no Map MIDI.

**Editor de grid** (botão EDITAR GRID no deck): tipo de grid, BPM, Tap,
âncora (Nova, Fixar), ajuste fino do grid e do BPM. Todos esses botões podem
ser mapeados na controladora, inclusive o **ajuste fino de grid** num knob.

Guia oficial: [Decks and mixer](../../website/docs/src/content/docs/guide/decks.md).

---

## 4. Pads, loops e sampler

Cada deck tem **8 pads**, com abas que trocam a função, como na DDJ-FLX4:

| Aba | O que faz |
|---|---|
| HOT CUES | Pad vazio marca um hot cue; pad marcado pula para ele |
| PAD FX 1 / 2 | Efeito enquanto segura o pad |
| BEAT JUMP | Pula 1 a 32 batidas para frente ou para trás (−4, +4, −8, +8…) |
| SAMPLER | Toca sons curtos por cima da mixagem |
| BEAT LOOP | Loops de 1/4 a 32 batidas |
| SLICER, FREEZE, KEYBOARD, STEMS | Fatiar, congelar a batida, tocar em outro tom, stems |

**Loops**: IN e OUT abaixo dos pads, o tamanho no meio (‹ 4 ›). Loops
caem sempre na batida. **Loop roll** só enquanto segura e volta como se
nunca tivesse feito o loop.

**Sampler**: 16 pads em duas páginas, packs de samples, seus próprios sons
(arraste um WAV, MP3 etc. até um minuto para o pad).

Guias oficiais: [Pads](../../website/docs/src/content/docs/guide/pads.md),
[Looping](../../website/docs/src/content/docs/guide/looping.md),
[Sampler](../../website/docs/src/content/docs/guide/sampler.md).

---

## 5. Efeitos e stems

**Efeitos**:

- **FX dos decks**: três por deck, na barra de FX (botão FX na barra de cima).
- **Beat FX**: um efeito para o master ou um deck, ao lado dos efeitos do
  Deck 2 (no 2-Deck), com o botão vermelho **Release** que corta tudo.
- **Color FX**: no knob de filtro de cada canal (botão direito escolhe qual).
- **Pad FX**: nos pads, enquanto segura.
- **Plugins**: CLAP, VST3 e Audio Units (Ajustes › Plugins).

**Stems**: toda faixa carregada ganha stems rápidos (vocal, instrumental,
baixo, bateria…) em um ou dois segundos. Para separação mais limpa,
**Preparar stems HQ** no menu do botão direito. A aba STEMS dos pads corta
ou ecoa cada parte.

Guias oficiais: [Effects](../../website/docs/src/content/docs/guide/fx.md),
[Stems](../../website/docs/src/content/docs/guide/stems.md).

---

## 6. A coleção de músicas

A **coleção** é tudo o que o openDJ conhece: tags, notas, cores, cues,
loops, grids, playlists, listas inteligentes e o histórico do que você
tocou, num banco de dados só.

**O browser tem três colunas**, da esquerda para a direita:

1. **Fontes** (a coluna de ícones): Coleção, Saúde da coleção, Arquivos
   (Folders), lojas, Spotify, SoundCloud, Jam etc.
2. **Pastas** (a árvore): pastas, playlists, caixas (crates), etapas.
3. **Músicas** (a lista de faixas).

A coluna ativa tem uma **barra lilás no topo**, e o nome dela ("FONTES",
"PASTAS" ou "MÚSICAS") aparece embaixo do seletor redondo. O teclado, o
knob do seletor e a controladora sobem e descem nessa coluna.

O **puxador ‹** na borda direita do painel de pastas recolhe o painel; o
**›** na borda da lista abre de novo. Também dá para mapear.

**Selecionar várias faixas**: clique numa, Shift+clique em outra para pegar
o intervalo, ⌘+clique para somar ou tirar uma. Shift+↑/↓ também estende a
seleção. O cabeçalho mostra "N selecionadas · tempo total".

**Mover arquivos para outra pasta (organizar por gênero)**: na aba
**Folders**, selecione as músicas na lista (por exemplo, olhando o BPM para
achar as que estão no gênero errado) e **arraste até a pasta certa** na
coluna de pastas. Aparece "Mover N para cá" e, ao soltar, os **arquivos
mudam de lugar de verdade**, em qualquer disco: Google Drive, HD, SSD ou
pendrive. Entre discos diferentes, o openDJ copia e só apaga o original
depois que a cópia termina. Análise, cues, grid e notas vão junto. As
faixas da aba Folders entram na coleção antes de mover. **Desfazer** volta
tudo para onde estava. Se já existir um arquivo com o mesmo nome no
destino, o novo ganha " (2)" no nome.

**Etapas** (Ajustes › Coleção): **Entrada** (onde chega música nova), **Em
preparo** e **Pronta para tocar**.

**Saúde da coleção**: encontra duplicadas, lixo nos nomes, tags faltando,
capas e problemas de arquivo, e mostra cada correção antes de aplicar.

**Importar**: bibliotecas do rekordbox, Traktor, Serato, VirtualDJ, Mixxx,
djay Pro e iTunes/Música (Ajustes › Coleção › Importar).

**Exportar para USB** (experimental): pendrive para players Pioneer e
Engine DJ.

Guias oficiais: [Your collection](../../website/docs/src/content/docs/guide/music.md),
[Collection Health](../../website/docs/src/content/docs/guide/collection-health.md),
[Export to USB](../../website/docs/src/content/docs/guide/usb-export.md).

---

## 7. Análise: BPM, tom e waveform

A análise calcula **waveform, BPM, grid de batidas e tom**. Artista e título
vêm das tags do arquivo.

- Faixas em **Em preparo** são analisadas em segundo plano; as outras, na
  primeira vez que vão para um deck.
- Para analisar de propósito: selecione as faixas e clique em **Analisar N
  faixas** no cabeçalho da lista, ou use o botão direito (há atalhos para
  as próximas 50, 100 ou 150 sem análise).
- Faixas abertas pela aba **Folders** entram na coleção antes de serem
  analisadas, para a análise ficar guardada.
- **Quantas ao mesmo tempo**: Ajustes › Análise › "Faixas analisadas ao
  mesmo tempo", de 1 a 5. O padrão usa os núcleos do Mac menos um. Com um
  deck tocando, analisa uma por vez, com calma, para não arriscar o áudio.
- O progresso aparece no anel do rodapé ("Analisando 3 de 40") e, em cada
  faixa sendo analisada, numa barra que enche com a % em cima, cada uma no
  seu ritmo. Assim que uma termina, a vaga dela já pega a próxima da fila.

---

## 8. Buscar, filtrar e "Combinam com o que toca"

- **Busca**: digite na caixa de busca; ela procura em todos os campos.
- **Barra de filtros**: chips de gênero, BPM, tom, nota, cor, tags. Os chips
  de **BPM** e **Tom** podem seguir a faixa que está tocando.
- **Salvar** transforma busca e filtros numa lista inteligente, que se
  atualiza sozinha.

**Combinam com o que toca** (botão no cabeçalho da lista): um clique mostra
só as faixas com **BPM perto** do da música tocando (dentro da tolerância do
filtro de BPM) e **tom harmônico** com ela (o mesmo número da roda de
Camelot, ou o vizinho com a mesma letra: 8A combina com 8A, 8B, 7A e 9A).
Clique de novo para ver todas. A lista acompanha sozinha quando a música
muda.

Guia oficial: [Filtering tracks](../../website/docs/src/content/docs/guide/filtering.md).

---

## 9. Pastas na nuvem (Google Drive, Dropbox, iCloud)

Abrir um arquivo que só existe na nuvem faz o Drive baixá-lo. Por isso o
openDJ:

- guarda um **índice** de cada pasta (nome, tamanho, data, tags, BPM, tom):
  no Mac, na pasta do openDJ, e nas pastas da nuvem também ao lado das
  músicas, no arquivo oculto `.opendj-index.json`, que sincroniza;
- guarda a **análise** das músicas da nuvem em `openDJ/analysis`, no topo
  do Meu Drive, para outro computador não precisar analisar de novo;
- **pré-carrega** a faixa selecionada: quando a seleção para numa faixa por
  cerca de meio segundo, ela começa a baixar em segundo plano.

Resultado: uma pasta já aberta antes lista na hora, sem baixar nada. A
primeira abertura de cada pasta ainda é lenta.

**Lista para o Obsidian**: Ajustes › "Lista .md nas pastas da nuvem" cria
um `_tracklist.md` em cada pasta da nuvem com título, artista, BPM, tom e
duração. O openDJ não lê esse arquivo.

**Dica**: no Google Drive, clique com o botão direito na pasta do set e
escolha **Disponível off-line**.

---

## 10. Controladoras e Map MIDI

O openDJ usa os mapeamentos do Mixxx: a maioria das controladoras MIDI
funciona ao conectar. Ajustes › Controladoras lista as conectadas.

### Map MIDI

1. Clique em **MAPEAR MIDI** na barra de cima. A barra lateral **CONTROLES
   MAPEADOS** abre à direita e a tela do openDJ diminui para caber.
2. Clique num controle da tela (fica lilás).
3. Mexa no botão, pad ou knob da controladora. Pronto.

- Clicar de novo num controle já mapeado remove o mapeamento; o **×** na
  lista também remove.
- Passar o mouse numa linha da lista **destaca na tela** o controle dela.
- **Desfazer** volta o último mapeamento.
- Controles que agem enquanto seguram (CUE, beat jump, falar no mic…)
  ganham sozinhos o "soltar".

### SHIFT + botão

No topo da barra lateral:

- **Definir botão SHIFT**: clique e aperte o botão que vai ser o SHIFT.
- **Usar SHIFT +**: ligue antes de mapear; o próximo controle só funciona com
  SHIFT segurado, e o mesmo botão sem SHIFT continua fazendo o que fazia.
  Ele desliga sozinho depois de cada mapeamento.

Na lista, esses aparecem como **"SHIFT + Pad X"**.

### Exportar e backup

- **Exportar** (topo da barra lateral): salva o mapeamento em uso em
  **Downloads** e mostra no Finder.
- **Backup automático**: toda mudança grava uma cópia em **Documentos ›
  openDJ › Mapeamentos**. Ao abrir, o openDJ copia os que ainda não estão lá.

### Navegar no browser pela controladora

Com o Map MIDI ativo, o painel **MAPEAR NAVEGAÇÃO** (canto inferior esquerdo
do browser) tem os alvos:

| Alvo | Sozinho | Pensado para |
|---|---|---|
| ◀ load Deck 1 / sair da pasta | Na lista: carrega no Deck 1. Nas pastas: sai da pasta | Botão ◀ |
| ▶ load Deck 2 / entrar na pasta | Na lista: carrega no Deck 2. Nas pastas: entra. Nas fontes: abre a fonte | Botão ▶ |
| SHIFT + ◀ Coluna | Coluna à esquerda | O mesmo ◀ com SHIFT |
| SHIFT + ▶ Coluna | Coluna à direita | O mesmo ▶ com SHIFT |
| Mostrar/ocultar painel de pastas | Recolhe ou abre o painel | Qualquer botão |

O knob do browse (o seletor redondo) **sobe e desce na coluna ativa**.

Guia oficial: [Controllers](../../website/docs/src/content/docs/guide/controllers.md).

---

## 11. AKAI APC Key 25 mk2

### Luzes

- Todos os pads mapeados acendem no **brilho máximo**, numa cor por função:
  PLAY verde, CUE laranja, SYNC azul, CUE do fone amarelo, hot cues
  vermelho, o resto branco.
- **PLAY**: verde fixo tocando, verde piscando parado (sincronizado com o
  botão da tela).
- **CUE**: laranja, como nos CDJs.
- **Falar (segurando)**: vermelho enquanto você fala. **Mic liga/desliga**:
  vermelho piscando enquanto o mic está ligado.
- **◀ e ▶** (quando mapeados na navegação): **acesos** na lista de músicas
  (load), **piscando** nas pastas (entrar/sair), só o ▶ piscando nas fontes.
  **Segurando SHIFT**, acende o lado para onde dá para trocar de coluna (o
  SHIFT da APC não tem luz própria).
- Ao fechar o openDJ, as luzes que ele acendeu se apagam.

### Fileiras de frase

As duas fileiras de cima viram **barras de frase**: a 1ª acompanha o deck 1
e a 2ª o deck 2. Cada fileira acende um pad por vez da direita para a
esquerda (um pad a cada oitavo da frase) e apaga quando a próxima frase
começa. Deck parado: fileira apagada.

Em **Ajustes › APC Key 25**: ligar/desligar as frases, o rastro (pads que
já passaram ficam mais fracos), as cores de cada deck e um **desenho 2D ao
vivo** da APC.

### Mapeamento da edição

O mapeamento "My APC Key 25 mk2 Control 3" usa: ◀ e ▶ para load e pastas,
SHIFT + ◀ ▶ para colunas, o knob CC 34 para o browse, CC 32/33 para os
jogs, CC 36/37 para o pitch, CC 30 para o zoom da waveform e os pads de
beat jump nas fileiras de baixo.

### Deck 2 "preso" em dois pads

Se o PLAY ou CUE do deck 2 só funcionam em certos pads, confira **Ajustes ›
Controladoras › APC Key 25 mk2 Control** e escolha **"Como mapeado"** no
seletor de decks.

---

## 12. Microfone e "falar por cima"

**Configurar a Scarlett 2i2 (uma vez)**: Ajustes › Áudio › entrada do
microfone = Scarlett. Em **Ajustes › Mixer › MIC**, escolha a redução
(Auto, Manual) e **quanto a música baixa** (−6 a −24 dB).

**Botões**:

- **Mic** (barra de cima): liga e desliga o microfone.
- **Falar (segurando)**: enquanto segura, o mic abre e a música baixa na
  hora; ao soltar, volta para onde estava. Mostra **"🎙 FALANDO"**.

No Map MIDI, o botão Mic se divide em dois alvos: **Segurar** e
**Liga/desliga**.

**No painel da live**:

- **MIC: Caixas + live** abaixa a música e põe a voz nas caixas e na
  transmissão. **Só na live** faz isso só na transmissão; as caixas do
  local continuam com a música normal e sem a voz.
- **AO FALAR: Fixa** deixa a música baixa até soltar. **Dinâmica** é o
  estilo radialista: a música baixa sob a voz e sobe rápido até a metade
  nas pausas entre as frases.

---

## 13. Live: YouTube, TikTok e Instagram

Clique em **LIVE** na barra de cima. O vídeo é codificado pelo ffmpeg
(`brew install ffmpeg`).

### Antes de entrar

**Checar antes de entrar ao vivo**: durante alguns segundos, fale no
microfone e deixe uma música tocando. O openDJ mede:

- a **internet** (velocidade de envio) e diz se aguenta 1080p ou só 720p;
- o **microfone** (chegando, sem sinal ou estourando);
- o **áudio** do master (tocando e sem estourar);
- as **câmeras** conectadas (quando a imagem usa câmera).

Cada linha vem com ✔ (ok), ⚠ (vale olhar) ou ✖ (corrija antes).

### Imagem

| Opção | O que faz |
|---|---|
| Solo / B2B | Um DJ ou batalha entre dois |
| Câmera + tela / Só a tela | Com câmeras de celular, ou só a tela do openDJ, inteira e sem cortes |
| Tela inteira / Só os decks | Mostra a janela toda, ou corta onde começa o browser (decks, waveforms e mixer, maiores) |
| FORMATO 9:16 / 16:9 | Vertical (TikTok, Instagram) ou horizontal (YouTube) |
| QUALIDADE 720p · 3 Mb/s / 1080p · 6 Mb/s | 1080p precisa de uns 9 Mb/s de envio |
| TOCANDO AGORA Mostrar / Ocultar | Caixa no canto do vídeo com artista e título da música no ar |

Mudar formato ou qualidade **com a live no ar** só vale na próxima
transmissão.

**Tocando agora**: a faixa mostrada é a do deck tocando com o volume mais
alto. Na mixagem, ela troca quando o outro deck fica mais alto por 6
segundos seguidos; trocar a música no mesmo deck troca na hora. No vertical
a caixa fica no alto (embaixo o TikTok põe o chat).

### Depois da live: tracklist

Ao encerrar, o painel mostra **TRACKLIST DA ÚLTIMA LIVE**, no formato
`00:00 Artista – Música`, e o botão **Copiar para o YouTube**. Cole na
descrição do vídeo: o YouTube transforma em capítulos clicáveis. O texto
também fica salvo em `live-tracklists`, na pasta do openDJ.

### Celular como câmera

1. Celular e Mac na **mesma rede Wi-Fi** (não use os dados móveis).
2. Leia o **QR code** do painel com a câmera do celular.
3. **Android (Chrome)**: no aviso de "conexão não particular", toque em
   **Avançado › Continuar para o site**. **iPhone**: Mostrar detalhes ›
   Visitar o site.
4. Toque em **Ligar câmera** e permita. **Trocar câmera** alterna frontal e
   traseira.
5. Deixe o celular na tomada; a página mantém a tela ligada.

Se não conectar, libere o openDJ no **Firewall do Mac** (Ajustes do Sistema
› Rede › Firewall). Se a câmera for bloqueada no Android: cadeado ao lado do
endereço › Permissões › Câmera › Permitir.

### Plataformas

- **YouTube e Instagram/TikTok por RTMP**: cole a URL do servidor e a chave
  de transmissão da plataforma no painel. A chave fica guardada no Keychain.
  Veja [guia-transmissao-rtmp.md](guia-transmissao-rtmp.md).
- **TikTok sem RTMP**: use o modo projetor com o TikTok LIVE Studio. Veja
  [live-tiktok.md](live-tiktok.md).
- **B2B online** (dois DJs pela internet): [manual-b2b-online.md](manual-b2b-online.md).

### Rádio na internet (Icecast/Shoutcast)

Ajustes › Transmissão, com medidor de volume percebido (LUFS) e limitador.
Guia oficial: [Loudness and broadcasting](../../website/docs/src/content/docs/guide/broadcasting.md).

---

## 14. Automix, Groove Box, letras e outros recursos

- **Automix**: mixa uma lista sozinho nos decks 1 e 2, com o crossfader e
  o EQ se mexendo na tela; você assume quando quiser.
  [Guia](../../website/docs/src/content/docs/guide/automix.md).
- **Groove Box**: bateria eletrônica que toca no lugar de uma faixa, no
  tempo da mixagem. [Guia](../../website/docs/src/content/docs/guide/groove-box.md).
- **Letras**: aba Letras com a linha cantada acesa, letras na waveform,
  tela de karaokê, busca no LRCLIB.
  [Guia](../../website/docs/src/content/docs/guide/lyrics.md).
- **Editor de sets gravados**: abre uma gravação como linha do tempo,
  confere transições e problemas, exporta tracklist e capítulos do YouTube.
  [Guia](../../website/docs/src/content/docs/guide/mixed-set-editor.md).
- **Controle pelo celular**: o celular controla o Automix pela rede.
  [Guia](../../website/docs/src/content/docs/guide/remote.md).
- **Ableton Link e MIDI Clock**: tocar no tempo de outros apps e
  equipamentos. [Link](../../website/docs/src/content/docs/guide/link.md),
  [MIDI Clock](../../website/docs/src/content/docs/guide/midi-clock.md).
- **OSC**: TouchOSC, Resolume, TouchDesigner, QLab controlam o openDJ.
  [Guia](../../website/docs/src/content/docs/guide/osc.md).
- **Mixer externo e saídas para DAW**:
  [Mixer externo](../../website/docs/src/content/docs/guide/external-mixer.md),
  [Saídas dos decks](../../website/docs/src/content/docs/guide/deck-outputs.md).

---

## 15. Atalhos de teclado

| Tecla | Faz |
|---|---|
| Espaço | Toca ou pausa o deck master |
| W E / U I | Desacelera ou acelera o deck 1 / deck 2 enquanto segura |
| ↑ ↓ | Sobe e desce na coluna ativa |
| Shift + ↑ ↓ | Estende a seleção de faixas |
| PageUp / PageDown | Pula uma página na lista |
| Enter | Carrega a faixa selecionada no deck ativo |
| ⌘F | Busca |
| ⌘A | Seleciona todas |
| ⇧⌘M | Mini player |
| ⇧⌘K | Tela de karaokê |

Os atalhos são linhas de openDJscript e podem ser trocados em Ajustes ›
Teclado. Guia oficial: [Keyboard shortcuts](../../website/docs/src/content/docs/guide/shortcuts.md).

---

## 16. Ajustes

| Página | Principais opções |
|---|---|
| Áudio | Interface de som, saídas, fone, entrada do microfone, taxa de amostragem, buffer |
| Mixer | Curva do crossfader, ganho automático, MIC (redução ao falar e profundidade) |
| Decks | Botão CUE, faixa e direção do fader de andamento, trava de tom, sync ao tocar, redefinir ao carregar, aviso de fim da faixa |
| Aparência | Tema, escala da interface, texto e waveforms da lista |
| Controladoras | Controladoras conectadas, mapeamentos, deck que cada lado controla, MIDI Clock |
| Teclado | Atalhos e conjuntos de atalhos |
| Coleção | Pastas de música, etapas, tags, importar, backups, Lista .md nas pastas da nuvem |
| Análise | Detecção de batidas e de tom, faixa de BPM, faixas analisadas ao mesmo tempo, stems, letras |
| Fontes | Lojas, streaming, downloads |
| Player | Opções do layout Player |
| Plugins | Pastas e lista de plugins |
| Transmissão | Estações de rádio, volume alvo |
| APC Key 25 | Frases nos pads, rastro, cores, desenho ao vivo |

A caixa de busca no topo dos Ajustes encontra qualquer opção.

---

## 17. Backup, arquivos e onde as coisas ficam

| O quê | Onde |
|---|---|
| Ajustes, coleção, mapeamentos | `~/Library/Application Support/openDJ` (pasta protegida do macOS) |
| Backup dos mapeamentos | `~/Documents/openDJ/Mapeamentos` |
| Mapeamento exportado | `~/Downloads/<nome>.opendj-mapping.json` |
| Tracklists das lives | `live-tracklists`, dentro da pasta do openDJ |
| Índice de pasta na nuvem | `.opendj-index.json` dentro de cada pasta |
| Análise das músicas da nuvem | `openDJ/analysis` no topo do Meu Drive |
| Lista para o Obsidian | `_tracklist.md` em cada pasta da nuvem (opcional) |

O openDJ faz **backup diário** da coleção e dos ajustes (Ajustes › Coleção
› Backups).

---

## 18. Problemas comuns

| Problema | O que fazer |
|---|---|
| A compilação demora muito | Normal depois de mudar o motor ou a interface. Use `--profile fast` no dia a dia e deixe o Mac na tomada |
| `cargo: command not found` | `source "$HOME/.cargo/env"` |
| PLAY/CUE do deck 2 não aceitam outro pad | Ajustes › Controladoras › escolha "Como mapeado" |
| Pads acesos fracos sem mapeamento | Atualize: o openDJ agora apaga as luzes que não usa |
| A análise não pegou as faixas selecionadas | Use o botão "Analisar N faixas" do cabeçalho; faixas do Folders entram na coleção sozinhas |
| A pasta do Google Drive demora para abrir | Só na primeira vez; depois o índice deixa instantâneo. Ou deixe a pasta "Disponível off-line" |
| O celular não conecta como câmera | Mesmo Wi-Fi, aceitar o aviso do Chrome, liberar o openDJ no Firewall do Mac |
| A live trava | Rode "Checar antes de entrar"; se a internet for menor que 9 Mb/s, use 720p |
| O mic não aparece na live | Confira a entrada em Ajustes › Áudio e o modo MIC no painel da live |
| Perdi o mapeamento da APC | Copie de volta de `~/Documents/openDJ/Mapeamentos` para `~/Library/Application Support/openDJ/controller-mappings` |

Para relatar um problema, veja [Feedback and logs](../../website/docs/src/content/docs/guide/feedback.md).
