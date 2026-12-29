#!/usr/bin/env python3
"""blocos.py - compor, criticar e renderizar trilhas ambientes (estética Minecraft/C418).
uso: blocos.py {dados [seed] | critica f.blc | render f.blc [-o pasta] | sessao a.wav b.wav ... [-o s.wav] | perfil ref.mp3 ... [-o p.json] | comparar minha.wav p.json}  (render aceita --ref p.json)}"""
import sys, re, os, random, wave, struct, subprocess, shutil, argparse
import numpy as np

SR = 44100
NOTE = dict(C=0, D=2, E=4, F=5, G=7, A=9, B=11)
MODES = {'major':[0,2,4,5,7,9,11],'ionian':[0,2,4,5,7,9,11],'dorian':[0,2,3,5,7,9,10],
 'phrygian':[0,1,3,5,7,8,10],'lydian':[0,2,4,6,7,9,11],'mixolydian':[0,2,4,5,7,9,10],
 'minor':[0,2,3,5,7,8,10],'aeolian':[0,2,3,5,7,8,10]}
QUAL = {'':[0,4,7],'m':[0,3,7],'maj7':[0,4,7,11],'maj9':[0,4,7,11,14],'maj7#11':[0,4,7,11,18],
 'm7':[0,3,7,10],'m9':[0,3,7,10,14],'m11':[0,3,7,10,14,17],'7':[0,4,7,10],'add9':[0,4,7,14],
 'madd9':[0,3,7,14],'sus2':[0,2,7],'sus4':[0,5,7],'7sus4':[0,5,7,10],'6':[0,4,7,9],'m6':[0,3,7,9],
 '69':[0,4,7,9,14],'dim':[0,3,6],'m7b5':[0,3,6,10]}

def pc(s): return (NOTE[s[0]] + s.count('#') - s[1:].count('b')) % 12
def midi(s):
    m = re.fullmatch(r'([A-G][#b]?)(-?\d)', s)
    if not m: raise ValueError(f'nota inválida: {s}')
    n = m[1]; return 12*(int(m[2])+1) + NOTE[n[0]] + n.count('#') - n[1:].count('b')
def chord(s):
    m = re.fullmatch(r'([A-G][#b]?)([^/]*)(?:/([A-G][#b]?))?', s)
    if not m or m[2] not in QUAL: raise ValueError(f'acorde desconhecido: {s} (qualidades: {", ".join(q or "maior" for q in QUAL)})')
    r = pc(m[1]); return r, QUAL[m[2]], pc(m[3]) if m[3] else r

# ---------------- partitura ----------------
def parse(path):
    song = dict(title='sem titulo', bpm=70.0, meter=4, key='C major', seed=1, reverb=.38, tape=1.0, dark=.5, tail=8.0, mic=.25, delay=.18, rubato=.012)
    motifs, secs, cur, form = {}, {}, None, []
    for ln, raw in enumerate(open(path, encoding='utf-8'), 1):
        line = raw.strip()
        if not line or line.startswith('#'): continue
        if line.startswith('motivo '):
            k, v = line[7:].split('=', 1); motifs[k.strip()] = v.strip(); continue
        if line.startswith('secao '):
            cur = line[6:].strip(); secs[cur] = dict(chords=[], tracks={}); continue
        k, sep, v = line.partition(':'); k, v = k.strip(), v.strip()
        if not sep: raise ValueError(f'linha {ln}: esperado "chave: valor"')
        if k == 'forma': form = v.split(); cur = None
        elif cur is None:
            song[k] = type(song[k])(v) if k in song else v
        elif k == 'acordes': secs[cur]['chords'] += [b.split() for b in v.split('|') if b.strip()]
        else: secs[cur]['tracks'][k] = (secs[cur]['tracks'].get(k, '') + ' | ' + v).strip(' |')
    if not form: form = list(secs)
    return song, motifs, secs, form

def scale_of(key):
    t, m = key.split(); return pc(t), MODES[m]
def diatonic(n, steps, key):
    t, sc = scale_of(key)
    full = [12*o + t + i for o in range(-1, 10) for i in sc]
    i = min(range(len(full)), key=lambda j: abs(full[j]-n))
    return full[i+steps] + (n-full[i])

TOK = re.compile(r'\$\w+(?:\^-?\d+)?(?:\*[\d.]+)?|\[[^\]]+\](?::[\d.]+)?(?:@\d+)?|\||[^\s|]+')
def events(text, motifs, song, shift=0, stretch=1.0, depth=0):
    """-> (lista [(inicio, dur, midi, vel)], duração, posições das barras)"""
    t, out, bars = 0.0, [], []
    for tok in TOK.findall(text):
        if tok == '|': bars.append(t); continue
        if tok[0] == '$':
            m = re.fullmatch(r'\$(\w+)(?:\^(-?\d+))?(?:\*([\d.]+))?', tok)
            if depth > 4 or m[1] not in motifs: raise ValueError(f'motivo inválido: {tok}')
            ev, d, _ = events(motifs[m[1]], motifs, song, shift+int(m[2] or 0), stretch*float(m[3] or 1), depth+1)
            out += [(t+a, b, c, v) for a, b, c, v in ev]; t += d; continue
        m = re.fullmatch(r'(\[[^\]]+\]|[^:@]+)(?::([\d.]+))?(?:@(\d+))?', tok)
        if not m: raise ValueError(f'token inválido: {tok}')
        d = float(m[2] or 1)*stretch; v = int(m[3] or 62)
        if m[1] != 'r':
            for i, n in enumerate(m[1].strip('[]').split()):
                x = midi(n); x = diatonic(x, shift, song['key']) if shift else x
                out.append((t+i*.04, d, x, v))
        t += d
    return out, t, bars

def voice(ch, prev):
    """voicing com condução de vozes: cada nota na oitava mais próxima do centro anterior"""
    r, iv, _ = ch
    ints = [i for i in iv if not (len(iv) > 4 and i == 7)]
    center = sum(prev)/len(prev) if prev else 59
    center = center*.7 + 59*.3
    return sorted(int(p + 12*round((center-p)/12)) for p in [(r+i) % 12 for i in ints])

# padrões: (posição em fração do acorde, índice da voz, -1 = baixo, duração em fração)
PATTERNS = {
 'rolar':  [(0,-1,1),(.125,0,.87),(.25,1,.75),(.375,2,.6),(.625,3,.37),(.75,1,.25)],
 'esparso':[(0,-1,1),(.375,1,.6),(.375,2,.6)],
 'valsa':  [(0,-1,1),(.333,0,.6),(.333,1,.6),(.667,2,.33),(.667,3,.33)],
 'pulso':  [(i/8, [-1,1,2,1,0,1,2,1][i], .25) for i in range(8)],
 'batida': [(i/8,-1,.1) for i in range(8)]+[(0,0,.5),(0,1,.5),(.5,2,.5),(.5,1,.5)],
 'brotar': [(0,-1,1),(.04,0,.96),(.08,1,.92),(.12,2,.88),(.16,3,.84)]}

def accompany(kind, style, bars, meter, rng):
    out, t, prev = [], 0.0, None
    for bar in bars:
        d = meter/len(bar)
        for name in bar:
            ch = chord(name); v = prev = voice(ch, prev); bass = 36 + ch[2] + (12 if ch[2] < 9 else 0)
            if kind == 'pad': out += [(t, d*1.05, n, 45) for n in v]
            elif kind == 'baixo': out.append((t, d, bass - (12 if bass > 52 else 0), 50))
            else:
                if style not in PATTERNS: raise ValueError(f'padrão desconhecido: {style}; use {list(PATTERNS)}')
                for i, (pos, idx, ln) in enumerate(PATTERNS[style]):
                    if i > 1 and style != 'batida' and rng.random() < .1: continue          # respiração: omite notas
                    n = bass if idx < 0 else v[idx % len(v)] + 12*(idx//len(v))
                    out.append((t+pos*d, ln*d, n, (50 if i == 0 else 40) + rng.randint(-5, 5)))
            t += d
    return out, t

def build(path):
    song, motifs, secs, form = parse(path)
    rng = random.Random(song['seed']); meter = song['meter']
    tracks, t0, info, warns = {}, 0.0, [], []
    for item in form:
        name, *mods = re.split(r'(?=[+-])', item)
        if name.startswith('pausa'):                      # pausa ou pausa:8 (tempos)
            t0 += float(name.partition(':')[2] or meter*2); continue
        far = '+longe' in mods
        level = next((g for m, g in (('+ppp', .1), ('+pp', .25), ('+p', .5), ('+f', 1.4)) if m in mods), 1.0)
        if name not in secs: raise ValueError(f'seção "{name}" não existe')
        s = secs[name]; bars = s['chords']; length = len(bars)*meter
        mute = {m[1:] for m in mods if m[0] == '-'}
        for tname, text in s['tracks'].items():
            inst = tname.split('.')[0]
            if tname in mute or inst in mute: continue
            if inst in ('mao', 'pad', 'baixo'):
                ev, d = accompany(inst, text, bars, meter, rng)
            else:
                if inst not in INSTR: raise ValueError(f'instrumento desconhecido: {inst}; use {list(INSTR)}, mao, pad, baixo')
                ev, d, marks = events(text, motifs, song)
                for i, b in enumerate(marks, 1):
                    if min(b % meter, meter - b % meter) > .01:   # nota longa pode cruzar compasso
                        warns.append(f'ERRO compasso {i} de {name}/{tname} desalinhado: barra no tempo {b:g}'); break
                if d > length+.01: warns.append(f'ERRO {name}/{tname} dura {d:g} tempos, a seção tem {length}')
            key = {'mao':'piano', 'baixo':'sub'}.get(inst, inst)
            tracks.setdefault(key, []).extend((t0+a, b, c, v, 'acc' if inst in ('mao','pad','baixo') or (inst == 'piano' and tname != 'piano') else 'mel', far, level) for a,b,c,v in ev)
        info.append((item, t0, length, bars)); t0 += length
    return song, tracks, info, list(dict.fromkeys(warns)), secs, form, t0

# ---------------- crítica ----------------
def critique(path):
    song, tracks, info, w, secs, form, total = build(path)
    spb = 60/song['bpm']; dur = total*spb
    mel = sorted(e for k, v in tracks.items() for e in v if e[4] == 'mel')
    if not 55 <= song['bpm'] <= 96: w.append('andamento fora de 55-96')
    if dur < 120: w.append(f'curta ({dur:.0f}s): o gênero precisa de tempo, mire 2-4 min')
    if mel:
        dens = len(mel)/(total/song['meter'])
        if dens > 4.5: w.append(f'melodia densa ({dens:.1f} notas/compasso): corte metade')
        busy, end = 0, 0
        for a, d, *_ in mel:
            s = max(a, end); end = max(end, a+d); busy += max(0, a+d-s)
        if 1-busy/total < .2: w.append(f'pouco silêncio na melodia ({1-busy/total:.0%}): abra pausas de 1+ compasso')
        if len({e[3] for e in mel}) < 3: w.append('dinâmica chapada: varie @velocidade (40-75)')
        if len(mel) > 12 and sum(abs(a % 1) < .01 and int(a) % song['meter'] == 0 for a, *_ in mel)/len(mel) > .5:
            w.append('melodia presa no tempo 1: antecipe ou atrase entradas')
        col = tot = 0
        for _, t0, ln, bars in info:
            for a, d, n, *_ in mel:
                if t0 <= a < t0+ln:
                    bar = bars[int((a-t0)//song['meter'])]; ch = chord(bar[int(((a-t0) % song['meter'])/song['meter']*len(bar))])
                    tot += 1; col += (n-ch[0]) % 12 not in (0, 3, 4, 7)
        if tot and col/tot < .2: w.append(f'melodia só na tríade ({col/tot:.0%} de cor): use 9ª, 7ª, #11, 6ª')
    else: w.append('sem melodia escrita')
    roots = [chord(c)[0] for s in secs.values() for b in s['chords'] for c in b]
    steps = ''.join(f'{(b-a)%12:x}.' for a, b in zip(roots, roots[1:]))
    for pat, n in [('7.2.8.','I-V-vi-IV'), ('8.7.2.','vi-IV-I-V'), ('9.8.2.','I-vi-IV-V'), ('2.2.8.','ciclo pop menor')]:
        if pat in steps: w.append(f'progressão batida ({n}): troque um acorde (empréstimo modal, mediante, pedal)')
    if len(set(form)) == 1 or any(a == b == c for a, b, c in zip(form, form[1:], form[2:])):
        w.append('forma repetitiva: varie camadas (A-mao, A-pad) ou crie B')
    if len({len(s['chords']) for s in secs.values()}) == 1 and len(secs) > 1:
        w.append('todas as seções têm o mesmo tamanho: considere frase de 3, 5 ou 6 compassos')
    print(f'{song["title"]}: {dur:.0f}s, {total/song["meter"]:.0f} compassos, camadas {sorted(tracks)}')
    print('\n'.join('- '+x for x in w) if w else 'OK: nenhum vício detectado (agora ouça com o gosto, não só com a regra)')
    return w

# ---------------- síntese ----------------
def hz(n): return 440*2**((n-69)/12)
def tl(sec): return np.arange(int(sec*SR))/SR
def fade(x, a=.005, r=.05):
    na, nr = min(int(a*SR), len(x)), min(int(r*SR), len(x))
    x[:na] *= np.linspace(0, 1, na); x[-nr:] *= np.linspace(1, 0, nr); return x

SAMPLES = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'assets', 'piano')
_cache = {}
def loud(x):
    """volume percebido aproximado (dB): o grave pesa menos; só trechos que soam"""
    f = np.fft.rfftfreq(len(x), 1/SR)
    y = np.fft.irfft(np.fft.rfft(x)*(f/150)**2/(1+(f/150)**2), len(x))
    r = np.sqrt((y[:len(y)//4410*4410].reshape(-1, 4410)**2).mean(1)); r = r[r > r.max()*.08]
    return 20*np.log10(np.sqrt((r**2).mean()) + 1e-12)

# volume de cada camada em dB em relação à melodia do piano
MIX = dict(piano=0, mellotron=-4, suave=-4, vidro=-4, piano_acc=-8, cordas=-10, orgao=-12, pad=-13,
           moog=-11, sub=-12, pulsar=-10, brilho=-14, sino=-9, triangulo=-16, dedilhado=-8, voz=-8, violao=-6, synth_a=-6)

def samples():
    """{midi: onda mono} das amostras reais; vazio sem ffmpeg (cai no piano sintetizado)"""
    if not _cache and shutil.which('ffmpeg') and os.path.isdir(SAMPLES):
        from referencia import decode
        for f in os.listdir(SAMPLES):
            m = re.match(r'([A-G]s?\d)v\d\.ogg$', f)
            if m:
                x = decode(os.path.join(SAMPLES, f)).mean(0)[:SR*12]
                start = max(0, int(np.argmax(np.abs(x) > np.abs(x).max()*.02)) - 80)
                _cache[midi(m[1].replace('s', '#'))] = x[start:]
        if _cache:
            alvo = loud(_cache[60][:SR]*(.2/np.abs(_cache[60]).max()))
            for k in _cache: _cache[k] = _cache[k]*10**((alvo - loud(_cache[k][:SR]))/20)
    return _cache

def piano(n, d, v, rs):
    bank = samples()
    if not bank: return piano_synth(n, d, v, rs)
    base = min(bank, key=lambda k: abs(k-n)); src = bank[base]
    ratio = 2**((n-base + rs.normal(0, .008))/12)
    N = int(min((d+1.8)*SR, (len(src)-1)/ratio))
    x = np.interp(np.arange(N)*ratio, np.arange(len(src)), src)
    off = int(d*SR)
    if off < N: x[off:] *= np.exp(-np.arange(N-off)/SR*2.6)   # abafador
    if v < 58: x = lowpass(x, 2200 + v*75)                    # toque de feltro
    return fade(x, .003, .35)

def piano_synth(n, d, v, rs):
    """piano de microfone ruim: inarmônico, decaimento em 2 estágios, martelo, desafinação fixa por tecla"""
    f = hz(n)*(1 + .0016*np.sin(n*12.9898)); t = tl(min(d+2.2, 10)); x = np.zeros_like(t); bright = .3 + v/170
    for k in range(1, 13):
        fk = f*k*np.sqrt(1+.00045*k*k)
        if fk > 8000: break
        r = (.3+.2*k)*(f/260)**.55
        env = .65*np.exp(-t*r*2.6) + .35*np.exp(-t*r*.55)
        amp = bright**(k-1)/k**.6 * (.25+.75*abs(np.sin(np.pi*k/8)))/.55
        for det in (.9993, 1.0007):
            x += amp*env*np.sin(2*np.pi*fk*det*t + rs.random()*.5)
    off = int(d*SR)
    if off < len(x): x[off:] *= np.exp(-(t[off:]-t[off])*2.4)
    m = int(.05*SR)
    thump = np.convolve(rs.standard_normal(m), np.ones(90)/90, 'same')*np.exp(-tl(.05)*90)
    x[:m] += thump*2.2
    return fade(x, .006, .3)*.2

def pad(n, d, v, rs):
    f = hz(n); t = tl(d+2.5); x = np.zeros_like(t)
    for det in (-.004, 0, .0045):
        ph = 2*np.pi*f*(1+det)*t + rs.random()*6
        for k, a in enumerate((1, .32, .14, .06), 1):
            x += a*np.sin(k*ph)*(1 + .3*np.sin(2*np.pi*(.07+.02*k)*t + rs.random()*6))
    return fade(x, min(1.8, d*.5), 2.4)*.035

def cordas(n, d, v, rs):
    f = hz(n); t = tl(d+1.2); x = np.zeros_like(t)
    for det in (-.003, .003):
        ph = 2*np.pi*f*(1+det)*t + .004*f/5*np.sin(2*np.pi*5*t+rs.random()*6)*np.minimum(t, 1)
        for k in range(1, 7): x += np.sin(k*ph)/k**1.6
    return fade(x, min(1.2, d*.6), 1.1)*.06

def sino(n, d, v, rs):
    f = hz(n); t = tl(4)
    x = sum(a*np.sin(2*np.pi*f*r*t)*np.exp(-t*k) for r, a, k in ((1,1,1.1),(2.76,.28,2.8),(5.4,.08,6)) if f*r < 16000)
    return fade(x, .004, .5)*.11

def vidro(n, d, v, rs):   # FM suave, tipo piano elétrico
    f = hz(n); t = tl(min(d+2, 7))
    x = np.sin(2*np.pi*f*t + 1.3*np.exp(-t*2.5)*np.sin(2*np.pi*f*t))*np.exp(-t*.8)
    return fade(x, .01, .8)*.16

def sub(n, d, v, rs):
    f = hz(n); t = tl(d+.8)
    return fade(np.sin(2*np.pi*f*t)+.15*np.sin(4*np.pi*f*t), .4, .8)*.11

def orgao(n, d, v, rs):
    f = hz(n); t = tl(d+1.5); trem = 1 + .12*np.sin(2*np.pi*.8*t + rs.random()*6)
    x = sum(a*np.sin(2*np.pi*f*h*t + rs.random()*6) for h, a in ((1,1),(2,.5),(3,.18),(4,.22),(6,.06)) if f*h < 9000)
    return fade(x*trem, min(.9, d*.4), 1.4)*.045

def dedilhado(n, d, v, rs):   # corda pinçada (Karplus-Strong)
    f = hz(n); p = max(2, int(round(SR/f - .5))); N = int(min(d+1.8, 5)*SR); y = np.zeros(N+p+1)
    y[:p+1] = np.convolve(rs.uniform(-1, 1, p+1), np.ones(6)/6, 'same')
    for i in range(p+1, len(y), p):
        m = min(p, len(y)-i); y[i:i+m] = .4975*(y[i-p:i-p+m] + y[i-p-1:i-p-1+m])
    return fade(y[:N], .002, .4)*.3

def moog(n, d, v, rs):        # baixo analógico: serra com filtro que fecha
    f = hz(n); t = tl(d+.6); fc = f*1.5 + 500*np.exp(-t*2.2)
    ph = 2*np.pi*np.cumsum(f*(1+.0025*np.sin(2*np.pi*.6*t)))/SR
    x = sum(np.sin(k*ph)/k/np.sqrt(1+(k*f/fc)**6) for k in range(1, 12))
    return fade(x, .06, .5)*.1

def suave(n, d, v, rs):       # synth distante e redondo, com portamento de afinação
    f = hz(n); t = tl(d+1.4)
    drift = 1 - .012*np.exp(-t*9) + .0035*np.sin(2*np.pi*4.3*t)*np.clip(t-.4, 0, 1)
    ph = 2*np.pi*np.cumsum(f*drift)/SR
    x = np.sin(ph) + .22*np.sin(2*ph) + .09*np.sin(3*ph)
    return fade(x, .14, 1.2)*.09

def mellotron(n, d, v, rs):   # flauta em fita gasta
    f = hz(n); t = tl(min(d, 7.5)+.5)
    wob = 1 + .004*np.sin(2*np.pi*.9*t+rs.random()*6) + .002*np.sin(2*np.pi*6.3*t)
    ph = 2*np.pi*np.cumsum(f*wob)/SR
    x = np.sin(ph) + .3*np.sin(2*ph) + .16*np.sin(3*ph) + .05*np.sin(5*ph)
    air = np.convolve(rs.standard_normal(len(t)), np.ones(12)/12, 'same')
    return fade(x + air*.12, .11, .35)*.08

def triangulo(n, d, v, rs):   # abafado, quase escondido
    f = hz(n); t = tl(2)
    x = sum(a*np.sin(2*np.pi*f*r*t)*np.exp(-t*3) for r, a in ((1,1),(2.71,.5),(4.1,.2)) if f*r < 9000)
    return fade(x, .003, .3)*.05

def pulsar(n, d, v, rs, spb=1.0):  # tom sustentado que pulsa em colcheias
    f = hz(n); t = tl(d+1.5)
    x = np.sin(2*np.pi*f*t) + .3*np.sin(4*np.pi*f*t+1) + .12*np.sin(6*np.pi*f*t)
    lfo = .55 + .45*np.cos(2*np.pi*(2/spb)*t)
    return fade(x*lfo, min(2.0, d*.4), 1.4)*.06

def brilho(n, d, v, rs):      # véu agudo que incha e recua
    f = hz(n); t = tl(d+2)
    x = sum(np.sin(2*np.pi*f*h*(1+rs.normal(0,.003))*t + rs.random()*6)/h**.5 for h in (1,2,3,4,6) if f*h < 12000)
    air = rs.standard_normal(len(t)); air -= np.convolve(air, np.ones(8)/8, 'same')
    env = np.sin(np.pi*np.clip(t/(d+2), 0, 1))**2
    return (x*.02 + air*.012)*env

# ---- motor analógico (redefine pad, orgao, suave, moog) ----
def analog(f, t, rs, voices, spread, cut, env=0.0, shape=1.0, sub=0.0):
    """serras em uníssono, limitadas em banda, com deriva de afinação e filtro ressonante que se move"""
    x = np.zeros_like(t)
    fc = cut*(1 + env*np.exp(-t*1.8))*(1 + .18*np.sin(2*np.pi*.13*t + rs.random()*6))
    harm = range(1, int(min(24, 7000/f, cut*6/f))+1)
    for det in np.linspace(-spread, spread, voices):
        drift = 1 + det + .0012*np.sin(2*np.pi*(.2+rs.random()*.5)*t + rs.random()*6)
        ph = 2*np.pi*np.cumsum(f*drift)/SR + rs.random()*6
        for k in harm:
            r = k*f/fc
            x += np.sin(k*ph)/k**shape/np.sqrt((1-r*r)**2 + (r/1.1)**2)
    x = x/voices + sub*np.sin(np.pi*2*f*.5*t)
    return np.tanh(x*.9)

def chorus(x, rate=.6, depth=.0025):
    t = np.arange(len(x))/SR
    return .65*x + .45*np.interp(t - .011 - depth*np.sin(2*np.pi*rate*t), t, x)

def pad(n, d, v, rs):
    f = hz(n); t = tl(d+2.5)
    return fade(chorus(analog(f, t, rs, 5, .006, max(700, f*2.5), shape=1.1)), min(1.8, d*.5), 2.4)*.075

def orgao(n, d, v, rs):
    f = hz(n); t = tl(d+1.5)
    x = analog(f, t, rs, 2, .0015, max(1500, f*4), shape=1.7) + .35*np.sin(4*np.pi*f*t)
    return fade(chorus(x, 5.2, .0008), min(.6, d*.4), 1.4)*.055

def suave(n, d, v, rs):
    f = hz(n); t = tl(d+1.6)
    return fade(chorus(analog(f, t, rs, 3, .0035, f*2.2, env=1.2, shape=1.2)), .09, 1.4)*.085

def moog(n, d, v, rs):
    f = hz(n); t = tl(d+.6)
    return fade(analog(f, t, rs, 2, .002, max(180, f*3), env=2.5, sub=.4), .04, .5)*.085

# ---- instrumentos amostrados: assets/<nome>/<Nota>.(ogg|mp3|wav) substitui a síntese ----
_banks = {}
def bank(name):
    if name not in _banks:
        folder = os.path.join(SAMPLES, '..', name); found = {}
        if shutil.which('ffmpeg') and os.path.isdir(folder):
            from referencia import decode
            for f in sorted(os.listdir(folder)):
                m = re.match(r'([A-G][sb]?\d).*\.(ogg|mp3|wav)$', f)
                if m:
                    x = decode(os.path.join(folder, f)).mean(0)[:SR*12]
                    x = x[max(0, int(np.argmax(np.abs(x) > np.abs(x).max()*.02))-80):]
                    found[midi(m[1].replace('s', '#'))] = x/(np.abs(x).max()+1e-9)
        _banks[name] = found
    return _banks[name]

def loop(x, need):
    """prolonga notas sustentadas repetindo o miolo com fusão cruzada"""
    seg = x[int(len(x)*.25):int(len(x)*.75)]; nf = len(seg)//3; ramp = np.linspace(0, 1, nf)
    y = x[:int(len(x)*.75)].copy()
    while len(y) < need:
        y[-nf:] = y[-nf:]*np.sqrt(1-ramp) + seg[:nf]*np.sqrt(ramp)
        y = np.concatenate([y, seg[nf:]])
    return y

# nome: (ganho, sustenta, ataque, soltura, corte do filtro)
SAMPLED = dict(cordas=(.09, True, .7, 1.2, 3500), mellotron=(.11, True, .09, .4, 3000),
               dedilhado=(.17, False, .003, 1.0, 5000), sino=(.13, False, .003, 1.5, 7000), vidro=(.16, False, .008, .9, 4000),
               voz=(.09, True, .5, 1.0, 3500), violao=(.2, False, .003, .5, 4500), synth_a=(.1, True, .06, 1.0, 5000))

def sampled(name, fallback):
    def play(n, d, v, rs):
        b = bank(name)
        if not b: return fallback(n, d, v, rs)
        gain, hold, att, rel, cut = SAMPLED[name]
        base = min(b, key=lambda k: abs(k-n)); src = b[base]; ratio = 2**((n-base)/12)
        need = int((d+rel)*SR)
        if hold: src = loop(src, int(need*ratio)+2)
        N = min(need, int((len(src)-1)/ratio)); t = np.arange(N)/SR
        wob = 1 + (.004*np.sin(2*np.pi*.9*t + rs.random()*6) if name == 'mellotron' else 0)   # fita gasta
        x = np.interp(np.cumsum(ratio*wob*np.ones(N)) - ratio, np.arange(len(src)), src)
        return fade(lowpass(x, cut), min(att, max(d*.5, .003)), rel)*gain
    return play
cordas, mellotron, dedilhado, sino, vidro = (sampled(k, f) for k, f in
    (('cordas', cordas), ('mellotron', mellotron), ('dedilhado', dedilhado), ('sino', sino), ('vidro', vidro)))

voz, violao, synth_a = sampled('voz', pad), sampled('violao', dedilhado), sampled('synth_a', suave)

INSTR = dict(voz=voz, violao=violao, synth_a=synth_a, pulsar=pulsar, brilho=brilho, orgao=orgao, dedilhado=dedilhado, moog=moog, suave=suave, mellotron=mellotron, triangulo=triangulo, piano=piano, pad=pad, cordas=cordas, sino=sino, vidro=vidro, sub=sub)
SEND = dict(voz=1.3, violao=.9, synth_a=1.1, pulsar=1.0, brilho=1.3, orgao=1.0, dedilhado=.9, moog=.1, suave=1.3, mellotron=.9, triangulo=1.5, piano=.8, pad=1.0, cordas=1.0, sino=1.4, vidro=1.0, sub=.1)
PAN = dict(voz=.1, violao=-.2, synth_a=.15, pulsar=-.1, brilho=0, orgao=.15, dedilhado=-.3, moog=0, suave=-.15, mellotron=.2, triangulo=.5, piano=0, pad=0, cordas=-.25, sino=.35, vidro=.2, sub=0)

def fftconv(x, h):
    n = 1 << int(np.ceil(np.log2(len(x)+len(h))))
    return np.fft.irfft(np.fft.rfft(x, n)*np.fft.rfft(h, n), n)[:len(x)]
def lowpass(x, fc):
    X = np.fft.rfft(x); f = np.fft.rfftfreq(len(x), 1/SR)
    return np.fft.irfft(X/np.sqrt(1+(f/fc)**4)/np.sqrt(1+(28/np.maximum(f, 1))**4), len(x))

def render(path, outdir, ref=None):
    song, tracks, info, warns, *_, total = build(path)
    errs = [x for x in warns if x.startswith('ERRO')]
    if song.get('ruido') != 'sim': song['mic'] = song['tape'] = 0.0   # som limpo: pedido da pessoa
    if errs: sys.exit('\n'.join(errs))
    rs = np.random.default_rng(song['seed']); spb = 60/song['bpm']
    N = int((total*spb + song['tail'])*SR)
    dry, wet, fdry = np.zeros((2, N)), np.zeros((2, N)), np.zeros((2, N))
    pdry = np.zeros((2, N))
    stems = {}
    for name, ev in tracks.items():
        for e in ev: stems.setdefault((name, e[4]), []).append(e)
    lead = None
    for (name, role), ev in sorted(stems.items(), key=lambda s: s[0] != ('piano', 'mel')):
        near, away, send = (np.zeros((2, N), np.float32) for _ in range(3))
        for a, d, n, v, _, far, level in ev:
            t = a*spb + song['rubato']*8*np.sin(a*.21) + (rs.normal(0, .012) if name in ('piano','sino','vidro') else 0) + .05
            vel = float(np.clip(v + rs.normal(0, 2), 20, 110))
            x = INSTR[name](n, d*spb, vel, rs, *([spb] if name == 'pulsar' else []))*(vel/62)**1.0*level
            i = max(0, int(t*SR)); x = x[:N-i]
            p = np.clip(PAN[name] + (n-62)/90 if name == 'piano' else PAN[name], -.7, .7)
            for c, g in enumerate((np.sqrt((1-p)/2), np.sqrt((1+p)/2))):
                (away if far else near)[c, i:i+len(x)] += x*g; send[c, i:i+len(x)] += x*g*SEND[name]*(1.8 if far else 1)
        # ganho medido sem o efeito de +p/+longe, para o arco das seções se manter
        solo = (near + away).mean(0)
        ref_lv = np.mean([e[6] for e in ev])
        now = loud(solo) - 20*np.log10(ref_lv)
        if lead is None: lead = now if (name, role) == ('piano', 'mel') else -32.0
        key = 'piano_acc' if (name, role) == ('piano', 'acc') else name
        g = 10**((lead + MIX.get(key, -8) - now)/20)
        print(f'  mix {name}/{role}: {20*np.log10(g):+.1f} dB')
        (pdry if name == 'piano' else dry).__iadd__(near*g); fdry += away*g; wet += send*g
    mic = song['mic']
    if mic and pdry.any():                               # piano "maltratado": caixa, saturação, banda estreita
        k = .3/(np.abs(pdry).max()+1e-9); q = pdry*k
        box = sum(np.roll(q, int(ms*SR/1000), 1)*g for ms, g in ((1.3,.4),(2.9,-.28),(5.3,.2)))
        bad = np.tanh((q + box)*2.6)/2.6
        bad = np.stack([lowpass(c - lowpass(c, 160)*.6, 5500) for c in bad])
        bad *= np.sqrt(np.mean(q**2)/(np.mean(bad**2)+1e-12))
        pdry = (q*(1-mic) + bad*mic)/k
    dry += pdry
    for c in range(2):                                   # trechos +longe: abafados e molhados
        if fdry[c].any(): dry[c] += lowpass(fdry[c], 1300)*.6
    lag = int(spb*.75*SR)
    if song['delay'] and 0 < lag < N//3:                 # eco pingue-pongue escuro
        src = lowpass(wet.mean(0), 2500)
        for k in range(1, 5):
            wet[k % 2, k*lag:] += src[:-k*lag]*song['delay']*.7**(k-1)
            dry[k % 2, k*lag:] += src[:-k*lag]*song['delay']*.5*.6**(k-1)
    irt = tl(6)
    for c in range(2):
        ir = lowpass(rs.standard_normal(len(irt))*np.exp(-irt*1.1), 3600)
        ir[:int(.025*SR)] = 0; ir /= np.sqrt(np.sum(ir**2))
        dry[c] += fftconv(wet[c], ir)*song['reverb']
    cut = 9000 - 6000*song['dark']; tape = song['tape']; t = np.arange(N)/SR
    warp = t + tape*(.0011*np.sin(2*np.pi*.43*t) + .00012*np.sin(2*np.pi*5.7*t))   # wow & flutter
    out = np.stack([lowpass(np.interp(warp, t, dry[c]), cut) for c in range(2)])
    out /= np.abs(out).max() + 1e-9
    out += np.stack([lowpass(rs.standard_normal(N), 5000) for _ in range(2)])*.0016*tape
    out = np.tanh(out*1.1)/np.tanh(1.1)*.8
    if ref:
        from referencia import match
        out = match(out, ref, .4)
    if song.get('arco'):                                   # curva de volume: "fração:dB" ao longo da faixa
        pts = [tuple(map(float, q.split(':'))) for q in song['arco'].split()]
        out *= 10**(np.interp(t/t[-1], *zip(*pts))/20)
    out *= np.minimum(1, np.minimum(t/1.5, (t[-1]-t)/6))
    os.makedirs(outdir, exist_ok=True)
    base = os.path.join(outdir, os.path.splitext(os.path.basename(path))[0])
    save(base+'.wav', out); write_midi(base+'.mid', tracks, song['bpm'])
    files = [base+'.wav', base+'.mid']
    if shutil.which('ffmpeg'):
        subprocess.run(['ffmpeg','-y','-loglevel','error','-i',base+'.wav','-b:a','192k',base+'.mp3'], check=True)
        files.insert(0, base+'.mp3')
    print(f'{N/SR:.0f}s ->', ' '.join(files))

def save(p, x):
    with wave.open(p, 'wb') as w:
        w.setnchannels(2); w.setsampwidth(2); w.setframerate(SR)
        w.writeframes((np.clip(x.T, -1, 1)*32767).astype('<i2').tobytes())

def write_midi(p, tracks, bpm):
    def vl(n):
        b = [n & 127]
        while n > 127: n >>= 7; b.insert(0, (n & 127) | 128)
        return bytes(b)
    def chunk(ev):
        d, last = b'', 0
        for t, m in sorted(ev, key=lambda e: (e[0], e[1][0] & 0xf0)): d += vl(t-last)+m; last = t
        d += b'\x00\xff\x2f\x00'; return b'MTrk'+struct.pack('>I', len(d))+d
    prog = dict(voz=52, violao=24, synth_a=81, pulsar=89, brilho=95, orgao=19, dedilhado=46, moog=39, suave=80, mellotron=73, triangulo=112, piano=0, pad=89, cordas=48, sino=10, vidro=4, sub=38)
    ch = [chunk([(0, b'\xff\x51\x03'+int(60e6/bpm).to_bytes(3, 'big'))])]
    for i, (name, ev) in enumerate(tracks.items()):
        i += i >= 9                                  # pula o canal de percussão
        m = [(0, bytes([0xc0+i, prog[name]]))]
        for a, d, n, v, *_ in ev:
            m += [(int(a*480), bytes([0x90+i, n, int(v)])), (int((a+d)*480), bytes([0x80+i, n, 0]))]
        ch.append(chunk(m))
    open(p, 'wb').write(b'MThd'+struct.pack('>IHHH', 6, 1, len(ch), 480)+b''.join(ch))

# ---------------- extras ----------------
def dice(seed):
    seed = int(seed) if seed else random.randrange(10**6); r = random.Random(seed); c = r.choice
    print(f'semente {seed}')
    print('tom:', c(['C','Db','D','Eb','E','F','F#','G','Ab','A','Bb','B']), c(['major','lydian','dorian','mixolydian','aeolian','major','lydian']))
    print('compasso:', c([3,4,4,5,6]), '| bpm:', r.randrange(58, 90))
    print('lugar:', c(['mina alagada','campo às 6h','neve sem vento','casa de terra na 1ª noite','fundo do mar','biblioteca abandonada','colina depois da chuva','ruína no deserto','barco à deriva','horta ao entardecer']))
    print('gesto:', c(['motivo de 2 notas que volta deslocado','começa com intervalo de 6ª e desce','nota repetida enquanto a harmonia muda','frase de 3 compassos sobre acordes de 4','melodia só entra no 9º compasso','pergunta sem resposta até o fim','mão esquerda é o tema, direita comenta']))
    print('harmonia:', c(['baixo pedal sob 3 acordes','mediante cromática na seção B','só dois acordes na seção A','iv menor emprestado, uma única vez','nunca tocar a tônica em estado fundamental até o final','descida do baixo por graus']))
    print('timbre:', c(['piano + pad','piano solo com silêncio','vidro + cordas','sino distante + sub','piano + cordas que entram tarde','pad sozinho e depois piano']))

def showcase(outdir):
    """cada instrumento toca sozinho a mesma frase; imprime os minutos para a pessoa apontar o ruim"""
    names = ['piano','cordas','dedilhado','violao','sino','vidro','mellotron','voz','synth_a','pad','orgao','suave','moog','pulsar']
    bpm, lines, form, t = 80, ['title: Mostruario', 'bpm: 80', 'mic: 0', 'tape: 0.3', 'dark: 0.2', 'reverb: 0.2', 'delay: 0', 'rubato: 0', 'tail: 3'], [], 0.0
    for name in names:
        o = 2 if name == 'moog' else 3 if name in ('violao','voz') else 4
        lines += [f'secao {name}', 'acordes: C | C', f'{name}: C{o}:1 E{o}:1 G{o}:2 [C{o} G{o}]:4']
        form += [name, 'pausa:2']; print(f'{int(t//60)}:{int(t%60):02d}  {name}'); t += 10*60/bpm
    os.makedirs(outdir, exist_ok=True); p = os.path.join(outdir, 'mostruario.blc')
    open(p, 'w').write('\n'.join(lines + ['forma: ' + ' '.join(form)])); render(p, outdir)

def session(files, out, lo, hi, seed):
    """experiência de jogo: faixas em ordem aleatória separadas por longos silêncios"""
    r = random.Random(seed); files = files[:]; r.shuffle(files); parts = []
    for f in files:
        with wave.open(f) as w: data = np.frombuffer(w.readframes(w.getnframes()), '<i2').reshape(-1, 2).T/32767
        parts += [np.zeros((2, int(r.uniform(lo, hi)*SR))), data]
    x = np.concatenate(parts, 1); save(out, x); print(f'{x.shape[1]/SR/60:.1f} min -> {out}')

if __name__ == '__main__':
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument('cmd', choices=['dados','critica','render','sessao','perfil','comparar','mostruario']); ap.add_argument('args', nargs='*')
    ap.add_argument('-o'); ap.add_argument('--ref'); ap.add_argument('--gap', nargs=2, type=float, default=[20, 90]); ap.add_argument('--seed', type=int)
    a = ap.parse_args()
    try:
        if a.cmd == 'dados': dice(a.args[0] if a.args else None)
        elif a.cmd == 'critica': critique(a.args[0])
        elif a.cmd == 'render': render(a.args[0], a.o or 'saida', a.ref)
        elif a.cmd == 'mostruario': showcase(a.o or 'saida')
        elif a.cmd in ('perfil', 'comparar'):
            import referencia as R
            R.profile(a.args, a.o or 'perfil.json') if a.cmd == 'perfil' else R.compare(*a.args)
        else: session(a.args, a.o or 'sessao.wav', *a.gap, a.seed)
    except ValueError as e: sys.exit(f'ERRO: {e}')
