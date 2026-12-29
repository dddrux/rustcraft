ARCO='0:-13 .18:-9 .42:-4 .62:0 .74:0 .88:-7 1:-18'
def faz(n,title,key,bpm,seed,mot,A,B,C,cordas,moogC,moogD,fim,extra):
    a,b,c=mot; x,y=extra
    mel=f'$c | $b | r:3 | $a | {x} | {y}'
    s=f'title: {title}\narco: {ARCO}\nbpm: {bpm}\nmeter: 3\nkey: {key}\nseed: {seed}\ndark: 0.66\nreverb: 0.4\nmotivo a = {a}\nmotivo b = {b}\nmotivo c = {c}\n'
    s+=f'\nsecao A\nacordes: {A}\nmao: valsa\npiano: $a | r:3 | $b | r:3 | $c\n'
    s+=f'\nsecao B\nacordes: {B}\nmao: valsa\nbaixo: hold\ncordas: {cordas}\npiano: {mel}\n'
    s+=f'\nsecao C\nacordes: {C}\npad: hold\nmoog: {moogC}\npiano: r:3 | $a | r:3 | {fim[0]} | {fim[1]}\n'
    s+=f'\nsecao D\nacordes: {B}\nmao: valsa\nbaixo: hold\ncordas: {cordas}\npad: hold\nmoog: {moogD}\npiano: {mel}\n'
    s+='\nforma: A-mao A B-cordas-baixo A B D D A-mao C\n'
    open(f'c{n}.blc','w').write(s)
def m(notes,v): return ' | '.join(f'{p}:3@{v}' for p in notes.split())
def bass(notes): return ' | '.join(f'{p}:3@38' for p in notes.split())
faz(2,'Balde no Poco','F major',66,101,('r:.5 A4:.5@48 G5:2@57','E5:1@50 C5:.5@42 G4:1.5@46','r:1 F5:.5@46 E5:.5@48 C5:1@48'),
 'Fmaj7 | Bbmaj7/F | Fmaj7 | Dm9 | Bbmaj7','Gm9 | Am7 | Bbmaj7#11 | Fmaj9 | Bbmaj7 | C7sus4','Dbmaj7 | Fmaj9 | Dbmaj7 | Bbm6 | Fmaj9',
 m('Bb3 C4 D4 E4 F4 G4',34),bass('Db2 F2 Db2 Bb1 F2'),bass('G1 A1 Bb1 F2 Bb1 C2'),('r:1 Db4:1@44 G4:1@42','E4:3@34'),('r:1 D5:1@44 A5:1@50','r:.5 G5:1.5@48 F5:1@42'))
faz(3,'Lenha no Canto','G major',70,103,('r:.5 D5:1@50 B5:1.5@56','A5:1.5@52 F#5:.5@42 D5:1@46','r:1 E5:1@48 B4:1@46'),
 'Gmaj7 | Cmaj7/G | Gmaj7 | Em9 | Cmaj7','Am9 | Bm7 | Cmaj7#11 | Gmaj9 | Cmaj7 | Dsus4','Ebmaj7 | Gmaj9 | Ebmaj7 | Cm6 | Gmaj9',
 m('C4 D4 E4 F#4 G4 A4',34),bass('Eb2 G1 Eb2 C2 G1'),bass('A1 B1 C2 G1 C2 D2'),('r:1 Eb4:1@44 A4:1@42','F#4:3@34'),('r:1 E5:1@44 B5:1@50','r:.5 A5:1.5@48 G5:1@42'))
faz(4,'Sal na Janela','D major',64,107,('r:.5 F#4:.5@46 C#5:2@56','B4:1@50 A4:.5@42 E4:1.5@46','r:1 D5:.5@46 E5:.5@50 F#5:1@48'),
 'Dmaj7 | Gmaj7/D | Dmaj7 | Bm9 | Gmaj7','Em9 | F#m7 | Gmaj7#11 | Dmaj9 | Gmaj7 | Asus4','Bbmaj7 | Dmaj9 | Bbmaj7 | Gm6 | Dmaj9',
 m('G3 A3 B3 C#4 D4 E4',34),bass('Bb1 D2 Bb1 G1 D2'),bass('E2 F#2 G1 D2 G1 A1'),('r:1 Bb4:1@44 E5:1@42','C#5:3@34'),('r:1 B4:1@44 F#5:1@50','r:.5 E5:1.5@48 D5:1@42'))
faz(5,'Luz no Curral','A major',68,109,('r:.5 C#5:.5@48 B5:2@56','G#5:1@50 E5:.5@42 B4:1.5@46','r:1 A4:1@46 F#5:1@50'),
 'Amaj7 | Dmaj7/A | Amaj7 | F#m9 | Dmaj7','Bm9 | C#m7 | Dmaj7#11 | Amaj9 | Dmaj7 | Esus4','Fmaj7 | Amaj9 | Fmaj7 | Dm6 | Amaj9',
 m('D4 E4 F#4 G#4 A4 B4',34),bass('F2 A1 F2 D2 A1'),bass('B1 C#2 D2 A1 D2 E2'),('r:1 F4:1@44 B4:1@42','G#4:3@34'),('r:1 F#5:1@44 C#6:1@46','r:.5 B5:1.5@46 A5:1@42'))
