# PENDÊNCIAS (fonte da verdade — atualizar a cada patch; histórico em patches/INDEX.md)
## Próximo
- biomas (65): falta neve, água/rios, folhas com textura por madeira, transição suave de cor, relevo próprio por bioma
- drops (64): falta soltar com Q, salvar drops no mundo, agrupar pilhas, ícone plano p/ plantas/tocha
- blocos (63): falta folhas por madeira, laje dupla dropar 2, escada de canto, lajes/escadas deixam a luz do céu passar, receitas vanilla 3x3; `ITEM0` agora é 1000
- gfx: DRI_PRIME=1 (HD 8600M) rende menos que a iGPU: patch 35 tirou `discard` do programa opaco; comparar FPS com RC_FPS=1 (VIS)
- gfx: soft.rs:150 estoura índice no `glcheck.sh` (854x480)
- build: cross precisa de linkers instalados (mingw-w64, gcc-aarch64-linux-gnu, gcc-arm-linux-gnueabihf, gcc-multilib, Android NDK via ANDROID_NDK_HOME); APK ainda via cargo-apk (VIS)
- gfx: GL feito p/ Linux (GLX) e Windows (WGL, não compilado no Windows: VIS) com cache de malha na GPU e mipmap por shader; falta EGL/Android, LOD de geometria distante, render de quadro N
- plataforma: Win32 existe mas nunca foi compilado aqui (VIS no Windows)
- game: quebra de bloco não confirmada no app: rodar com F3 e ver ATK/GRAB/DIG ao segurar o botão esquerdo (RC_SCALE feito; falta crack animation)
- game: suavidade de FPS (patch 17) feita; falta VIS em janela grande/tela cheia. Se ainda tremer: SHM sem sincronia (x11.rs shm_put escreve no mesmo segmento que o servidor lê) -> usar 2 segmentos alternados
- game: bloco na mão em 3ª pessoa feito (LayerHeldItem); item não-bloco/ferramenta e 2ª camada da skin ainda não
- plataforma: tela cheia (F11, RC_FULLSCREEN=1) feita em X11; Win32 escrita mas não compilada aqui (VIS)
- world: terreno infinito (24) + biomas/cavernas/minérios/árvores (26) feitos; falta água/lava e oceanos, neve, mais biomas (savana, taiga, pântano), cavernas em verme + ravinas, estruturas (vilas, minas), (geração em thread: feita no 28)
- game: inventário feito (patch 25: E, 36 slots, grade 2x2 com 1 receita, cliques vanilla); falta armadura/itens reais, prévia do boneco, mesa de criação 3x3, soltar itens (Q), ícones com textura, modo criativo
- game: opções feitas (patch 27); falta controles remapeáveis, volume, GUI scale, idioma, aplicar backend/VSync sem reiniciar
- game: itens de verdade (hoje hotbar = 9 ids de bloco; gravel/coal_ore só naturais), inventário
- patch 3: slotbar no formato 1.12.2 (widgets.png gerado + ícones isométricos dos blocos)
- game: skin real do Steve (hoje cores por face; precisa de decodificador PNG) e camada de chapéu/manga 2ª camada
- game: crosshair só em 1ª pessoa, câmera com balanço (bobbing) e agachar de verdade; render em escala interna (RC_SCALE) p/ PCs fracos
- gfx: Vulkan desenha com cache de malha na GPU (patch 32, blocos host-visible); falta: mipmap no SPIR-V (hoje lod 0; reaproveitar `atlas::grid_mips` + derivadas como no GL), buffer device-local com staging, testar em GPU real, Android (EGL/Vulkan), escolha automática Vulkan>GL>Soft
- game: ícones da hotbar com a textura do bloco (hoje quadrado de cor)
- gfx: carregar resource pack externo (precisa de inflate/PNG decoder em Rust puro)
- game/ui: fonte proporcional feita (30); faltam telas Skin, Music & Sounds, Language, Chat, Resource Packs, Accessibility, Advancements, Statistics, Open to LAN (slots vazios no layout)
- save (33) feito: falta salvar inventário/hotbar, seed por mundo, vários mundos, gravar fora da thread principal; Android: `world/` usa o diretório atual, que pode não ser gravável (VIS)
## Fila (INDEX)
- 05 luz · 06 geração · 07 save Anvil · 08 mobs · 11 mods WASM · 12 rede (protocolo 340)
## Física (vanilla 1.12.2) — falta
- água/lava, escadas, gelo (atrito), dano de queda
## Pesquisa
- TinyGL, Vulkan↔GL unificado, porting p/ kernel novo, formato Anvil, protocolo 340
## Soft (portátil) — segue em desenvolvimento
- paridade com o GL por `./glcheck.sh`; recursos novos de render entram nos dois backends
