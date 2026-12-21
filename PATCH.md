# Patch 33 — save do mundo e empacotador em Rust
Mudou: crates/world/src/{save.rs,world.rs,chunk.rs,lib.rs}, crates/game/src/lib.rs, bins/client/src/lib.rs, tools/mkepe (novo), scripts/ferrix-epe.sh, autocommit.sh, crates/tests/tests/all.rs, docs
Removido: scripts/mkepe.py (apague à mão se aplicar por zip)
Testado: ./teste.sh 39/39; mkepe Rust gera bytes idênticos ao Python
AINDA FALTA: inventário no save; testar no jogo real (VIS)
