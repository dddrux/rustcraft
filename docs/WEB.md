# Versão web (LAN)
- Rodar no PC: `./scripts/web.sh` (ou `./scripts/web.sh 9000`) e abrir no celular o endereço que aparecer (mesmo Wi-Fi).
- Alvo wasm32-wasip1, sem C, sem crates externas. JS mínimo em web/rc.js; servidor em tools/webserve.
- `?soft` no endereço força o render por CPU. Mundo e opções ficam salvos no navegador do celular.
- Limites: sem multiplayer, sem teclado virtual (nome/chat), geração de chunks em 1 thread.
