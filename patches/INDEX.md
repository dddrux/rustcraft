# Patches
| Nº | Área | Descrição | Status |
|---|---|---|---|
| 01 | infra | run.sh, patch.sh, testes compactos, SKILL, regra 100% Rust | aplicado |
| 02 | game | assets 1.12.2, mundo plano, hotbar, mira, quebrar/colocar | aplicado |
| 03 | platform | janela X11 do zero, Win32, Android (NativeActivity), ponte FFI p/ qualquer SO | aplicado |
| 04 | game/gfx | mesher greedy, frustum culling frente→trás, pool de threads, binning por faixa, preenchimento plano vetorizável (bench: `cargo run --release -p rc-game --example bench`) | aplicado |
| 05 | world | luz | pendente |
| 06 | world | geração de terreno | pendente |
| 07 | world | save Anvil | pendente |
| 08 | entity | mobs vanilla-like | pendente |
| 09 | gfx | backend GL | aplicado no patch 21 (Linux/Windows; Android pendente) |
| 10 | gfx | backend Vulkan | pendente |
| 11 | modapi | mods WASM | pendente |
| 12 | server | rede protocolo 340 | pendente |
| 13 | gfx | rasterizador soft real | parcial (UI+3D básico; falta clip near e perspectiva correta) |
| 14 | gfx/game | atlas pixel-art 16x (7 texturas, 4 níveis de luz, mipmaps), UV + perspectiva por trecho, tile no Vertex, texgen usa o mesmo gerador | aplicado |
| 15 | game/gfx/docs | física por ticks estilo 1.12.2 (câmera interpolada, degrau, pulo, corrida), raster mais rápido, SKILL enxuta + mapa.sh + PENDENCIAS.md | aplicado |
| 16 | game/gfx | corpo do jogador 3ª pessoa (F5: atrás/frente, animação vanilla), mão 1ª pessoa (braço/bloco, golpe, equip, sway, bob) via `Pipeline::Hand`, malha por orçamento de 3 ms, resize sem recriar threads, autocommit.sh (push p/ dddrux/rustcraft) | aplicado |
| 17 | game | suavidade de FPS: relógio virtual com média aparada dos últimos 16 quadros + correção de deriva (FPS continua ilimitado) | aplicado (não compilado no container; VIS) |
| 18 | game | RC_SCALE=1..4 (render em resolução interna menor + ampliação, padrão 1), linha ATK/GRAB/DIG no F3 p/ diagnosticar quebra de bloco | aplicado (não compilado no container; VIS) |
| 19 | game/world/core | malha de chunks em threads de CPU (mesher.rs) em paralelo com o render; World::snapshot 3x3, Chunk/Registry Clone; carga inicial continua síncrona; imagem idêntica | aplicado (não compilado no container; VIS) |
| 20 | build | build.sh com menu de seleção múltipla (Pi 3B 32/64, Windows x64/x86, Linux x86/x64/ARM32/ARM64, Android 4 ABIs), cross-linker autodetectado com dica de instalação, saída em dist/<id>/ | aplicado (testado com cargo simulado; build real VIS) |
| 21 | gfx/platform/docs | OpenGL 2.1/ES2 (`gl.rs`, shaders gerados em Rust) padrão em Linux (GLX via dlopen) e Windows (WGL); soft continua como portátil/reserva (`RC_GFX=soft|gl`, `RC_VSYNC`); `create(w,h,loader)`; `glcmp`/`glcheck.sh` (paridade ~0,4% no llvmpipe); SKILL mais enxuta + `ctx.sh` | aplicado (Linux testado no Xvfb/llvmpipe; Windows só type-check: VIS) |
| 22 | gfx/platform | Vulkan 1.0 base (`vulkan.rs`, `dl.rs`, `vkx.rs`): instância/GPU/swapchain/render pass/quadros em voo, superfície xcb (Linux) e win32; `RC_GFX=vulkan`, `RC_VK_VALIDATE=1`; captura p/ teste (`vkcmp`). Só limpa o céu (desenho = patch 23) | aplicado (Linux testado no lavapipe+validação; Windows só type-check) |
| 23 | gfx | Vulkan desenha: SPIR-V 1.0 gerado em Rust (`spirv.rs`, validado com `spirv-val`), atlas em textura, 3 pipelines (sólido/translúcido/UI), arena de vértices por quadro; atlas em grade compartilhado com o GL (`atlas::grid`); `glcheck.sh` cobre GL+Vulkan (paridade 0,36% no lavapipe, 0 erros de validação) | aplicado (Linux lavapipe; GPU real e Windows: VIS) |
| 24 | world/game/gfx/docs | terreno infinito (`gen_chunk` puro, `stream` 2 chunks/tick, `drop_far` mantém editados, `RC_VIEW`), +6 blocos (areia, cascalho, tronco, folhas, tijolo, minério de carvão) com texturas e hotbar, SKILL ~45% menor | aplicado (testado; VIS: andar longe e ver FPS) |
| 25 | game/docs | inventário 1.12.2 (`inv.rs`): tecla E, 36 slots + 4 armadura + mão secundária + grade 2x2/saída, cliques esq/dir/shift/número/duplo, pilhas até 64 com números, colocar consome e quebrar dropa, receita log→4 tábuas, cursor virtual (deltas do mouse) | aplicado (testado + captura soft; VIS no app) |
| 26 | world/gfx/game | geração de terreno por comportamento 1.12.2 (clean-room): 4 biomas (planície, floresta, deserto, montanha) por ruído de baixa frequência, relevo contínuo (base 64), cavernas (ruído 3D), minérios carvão/ferro/ouro/diamante por profundidade (+3 blocos e texturas), bedrock irregular, árvores determinísticas entre chunks; spawn no topo real | aplicado (testado + captura soft; sem água ainda) |
| 27 | core/game/gfx/platform | configurações em vez de flags: `rc_core::settings` (`options.txt`), menu ESC (pausa que congela o jogo → Options: distância, FOV, sensibilidade, FPS máx., tela cheia, VSync*, renderizador*, escala*, threads*; * = após reiniciar), efeitos ao vivo; `RC_*` viram sobrescrita; +glifos B J M Q * % ( ) | aplicado (testado + captura soft; VIS) |
| 28 | world/game | geração de chunks em threads: `Gen` (fila nearest-first, N-1 núcleos, `request`/`try_recv`), `terrain` paralelo, carga inicial malhada em paralelo (`batch_par`), `Chunk` em `Arc` (snapshot O(1)), mesher com N-1 threads e fila cheia, atalho em `tree`; `gen_chunk` idêntico (teste `world_gen_parallel`) | aplicado (testado; sandbox tem 1 núcleo: ganho multi-core VIS) |
| 29 | game | interface estilo 1.12: pausa (Game Menu) com slots vazios no lugar do que não existe, Options → Video Settings / Controls, sliders arrastáveis (distância, FOV, sensibilidade), fundo de terra, botões com luz/sombra e hover amarelo; ESC volta um nível | aplicado (testado + captura soft; VIS) |
| 30 | game | fonte proporcional estilo vanilla (`font.rs`): minúsculas com descendentes, acentos pt-BR (á à â ã ä é è ê ë í ì î ï ó ò ô õ ö ú ù û ü ç ñ + maiúsculas), +!?,'_=<>[]"; | #, dígitos de largura fixa; `put_text` e F3 usam a nova fonte; menus com larguras reais e rótulos mais completos | aplicado (testado + captura soft; VIS) |
| 31 | game | inventário no layout vanilla 1.12: caixas de slot 1 px antes do item (como o vanilla), painel com bevel e cantos cortados, moldura 51x72 com Steve pixel-art de frente, "Crafting" sem sombra, seta da receita, saída 18x18, escala h/240 (igual aos menus); slots de armadura/mão secundária vazios | aplicado (testado + captura soft; VIS) |

| 32 | gfx | cache de malhas no Vulkan: chunks (`Batch::id`) sobem 1 vez em blocos de 32 MB com alocador de faixas livres e liberação adiada por quadros em voo; `resident`/`forget` implementados; exemplo `vkmesh` (lavapipe: quadro 1 == quadro 4, 49 malhas) | aplicado (mipmap Vulkan pendente) |
| 33 | world/game/tools | save dos chunks editados + posição do jogador (`world.rcw`, RLE, gravação atômica, a cada 30 s e ao sair; save ilegível vira `.bak`); `scripts/mkepe.py` reescrito em Rust (`tools/mkepe`), o que corrige o teste `rust_only` | aplicado (testado; jogo real: VIS) |
| 34 | gfx/game | identificação da GPU: `Backend::info()` (GL = renderer \| versão), log `GPU: ...` na criação, aviso se for renderização por software (llvmpipe), linha `GPU:` no F3; teste `gfx_gpu_info` | aplicado (testado; DRI_PRIME na GPU real: VIS) |
| 35 | gfx/game | programa de mundo sem `discard` (early-Z) + programa separado de recorte; `RC_FPS=1` imprime FPS no terminal | aplicado (testes headless; FPS real: VIS) |
| 36 | game/world | autosave em thread de fundo; `RC_FPS=1` mostra ms de CPU e de swap (espera da GPU) | aplicado (testes headless; jogo real: VIS) |
| 37 | gfx/game | folhas com vãos transparentes (alfa 0), sem esconder faces vizinhas; chunk com folha usa recorte | aplicado (testes headless; jogo real: VIS) |
| 38 | gfx | correção do 37: cascalho e pedregulho saíam com alfa 0 (buracos); teste: só folhas têm vão | aplicado (testes headless; jogo real: VIS) |
| 39 | platform | glFinish após glXSwapBuffers: sem fila de quadros no driver (menos atraso de entrada) | aplicado (testes headless; jogo real: VIS) |
| 40 | game | malha espera os 4 vizinhos: menos remalhagem durante a geração | aplicado (testes headless; ganho no jogo: VIS) |
| 41 | gfx/game | tronco: casca e anéis novos; skin pintada pixel a pixel (rosto, gola, cinto, sapatos), também no braço | aplicado (testes headless; visual: VIS) |
| 42 | game | menus translúcidos; chunks carregam na pausa; boneco não treme pausado (alpha congelado) | aplicado (testes headless; visual: VIS) |
| 43 | world/game | chunks do save/editados também são descarregados (dados em `stash`); raio de descarte vr+2 -> vr+1 | aplicado (testes headless; jogo real: VIS) |
| 44 | game | limites de carregamento maiores (geração, instalação, malha) | aplicado (testes headless; jogo real: VIS) |
| 45 | game/world | menu principal (um jogador / multiplayer), mundos abertos via ZeroTier (UDP) e sincronia de blocos/jogadores (TCP), porta de 5 dígitos | testes locais; 2 PCs no ZeroTier: VIS |
| 46 | platform/game | janela sem foco: 10 FPS, mouse e teclas soltos (X11, Win32, ffi); remove `scripts/mkepe.py`, sobra que quebrava o teste `rust_only` | aplicado (testes headless; jogo real: VIS) |
| 47 | platform/game | mouse solto fora da câmera (menus/inventário, `MousePos`); menu inicial com fundo de terra e só botões reais, sem título | aplicado (testes headless; jogo real: VIS) |
| 48 | build | `build.sh windows|linux|android` (menu numerado 1–5) seleciona a plataforma inteira, 32 e 64 bits | aplicado (só linux64 compilado aqui; cross: VIS) |
| 49 | game/platform/world | lista de mundos (jogar, criar com semente, excluir), lista de servidores, conexão direta, Open to LAN na pausa, semente enviada ao convidado | aplicado (testes e Xvfb; 2 PCs: VIS) |
| 50 | world/gfx/game | grama alta, dente-de-leão e papoula (planos em X, sem colisão, somem sem apoio), geradas por bioma; ids 16-18 | aplicado (testes e Xvfb soft/GL; Vulkan: VIS) |
| 63 | world/game/gfx | patch-01.zip: 5 madeiras (tronco, tábuas, texturas), 9 lajes e 8 escadas (colisão, raycast, colocação, save Anvil, ícones), aba criativa e receitas sem forma | aplicado (testes headless; jogo real: VIS) |
| 64 | world/game | patch-02.zip: repõe block/world/save que faltavam do 63; drops no chão (queda, coleta, expira em 5 min) com multiplayer pelo anfitrião | aplicado (testes headless; jogo real: VIS) |
| 65 | world/gfx/game | patch-03.zip: 10 biomas (bétula, taiga, pântano, savana, selva, floresta escura), grama/folhas/mato com cor por bioma (também no LOD), árvores por bioma | aplicado (testes headless; jogo real: VIS) |
| 66 | game/gfx | patch-04.zip: item voa até quem pega e cai interpolado; cor de bioma com transição (meio-tom + borda irregular) | aplicado (testes headless; jogo real: VIS) |
| 67 | world/game/gfx | patch-05.zip: neve (bioma e picos), água/rios/natação, relevo por bioma, Q solta item, drops salvos (drops.txt) | aplicado (testes headless; jogo real: VIS) |
| 68 | game | patch-06.zip: nado (corpo deitado, braçada, pernada, braço em 1ª pessoa), passo com balanço/inclinação, pulo/queda/pouso; outros jogadores animados e suavizados | aplicado (testes headless; visual: VIS) |
| 69 | gfx/game | patch-07.zip: água translúcida com superfície a 8/9, véu e névoa submersos, natação/quebra submersa do 1.12.2 (sem pose deitada) | compila; testes iguais à base; visual: VIS |
| 70 | game | patch-08.zip: drops com física/coleta/visual do 1.12.2 (itens e plantas planos), Ctrl+Q, soltar clicando fora do inventário; survival começa vazio e o inventário é salvo (inv.txt) | testes: só as 2 falhas antigas; visual: VIS |
| 71 | game/core | patch-09.zip: HUD de sobrevivência (vida, fome, ar, XP), queda, afogamento, renascimento, rachaduras ao quebrar, opções View Bobbing e Invert Mouse, destaque nos botões | testes: só as 2 falhas antigas; visual: VIS |
| 72 | game | patch-10.zip: F5 (câmera não trava mais na água/planta, água cobre o corpo, sem mira), andar/correr com joelhos e cotovelos, inclinação ao correr, braçadas na água | testes: só as 2 falhas antigas; Xvfb não, soft headless OK; GL: VIS |
| 73 | gfx/game/tests | patch-11.zip: som certo p/ madeiras novas, lajes, escadas e neve; lajes/escadas fazem sombra; folhas com mais vãos; apagar scripts/mkepe.py | todos os testes passam |
| 74 | game | patch-12.zip: drops com quantidade (juntam no chão, pilha mostra 2 cópias), morte solta o inventário e abre tela "Você morreu!", Q sobre slot no inventário | 42 testes ok |
| 75 | game | patch-13.zip: menus em português; auditoria da base em PENDENCIAS.md | 42 testes ok |
| 76 | game | patch-14.zip: partículas ao quebrar bloco, respingo (gotas + som) ao cair na água | 42 testes ok; visual: VIS |
| 77 | game | patch-15.zip: andar/correr realistas (joelho, cotovelo, torção ombro×quadril, peso de um lado p/ outro, pés no chão) | testes: só rust_only (mkepe.py, antiga); visual: VIS |
| 78 | game | patch-16.zip: parado respirando (peito, ombros, cabeça), peso de uma perna p/ outra, mão sobe/desce em 1ª pessoa | testes: só rust_only (antiga); visual: VIS |
| 79 | game | patch-17.zip: inclina para os lados (andar de lado/virar), passo lateral aberto, braço equilibra, mão inclina | testes: só rust_only (antiga); visual: VIS |
| 80 | game | patch-18.zip: pulo (braços sobem, um joelho mais que o outro) e queda (braços girando, pernas pedalando, cabeça olha p/ baixo) | testes: só rust_only (antiga); visual: VIS |
| 81 | game | patch-19.zip: aterrissagem com peso (agacha conforme a altura, tronco dobra, braços equilibram, mão em 1ª pessoa afunda) | testes: só rust_only (antiga); visual: VIS |
| 82 | game | patch-20.zip: voo (paira flutuando com pernas soltas; em velocidade deita, braços para trás, inclina ao virar/subir/descer) | testes: só rust_only (antiga); visual: VIS |
| 83 | game/tests | patch-21.zip: nado (crawl com batida de pernas ao avançar, boiando em pé quando parado) + teste animacoes_estados | testes: só rust_only (antiga); visual: VIS |
| 84 | game | patch-69.zip: passos sincronizados ao pé, marcha/corrida mais naturais (sem mexer no rig) | testes: só rust_only (antiga); visual/som: VIS |
| 85 | game/world | patch-70.zip: neve/água/ovo no criativo; galinha sem spawn natural (não salva, não sincroniza) | testes: só rust_only (antiga); visual: VIS |
| 86 | game | patch-71.zip: hotbar minimalista | testes: só rust_only (antiga); visual: VIS |
| 87 | game | patch-72.zip: golpe/morte da galinha, animações e cacarejo | testes: só rust_only (antiga); visual/som: VIS |
| 88 | game | patch-74.zip: corrige frestas e pernas da galinha | testes: só rust_only (antiga); visual: VIS |
| 89 | game | patch-75.zip: galinha 16x, voos curtos, pulo/buracos, animações | testes: galinha ok; visual: VIS |
| 90 | game | patch-76.zip: sons reais da galinha (CC0) | testes: galinha ok; som: VIS |
| 91 | platform | patch-77.zip: mouse preso/oculto no Windows | compila p/ Windows; testes: só rust_only (antiga); mouse: VIS |
| 92 | game | patch-78.zip: penas ao bater e matar galinhas | compila; testes: só rust_only (antiga); penas: VIS |
| 93 | game | patch-79.zip: galinhas nadam (boiam, remam, saem pela margem) | compila; teste novo passa; só rust_only (antiga); visual: VIS |
| 94 | game | patch-80.zip: penas com formato (lâmina e haste), balançam ao cair | compila; só rust_only (antiga); visual: VIS |
| 95 | game | patch-81.zip: colocar corpo de ave no chão (clique direito); mão vazia libera p/ pegar | compila; só rust_only (antiga); VIS |
| 96 | game | patch-82.zip: partícula de pena usa o sprite do item | compila; VIS |
| 97 | game | patch-83.zip: redesign do inventário (survival e criativo) | 43 passam; só rust_only (antiga); VIS |
| 98 | game | patch-84.zip: itens na mão corrigidos; capim dropa sementes | 44 passam; só rust_only (antiga); VIS |
| 99 | game | patch-85.zip: nomes em português | 44 passam; só rust_only (antiga); VIS |
| 100 | game | patch-86.zip: inventários no estilo da hotbar | 44 passam; só rust_only (antiga); VIS |
| 101 | game/world/gfx | patch-87.zip: bancada de trabalho com grade 3x3 | só rust_only (antiga); VIS |
| 102 | game/world/gfx | patch-88.zip: fornalha completa | 46 passam; só rust_only (antiga); VIS |
| 103 | game/gfx/world | patch-89.zip: tela de carregamento, descarte de faces por direção (estilo Sodium), mesher sem HashMap | 47 passam + multi; só rust_only (antiga); VIS |
| 104 | game | patch-90.zip: capim dropa só semente de trigo ou de beterraba | 47 passam + multi; só rust_only (antiga) |
| 105 | game/core | patch-92.zip: volume de efeitos separado, som de nado; baixa das pendências já feitas | 48 passam + multi; só rust_only (antiga); VIS |
| 106 | game/world | patch-93.zip: árvores variadas com galhos, golpe de espada (rastro, faíscas, crítico), 64 mobs 22→14 ms/quadro | 48 passam + multi; só rust_only (antiga); VIS |
| 107 | game/core | patch-94.zip: escala da GUI, arrastar para distribuir no inventário | 49 passam + multi; só rust_only (antiga); VIS |
| 108 | game/world | patch-95.zip: boi (4 cortes) e porco (3 cortes), assam na fornalha, ovos geradores | 50 passam + multi; só rust_only (antiga); VIS |
| 109 | game/tests | patch-96.zip: animais salvos no mundo; removido scripts/mkepe.py | 69 passam; VIS |
| 110 | game | patch-97.zip: animais nascem na grama; soft.rs 854x480 não reproduz mais (baixa) | 70 passam; VIS |
| 111 | world/game/gfx | patch-98.zip: folhas por madeira (textura, nome, save Anvil) | 71 passam; VIS |
| 112 | game | patch-99.zip: 2ª camada da skin; semente por mundo e autosave conferidos (baixa) | 71 passam; VIS |
| 113 | game | patch-100.zip: luz de lajes/escadas (face cheia bloqueia; borda usa luz do vizinho) | 72 passam; VIS |
| 114 | game/gfx | patch-101.zip: desempenho: malha ~30% mais rápida, soft sem roundf (imagem idêntica) | 72 passam |
| 115 | game | patch-102.zip: aba própria "Ovos de spawn" no criativo | 73 passam; VIS |
| 116 | game/gfx | patch-132.zip: sombras 16x do sol (GL); rust_only corrigido | passam; VIS |
| 117 | game | patch-133.zip: casas usam uma madeira só; botão direito numa pessoa faz ela falar (inclui a lua destruída); animais deitam e dormem à noite | passam; VIS |
| 118 | game | patch-134.zip: botões de categoria do criativo com relevo de botão; emotes Acenar e Comemorar (B, teclas 6 e 7) | passam; VIS |
| 119 | game | patch-135.zip: corações e coxinhas novos; boneco 3D com a sua skin no inventário; ovos de spawn viram o bicho em 3D; areia e cascalho caem | passam; VIS |
| 120 | game | patch-136.zip: ovelha e porquinho-da-índia (ovo, nascimento natural, andar, pastar, dormir); sem som nem item próprios; ícones dos bichos virados de frente | passam; VIS |
| 121 | game | patch-137.zip: build.sh aceita 32 ou 64 (sozinho ou com o sistema, também no menu: 1 64) | passam; VIS |
| 122 | world/tests | patch-146.zip: água corrente seca sem origem e é salva; removido scripts/mkepe.py | 94 passam; só oclusão (antiga); VIS |
| 123 | game | patch-147.zip: tela de controles no menu | 94 passam; só oclusão (antiga); VIS |
| 124 | game/tests | patch-148.zip: pessoas nascem sozinhas (até 3 por perto); teste de oclusão espera a malha; removido scripts/mkepe.py | todos passam; VIS |
| 125 | world/game/gfx | patch-149.zip: tijolos de pedregulho (4 pedregulhos na grade 2x2; salva no Anvil) | todos passam; VIS |
| 126 | game/tests | patch-151.zip: conversa RPG com as pessoas (caixa, nomes, perguntas, lore da lua/Cacos/Lanterneiros) | 95 passam; só rust_only (scripts/mkepe.py); VIS |
| 127 | world/game/tests | patch-152.zip: ovelha e porquinho deixam carne (crua/assada); apagado scripts/mkepe.py | todos passam; VIS |
| 128 | game | patch-153.zip: conversa no estilo da hotbar; lua quadrada nas falas | todos passam; VIS |
| 129 | game | patch-154.zip: reprodução dos animais; pendências novas | aplicado |
| 130 | game | patch-155.zip: transição de cor entre biomas mais larga; apagar scripts/mkepe.py | 105 passam; VIS |
| 131 | world/game/tests | patch-156.zip: graveto e receitas 3x3 das ferramentas | todos passam; VIS |
| 132 | game | patch-157.zip: XP ao matar animais (barra e nível, salva); lajes e escadas 3x3; apagar scripts/mkepe.py | todos passam; VIS |
| 133 | game | patch-158.zip: XP da fornalha; pessoas contam os bichos por perto e se é noite | todos passam; VIS |
| 134 | game/tests | patch-161.zip: quebrar o pé derruba a árvore inteira; apagar scripts/mkepe.py | 106 passam; VIS |
| 135 | world | patch-162.zip: relevo mais detalhado, encostas de pedra, arbustos, pedras soltas, floresta mista | 113 passam; VIS |
| 136 | game/tests | patch-163.zip: cortar no meio derruba dali para cima; dominó | 113 passam; VIS |
| 137 | game | patch-164.zip: NPCs mais leves (caminho e buscas) e virada suave | 113 passam; VIS |
| 138 | game/tests | patch-165.zip: rachadura nos texels, na forma do bloco | 114 passam; VIS |
| 139 | game/tests | patch-166.zip: convidado vê as pessoas; tocha com graveto | 115 passam; VIS |
| 140 | game | patch-167.zip: troca de item na mão sem atraso | VIS |
| 141 | world/game/tests | patch-168.zip: receitas de tijolo e neve | 117 passam; VIS |
| 142 | world/tests | patch-170.zip: ruínas de cidade com musgo | 118 passam; VIS |
| 143 | game/world/tests | patch-171.zip: mana, cura, profissão na fala, quadrado partido | 89 passam; VIS |
| 144 | game/tests | patch-172.zip: crianças que crescem, pedido de tronco | 90 passam; VIS |
| 145 | world/gfx/game/tests | patch-173.zip: bloco de magma | 91 passam; VIS |
| 146 | game/world/tests | patch-174.zip: crianças com proporção de bebê (cabeça grande), tamanho certo no convidado | 122 passam; VIS |
| 147 | game/world/tests | patch-175.zip: torres de vigia de pedra em ruínas | 123 passam; VIS |
| 148 | game/world/tests | patch-176.zip: caminho de cascalho das torres para o leste | 124 passam; VIS |
| 149 | game/world/tests | patch-177.zip: magia de impulso (agachar + botão direito com pena, 6 de mana) | 125 passam; VIS |
| 150 | game/world/tests | patch-178.zip: gente e bichos além de 64 blocos não são desenhados | 126 passam; VIS |
| 151 | game/world/tests | patch-179.zip: servidor responde status e ping do protocolo 340 (lista de servidores) | 127 passam; VIS |
| 152 | game/world/tests | patch-180.zip: pedidos além do tronco (pedregulho, frango assado ou pena, conforme a pessoa) | 128 passam; VIS |
| 153 | game/world/tests | patch-181.zip: quadrado partido de pedra no fim do caminho do leste | 129 passam; VIS |
| 154 | game/world/tests | patch-182.zip: casas das pessoas ganham uma cadeira no canto | 130 passam; VIS |
| 155 | game/world/tests | patch-183.zip: login do protocolo 340 responde com aviso em vez de cair | 131 passam; VIS |
| 156 | game/world/tests | patch-184.zip: plantação de trigo: plantar sementes em grama/terra, cresce em 3 estágios, colher (trigo + semente), pão com 3 trigos | 132 passam; VIS |
| 157 | game/tests | patch-185.zip: escalada de até 3 blocos com botão direito, animada | 133 passam; VIS |
| 158 | game/tests | patch-186.zip: agarrar na borda ao pular e subir com novo pulo | 132 passam; VIS |
| 159 | game/tests | patch-187.zip: andar pendurado com A/D; mesa nas casas | 133 passam; VIS |
| 160 | game/tests | patch-188.zip: passar por cima de muro fino; magia de investida | 134 passam; VIS |
| 161 | game/tests | patch-189.zip: irrigação e três pedidos novos | 135 passam; VIS |
| 162 | game/tests | patch-190.zip: zumbis à noite | 136 passam; VIS |
| 163 | game/tests | patch-191.zip: gemido dos zumbis; somem na morte; testes de surgimento e investida | 138 passam; VIS |
| 164 | game/tests | patch-192.zip: zumbis atacam pessoas; guardas revidam | 139 passam; VIS |
| 165 | game/tests | patch-193.zip: zumbis na rede | 140 passam; VIS |
| 166 | game | patch-194.zip: zumbis mordem convidado; skins próprias | 140 passam; VIS |
| 167 | game/tests | patch-202.zip: lenhador estoca troncos, construtor calça estrada, cumprimento sem desviar o olhar | 150 passam; VIS |
| 168 | game/world/gfx/tests | patch-204.zip: enxada ara a terra; magia de colheita (agachar + botão direito com trigo, 5 de mana); banco nas casas | 153 passam; VIS |
| 169 | game/world/gfx/tests | patch-205.zip: baú dos mineradores (guarda, retirada com botão direito, salva) e plantação de beterraba | 156 passam; VIS |
| 170 | game/world/gfx/tests | patch-206.zip: cenoura e batata (plantar, colher, salvar); magias de luz (agachar + carvão, 3 mana) e fôlego (agachar + argila, 4 mana) | 158 passam; VIS |
| 171 | gfx/game | patch-207.zip: Vulkan igual ao GL (dia/noite, névoa e corte por névoa, mipmap, nome da GPU no F3); faltam sombras e MSAA | testes passam; GL×VK 0,00% em llvmpipe; VIS |
| 172 | core/game/tests | patch-208.zip: Opções → Mostrar FPS (contador no canto, funciona sem F3, ex.: Android) | testes passam; VIS |
| 173 | platform/client/tests/ios | patch-209.zip: backend iOS (UIKit/UIScene, render por software, toque compartilhado com Android em touch.rs) | 159 passam; check iOS e Android; sem link nem aparelho |
| 174 | ios/ci | patch-210.zip: workflow do GitHub Actions que gera o rustcraft.ipa | YAML válido; não executado |
| 175 | game | patch-212.zip: auditoria dos modelos 3D (rabo do boi, espada, pá, trigo, pena) | 161 passam; VIS |
| 176 | game | patch-213.zip: IA dos animais (fuga em bando, comida, rebanho, filhotes, barranco/água) | 165 passam; VIS |
| 177 | game | patch-214.zip: colocar segurando, pegar bloco no botão do meio, comida por espécie | 166 passam; VIS |
| 178 | game | patch-215.zip: assobio do meteoro caindo (tom desce, volume por distância) | testes passam; ouvir no jogo |
| 179 | world/game | patch-216.zip: mesa, cadeira, sofá e porta que abre | só falha rust_only (antiga); VIS |
| 180 | world/game | patch-217.zip: alçapão que abre | só falha rust_only (antiga); VIS |
| 181 | game | patch-218.zip: móveis novos nas vilas, convidado vê projétil, rust_only aceita web/rc.js | testes passam; VIS |
| 182 | game | patch-219.zip: planeta quadrado com anéis, nuvens novas | testes passam; VIS |
| 183 | game | patch-220.zip: planeta atrás da atmosfera; à noite no estilo da lua | testes passam; VIS |
| 184 | game | patch-221.zip: neblina, névoa rasteira, céu cinzento e lamento noturno | testes passam; VIS, medir FPS |
| 185 | game | patch-222.zip: ajustes de ambiente | testes passam |
| 186 | game | patch-223.zip: zumbis saem do chão | testes passam; VIS |
| 187 | world/game/gfx | patch-224.zip: baú com tela e receita, funil, cana-de-açúcar, pistão (botão direito; sem redstone) | 182 passam; VIS |
| 188 | game | patch-225.zip: chuva em riscos com vento e respingos; névoa em 2 camadas, mais fechada e cinza na chuva | 183 passam; VIS, medir FPS |
| 226 | game/gfx | patch-226.zip: limite de animais e fim do tremor ao longe; nuvens em volume; névoa por altura (GL); céu mais vivo | testes passam; VIS, medir FPS |
| 227 | game/gfx/core | patch-227.zip: Shaders 16x (GL): sombra suave, luz de sol/céu por horário, tocha quente, neblina do sol, água com reflexo | 185 passam; VIS, medir FPS |
| 228 | game/gfx/web | patch-228.zip: água com refração e reflexo do terreno/céu, raios/brilho do sol, sombra de mobs e do jogador | 185 passam; VIS, medir FPS |
| 229 | game/gfx | patch-229.zip: luz de tocha com sombra (blocos e mobs); corrige água com imagem congelada | 185 passam; VIS, medir FPS |
| 230 | game/gfx | patch-230.zip: sombra de mobs/jogador em 16x; sombra de tocha com formato do corpo; luz de tocha mais suave | 185 passam; VIS, medir FPS |
| 231 | game/gfx | patch-231.zip: chuva no shader (chão molhado, poças, respingos, raio), sombra de nuvens, sombra de tocha melhor | 185 passam; VIS, medir FPS |
| 232 | game/gfx/world | patch-232.zip: sol passa sob pontes, borda lateral suave, halo nas tochas, espuma na água; cana vira papel e açúcar | testes passam; VIS, medir FPS |
| 233 | gfx | patch-233.zip: brilho (bloom) e vinheta na passada final do Shaders 16x | testes passam; VIS, medir FPS |
| 234 | game/gfx | patch-234.zip: cáusticas no fundo da água, luar mais claro e azulado | testes passam; VIS, medir FPS |
| 235 | game/gfx | patch-235.zip: cores por horário (nascer rosado, meio-dia neutro, tarde dourada, pôr do sol, hora azul) | testes passam; VIS |
| 236 | game/ui | patch-236.zip: menus novos no estilo do HUD, fundo de galáxia animado, lua que se parte ao entrar no mundo | VIS, medir FPS |
| 237 | game/ui/som | patch-237.zip: lua 3D que explode, faíscas, fogo, onda de choque, som gravado CC0 | compila; testes NÃO rodados; VIS, medir FPS |
| 238 | game/ui/céu | patch-238.zip: menu com a lua quadrada do jogo (sky::moon_texel), partida ao meio, efeitos novos e mais leves | VIS, medir FPS |
| 239 | game/ui | patch-239.zip: menu e quebra da lua em 2D com VFX por ruído (nebulosa, raios, onda de choque, plasma, poeira, pedras, lente) | VIS, medir FPS |
| 240 | game/ui | patch-240.zip: logo do jogo no menu (assets/logo.bin), estrelas cadentes novas, explosão em pixels com rasgo no céu | VIS, medir FPS |
| 241 | world/game | patch-241.zip: fogo (luz, dano, alastra, apaga com água), Pedra Luminosa e Lanterna do Mar, fogo nas explosões e no isqueiro | VIS, medir FPS |
| 242 | build/platform/game | patch-242.zip: só exporta Pi 3B 32 bits, perfil mínimo 480p, gamepad, scripts de otimização | compila ARM; testes NÃO rodados; VIS |
| 243 | game | patch-243.zip (inclui o 242): drops escuros em caverna, martelo na 3ª pessoa, rachadura/pedaços 3x3, câmera de 3ª pessoa sem xray | 187 passam, 2 falhas antigas (anim_vanilla, menu_e_opcoes); VIS |
| 244 | game | patch-244.zip: chuva apaga fogo, fogo fere bichos e zumbis, raio incendeia, 2 testes antigos atualizados | 193 passam; VIS |
| 245 | game/ui | patch-245.zip: inventário novo (painéis, livro de receitas, organizar), criativo com busca, rolagem e lixeira | 194 passam; VIS |
| 246 | world/gfx/game | patch-246.zip: 10 flores novas em manchas por bioma; biomas cerejeiras, prado florido e lavanda; mesas em degraus com terracota e pilares de rocha | 195 passam; VIS (só aparece em chunks novos) |
| 247 | world/game | patch-247.zip (aplicar após o 246): relevo com distorção de domínio e encostas recortadas, rocha em encostas íngremes, troncos caídos, matacões, mato e flores com posição e altura variadas | 195 passam; VIS (chunks novos) |
| 248 | world/game | patch-248.zip (após o 247): vilas prontas com 10 casas, ruas, poço, hortas e postes; um morador por casa (salvo); sem limite de NPCs; moitas arredondadas; corrige overflow na chuva | 196 passam; captura soft; VIS |
| 249 | game/world | patch-249.zip (após o 248): fogo afugenta pessoas, fogo salvo volta a queimar, aldeões abrem e fecham portas (casas da vila com porta), chuva/neve por coluna | 198 passam; VIS |
| 250 | world/game | patch-250.zip (após o 249): água corrente com altura por distância da fonte, superfície suave, nado segue o nível | 199 passam; VIS |
| 251 | game/world | NPCs não batem nas casas prontas; câmera nos emotes; olhos fechados dormindo; borboletas, vagalumes e pássaros; /nick, nome sobre a cabeça e skin no multiplayer; terra arada mais baixa; vilas com 14 casas de formas variadas | testes passam; VIS |
| 252 | world/game | pato, cachorro e gato com macho e fêmea (modelos, ovos geradores, nascimento natural, reprodução macho+fêmea); carne de pato crua e assada | testes passam; VIS |
| 253 | world/game | cavalo (macho/fêmea) com sela, bote, montar/conduzir/descer e garupa no multiplayer | testes passam; VIS |
| 254 | world/ui | criar mundo: escolha de modo (sobrevivência/criativo) e tipo (normal/plano) | testes passam |
| 255 | world/game | vara de pesca, peixe cru/assado, alga marinha; peixes e algas na água | testes passam; VIS |
| 256 | game | malha dos animais dividida entre os núcleos (mesma imagem) | 2 núcleos: 150 bichos 28,7→14,0 ms; 40 bichos 6,1→4,1 ms |
| 257 | game | Eco usa o modelo do jogador, com olhos brancos 2x2 que brilham no escuro | testes passam; VIS |
| 258 | game | história "O Último Sino": 10 capítulos com objetivo na tela, lore, vigília final e lua inteira; Eco só aparece à vista; /historia | testes passam; VIS |
| 259 | game | domar cão e gato (segue/senta), tirar a sela (agachado + botão direito), colher alga, presentes por capítulo | testes passam |
| 260 | game/world | todo animal deixa corpo (espada destrincha na carne própria), corpos e itens em 3D, carne de cavalo, ferramentas encantadas na lanterna (25 XP), aldeões/zumbis montados em paralelo | testes passam; VIS do inventário |
| 261 | game | Eco: sino ao aparecer e sincronizado no multiplayer; vozes de cão, gato, pato, cavalo, ovelha e porquinho; teste da garupa pelas mensagens de rede | testes passam; falta ouvir e testar em 2 PCs |
| 262 | game | animação de morte dos zumbis (tomba de costas, quica, afunda), também no convidado | testes do rc-game passam (48); falta conferir na tela |
| 263 | game | animação de posicionar/quebrar usa a mesma textura por face da malha (baú, fornalha, bancada, troncos) | testes do rc-game passam; falta conferir na tela |
| 264 | game/world | baú menor que um bloco (14×14×14) e tampa que abre e fecha na dobradiça | testes rc-game e rc-world passam; falta conferir na tela |
| 265 | game | ovelha, porquinho-da-índia, cão, gato e cavalo: modelos com mais detalhe (olhos com brilho, manchas, crina, bigodes) e animações novas (joelhos, galope, sentar, farejar, lamber, pastar, orelhas, rabos, pulinhos) | testes passam; poses conferidas em render offline, falta ver em movimento no jogo |
| 266 | game | borboletas (asas recortadas, pouso em flores, pares, 7 cores) e pássaros (bando em V, asa em 3 partes, planar, 5 espécies); itens 3D na mão com pose própria na 1ª e 3ª pessoa | testes passam; poses conferidas em render offline, falta ver no jogo |
| 267 | game | um modelo 3D próprio por carne (7 cortes, frango, pato, carneiro, porquinho, cavalo, peixe, podre), cru e assado; vale na mão, no chão e no inventário | testes passam; render offline, falta ver no jogo |
| 268 | game | gato/cão: cílios iguais dos dois lados (faces finas agora são desenhadas) e rabo preso ao corpo; montarias: câmera sem balanço, sem atraso e sem tremor na água; WASD relativo à câmera (A/D viram), passada mais lenta, bicho montado não é empurrado | testes passam; falta testar a sensação no jogo |
| 269 | game/world | pedra, minérios, tijolo, fornalha etc. só dropam com picareta do nível certo (neve pede pá) e demoram mais sem ela; picareta/machado valem em mais blocos; armadura reduz dano (fórmula 1.12.2) e aparece no HUD | testes passam; falta conferir no jogo |
| 270 | game/world | durabilidade de ferramentas, martelos e armaduras (valores 1.12.2, barra de desgaste, salva no inventário/baú/chão); couro (boi e cavalo) e armadura de couro | testes passam; falta conferir no jogo |
| 271 | game | vara: linha sai da ponta e boia voa em arco; sons gerados por código trocados por gravações (assets/sounds/extra; pato mudo); apagar assets/generated/sounds |
| 272 | game | peixes e algas com a luz do mundo; cavalo: galope (Ctrl), pulo (Espaço), mira maior, rédeas; bote: curva suave e recolher (agachado + botão direito) |
| 273 | game | bote sem água dentro, remos entram na água; cavalo inclina na curva, galope mais solto e amortece o pulo; cavaleiro com pose própria (rédeas, pernas abertas, acompanha a passada) |
| 274 | game | bote: quem conduz rema (tronco, braços e pernas no ritmo dos remos), remos com cabo até as mãos; carona só senta |
| 275 | game | F5: transição suave da câmera (afasta, gira em volta do jogador e volta) |
| 276 | game | inventário, bancada, fornalha, baú e criativo no estilo da hotbar (sem painel com bordas); R organiza; a mão se reabastece da mochila |
| 277 | game | criativo: abas em coluna à esquerda, grade 9x6, barra rápida e lixeira na mesma linha; sobrevivência: receitas à esquerda, Organizar sob a fabricação |
| 278 | game | colisão: jogador não atravessa bicho grande, bichos se separam conforme a sobreposição; IA: desviam de quem está à frente, miúdos saem do caminho |
| 279 | game | IA dos bichos (`brain.rs`): temperamento por animal, fome/pasto, descanso, bando que se imita, cumprimentos, brincadeiras, curiosidade, medo e confiança, fuga de zumbi (cão encara), dormir juntos, galo no amanhecer | compila; testes passam (VIS) |
| 280 | game | zumbis: tipos (comum, corredor, brutamontes), disparam ao farejar, cortam caminho e cercam, bote, escalam atrás de quem sobe, horda enfurece, empurrão na mordida, não se amontoam, teto de 12 | compila; testes passam (VIS) |
| 281 | game/gfx | zumbis arrombam porta e folhagem, cortam caminho, desempacam, busca de rota maior, só cercam por onde dá; textura própria das portas (janela, almofadas, dobradiças, puxador) | compila; testes passam (VIS) |
| 282 | game | história discreta: sem caixa de objetivo; título breve e legendas; diário (J ou /historia); dica após 5 min parado; poeira à noite, sino distante, pensamentos; moradores comentam o capítulo | compila; testes passam (VIS) |
| 283 | game | imersão sonora: pássaros (coro ao amanhecer), grilos, coruja, pingos de caverna, silêncio com zumbi perto; coração e bordas escurecidas com pouca vida | compila; testes passam (VIS) |
| 284 | game/gfx/world | macho e fêmea em boi, porco, ovelha e porquinho; corrige trava do render por software (linhas ímpares >= 256, ex.: 900x500); isqueiro e vara gastam; fornalha salva desgaste; LB/RB rola listas | 229 passam; VIS |
| 285 | game/world | cão e gato com dono por apelido (salvo) e convidado domestica; pato com pose de nado e mergulho; autosave não apaga mais o nível da água | 231 passam; VIS |
| 286 | game/assets | músicas antigas trocadas pelas 5 novas (lista única); skill musica-de-blocos em docs/skills | 232 passam; apagar assets/music/{menu,game,cave}; ouvir no jogo (VIS) |
| 287 | world/game | patch-287.zip (após o 286): vilas ganham igreja com torre do sino, ferraria com chaminé e fornalha e celeiro com portão largo; morador com o ofício da construção (guarda, minerador, lavrador) | 135 passam; 2 falhas já existiam (mesh_greedy, occlusion); VIS (chunks novos) |
| 288 | world | patch-288.zip (após o 287): marcos por bioma (espigões de neve, troncos secos e agulhas de terracota no deserto, agulhas de rocha na savana); cache de bioma na geração; exemplo genbench | 135 passam (2 falhas antigas); 576 chunks 778→708 ms; VIS (chunks novos) |
| 289 | tests | patch-289.zip (após o 288): mesh_greedy deixa de contar a água (tem malha própria); falha da ocultação investigada e anotada em PENDENCIAS | 1 falha antiga (occlusion) |
| 290 | game | NPCs desviam de quinas e miram no vão livre da porta aberta; simulação (4 vilas, 320 viagens): raspões 5014→3990, ticks parados 711→475 | 1 falha antiga (occlusion); VIS |
| 291 | game | NPCs não escolhem lote encostado em construção nem completam o molde sobre casa de outro formato (+ teste) | 212 passam; 1 falha antiga (occlusion); VIS |
| 292 | world/game/tests | patch-292.zip (após o 291): colisão da terra arada na altura do visual; alga colhida rebrota em 10 min; teste convidado_recebe_blocos corrigido (queda matava o convidado) | falha antiga (occlusion); VIS |
| 294 | gfx/game/world | patch-294.zip: desempenho sem mudar a imagem: luz da malha copia os blocos por linha e usa tabela por id (32% mais rápida por chunk); soft transforma só os vértices desenhados e não copia triângulos (ganho pequeno) | 137 passam; falha antiga (occlusion); GL/GPU não medido |
| 295 | gfx/game/core | patch-295.zip (após o 294): opção "Shaders 16x: Leve" (sem sombra do sol e sem reflexo do terreno na água; no Mesa por software ~40% menos tempo por quadro); limite de sombra no mapa de alturas (mesma imagem) | 138 passam; falha antiga (occlusion); FPS em GPU real não medido (VIS) |
| 299 | gfx/game | patch-299.zip (após o 295, reúne 296-298): desempenho sem mudar a imagem: estado GL só quando o pipeline muda; malha das nuvens reaproveitada na GPU; céu desenhado depois do terreno | 206 passam; falha antiga (occlusion); GPU real: VIS |
| 300 | world/gfx/game | patch-300.zip (após o 299): madeiras cerejeira, mangue e carvalho pálido (com árvores), 10 pedras novas, 13 lajes e 13 escadas; bolsões de pedra no subsolo | 1 falha antiga (occlusion); VIS |
| 301 | game/gfx | patch-301.zip: chuva e neve juntas em faixa de transição (som, pingos, chão molhado e neve no chão graduais); partículas com 4 vértices (antes 24); poça no shader só calcula anel onde há poça | testes: só falha antiga (occlusion); GPU real: VIS |
| 302 | game | patch-302.zip (após o 301): animação 3D de quebrar/colocar também em lajes, escadas, móveis, baú, plantas, tochas, vidro e folhas; magma, terra arada, galhos e lavouras maduras no criativo | 1 falha antiga (occlusion) |
| 303 | world/game | patch-303.zip (após o 302): 7 biomas (taiga gigante, bétulas altas, floresta florida, jardim pálido, manguezal, oásis, terras áridas) e 6 árvores novas (pinheiro gigante, bétula alta, palmeira, árvore seca, mangue, salgueiro) | 1 falha antiga (occlusion) |
| 304 | world/game | patch-304.zip (após o 303): biomas maiores, Campos de Trigo (trigais com trilhas), plantações/capim/flores se dobram quando o jogador ou zumbi passa | 1 falha antiga (occlusion) |
| 305 | tudo | patch-305.zip: reúne 302, 303 e 304 num só (aplicar direto após o 301) | 1 falha antiga (occlusion) |
| 306 | game | patch-306.zip (após o 305): nuvens refeitas (cúmulos em 8 fatias de ruído com base cinzenta e topo claro, cirros no alto) | 1 falha antiga (occlusion) |
| 307 | game/world | patch-307.zip (após o 306): bloco Telão adaptável (até 16x9) e tela gráfica de escolha de vídeo | 1 falha antiga (occlusion) |
| 308 | game | patch-308.zip (após o 307): telão sem trancos no convidado (TCP sem atraso) e menu não congela o multiplayer | 1 falha antiga (occlusion) |
| 309 | game/platform | patch-309.zip (após o 308): launcher inicial (Início, Skins, nick, Atualizar, JOGAR) e moldura da janela no estilo do exemplo | 1 falha antiga (occlusion) |
| 310 | game | patch-310.zip (após o 309): adicionar/remover skin no launcher e carregamento de 2 s ao JOGAR | 1 falha antiga (occlusion) |
| 311 | game/platform | patch-311.zip (após o 310): gerenciador de arquivos embutido (skins e Telão) e seleção de texto (Shift+setas, Ctrl+A/C/X/V, Ctrl+Del) em todos os campos | 1 falha antiga (occlusion) |
| 312 | game | patch-312.zip (após o 311): telão rente aos blocos (eles formam a tela), dobras de cotovelo/joelho em meia-esquadria e skins de braço fino | 1 falha antiga (occlusion) |
| 313 | game | patch-313.zip (após o 312): vídeo do telão sem tarja embutida (quadro na proporção do próprio vídeo) | 1 falha antiga (occlusion) |
| 314 | game/world | patch-314.zip (após o 313): menu do Telão = só o seletor de arquivos; item Controle Remoto (Telão + ferro) com play/pausa, ±10 s e barra de tempo na tela | 1 falha antiga (occlusion) |
| 315 | game/world/gfx | patch-315.zip (após o 314): trigo alto (2 blocos) nos Campos de Trigo, sem terra arada; vizinhos balançam junto | 1 falha antiga (occlusion) |
| 316 | game | patch-316.zip (após o 315): trigo curvo em gomos com efeito de mola, farfalhar e palha voando ao atravessar | 1 falha antiga (occlusion) |
| 317 | game/audio | patch-317.zip (após o 316): telão sem triângulos pretos, não desenha/decodifica longe (/tv distancia), pause/avanço sincronizado | 1 falha antiga (occlusion) |
| 318 | game | patch-318.zip (após o 317): Controle Remoto 3D segurado apontando para a tela, com animação de apertar (tranco, botão, ondas) | 1 falha antiga (occlusion) |
| 319 | game/gfx/platform/core | patch-319.zip (após o 318): desempenho (sem glFinish por quadro no Linux, fila de 2 quadros; oclusão só quando muda; threads de chunk com nice 5; mesher um pouco mais rápido) e acabamento do shader (menos vinheta, sem faixas no céu) | 1 falha antiga (occlusion) |
| 320 | game | patch-320.zip (após o 319): céu montado numa thread própria (menos CPU por quadro) | 1 falha antiga (occlusion) |
| 321 | game/tools/build.sh | patch-321.zip (após o 320): Abrir para LAN serve a versão web (porta 8080) a quem não tem o jogo; build.sh põe o wasm (simd128) em assets/web | 1 falha antiga (occlusion) |
| 322 | game | patch-322.zip (após o 321): vida do ambiente remontada a 60 Hz em vez de todo quadro | 1 falha antiga (occlusion) |
| 323 | game/world | patch-323.zip (após o 322): baú duplo de 54 slots, tampas juntas, sem baú triplo | aplicado |
| 324 | game/world | patch-324.zip (após o 323): faces de folha enterradas não são malhadas (CullLeaves/MoreCulling), FPS máx. 60 no menu/título (Dynamic FPS), geração da cana sem recalcular ruído à toa | 1 falha antiga (occlusion) |
| 325 | game/tests | patch-325.zip (após o 324): árvore de Melhorias (pausa ou /melhorias), 14 objetivos com XP, sofá como cama e ponto de renascimento | 1 falha antiga (occlusion) |
| 326 | game | patch-326.zip (após o 325): golpes de espada de corpo inteiro em 3ª pessoa (corte, revés, salto), guarda e rastro na lâmina; sai o arco antigo da tela | 1 falha antiga (occlusion) |
| 327 | game | patch-327.zip (após o 326): vara de pesca com cortiça e molinete, ícone novo, animações de arremesso, ondas, peixe rondando, fisgada e recolhida em arco | testes de pesca e itens 3D passaram |
| 328 | game | patch-328.zip (após o 327): tela Progresso (pausa ou /progresso) com nível, XP, barra e os 14 objetivos marcados | ver testes |
| 329 | game | patch-329.zip (após o 328): capítulos da história não dão mais itens; continuam dando XP | ver testes |
| 330 | game/platform | patch-330.zip (após o 329): tela dividida com dois clientes (2º processo entra pela LAN), um controle por jogador | testes passaram; 2 clientes conectados em Xvfb |
| 331 | gfx | patch-331.zip (após o 330): shaders em GPU integrada no Windows: normal calculada antes do discard e protegida contra NaN (pontos brancos em folhas e capim) | GLSL validado; falta rodar ./teste.sh |
| 332 | game | patch-332.zip (após o 331): criativo reorganizado (8 abas + busca, uma linha por material/espécie), ferramentas encantadas no catálogo, galhos com nome da espécie | testes ok, menos occlusion_nao_muda_a_imagem; falta conferir a tela no jogo |
| 333 | game | patch-333.zip (após o 332): crash ao abrir baú duplo (título da tela 5 fora da lista); título não cobre mais os slots; textura única nas duas metades, fechado e abrindo | teste do baú duplo ok; falta ver a textura no jogo |
| 334 | game/platform/client | patch-334.zip (após o 333): launcher em janela própria no Windows/Linux (jogo em outro processo), animações, aba Novidades (NOTAS.md), título da moldura na fonte do jogo | testado no Linux/Xvfb; Windows só checagem de tipos |
| 338 | game/build/docs | patch-338.zip (após o 334; substitui 335 a 337): modloader (pastas/zip), aba Mods com foto e efeito, braços CEM com dedos, multiplayer, documentação | `teste.sh` no container; jogo, LAN, web e celular não conferidos (VIS) |
| 339 | água | mergulho que segue o olhar, braçada nova, algas em fita e capim marinho, fundo do mar com colinas, montes e fossas | aplicado |
| 340 | água | algas refeitas com folhas pontudas, recifes de coral, peixes morrem na porrada e dão peixe cru | aplicado |
| 341 | água/pesca | algas quebram na altura acertada, ondas e coroa quadradas, linha presa na ponta da vara | aplicado |
| 342 | água | algas em pixel no estilo dos blocos; corpo reposicionado na câmera em 1ª pessoa ao nadar | aplicado |
| 343 | emotes | câmera em 1ª pessoa ao rastejar: corpo reposicionado | aplicado |
| 344 | celular | seta ↑ tira do bolso; selfie (6 poses, dedos do mod), traseira, zoom, filtros, grade, luz; fotos em fotos/*.png | aplicado |
| 345 | ruas | asfalto, faixa, tijolos de calçada, poste, luminária, banco de praça (sentar) e 16 concretos; aba Blocos | testes ok (só occlusion, que já falhava) |
| 346 | blocos | vidro e painéis (incolor + 16 cores), lâmpada que liga/desliga, 16 lãs e 16 terracotas | só occlusion falha (já falhava) |
| 347 | comandos | /summon /tp /kick /ban /pardon /list, Tab autocompleta e alterna, Tab segurado lista jogadores, Diário no Esc; /historia /melhorias /progresso /dividir saíram do chat | só occlusion falha (já falhava) |
| 348 | ruas | banco se junta em fileira (braços só nas pontas), poste de cidade com duas lanternas | só occlusion falha |
| 349 | inventário | visual 1.12.2: janela cinza em relevo, slots fundos, abas em cima e embaixo, grade 9x5 com rolagem | só occlusion falha |
| 350 | construção | World Edit (//pos1 //pos2 //set //replace //walls //copy //paste //stack //undo) e botões Forma/Tamanho no Esc (fileira, parede, chão, quadrado) | só occlusion falha |
| 351 | plantio | 5 mudas (crescem sozinhas ou com adubo), item Adubo (1 osso = 3), folhas soltam muda de carvalho | só occlusion falha (já falhava) |
| 352 | visual | inventário no estilo da hotbar, ícones de blocos com forma própria (ordem, vidro/painel, transparência), galhos da árvore seca retos | compila e testes passam (VIS) |
| 353 | receitas | sobrevivência: asfalto, faixas, calçada, concreto, poste, luminária, banco, painéis, lâmpada, cores; areia→vidro, tijolo→terracota | compila; ver teste |
| 354 | receitas | luzes coloridas, mesa de centro, banqueta, geladeira, estante | só occlusion falha (já falhava) |
| 355 | móveis | vaso com planta, abajur (ilumina), TV, cômoda, quadro, tapetes 16 cores; corrige drop de geladeira/estante viradas | só occlusion falha (já falhava) |
| 356 | móveis | fogão, pia, mesa com computador, lareira (ilumina) | só occlusion falha (já falhava) |
| 357 | móveis | vaso sanitário, banheira, relógio de pé, guarda-roupa; textura por face (fogão, TV, cômoda, PC, lareira) | só occlusion falha (já falhava) |
| 358 | móveis | lareira, relógio de pé e pia redesenhados | só occlusion falha (já falhava) |
