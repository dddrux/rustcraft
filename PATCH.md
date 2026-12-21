# Patch 34 — identificação da GPU (DRI_PRIME)
Mudou: crates/gfx/src/{lib.rs,gl.rs}, crates/game/src/lib.rs, crates/tests/tests/all.rs, patches/INDEX.md, PENDENCIAS.md
Removido: scripts/mkepe.py (apague à mão; o teste rust_only falha com ele)
Testado: ./teste.sh 43/43 (compila e passa nos testes)
Conferir (VIS): rodar com e sem DRI_PRIME=1 e comparar a linha `GPU:` (terminal e F3) e o FPS
AINDA FALTA: causa da queda com DRI_PRIME=1 (depende do que a linha GPU: mostrar)
