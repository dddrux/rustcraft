"""Perfil sonoro de áudio de referência: só estatísticas (timbre, volume, largura, densidade, tom), nenhuma nota copiada."""
import json, shutil, subprocess, sys
import numpy as np
SR = 44100
EDGES = 30*2**(np.arange(0, 28)/3)           # terços de oitava, 30 Hz - 15 kHz
NAMES = ['C','C#','D','Eb','E','F','F#','G','Ab','A','Bb','B']

def decode(path):
    if not shutil.which('ffmpeg'): sys.exit('ERRO: ffmpeg é necessário')
    raw = subprocess.run(['ffmpeg','-loglevel','error','-i',path,'-f','f32le','-ac','2','-ar',str(SR),'-'], capture_output=True, check=True).stdout
    return np.frombuffer(raw, '<f4').reshape(-1, 2).T.astype(float)

def spectrum(x, size=8192):
    mono = x.mean(0); win = np.hanning(size); acc = 0; k = 0
    for i in range(0, len(mono)-size, size//2):
        seg = mono[i:i+size]
        if np.sqrt(np.mean(seg**2)) > 1e-3: acc = acc + np.abs(np.fft.rfft(seg*win))**2; k += 1
    return acc/max(k, 1), np.fft.rfftfreq(size, 1/SR)

def bands(x):
    p, f = spectrum(x)
    e = np.array([p[(f >= a) & (f < b)].sum() for a, b in zip(EDGES[:-1], EDGES[1:])])
    return 10*np.log10(e/e.sum() + 1e-9)

def measure(x):
    mono = x.mean(0); hop = 1024
    frames = mono[:len(mono)//hop*hop].reshape(-1, hop); rms = np.sqrt((frames**2).mean(1))
    active = rms > rms.max()*.03
    mag = np.abs(np.fft.rfft(frames*np.hanning(hop), axis=1))
    flux = np.maximum(np.diff(np.log1p(mag*10), axis=0), 0).sum(1)
    k = 20; local = np.convolve(flux, np.ones(k)/k, 'same')
    peaks = (flux[1:-1] > flux[:-2]) & (flux[1:-1] >= flux[2:]) & (flux[1:-1] > local[1:-1]*1.5 + 3) & active[2:len(flux)]
    p, f = spectrum(x); ok = (f > 55) & (f < 2000)
    chroma = np.bincount((np.round(12*np.log2(f[ok]/440)+69).astype(int)) % 12, np.sqrt(p[ok]), 12)
    major = np.array([6.35,2.23,3.48,2.33,4.38,4.09,2.52,5.19,2.39,3.66,2.29,2.88])
    minor = np.array([6.33,2.68,3.52,5.38,2.60,3.53,2.54,4.75,3.98,2.69,3.34,3.17])
    key = max(((np.corrcoef(chroma, np.roll(prof, t))[0,1], f'{NAMES[t]} {m}') for m, prof in (('maior', major), ('menor', minor)) for t in range(12)))[1]
    mid, side = x.mean(0), (x[0]-x[1])/2
    return dict(bandas=bands(x).tolist(),
                volume_db=float(20*np.log10(np.sqrt(np.mean(rms[active]**2))+1e-9)),
                largura=float(np.sqrt(np.mean(side**2)/(np.mean(mid**2)+1e-12))),
                silencio=float(1-active.mean()),
                ataques_por_min=float(peaks.sum()/(len(mono)/SR/60)),
                tom_estimado=key, duracao=len(mono)/SR)

def profile(files, out):
    ms = [measure(decode(f)) for f in files]
    prof = {k: (np.mean([m[k] for m in ms], 0).tolist() if k != 'tom_estimado' else [m[k] for m in ms]) for k in ms[0]}
    json.dump(prof, open(out, 'w'), indent=1)
    show(prof); print('perfil salvo em', out)

def show(p):
    t = p.get('tom_estimado')
    print(f"volume {p['volume_db']:.1f} dB | largura {p['largura']:.2f} | silêncio {p['silencio']:.0%} | ataques/min {p['ataques_por_min']:.0f} | duração {p['duracao']:.0f}s | tom {', '.join(t) if isinstance(t, list) else t}")

def compare(path, prof_path):
    a, b = measure(decode(path)), json.load(open(prof_path))
    print('sua:', end=' '); show(a); print('ref:', end=' '); show(b)
    d = np.array(a['bandas']) - np.array(b['bandas'])
    for name, lo, hi in (('graves', 30, 250), ('médios', 250, 2000), ('agudos', 2000, 15000)):
        sel = (EDGES[:-1] >= lo*.9) & (EDGES[:-1] < hi*.9)
        print(f'{name}: {np.mean(d[sel]):+.1f} dB em relação à referência')
    if a['ataques_por_min'] > b['ataques_por_min']*1.3: print('- notas demais: rareie a partitura')
    if a['ataques_por_min'] < b['ataques_por_min']*.7: print('- notas de menos para esta referência')

def match(out, prof_path, amount=1.0):
    """aplica EQ, largura e volume da referência a um mix estéreo"""
    ref = json.load(open(prof_path))
    d = np.clip(np.array(ref["bandas"]) - bands(out), -24, 12)*amount
    d = np.convolve(np.pad(d, 1, 'edge'), [.25,.5,.25], 'valid')
    centers = np.sqrt(EDGES[:-1]*EDGES[1:]); f = np.fft.rfftfreq(out.shape[1], 1/SR)
    gain = 10**(np.interp(np.log(np.maximum(f, 1)), np.log(centers), d)/20)
    y = np.stack([np.fft.irfft(np.fft.rfft(c)*gain, len(c)) for c in out])
    mid, side = y.mean(0), (y[0]-y[1])/2
    w = np.sqrt(np.mean(side**2)/(np.mean(mid**2)+1e-12))
    side *= np.clip(ref['largura']/(w+1e-9), .3, 2.5)
    y = np.stack([mid+side, mid-side])
    y *= 10**((ref['volume_db'] - measure(y)['volume_db'])/20)
    return np.tanh(y/.95)*.95
