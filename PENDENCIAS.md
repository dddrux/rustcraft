# PENDÊNCIAS (só o que falta; atualizar a cada patch; histórico em patches/INDEX.md)

## Fila (nesta ordem)
- [x] Redesign do inventário no padrão Minecraft 1.12.2
- [x] World Edit
- [x] Ferramenta para copiar blocos (fileira, quadrado, chão etc.)
- [ ] Blocos de luz colorida
- [ ] Árvores diferentes do padrão do Minecraft (já há //tree com 4 tipos; falta aparecer na geração do mundo)
- [ ] Móveis
- [x] Receitas de sobrevivência dos blocos urbanos, vidros, lâmpadas e cores (patch 353; lã branca ainda sem fonte)
- [x] Receitas das luzes coloridas, mesa de centro, banqueta, geladeira e estante (patch 354)
- [ ] Conferir no jogo (VIS): vidro/painel, lâmpada, comandos em LAN com PC, navegador e celular

## Ruas (patch 345)
- [ ] Conferir no jogo: poste, luminária, sentar no banco e texturas (VIS)

## Mods (FOCO ATUAL: compatibilidade)
Como funciona hoje (guia completo em docs/MODDING.md):
- `mods/` aceita pastas e `.zip`; a tela Mods do launcher mostra foto, nome, descrição e Ligado/Desligado (`mods/desativados.txt`). A troca vale no próximo JOGAR.
- Lê `mod.toml` ou `pack.mcmeta`, foto `icon.png` ou `pack.png` (até 1024 px, sem entrelaçamento) e braços CEM `player.jem`/`player_slim.jem` (`emf/` ou `optifine/`).
- Dedos: `mods/Fingers1_0.zip` (de Zomphey; conferir a permissão antes de distribuir).

Falta, em ordem:
- [ ] Conferir no jogo: dedos em 1ª e 3ª pessoa, mãos vazias e com arma, skin normal e fina; tela Mods no PC e no celular (VIS)
- [ ] CEM: cabeça, tronco e pernas; `animations`; `parent`/`.jpm`; textura própria e `textureSize` diferente de 64x64
- [ ] Resource pack: texturas de blocos e itens, sons, idiomas; ordem de prioridade entre mods
- [ ] Dados: blocos, itens e receitas por `mods/<id>/` (hoje só o exemplo compilado registra bloco)
- [ ] Na tela Mods, detalhar o que de cada mod é ignorado (hoje só o efeito geral)
- [ ] Conferir no jogo em LAN: anfitrião e convidado (PC, navegador, celular) se veem com dedos (VIS)
- [ ] Multiplayer: mods são de cada cliente; mod novo do anfitrião ainda não é enviado ao convidado (navegador e celular só têm os dedos embutidos)
- [ ] Conferir se o atualizador e o APK levam `mods/`

## Água e oceanos (patch 339)
- [ ] Conferir: mergulho (correr com a cabeça na água), braçada, algas, capim marinho, relevo e materiais do fundo (VIS)
- [ ] Superfície da água (ondas, cor por profundidade)
- [ ] Patch 343: emote de rastejar em 1ª pessoa (mãos ao olhar para baixo); conferir sentar, deitar e montado (VIS)
- [ ] Patch 342: algas em pixel e braçadas visíveis em 1ª pessoa; conferir olhando para frente e para baixo (VIS)
- [ ] Patch 341: quebrar alga/capim com o botão esquerdo, ondas quadradas, linha presa na vara em 1ª e 3ª pessoa (VIS)
- [ ] Convidado (LAN) não quebra alga; alga quebrada não vai para o save
- [ ] Patch 340: conferir algas novas, recifes e bater em peixe (VIS)
- [ ] Mais tipos de peixe; coral como bloco (colher e colocar)
- [ ] Convidado (LAN) ainda não acerta peixe; peixe morto não sincroniza
- [ ] Mergulho com caixa baixa (passar em vão de 1 bloco) e pose nos outros jogadores (LAN)
- [ ] `occlusion_nao_muda_a_imagem` falha (264 px, vista yaw 1.6): some sem a regra "não voltar direção" em `occlusion.rs`, mas aí o culling quase não corta; suspeita: `links` em `mesh.rs`

## Conferir no jogo (patch 334)
- [ ] Windows: launcher abre separado, JOGAR abre o jogo, título na fonte e botões acendendo (só checagem de tipos) (VIS)
- [ ] Linux real: animações, boneco girando, botão vermelho até fechar o jogo; Novidades após atualizar; celular igual, com a aba Novidades (VIS)

## Conferir no jogo (patch 330)
- [ ] Tela dividida (Pausa ou /dividir): 1 e 2 controles, janelas lado a lado no gerenciador de janelas real, inventário do jogador 2, fechar e reabrir (VIS)

## Conferir no jogo (patch 329)
- [ ] História: concluir um capítulo dá XP e narração, sem itens (VIS)

## Conferir no jogo (patch 328)
- [ ] Tela Progresso (Pausa ou /progresso): textos cabendo, barras, objetivos marcados e botões; escala de GUI grande e pequena (VIS)

## Conferir no jogo (patch 327)
- [ ] Pesca: vara e ícone novos; arremesso, ondas, sombra do peixe, fisgada com "!" e peixe voando até a mão (1ª e 3ª pessoa) (VIS)

## Conferir no jogo (patch 326)
- [ ] Combo de espada em 3ª pessoa (F5): corte, revés, salto, guarda e rastro; parado, andando e em outro jogador (VIS)

## Conferir no jogo (patch 323)
- [ ] Baú duplo: abrir pelas duas metades, tampa nos 4 lados, quebrar uma metade, sair e voltar; a textura repete a fechadura em cada metade (VIS)

## A fazer
- [ ] Voice chat por proximidade como o mod Simple Voice Chat (patch 324)

## Conferir no jogo (patch 318)
- [ ] Controle na mão (1ª/3ª pessoa, olhando para cima/baixo) e animação ao apertar (VIS)

## Conferir no jogo (patch 317)
- [ ] Telão de perto e de longe (triângulos), corte aos 64 blocos; pause/avanço em 2 PCs com o mesmo patch (VIS)

## Conferir no jogo (patch 316)
- [ ] Andar no trigo: curva, mola, som e palha (VIS)

## Conferir no jogo (patch 315)
- [ ] Campos de Trigo (terreno novo): visual do trigo de 2 blocos, balanço dos vizinhos e FPS (VIS)

## Conferir no jogo (patch 310)
- [ ] Skins: Adicionar (Linux e Windows), trocar e Remover; carregamento de 2 s ao apertar JOGAR (VIS)

## Conferir no jogo (patch 309)
- [ ] Launcher ao abrir (Início, Skins, nick, Atualizar, JOGAR) e moldura nova em Linux e Windows (VIS)
- [ ] Falta: fechar/minimizar acender ao passar o mouse; boneco 3D girando

## Conferir no jogo (patch 308)
- [ ] 2 PCs: vídeo do telão fluido no convidado; outros jogadores andando com o menu aberto (VIS)

## Conferir no jogo (patch 307, bloco Telão)
- [ ] Juntar blocos e ver a tela crescer (até 16x9); clicar e escolher o vídeo na tela gráfica; textura do bloco (VIS)
- [ ] Telão não fica salvo ao sair do mundo; uma tela por vez; falta controle de volume na tela gráfica e colar link (Ctrl+V)

## Conferir no jogo (telão /tv)
- [ ] 2 aparelhos (Windows, Linux, Android): imagem, som e sincronia; som no Windows (novo, winmm); FPS no celular (VIS)
- [ ] Android como anfitrião (sem ffmpeg); cliente web não vê o telão

## Pedido de 27/12 (o que falta)
- [ ] Montaria: testar garupa em 2 PCs; cavalo com nado melhor; conferir descer no gamepad/celular (já implementado) (VIS)
- [ ] Pesca e água: capturar os peixes que nadam, mais espécies; boia e vara visíveis para os outros no multiplayer (VIS)
- [ ] Itens 3D sem modelo próprio (hoje 2D em relevo): sementes, ovos, tocha e plantas
- [ ] Ferramentas e armaduras: conferir no jogo barra de desgaste, escudos, couro vestido e tempo de quebra (VIS); desgaste e armadura do convidado em 2 PCs
- [ ] Encantamento: só ferramentas, um efeito por tipo; faltam armaduras, níveis e mais efeitos; encantada não entra no catálogo do criativo
- [ ] Progressão (patch 325): jogar e ajustar XP/custos; conferir tela Melhorias e sofá-cama no jogo (VIS); melhorias do convidado em 2 PCs
- [ ] História: só o anfitrião acompanha (convidado não tem capítulos); não existe em mundo plano (sem minério) nem no criativo; falta jogar do começo ao fim para ajustar a dificuldade
- [ ] História (patch 282): conferir legendas, diário, poeira e sino no jogo; botão do diário no gamepad e celular; cenas/ruínas ligadas aos capítulos (VIS)
- [ ] Ambiente (patch 283): ouvir e ajustar volumes (VIS); sons de ambiente são sintetizados, trocar por gravações
- [ ] Som: pato sem gravação (mudo); ouvir no jogo os sons de assets/sounds/extra (VIS)
- [ ] FPS com muitos mobs: animais já montam em paralelo (patch 256); aldeões e zumbis também (patch 260); falta reduzir vértices do porquinho-da-índia e do boi de longe, e medir no PC real
- [ ] Melhorar mobs
- [ ] IA dos bichos (brain.rs): ajustar no jogo frequência de pasto, brincadeira, curiosidade e susto (VIS); medo/confiança não vão para o save; beber água e abrigo da chuva; desviar obstáculos com rota (hoje só vira/pula)
- [ ] Tela para trocar skin/apelido no menu (hoje é `/skin` e `/nick`); skin PNG própria não vai pela rede
- [ ] Vilas: plantas e tamanhos de casa diferentes; conferir igreja, ferraria e celeiro no jogo (patch 287, VIS)

## Conferir no jogo (patch 292)
- [ ] Andar sobre terra arada (sem travar na borda); alga rebrota após 10 min (VIS)

## Conferir no jogo (patch 285)
- [ ] Dono em 2 PCs com /nick diferentes (apelidos iguais valem como o mesmo dono); pose do pato nadando e mergulhando; corrente de água depois de reabrir (VIS)

## Conferir no jogo (patch 284)
- [ ] Chifres/úbere/presas/cílios dos 4 bichos em movimento; LB/RB com controle real; janela 900x500 no PC (VIS)

## Conferir no jogo (patch 251)
- [ ] NPCs não batem mais nas casas; câmera nos emotes (deitar/dormir, F5); olhos fechados dormindo; vagalumes, borboletas, pássaros; nome em 2 PCs (VIS)
- [ ] Água do canal da horta não aparece na captura sem janela (já era assim antes): conferir

## Conferir no jogo (patch 300)
- [ ] Texturas das pedras/madeiras novas, árvores de cerejeira/mangue/pálido (só em chunks novos), bolsões no subsolo, receitas e catálogo do criativo (VIS)
- [ ] Árvores novas sem galhos finos; formatos de copa próprios; portas e móveis das madeiras novas

## Construções
- [ ] Mais variações de casas e estruturas (há torre de pedra)
- [ ] Mais decorações (há mesa, cadeira, sofá, porta e alçapão)
- [ ] Portas: outras madeiras; animais saberem atravessar; conferir textura nova e aldeões saindo de casa (VIS)

## Mundo e lore
- [ ] Lore: ampliar (mais ruínas, cacos no mundo; há um marco no fim do caminho do leste)
- [ ] Zumbis: modelo próprio (já usam roupas de gente) (já aparecem à noite, perseguem e mordem)
- [ ] Zumbis (patch 280): ajustar dificuldade no jogo (velocidade, dano, quantidade) (VIS); pose e som próprios por tipo
- [ ] Mais mobs
- [ ] Vaca e porco mais quadrados e realistas, bocas melhores

## Mecânicas
- [ ] Água: textura de correnteza; conferir no jogo (VIS)
- [ ] Lava líquida (há só o bloco de magma, fundo das cavernas)

## Clima e desastres (`game/src/weather.rs`)
- [ ] Conferir no jogo: chuva apagando fogo, galinhas/zumbis queimando, raio incendiando (VIS)
- [ ] Multijogador: testar em 2 PCs; convidado não vê os destroços do tornado; `/weather` e `/desastre` só no anfitrião (VIS)
- [ ] Poças no Soft/Vulkan; neve acumulada em camadas (hoje a grama vira bloco de neve); neve coberta derrete só na mesma sessão; conferir mistura chuva/neve na fronteira e partículas novas em GPU real (VIS)
- [ ] Tsunami: o mar recuar antes da onda; a água seguir o relevo (hoje faixas retas); autosave pode guardar a água se fechar à força; medir FPS (VIS)
- [ ] Fogo: textura animada; luz por pixel (Shaders 16x); fumaça e som (VIS)

## Bazuca
- [ ] Bazuca Nuclear: desativada no multijogador; só destrói chunks carregados; medir travada na explosão (VIS)
- [ ] Só o anfitrião atira; sem munição (tiros infinitos); ícone e modelo simples (VIS)

## Interface
- [ ] Criar mundo: a semente digitada num mundo plano só usa os 16 bits baixos (não muda o terreno)

## Gráficos, plataforma e desempenho
- [ ] Android: gerar APK (`./build.sh android-arm64`) precisa de SDK/NDK do Google; testar em aparelho
- [ ] iOS: rodar o workflow `ios` e testar o .ipa em aparelho
- [ ] iOS: OpenGL ES e som — patch 211
- [ ] Vulkan: vértice compacto, multidraw e MSAA (sombras no item abaixo)
- [ ] Shaders 16x: levar ao Vulkan/soft; sob pontes só vale perto (grade 64×32×64); medir FPS em GPU fraca (VIS)
- [ ] Soft: paridade com o GL (`./scripts/glcheck.sh`)
- [ ] Mais otimizações inspiradas em mods (há corte de entidades distantes)
- [ ] Desempenho no GL: medir FPS no PC real com Shaders 16x "Sim", "Leve" e "Não" e alcance 8 vs 12 (patch 295); a sombra do sol segue como a parte mais cara (VIS)

## Longo prazo
- [ ] Mods WASM
- [ ] Rede protocolo 340 (há status/ping; login só recusa com aviso; falta entrar e jogar)

## Baú, funil, cana, pistão
- [ ] Pistão: redstone/alavanca, pistão grudento, animação (VIS)
- [ ] Cana: nasce só em praias de mundo novo (VIS)
- [ ] Baú/funil: conteúdo não vai pela rede; baú duplo

## Névoa e chuva
- [ ] Névoa de distância no Soft/web; medir FPS na tempestade (VIS)

## Pi 3B (patch 242)
- [ ] Rodar testes em ARM; testar no Pi: FPS, 480p, gamepad, GLIBC do binário cruzado (VIS)

## Testes (patch 243)
- [ ] Conferir no jogo: drops em caverna/noite com tocha, martelo em 1ª e 3ª pessoa, 3x3, câmera 3ª pessoa (VIS)

## Inventário (patch 245)
- [ ] Conferir no jogo: receitas, organizar, busca digitando, rolagem e lixeira, também com escala de interface 1x/3x (VIS)

## Terreno
- [ ] Geração de terreno ainda melhor

## Continuação (patch 288)
- [ ] Conferir no jogo os marcos de bioma (VIS); marcos para os demais biomas
- [ ] Ocultação de chunks muda a imagem (teste occlusion_nao_muda_a_imagem): some terreno/caverna visível. Sem a regra de direção em `occlusion.rs` a diferença cai quase a zero, mas o corte na superfície cai de ~12% para ~2%; revisitar seção por face de entrada não resolveu
  - Investigado (292): a diferença vem só do corte de terreno (com `m.skip = 0` dá 0 pixels). Regra de direção "só se afasta da câmera", revisitando por face de entrada: continua 334/60 px. Em yaw 1.6 faltam seções y=3 (48..63) a ~7 chunks em -x, e as ligações ali não mostram caminho. Ligações conferidas contra o mundo (mesmo método, 0 de 1121 seções divergentes): suspeita agora é buraco no desenho (face faltando ou fresta) por onde se vê a caverna; comparar as imagens com e sem ocultação
- [ ] NPCs: ainda esbarram em portas, quinas, peitoris, móveis e pedregulho; conferir no jogo (VIS)

## Patch 293 (atualização automática, .deb, releases)
- [ ] Conferir em aparelho: atualização no Windows, Linux (.tar.gz e .deb) e Android (VIS)
- [ ] Primeira `./build.sh --all` com `gh auth login` para criar a release (VIS)
