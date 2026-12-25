# Patch 215
Mudou: pederneira (3 cascalhos), isqueiro (pederneira + ferro) e bomba nuclear (8 ferros + 1 diamante; /give ou criativo); pavio de 4 s, cratera em ondas, cogumelo 3D, clarão e tremor
Testado: compila
Conferir (VIS): explosão, FPS no gfx=soft, ícones 3D

# Patch 214
Mudou: segurar o botão direito continua colocando blocos; botão do meio pega o bloco mirado; cada animal aceita e segue a sua comida (trigo: boi e ovelha; cenoura, batata, beterraba: porco; cenoura: porquinho; sementes: todos)
Testado: 166 passam
Conferir (VIS): ritmo da colocação, botão do meio no X11/Windows, comida na mão
Obs: aplicar depois do 213

# Patch 213
Mudou: IA dos animais: fogem para longe do golpe e o bando foge junto; seguem quem segura sementes; desgarrados voltam ao rebanho; filhotes seguem adultos; pares andam até se encontrar; olham o jogador; passeando não caem de barranco nem entram na água
Testado: 165 passam
Conferir (VIS): tudo acima em terreno real; cercados e margens
Obs: aplicar depois do 212

# Patch 212
Mudou: auditoria dos modelos 3D: rabo do boi saiu de dentro das ancas; espada com fios visíveis; espada, pá e trigo sem faces disputando o z-buffer; pena mais larga; teste novo dos itens e teste de faces cobre ovelha e porquinho
Testado: 161 passam; conferido em render à parte
Conferir (VIS): rabo do boi andando e deitado; espada, pá, trigo e pena na mão
Obs: aplicar depois do 209; independe do 210 e do 211

# Patch 209
Mudou: backend iOS (crates/platform/src/ios.rs, ios/Info.plist); controles de toque em touch.rs, usados por Android e iOS
Testado: 159 passam; cargo check para aarch64-apple-ios e aarch64-linux-android; sem link, sem aparelho
Conferir (VIS): toque no Android continua igual; iOS só depois do 210
Obs: aplicar depois do 208

# Patch 208
Mudou: ESC/MENU → Opções → Mostrar FPS (contador no canto superior esquerdo, sem F3)
Testado: compila e testes passam
Conferir (VIS): botão e contador no Android
Obs: aplicar depois do 207

# Patch 206
Mudou: ferramentas (25) e graveto em 3D de verdade na mão, na 3ª pessoa e no chão (crates/game/src/items3d.rs)
Testado: compila e testes passam (sem rc-client); formatos conferidos em render à parte
Conferir (VIS): pegada na mão em 1ª e 3ª pessoa, item no chão
Obs: aplicar depois do 205; o ícone do inventário segue 2D

# Patch 205
Mudou: mineradores guardam pedregulho, terra, areia e cascalho num baú ao lado da escada (botão direito retira; quebrar derruba o conteúdo); beterraba: planta, cresce, colhe, come, lavrador replanta
Testado: 156 passam (sem o doctest, que não rodou aqui)
Conferir (VIS): texturas do baú e da beterraba, ícone, minerador indo até o baú
Obs: aplicar depois do 204; o baú não vai pela rede (como a fornalha) e não vira item

# Patch 203
Mudou: carvão e diamante soltam o item (não o bloco) e orbes de XP (0–2 e 3–7) que voam até o jogador; 12 missões em sequência por morador, com quantidade
Testado: 152 passam
Conferir (VIS): ícones de carvão, diamante e orbe; orbe voando; falas das missões
Obs: aplicar depois do 202

# Patch 202
Mudou: lenhador com a casa pronta estoca até 32 troncos; construtor abre estrada de cascalho da casa ao poço; morador não vira o rosto para outro lado com o jogador perto
Testado: 150 passam (sem scripts/mkepe.py)
Conferir (VIS): estrada, lenhador cortando, cumprimento
Obs: aplicar depois do 201; antes, rm scripts/mkepe.py

# Patch 201
Mudou: guardas fazem ronda na vila (também à noite); lavradores mantêm um canteiro 3x3 e colhem; mineradores cavam uma escada ao sul da casa
Testado: compila; 3 testes headless novos passam; pessoa_contorna_parede_e_olha_o_jogador já falhava antes deste patch
Conferir (VIS): ronda, canteiro, escada
Obs: aplicar depois do 200; apagar scripts/mkepe.py antes

# Patch 200
Mudou: mão em 1ª pessoa reage a degraus e a giros; itens soltos saltam, rodopiam, esticam no ar e voam em arco até quem pega; corrigido NPC tombando ao passar por 180°
Testado: 143 passam (com scripts/mkepe.py apagado)
Conferir (VIS): mão ao subir/descer e girar; itens ao quebrar blocos
Obs: aplicar depois do 199

# Patch 199
Mudou: sem limite de animais e zumbis (moradores continuam com teto: sem ele a vila não se forma)
Testado: 142 passam (com scripts/mkepe.py apagado)
Conferir (VIS): FPS depois de muito tempo de jogo
Obs: aplicar depois do 198

# Patch 198
Mudou: boi, porco, ovelha, porquinho, galinha, galo e pintinho inclinam o corpo e dobram as pernas ao subir e descer blocos; amortecem a chegada
Testado: 142 passam (com scripts/mkepe.py apagado)
Conferir (VIS): bichos subindo e descendo blocos
Obs: aplicar depois do 197

# Patch 197
Mudou: player, zumbis e moradores: ao girar parado os pés ficam plantados e reposicionam um por vez, tronco com peso; animação de subir e descer degrau/bloco; corrigido corpo em pose de queda no convidado
Testado: 142 passam (com scripts/mkepe.py apagado)
Conferir (VIS): player em 3ª pessoa: girar devagar e rápido, subir e descer
Obs: aplicar depois do 196

# Patch 196
Mudou: parado, o corpo do jogador se vira dando passos (joelhos, pés e braços) quando a cabeça passa de 35°
Testado: 140 passam (com scripts/mkepe.py apagado)
Conferir (VIS): olhar para os lados em 3ª pessoa
Obs: completo (inclui o 195); aplicar depois do 194

# Patch 195
Mudou: galinhas com penas em textura e mais leves; boi, porco, ovelha e porquinho-da-índia com modelos, juntas e gestos novos
Testado: 140 passam (com scripts/mkepe.py apagado)
Conferir (VIS): aparência e animações dos animais; FPS perto do galinheiro e do rebanho
Obs: completo, aplicar depois do 194

# Patch 194
Mudou: zumbis mordem o convidado; cada um usa roupas de gente (não a sua skin)
Testado: 140 passam (com scripts/mkepe.py apagado)
Conferir (VIS): aparência; mordida numa partida com 2 jogadores
Obs: completo (reúne 187–194); aplicar depois do 186. Os zips 187–193 saíram sem o código: não usar

# Patch 193
Mudou: convidado vê os zumbis e consegue golpeá-los
Testado: 140 passam (com scripts/mkepe.py apagado)
Conferir (VIS): partida com 2 jogadores à noite
Obs: aplicar depois do 192

# Patch 192
Mudou: zumbis também atacam pessoas; guardas golpeiam zumbis próximos
Testado: 139 passam (com scripts/mkepe.py apagado)
Conferir (VIS): briga entre guarda e zumbi
Obs: aplicar depois do 191

# Patch 191
Mudou: zumbis gemem (também ao apanhar) e somem quando o jogador morre
Testado: 138 passam (com scripts/mkepe.py apagado)
Conferir (VIS): som e volume do gemido
Obs: aplicar depois do 190

# Patch 190
Mudou: zumbis à noite (até 4) perseguem e mordem (1,5 coração); 5 golpes matam e dão 5 XP; somem de dia
Testado: 136 passam (com scripts/mkepe.py apagado)
Conferir (VIS): cor, braços esticados, dificuldade
Obs: aplicar depois do 189

# Patch 189
Mudou: plantação seca cresce na metade do ritmo (água a até 4 blocos irriga); pessoas pedem também pão, osso e tocha
Testado: 135 passam (com scripts/mkepe.py apagado)
Conferir (VIS): ritmo das plantas e falas novas
Obs: aplicar depois do 188

# Patch 188
Mudou: subir com W segurado passa por cima de muro fino; magia de investida (Shift + botão direito com osso, 5 de mana)
Testado: 134 passam (com scripts/mkepe.py apagado)
Conferir (VIS): salto sobre o muro e investida
Obs: aplicar depois do 187

# Patch 187
Mudou: A/D anda pendurado pela borda; casas das pessoas ganham mesa ao lado da cadeira
Testado: 133 passam (com scripts/mkepe.py apagado)
Conferir (VIS): mãos andando pendurado; mesa nas casas novas
Obs: aplicar depois do 186; antes, rm scripts/mkepe.py

# Patch 186
Mudou: pular perto de parede de 2 ou 3 blocos agarra a borda; novo pulo sobe; Shift/S solta. Sai o botão direito
Testado: 132 passam; rust_only falha por scripts/mkepe.py (já estava)
Conferir (VIS): pose pendurado e subida
Obs: aplicar depois do 185

# Patch 185
Mudou: escalada de 1 a 3 blocos com o botão direito (mão vazia ou item), animada
Testado: 133 passam; rust_only falha por scripts/mkepe.py (já estava)
Conferir (VIS): animação em 1ª e 3ª pessoa
Obs: aplicar depois do 184

# Patch 184
Mudou: plantação de trigo: plantar sementes em grama/terra, cresce em 3 estágios, colher (trigo + semente), pão com 3 trigos
Testado: 132 passam
Conferir (VIS): textura, tempo de crescimento, colheita e pão
Obs: aplicar depois do 183

# Patch 183
Mudou: login do protocolo 340 responde com aviso em vez de cair
Testado: 131 passam
Conferir (VIS): entrar no servidor com cliente 1.12.2 e ver o aviso
Obs: aplicar depois do 182

# Patch 182
Mudou: casas das pessoas ganham uma cadeira no canto
Testado: 130 passam
Conferir (VIS): se a cadeira fica bem e se terminam a casa (obra já em andamento pode pular 1 bloco)
Obs: aplicar depois do 181

# Patch 181
Mudou: quadrado partido de pedra no fim do caminho do leste
Testado: 129 passam
Conferir (VIS): monumento em chunks novos
Obs: aplicar depois do 180

# Patch 180
Mudou: pedidos além do tronco (pedregulho, frango assado ou pena, conforme a pessoa)
Testado: 128 passam
Conferir (VIS): falas e entrega
Obs: aplicar depois do 179

# Patch 179
Mudou: servidor responde status e ping do protocolo 340 (lista de servidores)
Testado: 127 passam
Conferir (VIS): adicionar o servidor num cliente 1.12.2
Obs: aplicar depois do 178

# Patch 178
Mudou: gente e bichos além de 64 blocos não são desenhados
Testado: 126 passam
Conferir (VIS): se o sumiço ao longe incomoda
Obs: aplicar depois do 177

# Patch 177
Mudou: magia de impulso (agachar + botão direito com pena, 6 de mana)
Testado: 125 passam
Conferir (VIS): altura do salto
Obs: aplicar depois do 176

# Patch 176
Mudou: caminho de cascalho das torres para o leste
Testado: 124 passam
Conferir (VIS): caminho em chunks novos
Obs: aplicar depois do 175

# Patch 175
Mudou: torres de vigia de pedra em ruínas
Testado: 123 passam
Conferir (VIS): torres em chunks novos
Obs: aplicar depois do 174

# Patch 174
Mudou: crianças com proporção de bebê (cabeça grande), tamanho certo no convidado
Testado: 122 passam
Conferir (VIS): crianças, nas duas máquinas (mesma versão)
Obs: apagar scripts/mkepe.py antes

# Patch 173
Mudou: bloco de magma no fundo das cavernas (brilha, queima quem pisa sem agachar)
Testado: 91 passam; rust_only falha por sobra de scripts/mkepe.py (apagar)
Conferir (VIS): cavernas em chunks novos, textura, dano
Obs: aplicar depois do 172

# Patch 172
Mudou: crianças que crescem (1 em 4 pessoas novas); pedido de tronco (falar com tronco na mão: +5 XP)
Testado: 90 passam; rust_only falha por sobra de scripts/mkepe.py (apagar)
Conferir (VIS): tamanho das crianças, entrega do tronco
Obs: aplicar depois do 171

# Patch 171
Mudou: barra de mana; cura (agachar + botão direito com graveto); profissão na fala; praça com quadrado partido nas ruínas
Testado: 89 passam; rust_only falha por sobra de scripts/mkepe.py (apagar)
Conferir (VIS): mana, cura, conversa, ruínas em chunks novos
Obs: aplicar depois do 170

# Patch 170
Mudou: ruínas modernas (quarteirões raros de prédios e casas destruídos; folhas como musgo)
Testado: 118 passam
Conferir (VIS): explorar chunks novos
Obs: aplicar depois do 169

# Patch 168
Mudou: receitas de tijolo e bloco de neve (bola de neve, argila, tijolo)
Testado: 117 passam
Conferir (VIS): quebrar neve e terra junto da água, assar, fabricar
Obs: aplicar depois do 167

# Patch 167
Mudou: item na mão troca na hora, sem esperar a mão descer
Testado: 115 passam; rust_only falha por sobra de scripts/mkepe.py (apagar)
Conferir (VIS): trocar com rodinha e números
Obs: aplicar depois do 166

# Patch 166
Mudou: o convidado do multiplayer vê as pessoas (posição, olhar, agachar, mão); tocha também com carvão + graveto
Testado: 115 passam; rust_only falha por sobra de scripts/mkepe.py (apagar)
Conferir (VIS): duas máquinas na rede (mesma versão nas duas)
Obs: aplicar depois do 165

# Patch 165
Mudou: a rachadura de quebra segue a forma real do bloco e só aparece nos texels visíveis da textura (laje, escada, galho, folha, planta, tocha)
Testado: 114 passam; rust_only falha por sobra de scripts/mkepe.py (apagar)
Conferir (VIS): quebrar cada formato
Obs: aplicar depois do 164

# Patch 164
Mudou: NPCs não recalculam mais o caminho a cada tick quando não há rota; busca larga de árvore a cada 10 s e de terreno a cada 5 s; cabeça e corpo viram desacelerando
Testado: 113 passam; rust_only falha por sobra de scripts/mkepe.py (apagar)
Conferir (VIS): suavidade e desempenho perto de várias pessoas
Obs: aplicar depois do 163

# Patch 163
Mudou: quebrar o tronco no meio derruba dali para cima (o toco fica); os blocos somem em efeito dominó, do corte para as pontas, com estilhaços
Testado: 113 passam; rust_only falha por sobra de scripts/mkepe.py (apagar)
Conferir (VIS): ritmo do dominó, cortar no meio e no pé, super árvore 2x2
Obs: aplicar depois do 162

# Patch 162
Mudou: relevo com ondulações menores; pedra nas encostas íngremes das montanhas; arbustos por bioma, pedras soltas e bétulas na floresta comum
Testado: 113 passam; rust_only falha por sobra de scripts/mkepe.py (apagar)
Conferir (VIS): andar por chunks novos; ver a emenda com chunks já editados (pode haver degrau)
Obs: aplicar depois do 161

# Patch 161
Mudou: quebrar o pé de uma árvore (survival) quebra a árvore inteira e solta os troncos; folhas da copa somem; construções (tronco sem folhas ou junto de tábuas) e o modo criativo não mudam
Testado: 106 passam; rust_only falha por sobra de scripts/mkepe.py (apagar)
Conferir (VIS): derrubar carvalho, pinheiro e super árvore (2x2)
Obs: aplicar com `rm -f scripts/mkepe.py && ./patch.sh patch-161.zip`

# Patch 160
Mudou: árvores com galhos em 2 grossuras, ponta do tronco afinada e super árvores com tronco 2x2; galho solta o tronco comum; salvo como cerca do 1.12.2
Testado: 113 passam
Conferir (VIS): andar em floresta nova (chunks não editados), olhar e quebrar galhos, sair e reabrir
Obs: aplicar depois do 159

# Patch 159
Mudou: 12 armaduras (ferro, ouro, diamante) com receitas na bancada, ícones, slots por peça, shift para vestir e aba Ferramentas; apagada a sobra scripts/mkepe.py. Ainda não reduzem dano (só há queda, afogamento e fome)
Testado: 112 passam
Conferir (VIS): fabricar, vestir, sair e reabrir
Obs: aplicar com `rm -f scripts/mkepe.py && ./patch.sh patch-159.zip`

# Patch 156
Mudou: graveto (2 tábuas em coluna = 4) e receitas 3x3 das 25 ferramentas na bancada
Testado: todos os testes passam
Conferir (VIS): ícone do graveto, fabricar na bancada, sair e reabrir
Obs: aplicar depois do 155

# Patch 155
Mudou: transição de cor entre biomas com o dobro da largura e manchas mais misturadas; apagada a sobra scripts/mkepe.py
Testado: 105 passam
Conferir (VIS): andar pela divisa de biomas; ver se o carregamento de chunks continua fluido
Obs: aplicar com `rm -f scripts/mkepe.py && ./patch.sh patch-155.zip`

# Patch 154
Mudou: reprodução dos animais (sementes em 2 adultos; filhote cresce em 20 min e não solta nada; filhote não é salvo como filhote); pendências novas
Testado: 79 passam; rust_only falha por sobra de scripts/mkepe.py (apagar)
Conferir (VIS): alimentar e tamanho do filhote

# Patch 153
Mudou: conversa e escolhas no desenho da hotbar (quadrados translúcidos separados, borda clara no escolhido), acima da hotbar; nas falas a lua agora é quadrada
Testado: todos os testes passam
Conferir (VIS): abrir conversa, mouse, teclado e toque
Obs: aplicar depois do 152

# Patch 152
Mudou: ovelha solta 2 carneiros e porquinho-da-índia 1 carne; assam na fornalha e matam a fome; apagado scripts/mkepe.py
Testado: todos os testes passam
Conferir (VIS): derrotar os dois bichos, pegar, assar, comer; aba Materiais do criativo
Obs: aplicar depois do 151 com `rm -f scripts/mkepe.py && ./patch.sh patch-152.zip`

# Patch 150
Mudou: menu de emotes virou uma roda com ícones (aponte com o mouse e clique; rodinha e teclas 1-7; botão direito ou B fecha; indisponíveis ficam apagados); PENDENCIAS.md só com o que falta
Testado: teste novo da roda passa; 1 falha antiga (rust_only, por scripts/mkepe.py)
Conferir (VIS): usar cada emote no jogo
Obs: aplicar depois do 149 com `rm -f scripts/mkepe.py && ./patch.sh patch-150.zip`

# Patch 149
Mudou: bloco Tijolos de Pedregulho (4 pedregulhos na grade 2x2 = 4 blocos; também no criativo)
Testado: todos os testes passam
Conferir (VIS): textura, receita, colocar, sair e reabrir
Obs: aplicar depois do 148 (contém os testes e textura novos)

# Patch 148
Mudou: pessoas nascem sozinhas na grama (1 tentativa por minuto, até 3 por perto); teste de oclusão deixou de falhar; removido scripts/mkepe.py
Testado: todos os testes passam; oclusão 18/18 sob carga
Conferir (VIS): andar pela grama alguns minutos e ver gente chegando
Obs: aplicar depois do 147; apague scripts/mkepe.py (o zip não apaga arquivos)

# Patch 147
Mudou: ESC > Opções > Controles mostra as 10 ações; clicar e apertar a tecla remapeia (ESC cancela); botão Restaurar teclas
Testado: 94 testes passam (inclui layout da tela); 1 falha antiga (occlusion_nao_muda_a_imagem)
Conferir (VIS): remapear pular, voltar ao jogo, reabrir
Obs: aplicar depois do 146

# Patch 146
Mudou: água corrente seca quando perde a origem; o estado é salvo no mundo (agua.txt); removido scripts/mkepe.py
Testado: 94 testes passam, 1 falha antiga (occlusion_nao_muda_a_imagem); rust_only voltou a passar
Conferir (VIS): tapar a entrada de um canal e ver secar; salvar, reabrir e tapar de novo
Obs: aplicar depois do 145 com `rm -f scripts/mkepe.py && ./patch.sh patch-146.zip`; água escorrida antes deste patch continua fonte

# Patch 145
Mudou: água escorre para buracos abertos ao lado ou embaixo (cai sempre; espalha até 7 blocos quando apoiada); também vale para o que o convidado quebra
Testado: 76 testes passam (oclusão fora da rodada; rust_only falha por scripts/mkepe.py)
Conferir (VIS): cavar ao lado do mar e de um lago
Obs: aplicar depois do 144; a água não seca depois que a fonte é tapada

# Patch 144
Mudou: controles remapeáveis por comando no chat (/tecla <acao> <tecla>, /tecla padrao), salvos em teclas.txt
Testado: 75 testes passam, incluindo o dos controles (oclusão fora da rodada; rust_only falha por scripts/mkepe.py); cargo check ARM64 passa
Conferir (VIS): /tecla pular J no jogo; reabrir e ver se continua
Obs: aplicar depois do 143; occlusion_nao_muda_a_imagem segue falhando às vezes (causa não encontrada)

# Patch 143
Mudou: pessoas são salvas no mundo (pessoas.txt: lugar, inventário, obra e vila); ovelha e porquinho-da-índia não somem mais ao reabrir
Testado: 75 testes passam (inclui ida e volta da linha de uma pessoa); rust_only falha por scripts/mkepe.py; cargo check ARM64 passa
Conferir (VIS): /pessoa, sair no meio de uma obra e reabrir; ovelha após reabrir
Obs: aplicar depois do 142

# Patch 142
Mudou: o convidado do multiplayer guarda inventário, vida e fome no próprio aparelho (convidado/<semente>.txt) e recupera ao voltar
Testado: teste multi (sair e entrar de novo) passa; occlusion_nao_muda_a_imagem falha de forma intermitente desde antes; rust_only falha por scripts/mkepe.py
Conferir (VIS): dois aparelhos na rede
Obs: aplicar depois do 141

# Patch 141
Mudou: fome diminui (andar, pular, regenerar); comer carne com botão direito/toque; sem fome não regenera e perde vida até meio coração; fome salva no mundo
Testado: 74 testes passam (rust_only falha por scripts/mkepe.py); cargo check ARM64 do cliente passa
Conferir (VIS): coxinhas diminuindo, comer pelo toque, salvar e reabrir
Obs: aplicar depois do 140

# Patch 140
Mudou: som no Android (efeitos por AAudio; músicas OGG pelo MediaCodec); silencia em segundo plano
Testado: cargo check simulando Android no host (1.75, com ajustes temporários); nada rodado em aparelho
Conferir (VIS): efeitos, música, fone, minimizar
Obs: aplicar depois do 139; exige Android 8+ para ter som

# Patch 139
Mudou: Android com OpenGL ES 2 (padrão) e Vulkan; controles desenhados pelo backend; Vulkan lê transformação/alpha nos campos certos
Testado: cargo check do rc-client com o módulo Android (compilador 1.75 do host, com ajustes temporários); nada rodado em aparelho
Conferir (VIS): GL e Vulkan no celular, minimizar e voltar, controles; Vulkan no PC
Obs: aplicar depois do 138

# Patch 138
Mudou: Android gera APK (apk.sh, chamado pelo build.sh); controles de toque multitoque com joystick; assets copiados para a pasta do app; build.sh evita cache velho do cargo
Testado: rc-platform (módulo Android) passa no cargo check; apk.sh empacota com .so falsa
Conferir (VIS): build real, instalar no celular, controles, menus, desempenho
Obs: aplicar depois do 137; Android ainda sem som

# Patch 137
Mudou: build.sh aceita 32 ou 64 (sozinho ou com o sistema, também no menu: 1 64)
Testado: seleção de alvos conferida com cargo simulado (nada compilado)
Conferir (VIS): compilar de verdade cada alvo na sua máquina
Obs: aplicar depois do 136

# Patch 136
Mudou: ovelha e porquinho-da-índia (ovo, nascimento natural, andar, pastar, dormir); sem som nem item próprios; ícones dos bichos virados de frente
Testado: cargo test --workspace passa
Conferir (VIS): os dois no mundo, andando e deitados à noite
Obs: aplicar depois do 135

# Patch 135
Mudou: corações e coxinhas novos; boneco 3D com a sua skin no inventário; ovos de spawn viram o bicho em 3D; areia e cascalho caem
Testado: cargo test --workspace passa
Conferir (VIS): inventário com o cursor de um lado e do outro; aba Ovos de spawn; cavar embaixo de areia
Obs: aplicar depois do 134

# Patch 134
Mudou: botões de categoria do criativo com relevo de botão; emotes Acenar e Comemorar (B, teclas 6 e 7)
Testado: cargo test --workspace passa
Conferir (VIS): aparência das categorias; acenar/comemorar em 3ª pessoa
Obs: aplicar depois do 133

# Patch 133
Mudou: casas usam uma madeira só; botão direito numa pessoa faz ela falar (inclui a lua destruída); animais deitam e dormem à noite
Testado: cargo test --workspace passa
Conferir (VIS): casa nova inteira de uma madeira; falar com /pessoa; /time set night perto dos animais
Obs: aplicar depois do 132

# Patch 132
Mudou: sombras do sol presas aos pixels 16x dos blocos (só OpenGL; ESC > Opções > Vídeo > Sombras 16x, desligado por padrão); removido scripts/mkepe.py
Testado: testes passam (inclui rust_only); paridade GL x soft 0,21% com sombras desligadas; captura no llvmpipe
Conferir (VIS): FPS com e sem sombras; manhã, meio-dia e fim de tarde
Obs: aplicar com `rm -f scripts/mkepe.py && ./patch.sh patch-132.zip`; sombra cobre ~100 blocos; soft e Vulkan sem sombras

# Patch 131
Mudou: NPCs, animais, jogadores, drops e partículas escondidos pelo terreno não são desenhados; F3 mostra tempo médio de quadro e o pior dos últimos 5 s
Testado: 69 testes passam, rust_only segue falhando
Conferir (VIS): entidades não podem sumir/piscar ao sair de trás de morro ou em buracos; linha FRAME MS no F3
Obs: aplicar depois do 130

# Patch 130
Mudou: OpenGL usa vértice compacto (16 B) e arena por região 8x8 com glMultiDrawElements para as malhas de chunk (gfx/arena.rs, gl.rs)
Testado: testes passam (rust_only segue falhando); gl_arena no llvmpipe: chamadas de desenho ~10x menores, até 7 pixels diferentes em 230400
Conferir (VIS): FPS no F3 na sua GPU; andar bastante e quebrar blocos
Obs: aplicar depois do 129; Vulkan, software e GLES2 seguem no formato antigo

# Patch 129
Mudou: occlusion culling por seção 16³ (como Sodium; game/occlusion.rs); governador (auto) e LOD desligados por padrão e auto:false no options.txt
Testado: 67 testes passam (novo: imagem idêntica no soft com e sem culling), rust_only segue falhando
Conferir (VIS): FPS no F3 em caverna e superfície; quebrar/colocar blocos perto de cavernas no GL/Vulkan

# Patch 128
Mudou: cumprimento (acena, assente com a cabeça, agacha), mesmo durante o trabalho; preso: quebra blocos naturais ou sobe colocando terra/pedra/tábua
Testado: compila; 66 testes passam (novo: buraco, muro de pedra e aceno), rust_only segue falhando
Conferir (VIS): pose do braço no aceno; prender um NPC num buraco
Obs: aplicar depois do 127; não quebra tábuas nem troncos, para não destruir construções

# Patch 127
Mudou: vila (o primeiro NPC define o centro; casas em lotes), poço com água, ruas de terra, ajuda entre vizinhos; faixa colorida e varanda nas casas
Testado: compila; rodar ./teste.sh (teste novo: dois NPCs formam vila); rust_only segue falhando
Conferir (VIS): /pessoa várias vezes no mesmo lugar, em terreno plano
Obs: aplicar depois do 126; poço e casas usam madeira do inventário; a vila não é salva ao fechar o mundo

# Patch 126
Mudou: luz de céu/tocha em jogadores, NPCs, mobs e na mão (pipeline Entity, tocha não escurece à noite); casas com 3 telhados (duas águas, reto, pirâmide) e janelas normais ou largas
Testado: compila; 64 testes de integração passam (novo: casas variadas), rust_only segue falhando
Conferir (VIS): tocha à noite perto de jogador/NPC/mob; formato dos telhados novos; no Vulkan o mundo ainda ignora dia/noite
Obs: aplicar depois do 125

# Patch 125
Mudou: NPCs usam o próprio inventário (machado, tocha, troncos, tábuas); casa com madeiras variadas; torre de tábuas para as partes altas, desmontada depois; constroem agachados; consertam a casa; procuram árvores mais longe
Testado: compila; 63 testes de integração passam, rust_only segue falhando (scripts/mkepe.py)
Conferir (VIS): pulo na torre, descida e troca de bloco na mão
Obs: aplicar depois do 124; laje, escada e tocha gastam 1 tábua cada (simplificado)

# Patch 124
Mudou: casa nova (cantos de tronco, 3 janelas abertas, telhado de duas águas com beiral e tocha dentro); a pessoa dá a volta na obra e coloca cada bloco pelo lado mais próximo
Testado: compila; 63 testes de integração passam (casa completa conferida bloco a bloco), rust_only segue falhando
Conferir (VIS): formato do telhado e das janelas, a volta na obra e dormir dentro
Obs: aplicar depois do 123; a casa pede ~28 troncos (antes 18); os blocos altos são colocados do chão; sem vidro e porta (o jogo não tem)

# Patch 123
Mudou: os blocos que as pessoas quebram caem como item (mesmas regras do jogador; folhas não dropam); elas vão até os troncos e só ganham madeira ao recolher
Testado: compila; 63 testes de integração passam (novo: cortar e recolher 4 troncos no jogo), rust_only segue falhando
Conferir (VIS): /pessoa cortando: item caindo e ela indo buscar; você também consegue pegar antes dela
Obs: aplicar depois do 122; o item some ao ser pego (sem animação até a pessoa)

# Patch 122
Mudou: pessoas reagem a golpes (são empurradas e encaram você; no 3º seguido fogem); param para olhar em volta depois de cada árvore
Testado: compila; 62 testes de integração passam (novo: empurrão e fuga), rust_only segue falhando
Conferir (VIS): bater numa pessoa 1 e 3 vezes, também dormindo
Obs: aplicar depois do 121 (ou do unificado 116-121)

# Patch 121
Mudou: à noite, com a casa pronta, a pessoa entra pela porta e dorme; levanta de manhã; em trajetos longos corre pulando
Testado: compila; 61 testes de integração passam (novo: dormir em casa e acordar), rust_only segue falhando
Conferir (VIS): /pessoa com casa pronta ao anoitecer e ao amanhecer
Obs: aplicar depois do 120

# Patch 120
Mudou: andam em diagonal quando o caminho está livre; cortam o tronco com batidas olhando para ele; na obra olham cada bloco e colocam em ritmo irregular
Testado: compila; 60 testes de integração passam, rust_only segue falhando
Conferir (VIS): acompanhar uma pessoa cortando e construindo
Obs: aplicar depois do 119

# Patch 119
Mudou: pessoas viram a cabeça e o corpo aos poucos; cumprimentam agachando quando você chega perto e olham nos seus olhos; paradas, olham em volta
Testado: compila; 60 testes de integração passam (ampliado: giro suave e cumprimento), rust_only segue falhando
Conferir (VIS): chegar perto de uma pessoa com a casa pronta; observar parada e andando
Obs: aplicar depois do 118

# Patch 118
Mudou: pessoas não ficam mais presas em folhas (abrem caminho batendo, também para descer da copa); olham o bloco que quebram; correm quando o destino está longe
Testado: compila; 60 testes de integração passam (novo: sair de dentro e de cima das folhas), rust_only segue falhando
Conferir (VIS): /pessoa em floresta fechada; movimento da cabeça e do braço ao quebrar
Obs: aplicar depois do 117

# Patch 117
Mudou: depois do último tronco a pessoa quebra as folhas da copa; folhas no terreno não impedem mais a casa e são limpas antes da obra
Testado: compila; 59 testes de integração passam (novo: copa toda quebrada), rust_only segue falhando
Conferir (VIS): /pessoa em floresta: copa sumindo depois do tronco e casa em terreno com folhas
Obs: aplicar depois do 116

# Patch 116
Mudou: pessoas acham caminho (contornam paredes e buracos, sobem degrau, descem até 3, evitam água), nadam em vez de afundar e, no tempo livre, param e olham o jogador perto
Testado: compila; 58 testes de integração passam (novo: contornar parede, cortar árvore atrás dela e olhar o jogador), rust_only segue falhando
Conferir (VIS): /pessoa com parede, buraco ou rio entre ela e as árvores; chegar perto depois da casa pronta
Obs: aplicar depois do 115

# Patch 115
Mudou: pessoas vivas (`/pessoa [homem|mulher]`, até 8): skin aleatória, cortam árvores, constroem casa 5×5 de tábuas e passeiam por perto
Testado: 57 testes de integração passam (novo: pessoa corta 5 árvores e ergue a casa em mundo plano), rust_only segue falhando; não visto dentro do jogo
Conferir (VIS): /pessoa perto de árvores e de um terreno plano; acompanhar até a casa ficar pronta
Obs: aplicar depois do 114; as pessoas não são salvas (as casas sim)

# Patch 114
Mudou: gerador de skins aleatórias de homem e mulher (`/skin <homem|mulher> [semente]`); troca na hora, grava `skin.png` e guarda a anterior em `skin.anterior.png` (só a última)
Testado: 11 testes de rc-game e 56 de integração passam (rust_only segue falhando) (novo: 120 skins válidas e variadas); prévia renderizada fora do jogo; comando não usado dentro do jogo
Conferir (VIS): /skin homem e /skin mulher várias vezes, com F5 e a mão em 1ª pessoa
Obs: aplicar depois do 113

# Patch 113
Mudou: o jogador usa skin no formato Minecraft (64×64 ou 64×32, com 2ª camada), em 3ª pessoa e na mão; nova skin padrão original (assets/skins/padrao.png); `skin.png` na pasta do jogo troca a skin (ao reiniciar). Caixas do modelo iguais; skin "slim" (braço de 3 px) não é suportada. Limite do teste do corpo: 1500 → 3000 triângulos
Testado: 10 testes de rc-game e 56 de integração passam (rust_only segue falhando); prévia renderizada fora do jogo
Conferir (VIS): F5, mão em 1ª pessoa, andar/correr (cotovelos e joelhos), uma skin baixada como skin.png
Obs: aplicar depois do 112; no multiplayer todos aparecem com a skin local

# Patch 112
Mudou: boca do porco refeita (era uma placa solta embaixo do queixo): linha escura e lábio encaixados na cabeça; focinho 0,5 px acima
Testado: 10 testes de rc-game passam; prévia renderizada fora do jogo (parado e mastigando); suíte completa não rodou
Conferir (VIS): porco de frente e de lado, parado, pastando e deitado
Obs: aplicar depois do 111

# Patch 111
Mudou: pixels piscando em boi e porco (faces no mesmo plano; texels sobrando em peças de tamanho quebrado)
Testado: novo teste de faces coplanares (boi e porco, pose reta) passa; 56 testes de integração passam, rust_only segue falhando; visual não conferido
Conferir (VIS): boi e porco de perto e a distância, parados e andando
Obs: aplicar depois do 110

# Patch 110
Mudou: escada de canto (interno e externo) na malha, colisão e mira, calculada pelos vizinhos (sem ids novos nem mudança no save); corrigida a chamada de `mesh` no teste de boi/porco
Testado: Rust 1.97; 56 testes de integração passam, 1 falha já existente (rust_only acusa scripts/mkepe.py)
Conferir (VIS): duas escadas em L (canto de fora e de dentro), de cabeça para baixo, na divisa de chunk
Obs: aplicar depois do 109

# Patch 109
Mudou: modelos de boi e porco refeitos (tronco arredondado, cabeça destacada, pernas afinadas, casco fendido, chifres curvos, orelhas, manchas orgânicas, listra na testa, focinho de porco)
Testado: compila; 8 testes de rc-game passam; prévia renderizada fora do jogo
Conferir (VIS): boi e porco de perto, andando, pastando e deitados
Obs: aplicar depois do 108

# Patch 108
Mudou: mugidos e grunhidos gravados (Freesound via ESC-50, CC0/CC-BY, ver assets/sounds/mobs/CREDITOS.txt) no lugar dos sintetizados
Testado: compila; 8 testes de rc-game passam; áudio não ouvido aqui
Conferir (VIS): ouvir boi e porco parados e apanhando
Obs: aplicar depois do 107; antes de uso comercial, revisar a licença do pacote ESC-50

# Patch 107
Mudou: manchas do boi não trocam mais (e o compasso das animações não pula); pelagem é salva no mundo
Testado: compila; 8 testes de rc-game passam; suíte completa não rodou
Conferir (VIS): vaca parada e andando; sair e voltar ao mundo
Obs: aplicar depois do 106; em save antigo a pelagem pode mudar uma vez

# Patch 106
Mudou: animação de boi e porco: pernas com joelho, caminhada que vira trote na fuga, casco sem patinar, pastar com pescoço até o chão, ruminar, deitar, chicotada de rabo, reação ao golpe
Testado: compila; 7 testes de rc-game passam (novo: não afunda no chão); animação não conferida na tela; suíte completa não rodou
Conferir (VIS): andando, fugindo, pastando, deitado e morrendo
Obs: aplicar depois do 105

# Patch 105
Mudou: boi e porco com textura por texel, malhas do boi, úbere, rabo balançando, rabo enrolado do porco, piscar, orelhas, respiração; mugido e grunhido; fogem de quem bate; longe usam cor lisa
Testado: compila; 6 testes de rc-game passam (suíte completa não rodou; visual e som não conferidos aqui)
Conferir (VIS): aparência de perto e de longe, sons, bater em um e ver a fuga
Obs: aplicar depois do 104

# Patch 104
Mudou: boi e porco refeitos (frente certa, pernas no quadril sem tremer, olhos/orelhas/rabo/cascos, pastam, olham em volta, tombam ao morrer); não voam, boiam na altura certa, não atravessam parede nem uns aos outros
Testado: compila; 6 testes de rc-game passam (suíte completa não rodou)
Conferir (VIS): andar em volta de boi e porco, matar um, colocar vários num cercado e na água
Obs: aplicar depois do 103

# Patch 103
Mudou: bichos, jogadores, drops e partículas fora da tela não montam malha; malha de água pula chunk sem água e lê blocos mais rápido
Testado: compila; bench com hash idêntico; 5 testes de rc-game (suíte completa não terminou aqui)
Conferir (VIS): olhar para cima/baixo e girar perto de bichos e drops (nada deve sumir na borda)
Obs: aplicar depois do 102

# Patch 102
Mudou: ovos de galinha, boi e porco saíram de Materiais para a aba "Ovos de spawn"
Testado: compila; 73 testes passam
Conferir (VIS): aba nova no inventário criativo (ícone do ovo de boi)
Obs: aplicar depois do 101

# Patch 101
Mudou: malha de chunk 5,46→3,85 ms (fila de luz menor, faces enterradas saem cedo); Soft sem roundf
Testado: compila; 72 testes passam; hash do bench idêntico
Conferir (VIS): se voar pelo mundo engasga menos
Obs: aplicar depois do 100; medido numa máquina de 1 núcleo, sem GPU

# Patch 100
Mudou: lajes e escadas sob teto escurecem certo; teto de laje agora bloqueia a luz
Testado: compila; 72 testes passam; GL x soft 0,21%
Conferir (VIS): casa com teto de lajes e escadas
Obs: aplicar depois do 99

# Patch 99
Mudou: 2ª camada da skin (cabelo em relevo, gola/barra e mangas)
Testado: compila; 71 testes passam
Conferir (VIS): F5, frente e costas, andando e agachado
Obs: aplicar depois do 98; semente por mundo e autosave em segundo plano já existiam (salvar ao sair segue direto)

# Patch 98
Mudou: abeto, bétula, selva, acácia e carvalho escuro têm folhas próprias
Testado: compila; 71 testes passam; GL x soft 0,21%
Conferir (VIS): cores das folhas nas árvores e no inventário (aba Enfeites)
Obs: aplicar depois do 97; só chunks gerados de novo mudam

# Patch 97
Mudou: galinhas, bois e porcos nascem sozinhos na grama, em grupos, a 16–40 blocos
Testado: compila; 70 testes passam; GL x soft 0,22% de diferença
Conferir (VIS): explorar e ver a frequência dos animais
Obs: aplicar depois do 96; convidado no multiplayer não gera animais

# Patch 96
Mudou: animais vivos são salvos no mundo (animals.txt); removido scripts/mkepe.py (use tools/mkepe)
Aplicar: `rm scripts/mkepe.py && ./patch.sh patch-96.zip`
Testado: compila; 69 testes passam, 0 falham
Conferir (VIS): criar animais, sair e reabrir o mundo
Obs: vida e corpos no chão não são salvos

# Patch 88
Mudou: fornalha (8 pedregulhos na bancada), tela com entrada/combustível/saída, chama e progresso, bloco aceso, funde pedregulho, ferro, ouro, tronco e frango; conteúdo salvo e cai ao quebrar
Testado: compila; 46 testes passam; rust_only falha (antiga: scripts/mkepe.py)
Conferir (VIS): texturas, luz acesa, tela, salvar e reabrir o mundo
Obs: frente nos 4 lados; conteúdo não sincroniza no multiplayer; sem areia→vidro (não há vidro)

# Patch 87
Mudou: bancada de trabalho (4 tábuas), grade 3x3 ao clicar nela com o botão direito (Shift coloca bloco)
Testado: compila; testes passam, menos rust_only (antiga: scripts/mkepe.py)
Conferir (VIS): textura, tela 3x3, abrir/fechar
Obs: receitas ainda são sem formato; fornalha vem no 88

# Patch 86
Mudou: inventários refeitos no estilo da hotbar (sem painel, slots translúcidos, abas em fileira no topo)
Testado: compila; 44 testes passam; rust_only falha (antiga: scripts/mkepe.py)
Conferir (VIS): layout novo, cliques nas abas e slots

# Patch 85
Mudou: nomes de blocos/itens e aviso de modo de jogo em português
Testado: compila; 44 testes passam; rust_only falha (antiga: scripts/mkepe.py)
Conferir (VIS): nomes na hotbar e no inventário, acentos

# Patch 84
Mudou: itens, ferramentas e plantas na mão como sprite (1ª e 3ª pessoa, poses do vanilla); capim dropa 4 tipos de semente
Testado: compila; 44 testes passam; rust_only falha (antiga: scripts/mkepe.py)
Conferir (VIS): pose dos itens, ícones das sementes
Obs: sementes ainda não plantam

# Patch 83
Mudou: inventário survival e criativo com tema escuro, abas na lateral, destaque do slot, nomes em português
Testado: compila; 43 testes passam; rust_only falha (antiga: scripts/mkepe.py)
Conferir (VIS): layout, abas, textos

# Patch 82
Mudou: partícula de pena usa o sprite do item de pena (tingido pela ave, balança)
Testado: compila; teste da galinha passa
Conferir (VIS): tamanho e aparência

# Patch 76
Mudou: galinha com sons reais (gravações CC0): 6 cacarejos, 3 gritos; cacareja ao decolar
Testado: compila; testes da galinha passam
Conferir (SOM): ouvir no jogo

# Patch 75
Mudou: galinha com textura 16x (texels em todas as partes), voos curtos, pulo de 1 bloco corrigido (o impulso não chegava a 1 bloco), sai de buracos de até 3, senta, abana o rabo, inclina a cabeça
Testado: compila; 3 testes da galinha passam (inclui buracos de 1 a 3)
Conferir (VIS): textura, voo, sentada
