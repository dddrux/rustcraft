---
name: musica-de-blocos
description: Compõe e renderiza música ambiente original na estética da trilha de Minecraft (C418), sem soar genérica. Use ao pedir música estilo Minecraft, C418, lo-fi ambiente, piano calmo para jogo ou trilha contemplativa.
---
# Música de Blocos

Compor original em `.blc`, criticar, renderizar (WAV/MP3/MIDI). Requer Python + numpy; MP3 só com ffmpeg.
**Nunca** transcrever ou parafrasear faixas do C418 ou da trilha do jogo: imitar a linguagem, não as notas. Não dar à faixa o nome de uma delas.

## A experiência
A música não narra nem pede atenção: aparece enquanto a pessoa faz outra coisa, fica alguns minutos e some. Sensação: solidão boa, nostalgia sem drama, manhã em um lugar enorme e vazio. Parentes: Satie, Eno (ambient), piano de feltro.

- **Espaço**: o silêncio é material. Melodia entra tarde, para, volta. Reverb longo, fim que se dissolve.
- **Célula**: um motivo de 2-4 notas, lembrável, que volta deslocado, transposto ou esticado. Sem refrão, clímax, bateria ou virada.
- **Harmonia**: maj7, maj9, add9, sus; lídio e maior com um empréstimo pontual. Poucos acordes, ritmo harmônico lento (1 por compasso ou menos). Terminar sem "resolver demais".
- **Cor**: melodia pousa em 7ª, 9ª, #11. Saltos abertos (5ª, 6ª) e depois passo.
- **Forma**: constrói-se ligando e desligando camadas; uma seção B muda a luz (mediante, pedal), não a energia.
- **Timbre**: poucos por vez, escuro, com leve instabilidade de fita.

## Como o C418 trabalhou (entrevistas)
- Piano inspirado numa gravação com microfone ruim sobre o instrumento, depois muito processado → `mic`.
- Cerca de 80% eletrônico, 20% acústico; Ableton, plugins, Moog (baixo), Prophet, Virus. Não fazer só piano → `suave orgao moog pad vidro`.
- Mellotron de fita, bamboleante e amador, nos discos → `mellotron`.
- Referências: Eno, Vangelis, Steve Reich (laços que se deslocam).
- A música não deve revelar o que o jogador faz (caverna, casa, luta, noite); toca raramente, com silêncio longo antes e depois.
- No álbum, as faixas do jogo foram estendidas em duas partes com uma pausa curta → `pausa:6` na forma.

Fontes: Red Bull Music Academy (2015), Vice, Twenty Thousand Hertz.

## Máxima fidelidade: usar referência
Se a pessoa anexar faixas que ela possui, medir e aproximar (só estatísticas; não transcrever notas):
```
python3 scripts/blocos.py perfil ref1.mp3 ref2.mp3 -o perfil.json
python3 scripts/blocos.py render faixa.blc --ref perfil.json -o saida
python3 scripts/blocos.py comparar saida/faixa.wav perfil.json
```
Ajustar densidade, camadas, `dark`, `mic` e `reverb` pelo relatório. Uma faixa de piano e uma de synth têm perfis diferentes: não misturar. Sem referência, oferecer isso uma vez à pessoa.

Piano: amostras reais em `assets/piano/` (Salamander, CC BY 3.0, crédito em CREDITOS.txt; citar se a música for publicada). Precisa de ffmpeg, senão usa o sintetizado.

## Instrumentos
Amostras reais: piano (Salamander), cordas, dedilhado=harpa, mellotron=flauta com fita, sino=celesta, vidro=piano elétrico (FluidR3, CC BY 3.0). `voz`, `violao`, `synth_a` (CC0). Os demais são sintetizados. Se a pessoa disser que um instrumento soa mal, rodar `blocos.py mostruario -o saida`, mandar o MP3 com os minutos e trocar só o apontado. Não são os instrumentos do C418: não prometer timbre idêntico.
Para trocar um timbre, pôr amostras que a pessoa tenha direito de usar em `assets/<instrumento>/C4.wav, E4.wav...` (vale para cordas, mellotron, dedilhado, sino, vidro). Nunca recortar amostras das faixas do C418.

## Arco medido numa faixa longa de piano e synth
Perfil pronto: `--ref assets/perfis/longa_piano_synth.json` (só estatísticas). Usar em faixas longas com as duas partes; não em piano solo.

Medições (~4min40, ~55 bpm sentido): volume -18,6 dB, largura 0,65, muito escuro (energia em 60-500 Hz; acima de 4 kHz quase nada), 1/3 do tempo quase em silêncio.
1. 0-45s: nasce do nada, só notas sustentadas e esparsas (`+ppp`, `+pp`).
2. 45-145s: piano em pulso constante, baixo que caminha por graus; um véu agudo incha perto do fim (`brilho`).
3. ~20s quase vazios com um único tom pulsando (`pulsar`).
4. ~100s bem mais cheios e um pouco mais claros: camadas de synth, grave pulsado (`mao: batida`), duas quedas breves a silêncio (`pausa:2`).
5. ~12s sumindo (`+p`, `+pp`).
Modelo: `exemplos/poeira_no_parapeito.blc` (forma, não notas).

## Parâmetros do Volume Alpha (medições de terceiros, aproximadas e divergentes entre sites)
- Tons frequentes: C, D, A maior; também Mi menor, Si menor. Maior simples é tão típico quanto lídio.
- Andamento sentido: 55-90 (sites que marcam 110-150 estão contando em dobro).
- Duração: de cerca de 1 min (piano solo) a mais de 4 min.
- Traço recorrente em análises: baixo ou voz interna que desce por semitons sob um acorde parado, e o iv menor emprestado. Usar o recurso com progressão própria.

## Três receitas
1. **Piano solo frágil**: `mao: esparso/rolar`, começa `+longe` e depois fica perto; 1-2 min é aceitável (ignorar o aviso de duração); `mic: 0.8`, um `triangulo` quase inaudível uma vez.
2. **Synth distante**: `suave` + `orgao` + `dedilhado` + `moog`, meio andamento, `mic: 0.2`, `delay: 0.25`.
3. **Longa em duas partes**: parte A com piano e cordas, `pausa:8`, parte B com o mesmo motivo (`$p*2`) em synth.

Laço à Reich: duas faixas com motivos de durações diferentes (ex. 5 e 6 tempos) repetidos, que vão se desencontrando.

## Seleção natural (ler antes de compor)
Ler `selecao.md`: o gosto da pessoa vence as receitas e o sorteio de `dados`. Depois de cada retorno dela, atualizar a tabela e as hipóteses e reempacotar a skill. As sobreviventes em `exemplos/sobrevivente_*.blc` podem ser cruzadas e mutadas (são composições próprias).

Com tempo limite por comando (ex. 300 s), renderizar 1-2 faixas por chamada: cada uma leva de 1 a 2 min.

## Fluxo
1. `python3 scripts/blocos.py dados` sorteia tom, compasso, lugar, gesto, harmonia e timbre. Serve para fugir do hábito (C ou F, 4/4, 70 bpm, arpejo subindo). O pedido do usuário vence o sorteio.
2. Antes de notas, uma frase: *que lugar é, que hora, o que a pessoa está fazendo*. Ela decide registro e densidade.
3. Escrever o motivo, cantá-lo mentalmente, só então harmonizar. Testar o mesmo motivo sobre outro acorde.
4. `critica faixa.blc`: corrigir `ERRO` sempre; os avisos são conselhos, ignorar só com motivo.
5. `render faixa.blc -o saida` e entregar o MP3, com 1-2 frases sobre a peça. Você não ouve o áudio: diga isso se perguntarem pela qualidade sonora e ajuste pelo retorno da pessoa.

## Antigenérico (rever à mão)
- A 1ª ideia é a genérica: escreva 3 motivos e use o que tem um ritmo torto ou um intervalo inesperado.
- Nada de arpejo contínuo do início ao fim, frases sempre de 4, melodia começando no tempo 1, final na tônica longa.
- Uma única surpresa por peça (um acorde emprestado, um compasso a mais, um timbre que só toca uma vez).
- Cortar 30% das notas e ver se melhora.
- Título concreto e pequeno, não "Sonhos" ou "Jornada".

## Formato `.blc`
```
title: Nome          # cabeçalho: title bpm meter key(ex. "D major") seed
mic: 0.5             # 0 limpo - 1 microfone ruim; delay: .18 (eco); rubato: .012
dark: 0.5            # 0 claro - 1 abafado; reverb: .38; tape: 1 (0 = limpo); tail: 8
motivo p = r:.5 D5:1@54 Bb4:1.5
secao A
acordes: Ebmaj7 | F/Eb Gm9      # | separa compassos; vários no compasso dividem o tempo
pad: hold                       # acordes sustentados
baixo: hold
mao: valsa                      # rolar | esparso | valsa | pulso | brotar | batida
piano: $p | r:3                 # piano sino vidro cordas pad sub suave orgao moog dedilhado mellotron triangulo pulsar brilho
piano.2: [G3 D4]:3@40 | r:3     # sufixo = segunda voz
forma: A A-pad B A-mao          # -nome desliga camada; +longe abafa e afasta; pausa:6 = silêncio; +ppp +pp +p +f = volume da seção
```
Nota `C#5:1.5@60` = altura:tempos@força (tempos padrão 1, força 62). `[C4 G4]:3` acorde, `r:2` pausa. `$p^2` sobe 2 graus do tom, `$p*2` dobra a duração. `|` na melodia faz o programa conferir o compasso. Acordes: maior (sem sufixo) m 7 maj7 maj9 maj7#11 m7 m9 m11 add9 madd9 sus2 sus4 7sus4 6 m6 69 dim m7b5, com `/baixo`.
`valsa` é para compasso 3; `pulso` fica mecânico fácil, usar pouco.

Em `exemplos/`, os que não são `sobrevivente_*` mostram só o formato; não reaproveitar o material deles.

## Modo "dentro do jogo"
`python3 scripts/blocos.py sessao a.wav b.wav -o sessao.wav --gap 30 180`: ordem aleatória com longos silêncios entre faixas, como no jogo. Para um álbum, variar tom, timbre e densidade entre as faixas e deixar uma quase vazia.
