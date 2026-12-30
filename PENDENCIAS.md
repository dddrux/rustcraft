# PENDÊNCIAS (só o que falta; atualizar a cada patch; histórico em patches/INDEX.md)

## Pedido de 27/12 (o que falta)
- [ ] Montaria: testar garupa em 2 PCs; cavalo com nado melhor; descer no gamepad/celular (VIS)
- [ ] Pesca e água: capturar os peixes que nadam, mais espécies; boia e vara visíveis para os outros no multiplayer (VIS)
- [ ] Itens 3D: os sem modelo próprio são o desenho 2D em relevo; modelar melhor os principais (ver "Itens 3D (lotes)")
- [ ] Ferramentas e armaduras: conferir no jogo barra de desgaste, escudos, couro vestido e tempo de quebra (VIS); desgaste e armadura do convidado em 2 PCs
- [ ] Encantamento: só ferramentas, um efeito por tipo; faltam armaduras, níveis e mais efeitos; encantada não entra no catálogo do criativo
- [ ] Progressão: a história em capítulos já existe (HISTORIA.md); faltam árvore de melhorias e recompensas além de XP
- [ ] História: só o anfitrião acompanha (convidado não tem capítulos); não existe em mundo plano (sem minério) nem no criativo; falta jogar do começo ao fim para ajustar a dificuldade
- [ ] História (patch 282): conferir legendas, diário, poeira e sino no jogo; botão do diário no gamepad e celular; cenas/ruínas ligadas aos capítulos (VIS)
- [ ] Ambiente (patch 283): ouvir e ajustar volumes (VIS); sons são sintetizados, trocar por gravações; névoa da manhã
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

## NPCs

## Construções
- [ ] Mais variações de casas e estruturas (há torre de pedra)
- [ ] Mais decorações (há mesa, cadeira, sofá, porta e alçapão)
- [ ] Portas: outras madeiras; animais saberem atravessar; conferir textura nova e aldeões saindo de casa (VIS)

## Mundo e lore
- [ ] Porquinho-da-índia e ovelha com modelos melhores
- [ ] Animais com mais dobras no corpo e animações mais realistas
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
- [ ] Chuva/vento com áudio em loop de verdade (hoje são rajadas sintetizadas) (VIS)
- [ ] Poças no Soft/Vulkan; neve acumulada em camadas (hoje a grama vira bloco de neve); neve coberta derrete só na mesma sessão; som da chuva e neve no chão seguem o bioma do jogador (VIS)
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

## Itens 3D (lotes)
- [ ] Lote 2: minérios e materiais (lingotes, carvão, diamante, bola de neve, argila, tijolo, osso, pena)
- [ ] Lote 3: comida e plantio (trigo, pão, sementes, beterraba, cenoura, batata, carnes)
- [ ] Lote 4: armaduras, ovos, corpos de galinha, tocha e plantas
- [ ] Ícones do inventário a partir dos modelos 3D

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

## Pendências novas (29/12/2026)
- [x] F5: troca de câmera ainda mais suave.
- [ ] Geração de terreno ainda melhor.
- [x] Geração de terreno mais otimizada (ganho pequeno: ~8%, mundo idêntico).
- [x] Não dar para perceber os chunks surgindo. (conferir no jogo)
- [x] 3ª pessoa: corpo meio transparente quando a câmera estiver perto dele.
- [ ] NPCs batendo nas casas: melhorou (batidas paradas na simulação: 1978 → 873), mas não acabou. Sobram esbarrões em quinas, peitoris e móveis; conferir no jogo.

## Continuação (patch 288)
- [ ] Conferir no jogo os marcos de bioma (VIS); marcos para os demais biomas
- [ ] Ocultação de chunks muda a imagem (teste occlusion_nao_muda_a_imagem): some terreno/caverna visível. Sem a regra de direção em `occlusion.rs` a diferença cai quase a zero, mas o corte na superfície cai de ~12% para ~2%; revisitar seção por face de entrada não resolveu
  - Investigado (292): a diferença vem só do corte de terreno (com `m.skip = 0` dá 0 pixels). Regra de direção "só se afasta da câmera", revisitando por face de entrada: continua 334/60 px. Em yaw 1.6 faltam seções y=3 (48..63) a ~7 chunks em -x, e as ligações ali não mostram caminho. Ligações conferidas contra o mundo (mesmo método, 0 de 1121 seções divergentes): suspeita agora é buraco no desenho (face faltando ou fresta) por onde se vê a caverna; comparar as imagens com e sem ocultação
- [ ] NPCs: ainda raspam em portas e pedregulho (patch 290 cortou ~20%); conferir no jogo (VIS)

## Patch 293 (atualização automática, .deb, releases)
- [ ] Conferir em aparelho: atualização no Windows, Linux (.tar.gz e .deb) e Android (VIS)
- [ ] Primeira `./build.sh --all` com `gh auth login` para criar a release (VIS)
