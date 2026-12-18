# PENDÊNCIAS (fonte da verdade — atualizar a cada patch; histórico em patches/INDEX.md)
## Próximo
- game: skin real do Steve (hoje cores por face; precisa de decodificador PNG) e camada de chapéu/manga 2ª camada
- game: crosshair só em 1ª pessoa, câmera com balanço (bobbing) e agachar de verdade; render em escala interna (RC_SCALE) p/ PCs fracos
- gfx: backend GL (09) e Vulkan (10) — fillrate em 1080p+; `create()` ainda só devolve Soft
- game: ícones da hotbar com a textura do bloco (hoje quadrado de cor)
- gfx: carregar resource pack externo (precisa de inflate/PNG decoder em Rust puro)
## Fila (INDEX)
- 05 luz · 06 geração · 07 save Anvil · 08 mobs · 11 mods WASM · 12 rede (protocolo 340)
## Física (vanilla 1.12.2) — falta
- agachar de verdade (borda sem cair, câmera 1.54), água/lava, escadas, gelo (atrito), dano de queda, duplo toque no Espaço p/ voar, FOV de corrida
## Pesquisa
- TinyGL, Vulkan↔GL unificado, porting p/ kernel novo, formato Anvil, protocolo 340
