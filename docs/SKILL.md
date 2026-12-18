# SKILL — Rustcraft (leia SÓ este arquivo; abra outros docs apenas se a tarefa pedir)

## 1. Economia de tokens (regras do dono do projeto)
1. Não leia arquivos inteiros: `./mapa.sh` (linhas por arquivo) → `./mapa.sh <crate|arquivo>` (API pública, arquivo:linha) → `grep -n` → `view` só do intervalo.
2. Nunca `cargo` cru nem `cat` de log: `./teste.sh` (2–3 linhas) e `./build.sh`; qualquer outra saída com `| tail -5`.
3. Antes de mexer: grep + backup (`tar --exclude=target -czf ../bk.tgz .`). Faltou arquivo/pasta? Peça, não invente.
4. Um patch por vez, 2–4 itens relacionados; espere aprovação. Zip só com o que mudou; testar antes de zipar.
5. Resposta final ~8 linhas: **Mudou / Testado / Conferir no app (VIS) / AINDA FALTA / Zip**. Nunca "funciona no app": diga "compila e passa nos testes" e marque (VIS) o que só ele vê.
6. `PENDENCIAS.md` = fila (fonte da verdade); `patches/INDEX.md` = histórico. Atualize os dois a cada patch.
7. Meça antes de otimizar: `cargo run --release -p rc-game --example bench [W H]` (FPS + hash; `RC_THREADS=1` p/ comparar). Imagem não pode mudar sem motivo.

## 2. Regras de ouro
100% Rust (`docs/RUST_ONLY.md`) · clean-room (zero código/asset da Mojang) · dependências só descem (`game→…→core`) · SO/GPU só atrás de `Platform`/`Backend` · código curto e comentado, dados > código · pendência = `TODO(patch)`.

## 3. Patch
Nome `patch-NN.zip` (NN = último do INDEX + 1), só arquivos novos/alterados, caminhos relativos à raiz. `./patch.sh patch-NN.zip` descompacta, testa, registra e commita. Todo patch ajusta testes da área (1 função por área, casos em tabela: `crates/tests/tests/all.rs`) e `INDEX.md`. Nenhum patch quebra `./teste.sh`.

## 4. Onde mexer
| Assunto | Arquivo |
|---|---|
| render (raster, mip, threads) | `crates/gfx/src/soft.rs`, `pool.rs` |
| texturas/atlas (pixel-art 16x, gerado por código) | `crates/gfx/src/atlas.rs` (+ `tools/texgen`) |
| malha (greedy, UV, tile) | `crates/game/src/mesh.rs` |
| loop, ticks, câmera, culling | `crates/game/src/lib.rs` |
| física/jogador/quebrar/colocar | `crates/game/src/player.rs` |
| blocos/chunks/mundo/raycast | `crates/world/src/` |
| janela/input | `crates/platform/src/` |
| mods | `crates/modapi` · mobs `crates/entity` · som `crates/audio` |

## 5. Fatos que evitam reler código
- Lógica 20 TPS fixo; render livre; câmera interpolada (`Player::set_cam(alpha)`). Física em ticks, constantes vanilla 1.12.2 (andar 4.317 b/s, correr 5.612, pulo 1.25, degrau 0.6).
- `Vertex{pos,uv,rgba,tile}`: `tile`≠0 = atlas (`atlas::tile(nome, nível)`), uv em 1/16 texel (256 = 1 bloco, repete). Atlas vem pré-sombreado em 4 níveis + mipmaps.
- Render soft: transforma por vértice → bins por faixa de linhas → faixas em paralelo (pool persistente, `RC_THREADS`, `RC_FPS` limita).
- Teclas: WASD, Espaço, Shift, Ctrl corre, F voa, F3 debug, 1–9/scroll hotbar, ESC solta o mouse.
- Cargo.lock novo (v4) não abre em cargo < 1.78: troque `version = 4` por `3` só localmente.
