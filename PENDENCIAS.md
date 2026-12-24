# PENDÊNCIAS (fonte da verdade — atualizar a cada patch; histórico em patches/INDEX.md)
## Pedidos do dono (próximos patches)
1. Animais: boi, porco, ovelha e porquinho-da-índia (136; sem som e sem item próprios). Falta: sons próprios, Salvar no mundo (patch-96) e nascer sozinhos (patch-97): feitos.
Feitos no patch-93 (conferir na tela): árvores com altura variada e galhos; rastro de espada, faíscas e crítico; muitas galinhas juntas.

## Novos pedidos do dono (ainda não feitos)
### NPCs
- Menos bugados, mais suaves e otimizados.
- Áreas de mineração: minerar e guardar os itens no baú.
- Plantações: criar e cuidar.
- Profissões diferentes; NPCs guardas.
- Crianças NPC com proporções de bebê, que crescem.
- Spawn aleatório de pessoas.
- Conversar: falas com botão direito feitas (133). Falta diálogo de verdade.
### Construções
- Mais variações de casas e mais estruturas (pedra etc.).
- Tijolos de pedregulho; decorações; móveis (cadeiras, mesas).
### Lore
- Lore simples, melhorada com o tempo.
- Lua destruída: NPCs já comentam (133); não há como perguntar, então ninguém responde.
- Zumbis são pessoas que se transformaram.
### Mobs e animais
- Mais mobs; zumbis à noite.
- Vaca e porco: modelos mais quadrados, bonitos e realistas, com bocas melhores. Animais bem trabalhados.
- Sistema de reprodução (dormir à noite feito no 133).
### Mecânicas
- Sistema de plantação.
- Água que escorre; lava (areia/cascalho caem desde o 135).
- Minérios; armaduras (bonitas e realistas).
- Craft para todos os itens.
- Sistema de magia bem simples.
### Interface
- HUD: corações e coxinhas redesenhados (135); fome e comer carne feitos no patch-141 (conferir na tela).
- Mana na hotbar do inventário do survival.
- Menu de emotes mais bonito (Acenar e Comemorar feitos no 134).
- HUD mobile (toque) para a versão Android: direcional, olhar arrastando, botões de pular, agachar, quebrar, colocar, inventário e pausa.
### Desempenho
- Mais otimizações baseadas em mods reais.

## Visão do dono: um mundo com gente viva
Diferente do Minecraft, onde a civilização morreu: aqui há pessoas vivas que pegam madeira, constroem casas etc.
- Patch 115: 1ª versão (`/pessoa`): corta árvores, constrói casa de tábuas, passeia.
- Patch 116: caminho A* (path.rs), nado e olhar o jogador.
- Salvar as pessoas feito (patch-143). Falta: nascer sozinhas, multiplayer (convidado não as vê), outras tarefas (plantar, minerar), vilas, conversar.

## Auditoria da base (2026-12-23) — sem mecânicas novas
Feito nos patches 07–13: água, nado, drops/pilhas, HUD, morte, F5, animações, sons de material, sombra de laje/escada, menus em português.
### A corrigir (base existente; partículas e respingo feitos no 14)
3. Blocos: escada de canto feita no patch 110 (validar: VIS).
4. Interface: controles remapeáveis. (feito: /tecla no 144, tela no menu no 147; validar VIS)
Oclusão: occlusion_nao_muda_a_imagem falha às vezes (sala subterrânea); a busca em largura não é a causa.
6. Mundo/save: inventário do convidado no multiplayer feito (patch-142).
7. Desempenho/plataforma: Win32 compila (patch 77); mouse preso no Windows: validar (VIS); Vulkan sem mipmap.
8. Desempenho (patch 103: culling de entidades e água mais rápida; rodar `cargo test --workspace`). A fazer: levar vértice compacto e multidraw ao Vulkan.
### Mecânicas (só depois da base)
Fome/comida, mesa 3x3 e receitas, mobs, lava, água que escorre, XP, armadura.
## Sombras (patch 132, só GL)
- Falta: soft/Vulkan; entidades não projetam nem recebem (no pipeline Entity); vãos sob pontes contam como maciços.
## Fila (INDEX)
- 05 luz · 06 geração · 07 save Anvil · 08 mobs · 11 mods WASM · 12 rede (protocolo 340)
## Pesquisa
- TinyGL, Vulkan↔GL unificado, porting p/ kernel novo, formato Anvil, protocolo 340
## Soft (portátil) — segue em desenvolvimento
- paridade com o GL por `./glcheck.sh`; recursos novos de render entram nos dois backends

Água: escorre (145) e seca sem origem (146). Falta: níveis de altura.
