# Rustcraft
Clone clean-room da jogabilidade do Minecraft 1.12.2 em Rust, portátil (soft/GL/Vulkan).
`./build.sh` abre um menu de alvos (Pi 3B, Windows x64/x86, Linux x86/ARM, Android ARM/x86; saída em `dist/<id>/`; também `./build.sh win64 pi3-64`, `--all`, `--list`) e commita+push · `./run.sh` roda · `./teste.sh` testa · `./patch.sh` aplica patches. `RC_GFX=soft|gl` escolhe o renderizador (GL padrão em Linux/Windows, soft portátil como reserva). Leia `docs/SKILL.md` e `docs/RUST_ONLY.md`.
Docs em `docs/`.
Commit automático: `./autocommit.sh` (também chamado por build/run/patch) envia para https://github.com/dddrux/rustcraft.git; `./autocommit.sh --watch 120` faz isso em loop. Use suas credenciais do git (gh auth login/SSH).
Controles: WASD, Espaço, Shift, Ctrl, F voo, F3 debug, **F5 3ª pessoa** (atrás/frente), ESC solta o mouse.
