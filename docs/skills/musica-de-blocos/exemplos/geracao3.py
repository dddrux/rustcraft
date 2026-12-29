# mao esquerda escrita: arpejo aberto e constante, um desenho por acorde
V={'Gmaj7':'G2 D3 B3 F#4','Dmaj9':'D2 A2 E3 F#3','Em9':'E2 B2 F#3 G3','F#m7':'F#2 C#3 A3 E4','Bm7':'B1 F#2 D3 A3',
'Dmaj7':'D2 A2 F#3 C#4','Amaj7':'A1 E2 C#3 G#3','F#m9':'F#2 C#3 G#3 A3','Bm9':'B1 F#2 C#3 D3','Esus4':'E2 B2 A3 B3',
'Cmaj7':'C2 G2 E3 B3','Am9':'A1 E2 B2 C3','Dsus4':'D2 A2 G3 A3'}
def lh(chords,meter):
    out=[]
    for i,c in enumerate(chords):
        a,b,x,y=V[c].split()
        seq=[a,b,x,y,x,b,x,b] if meter==4 else [a,b,x,y,x,b]
        out.append(' '.join(f'{n}:.5@{(44 if j==0 else 33+(j==3)*5+(i%2)*2)}' for j,n in enumerate(seq)))
    return ' | '.join(out)
def song(name,title,bpm,meter,key,seed,motifs,secs,form):
    t=f'title: {title}\nbpm: {bpm}\nmeter: {meter}\nkey: {key}\nseed: {seed}\nmic: 0.65\ndark: 0.66\nreverb: 0.4\nrubato: .009\n\n'
    t+=''.join(f'motivo {k} = {v}\n' for k,v in motifs.items())
    for s,(ch,left,tr) in secs.items():
        t+=f'\nsecao {s}\nacordes: {" | ".join(ch)}\n'
        if left: t+=f'piano.2: {lh(ch,meter)}\n'
        t+=''.join(f'{k}: {v}\n' for k,v in tr.items())
    open(name+'.blc','w').write(t+f'\nforma: {form}\n')
R4='r:4'; R3='r:3'
loop=['Gmaj7','Dmaj9']*4
song('09_degrau_de_pedra','Degrau de Pedra',76,4,'D major',83,
 {'a':'r:1 F#5:1@54 A5:1@58 E5:1@48','b':'F#5:2@52 r:1 D5:1@44','c':'r:1 B4:1@48 D5:1@52 E5:1@50','d':'A4:3@46 r:1'},
 {'I':(loop[:4],True,{}),
  'A':(loop,True,{'piano':'$a | $b | $c | $d | $a | $b | $c | r:4'}),
  'B':(['Em9','F#m7','Gmaj7','Dmaj9','Em9','F#m7','Gmaj7','Gmaj7'],True,{'piano':'r:2 G5:2@54 | $b | $c | $d | r:2 G5:1@52 B5:1@56 | A5:3@52 r:1 | $c | r:4','cordas':'G4:4@32 | A4:4 | B4:4 | A4:4 | G4:4 | A4:4 | B4:4 | B4:4'}),
  'C':(['Gmaj7','Dmaj9','Gmaj7','Dmaj9'],False,{'pad':'hold','piano':'$a | $b | r:4 | F#5:4@36'})},
 'I+p A A B A B-cordas A C+p')
w=['Dmaj7','Amaj7']*4
song('10_pao_no_forno','Pao no Forno',84,3,'A major',89,
 {'a':'C#5:2@52 E5:1@48','b':'G#5:2@56 E5:1@44','c':'F#5:1@52 E5:1@48 C#5:1@46','d':'B4:3@44'},
 {'I':(w[:4],True,{}),
  'A':(w,True,{'piano':'$a | $b | $c | r:3 | $a | $b | $c | $d'}),
  'B':(['F#m9','Dmaj7','Amaj7','Esus4','F#m9','Dmaj7','Bm9','Esus4'],True,{'piano':'r:1 A5:2@56 | $c | G#5:3@50 | $d | r:1 A5:1@54 B5:1@56 | A5:2@52 F#5:1@46 | $c | r:3','cordas':'A4:3@32 | A4:3 | G#4:3 | A4:3 | A4:3 | A4:3 | F#4:3 | A4:3'}),
  'C':(['Dmaj7','Amaj7','Dmaj7','Amaj7'],False,{'pad':'hold','piano':'$a | $b | r:3 | E5:3@34'})},
 'I+p A A B A A B C+p')
v=['Cmaj7','Gmaj7']*4
song('11_fim_de_chuva','Fim de Chuva',72,4,'G major',97,
 {'a':'r:.5 E5:1.5@52 D5:1@48 B4:1@46','b':'D5:2@52 r:1 F#5:1@48','c':'r:.5 G5:1.5@56 E5:2@48','d':'D5:3@44 r:1'},
 {'I':(v[:4],True,{}),
  'A':(v,True,{'piano':'$a | $b | $c | $d | $a | $b | $c | r:4'}),
  'B':(['Am9','Bm7','Cmaj7','Dsus4','Am9','Bm7','Cmaj7','Dsus4'],True,{'piano':'$c | $d | r:1 B5:2@56 G5:1@48 | A5:3@50 r:1 | $c | $d | $a | r:4','cordas':'C5:4@32 | D5:4 | E5:4 | D5:4 | C5:4 | D5:4 | E5:4 | D5:4'}),
  'C':(['Cmaj7','Gmaj7','Cmaj7','Gmaj7'],False,{'pad':'hold','moog':'C2:4@36 | G1:4 | C2:4 | G1:4','mellotron':'r:4 | $a | $c | D5:4@36'})},
 'I+p A A B A B C A-cordas C+pp-moog')
