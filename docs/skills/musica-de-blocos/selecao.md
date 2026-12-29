# Seleção natural
Registro do gosto desta pessoa. Ler antes de compor; atualizar depois de cada retorno.

## Ciclo
1. Gerar poucas faixas (3-5). Cada filha parte de uma sobrevivente e muda um ou dois traços.
2. A pessoa diz de quais gostou. Não presumir o motivo; anotar o que as aprovadas têm em comum como hipótese.
3. Sobreviventes viram pais (`exemplos/sobrevivente_*.blc`). Descartadas ficam só na tabela.
4. Traço só vira regra depois de se confirmar em 2 gerações. Se uma filha com o traço cair, rebaixar.
5. Filhas herdam o modo de fazer (timbre, densidade, forma), com motivo e harmonia novos.

## Gerações
| ger | faixa | piano lidera | acompanhamento | mic | tom/compasso | veredito |
|---|---|---|---|---|---|---|
| 1 | Orvalho na Cerca | sim | rolar + esparso, pad, cordas | 0.6 | D 4/4 | caiu |
| 1 | Caneca Morna | sim | valsa | 0.75 | A 3/4 | **viveu** |
| 1 | Barco Amarrado | não (vidro) | rolar, sino, cordas | 0.4 | Em 4/4 | caiu |
| 1 | Janela do Sótão | não (synth) | pad, moog, dedilhado | 0.2 | Bb 4/4 | caiu |
| 1 | Última Brasa | sim | esparso + rolar, cordas, mellotron no fim | 0.65 | C 4/4 | **viveu** |
| 2 | Colher na Mesa (filha da Caneca) | sim | valsa + esparso | 0.75 | F 3/4 | caiu |
| 2 | Cinza Clara (filha da Brasa) | sim | esparso + rolar, cordas, mellotron | 0.65 | G 4/4 | **viveu** |
| 2 | Chave no Prego (cruzamento) | sim | valsa, cordas, moog | 0.7 | C 3/4 | **viveu** (a pessoa escreveu "9"; entendido como a 8, confirmar) |
| 3 | Degrau de Pedra | sim | arpejo escrito contínuo | 0.65 | D 4/4, 76 | não escolhida |
| 3 | Pão no Forno | sim | arpejo escrito contínuo | 0.65 | A 3/4, 84 | não escolhida |
| 3 | Fim de Chuva | sim | arpejo escrito contínuo | 0.65 | G 4/4, 72 | **viveu** (a melhor) |

## Retorno após a geração 2
"Ainda não está perto do C418; se inspire nas partituras dele."

## Teste da geração 3 (de análises publicadas, sem copiar notas)
Hooktheory e sites de MIDI, valores aproximados: Wet Hands, Sweden e Subwoofer Lullaby em tom maior, 72-88 bpm, melodia quase toda diatônica (99-100%) e com muitas notas do acorde, acordes com 7ª e add9, trechos que se repetem.
- Mão esquerda em arpejo aberto e constante (escrita em `piano.2`, não `mao`).
- Laço de 2 acordes na seção A; sem empréstimos.
- Melodia simples, repetida.
- Os avisos de densidade e silêncio da `critica` aparecem por causa da mão esquerda: esperado neste teste.
Isso contradiz receitas do SKILL.md (poucas notas, sem arpejo contínuo): decidir pelo veredito.

## Hipóteses (geração 1, só 5 amostras)
- Piano real na frente; vidro ou synth como voz principal caíram.
- `mic` entre 0.65 e 0.75.
- Poucas notas: `valsa` ou `esparso` na abertura; synth e flauta só como visita, perto do fim.
- Ponto fraco: Orvalho também era de piano e caiu, então piano sozinho não explica.

## Retorno após a geração 3
"A 11 foi a melhor, mas todas têm problema de volume em cada instrumento, sem harmonia."
Medido: amostras de piano variando até 9 dB entre notas; baixo e mão esquerda acima da melodia em algumas faixas; cordas e flauta perto demais.
Corrigido em `scripts/blocos.py`: piano nivelado por nota, mixagem por camada (tabela `MIX`), EQ de referência mais suave. Ajustar volume em `MIX`, não nas partituras. Aguardando o ouvido da pessoa.

## Retorno após a remixagem
Ficou com Fim de Chuva, Caneca Morna e Chave no Prego. Pediu: começar devagar, ir aumentando como no Minecraft e depois diminuir.
Regra pedida pela pessoa (vale já, não é hipótese): toda faixa tem arco.
- Cabeçalho `arco: 0:-13 .18:-9 .42:-4 .62:0 .74:0 .88:-7 1:-18` (fração da faixa : dB).
- A forma acompanha: entra uma voz só, camadas somam, ponto alto perto de 2/3, camadas saem.
- Vale sobre a regra "sem clímax" do SKILL.md.

## Retorno após o arco
Gostou de Fim de Chuva e Chave no Prego. Pediu para remover o ruído de fundo.
Regra (vale já): som limpo, sem chiado de fita nem microfone ruim. `render` zera `mic` e `tape`; só com `ruido: sim` eles voltam. Isso vale sobre as receitas do SKILL.md e sobre a hipótese antiga de `mic` 0.65-0.75.

## Retorno após a limpeza
Favorita atual: Chave no Prego (limpa). Pediu um compilado nesse estilo. Molde (`exemplos/sobrevivente_favorita_chave.blc`): 3/4, ~68 bpm, piano em valsa, cordas e sub na B, pad e moog no alto, C com bVI e iv emprestado, arco, som limpo.
Filhas do compilado (`compilado_chave_2..5`): aguardando veredito.
