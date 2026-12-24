# PENDÊNCIAS (fonte da verdade — atualizar a cada patch; histórico em patches/INDEX.md)
## Pedidos do dono (próximos patches)
1. Animais: boi e porco feitos (patch-95). Falta: ovelha e outros, sons próprios, Salvar no mundo (patch-96) e nascer sozinhos (patch-97): feitos.
Feitos no patch-93 (conferir na tela): árvores com altura variada e galhos; rastro de espada, faíscas e crítico; muitas galinhas juntas.

## Visão do dono: um mundo com gente viva
Diferente do Minecraft, onde a civilização morreu: aqui há pessoas vivas que pegam madeira, constroem casas etc.
- Patch 115: 1ª versão (`/pessoa`): corta árvores, constrói casa de tábuas, passeia.
- Patch 116: caminho A* (path.rs), nado e olhar o jogador.
- Falta: salvar as pessoas no mundo, nascer sozinhas, multiplayer (convidado não as vê), outras tarefas (plantar, minerar), vilas, conversar.

## Auditoria da base (2026-12-23) — sem mecânicas novas
Feito nos patches 07–13: água, nado, drops/pilhas, HUD, morte, F5, animações, sons de material, sombra de laje/escada, menus em português.
### A corrigir (base existente; partículas e respingo feitos no 14)
3. Blocos: escada de canto feita no patch 110 (validar: VIS).
- Testes: `rust_only` falha por causa de `scripts/mkepe.py` (portar p/ Rust ou abrir exceção).
4. Interface: controles remapeáveis.
5. Inventário: boneco no inventário.
6. Mundo/save: inventário do convidado no multiplayer.
7. Desempenho/plataforma: Win32 compila (patch 77); mouse preso no Windows: validar (VIS); Vulkan sem mipmap.
8. Desempenho (patch 103: culling de entidades e água mais rápida; rodar `cargo test --workspace`). A fazer: occlusion culling por seção, vértice compacto, arena de buffers/multidraw na GPU.
### Mecânicas (só depois da base)
Fome/comida, mesa 3x3 e receitas, mobs, lava, água que escorre, areia/cascalho caindo, XP, armadura.
## Fila (INDEX)
- 05 luz · 06 geração · 07 save Anvil · 08 mobs · 11 mods WASM · 12 rede (protocolo 340)
## Pesquisa
- TinyGL, Vulkan↔GL unificado, porting p/ kernel novo, formato Anvil, protocolo 340
## Soft (portátil) — segue em desenvolvimento
- paridade com o GL por `./glcheck.sh`; recursos novos de render entram nos dois backends
