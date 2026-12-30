# SKILL — Rustcraft (leia SÓ este arquivo; outros docs só se a tarefa pedir)

## 1. Tokens (ordem fixa, barata → cara)
`./scripts/ctx.sh <regex>` (arquivo:linha) → `./scripts/mapa.sh <crate|arq>` (API) → `sed -n 'A,Bp' arq`. Nunca `cat` de arquivo; > 150 linhas só por intervalo.
1. Não releia o que acabou de escrever nem o já visto; não imprima diff (`git diff --stat | tail -5`).
2. Edições em lote (1 `sed -i`/script python com asserts); arquivo novo = 1 `cat > f <<'E'`. Nunca reescreva arquivo grande p/ 3 linhas.
3. Saída filtrada: `./teste.sh` (2–3 linhas), `./build.sh`, `cargo … 2>&1 | grep -E "^error|-->|Finished" | head`.
4. Faltou arquivo? Peça, não invente. Backup antes: `tar --exclude=target -czf ../bk.tgz .`
5. 1 patch por vez, 2–4 itens; zip só do que mudou (sem `target/`, sem `Cargo.lock` local); teste antes de zipar.
6. Imagem só se for o ponto (1/patch, ≤ 480 px); paridade = `./scripts/glcheck.sh`, não olhar.
7. Resposta final ~8 linhas: **Mudou / Testado / Conferir (VIS) / AINDA FALTA / Zip**. Nunca "funciona no app": "compila e passa nos testes"; (VIS) = só o dono vê.
8. `PENDENCIAS.md` = fila; `patches/INDEX.md` = histórico; 1 linha por patch, edite a linha.
9. Meça antes de otimizar: `cargo run --release -p rc-game --example bench [W H]`. Pesquisa/instalação: 1 comando, `| tail -2`.

## 2. Regras
100% Rust (`docs/RUST_ONLY.md`) · clean-room · dependências só descem (`game→…→core`) · SO/GPU só atrás de `Platform`/`Backend` · código curto, dados > código · pendência = `TODO(patch)`.
Atualização automática e releases: `docs/UPDATE.md` (não quebrar os nomes dos pacotes).

## 3. Gráficos
GL (`gl.rs`, padrão Linux/Windows) e Soft (`soft.rs`, portátil e referência) andam juntos; Vulkan (`vulkan.rs`+`spirv.rs`) é opt-in. Configuração = `rc_core::settings::get()` (arquivo `options.txt`, menu ESC→Options em `game/src/menu.rs`; nova opção = campo em `Settings` + `step`/`label`). `RC_GFX|VSYNC|SCALE|FPS|THREADS|VIEW|FULLSCREEN` só sobrescrevem a sessão. NUNCA leia `env::var` direto no código. Feature visual nasce em `DrawList`/`Pipeline` e vai nos backends. Mudou `Pipeline`/`Vertex`? Atualize soft, gl (`VERTEX_LAYOUT`,`sources`), vulkan/`spirv.rs` e testes `gfx_gl_layout`/`gfx_spirv_wellformed`. Paridade: `./scripts/glcheck.sh` (< 2%).

## 4. Patch
`patch-NN.zip` (NN = último do INDEX + 1), caminhos relativos à raiz. `./patch.sh` descompacta, testa, registra e commita. Ajuste os testes da área (`crates/tests/tests/all.rs`, 1 fn por área) e `INDEX.md`.

## 5. Onde mexer
| Assunto | Arquivo |
|---|---|
| raster soft / GL / Vulkan | `gfx/src/soft.rs`+`pool.rs` / `gl.rs` / `vulkan.rs`+`spirv.rs` |
| janela, input, contexto GL/VK | `platform/src/` (`glx.rs`, `win32.rs`, `vkx.rs`) |
| escolha de backend | `rc_gfx::create` |
| texturas (pixel-art por código; nova textura = `NAMES`+fn+`base`; rode `cargo run -p rc-texgen`) | `gfx/src/atlas.rs` |
| blocos (id = constante + linha em `vanilla()`; cor do HUD em `hud::PAL`) | `world/src/block.rs` |
| malha (greedy; textura por face p/ grama/tronco) | `game/src/mesh.rs`, `mesher.rs` |
| mundo, geração (`biome`,`height`,`column`,`tree`,`ore`,`cave`), streaming, raycast | `world/src/world.rs` |
| loop, ticks, câmera, culling | `game/src/lib.rs` |
| jogador, física, hotbar | `game/src/player.rs` |
| save do mundo | `world/src/save.rs` (+`nbt.rs`, `flate.rs`), `Game::open_save`/`save` |
| empacotador `.epe` | `tools/mkepe` |
| mods / mobs / som | `modapi` / `entity` / `audio` |
| música nova | skill `docs/skills/musica-de-blocos/SKILL.md` (ler antes); saída OGG em `assets/music/` |

## 6. Fatos
- 20 TPS fixo, render livre, câmera interpolada. Constantes vanilla 1.12.2 (andar 4.317, correr 5.612, pulo 1.25, degrau 0.6).
- Terreno infinito: `gen_chunk(seed,pos)` é puro (sem vizinhos); `tick` gera 2 chunks/tick no raio `vr` e descarrega além de `vr+2`, exceto chunks editados.
- Save (`world/src/save.rs`): formato Anvil 1.12.2 (DataVersion 1343) em pasta; grava chunks novos/editados + jogador; ids internos↔vanilla na tabela `VANILLA`. Só o cliente liga (`Game::open_save`); testes e exemplos não gravam. A tabela `VANILLA` segue a ordem de registro: novos blocos entram no fim e ganham seu id vanilla lá.
- `Vertex{pos,uv,rgba,tile}` 24 B: `tile`≠0 = atlas (`atlas::tile(nome,nível)`), uv 1/16 texel (256 = 1 bloco). `rgba`=0xRRGGBBAA. Atlas pré-sombreado em 4 níveis.
- Pipelines: Opaque/Cutout/Hand = z-test+write+cull trás (CCW=frente); Translucent = sem z-write, sem textura; Ui = pixels (y p/ baixo). Matrizes em linhas; GL sobe com `gl::colmajor`. Vulkan: y invertido, z 0..1.
- Inventário (`game/src/inv.rs`): E abre; `Hotbar.inv` é a verdade, `Hotbar.slots` só espelho (`sync()`); receitas = tabela `RECIPES`.
- Teclas: E inventário, WASD, Espaço, Shift, Ctrl corre, F voa, F3 debug, F5 3ª pessoa, F11 tela cheia, 1–9/scroll hotbar, ESC solta o mouse.
- Cargo.lock v4 não abre em cargo < 1.78: troque p/ `version = 3` só local.
