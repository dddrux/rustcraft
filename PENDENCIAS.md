# PENDÊNCIAS (fonte da verdade — atualizar a cada patch; histórico em patches/INDEX.md)
## Pedidos do dono (próximos patches)
1. Animais: boi e porco feitos (patch-95). Falta: ovelha e outros, sons próprios, nascer sozinhos no mundo (hoje só pelo ovo), salvar no mundo.
Feitos no patch-93 (conferir na tela): árvores com altura variada e galhos; rastro de espada, faíscas e crítico; muitas galinhas juntas.

## Auditoria da base (2026-12-23) — sem mecânicas novas
Feito nos patches 07–13: água, nado, drops/pilhas, HUD, morte, F5, animações, sons de material, sombra de laje/escada, menus em português.
### A corrigir (base existente; partículas e respingo feitos no 14)
1. Visual: 2ª camada da skin.
3. Blocos: folhas com textura por madeira; escada de canto; luz nas faces de lajes/escadas sob teto.
4. Interface: controles remapeáveis.
5. Inventário: boneco no inventário.
6. Mundo/save: semente por mundo (conferir); gravar fora da thread principal; inventário do convidado no multiplayer.
7. Desempenho/plataforma: soft.rs estoura índice no glcheck (854x480); Win32 compila (patch 77); mouse preso no Windows: validar (VIS); Vulkan sem mipmap.
8. Desempenho (estilo Sodium) a fazer: occlusion culling por seção, vértice compacto, arena de buffers/multidraw na GPU.
### Mecânicas (só depois da base)
Fome/comida, mesa 3x3 e receitas, mobs, lava, água que escorre, areia/cascalho caindo, XP, armadura.
## Fila (INDEX)
- 05 luz · 06 geração · 07 save Anvil · 08 mobs · 11 mods WASM · 12 rede (protocolo 340)
## Pesquisa
- TinyGL, Vulkan↔GL unificado, porting p/ kernel novo, formato Anvil, protocolo 340
## Soft (portátil) — segue em desenvolvimento
- paridade com o GL por `./glcheck.sh`; recursos novos de render entram nos dois backends
