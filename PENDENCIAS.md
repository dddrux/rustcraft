# PENDÊNCIAS (só o que falta; atualizar a cada patch; histórico em patches/INDEX.md)

## NPCs

## Construções
- [ ] Mais variações de casas e estruturas (há torre de pedra)
- [ ] Mais decorações (há mesa, cadeira, sofá, porta e alçapão)
- [ ] Portas: outras madeiras; aldeões e animais saberem atravessar

## Mundo e lore
- [ ] Porquinho-da-índia e ovelha com modelos melhores
- [ ] Animais com mais dobras no corpo e animações mais realistas
- [ ] Lore: ampliar (mais ruínas, cacos no mundo; há um marco no fim do caminho do leste)
- [ ] Zumbis: modelo próprio (já usam roupas de gente) (já aparecem à noite, perseguem e mordem)
- [ ] Mais mobs
- [ ] Vaca e porco mais quadrados e realistas, bocas melhores

## Mecânicas
- [ ] Água com níveis de altura
- [ ] Lava líquida (há só o bloco de magma, fundo das cavernas)

## Clima e desastres (`game/src/weather.rs`)
- [ ] Conferir no jogo: chuva apagando fogo, galinhas/zumbis queimando, raio incendiando (VIS)
- [ ] Multijogador: testar em 2 PCs; convidado não vê os destroços do tornado; `/weather` e `/desastre` só no anfitrião (VIS)
- [ ] Chuva/vento com áudio em loop de verdade (hoje são rajadas sintetizadas) (VIS)
- [ ] Poças no Soft/Vulkan; neve acumulada em camadas (hoje a grama vira bloco de neve); neve coberta derrete só na mesma sessão; neve/chuva seguem o bioma do jogador, não de cada coluna (VIS)
- [ ] Tsunami: o mar recuar antes da onda; a água seguir o relevo (hoje faixas retas); autosave pode guardar a água se fechar à força; medir FPS (VIS)
- [ ] Fogo: dano em pessoas; focos do save voltarem a queimar; textura animada; luz por pixel (Shaders 16x); fumaça e som (VIS)

## Bazuca
- [ ] Bazuca Nuclear: desativada no multijogador; só destrói chunks carregados; medir travada na explosão (VIS)
- [ ] Só o anfitrião atira; sem munição (tiros infinitos); ícone e modelo simples (VIS)

## Interface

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
- [ ] Gamepad não rola o catálogo nem o livro de receitas
