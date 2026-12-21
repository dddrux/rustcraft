# Patch 37 — folhas transparentes
Mudou: crates/gfx/src/{atlas.rs,soft.rs}, crates/game/src/mesh.rs, crates/tests/tests/all.rs, patches/INDEX.md
Removido: scripts/mkepe.py (apague à mão)
Testado: ./teste.sh 45/45 (compila e passa nos testes)
Conferir (VIS): copas de perto e de longe, FPS em floresta
AINDA FALTA: Vulkan não testado; chunks com folha usam o shader de recorte (pode custar FPS)
