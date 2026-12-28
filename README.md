# Rustcraft
Clone clean-room da jogabilidade do Minecraft 1.12.2 em Rust, portátil (soft/GL/Vulkan).
`./build.sh` abre um menu numerado de alvos (1–15, 0 = todas; também `./build.sh win64 pi3-32`, `9-12`, `--all`, `--list`; saída em `dist/<id>/`) e commita+push · `./run.sh` roda · `./teste.sh` testa · `./patch.sh` aplica patches. Opções no jogo: **ESC → Options** (distância, FOV, sensibilidade, FPS máx., tela cheia, VSync, renderizador, escala, threads), gravadas em `options.txt`; as `RC_*` ainda valem como sobrescrita da sessão (scripts/testes). GL é o padrão em Linux/Windows, soft a reserva. Leia `docs/SKILL.md` e `docs/RUST_ONLY.md`.
Docs em `docs/` (web/celular: `docs/WEB.md`). Atalhos na raiz: build, run, teste, patch, autocommit; auxiliares em `scripts/`.
Commit automático: `./autocommit.sh` (também chamado por build/run/patch) envia para https://github.com/dddrux/rustcraft.git; `./autocommit.sh --watch 120` faz isso em loop. Use suas credenciais do git (gh auth login/SSH).
O mundo é salvo no **formato Anvil do Minecraft 1.12.2** na pasta `world/` (`level.dat` + `region/r.X.Z.mca`, só Rust, sem dependências): a cada 30 s se houve edição e ao sair. Apague a pasta para recomeçar; um save ilegível vira `world.bak`. Blocos fora dos 16 suportados viram ar ao carregar. Inventário ainda não é salvo.
Instalador do Ferrix OS: `scripts/ferrix-epe.sh` (empacota com `tools/mkepe`, em Rust).
Controles: E inventário, ESC pausa/menu, WASD, Espaço, Shift, Ctrl, F voo, F3 debug, **F5 3ª pessoa** (atrás/frente), ESC solta o mouse.
