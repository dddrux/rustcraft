'use strict';
const cv = document.getElementById('c'), msg = document.getElementById('m');
const te = new TextEncoder(), td = new TextDecoder();
let mem, ex, wantGrab = false;
const u8 = () => new Uint8Array(mem.buffer), dv = () => new DataView(mem.buffer);
const str = (p, n) => td.decode(u8().subarray(p, p + n));
const cstr = p => { const m = u8(); let e = p; while (m[e]) e++; return str(p, e - p); };

// ---- arquivos em memória + IndexedDB (mundo e opções ficam no celular)
const files = new Map(), dirs = new Set(['']), fds = new Map([[3, {path: '', dir: true}]]);
let nfd = 4, db = null;
const norm = p => { const o = []; for (const s of p.split('/')) { if (s === '..') o.pop(); else if (s && s !== '.') o.push(s); } return o.join('/'); };
const parents = p => { const s = p.split('/'); for (let i = 1; i < s.length; i++) dirs.add(s.slice(0, i).join('/')); };
const store = (k, v) => { if (!db) return; const s = db.transaction('f', 'readwrite').objectStore('f'); v ? s.put(v, k) : s.delete(k); };
const openDB = () => new Promise(res => {
  try {
    const r = indexedDB.open('rustcraft', 1);
    r.onupgradeneeded = () => r.result.createObjectStore('f');
    r.onerror = () => res();
    r.onsuccess = () => { db = r.result; const c = db.transaction('f').objectStore('f').openCursor();
      c.onsuccess = () => { const x = c.result; if (!x) return res(); files.set(x.key, x.value); parents(x.key); x.continue(); };
      c.onerror = () => res(); };
  } catch { res(); }
});
const at = (fd, p, n) => norm((fds.get(fd)?.path || '') + '/' + str(p, n));
function stat(path, buf) {
  const d = dirs.has(path), f = files.get(path);
  if (!d && !f) return 44;
  u8().fill(0, buf, buf + 64); const v = dv();
  v.setUint8(buf + 16, d ? 3 : 4); v.setBigUint64(buf + 24, 1n, true); v.setBigUint64(buf + 32, BigInt(d ? 0 : f.length), true);
  return 0;
}
function iov(p, n, fn) { const v = dv(); let t = 0; for (let i = 0; i < n; i++) { const b = v.getUint32(p + i * 8, true), l = v.getUint32(p + i * 8 + 4, true); const k = fn(b, l); t += k; if (k < l) break; } return t; }
const children = d => { const pre = d ? d + '/' : '', out = [];
  for (const [set, type] of [[dirs, 3], [files, 4]]) for (const k of set.keys()) if (k && k.startsWith(pre) && !k.slice(pre.length).includes('/')) out.push([k.slice(pre.length), type]);
  return out; };

const wasi = {
  fd_prestat_get(fd, b) { if (fd !== 3) return 8; dv().setUint32(b, 0, true); dv().setUint32(b + 4, 1, true); return 0; },
  fd_prestat_dir_name(fd, p) { u8()[p] = 47; return 0; },
  fd_fdstat_get(fd, b) { u8().fill(0, b, b + 24); dv().setUint8(b, fd < 3 ? 2 : fds.get(fd)?.dir ? 3 : 4); dv().setBigUint64(b + 8, ~0n, true); dv().setBigUint64(b + 16, ~0n, true); return 0; },
  fd_fdstat_set_flags: () => 0,
  path_open(dfd, _, p, n, of, _r, _i, fl, out) {
    const path = at(dfd, p, n), dir = dirs.has(path);
    if (!dir) {
      let f = files.get(path);
      if (of & 2) return 44;
      if (!f && !(of & 1)) return 44;
      if (f && (of & 4)) return 20;
      if (!f || (of & 8)) { files.set(path, new Uint8Array(0)); parents(path); }
    }
    const o = {path, dir, pos: 0, app: fl & 1, dirty: !dir && !!(of & 9), chunks: null};
    fds.set(nfd, o); dv().setUint32(out, nfd++, true); return 0;
  },
  fd_read(fd, p, n, out) {
    const o = fds.get(fd); let t = 0;
    if (o) { const f = files.get(o.path) || new Uint8Array(0); t = iov(p, n, (b, l) => { const s = f.subarray(o.pos, o.pos + l); u8().set(s, b); o.pos += s.length; return s.length; }); }
    dv().setUint32(out, t, true); return 0;
  },
  fd_write(fd, p, n, out) {
    const t = iov(p, n, (b, l) => {
      const s = u8().slice(b, b + l);
      if (fd < 3) { console.log(td.decode(s)); return l; }
      const o = fds.get(fd); let f = files.get(o.path) || new Uint8Array(0);
      const pos = o.app ? f.length : o.pos, end = pos + l;
      if (end > f.length) { if (end > f.buffer.byteLength) { const g = new Uint8Array(Math.max(end, f.buffer.byteLength * 2)); g.set(f); f = g.subarray(0, end); } else f = new Uint8Array(f.buffer, 0, end); }
      f.set(s, pos); files.set(o.path, f); o.pos = end; o.dirty = true; return l;
    });
    dv().setUint32(out, t, true); return 0;
  },
  fd_close(fd) { const o = fds.get(fd); if (o?.dirty && files.has(o.path)) store(o.path, files.get(o.path).slice()); fds.delete(fd); return 0; },
  fd_filestat_get(fd, b) { const o = fds.get(fd); return o ? stat(o.path, b) : 8; },
  path_filestat_get(fd, _, p, n, b) { return stat(at(fd, p, n), b); },
  fd_readdir(fd, buf, len, cookie, used) {
    const list = children(fds.get(fd).path); let off = 0;
    for (let i = Number(cookie); i < list.length && off < len; i++) {
      const name = te.encode(list[i][0]), e = new Uint8Array(24 + name.length), v = new DataView(e.buffer);
      v.setBigUint64(0, BigInt(i + 1), true); v.setUint32(16, name.length, true); v.setUint8(20, list[i][1]); e.set(name, 24);
      const k = Math.min(e.length, len - off); u8().set(e.subarray(0, k), buf + off); off += k;
    }
    dv().setUint32(used, off, true); return 0;
  },
  fd_seek(fd, off, wh, out) { const o = fds.get(fd); if (!o) return 8; o.pos = Number(off) + (wh === 1 ? o.pos : wh === 2 ? (files.get(o.path)?.length || 0) : 0); dv().setBigUint64(out, BigInt(o.pos), true); return 0; },
  fd_tell(fd, out) { dv().setBigUint64(out, BigInt(fds.get(fd)?.pos || 0), true); return 0; },
  fd_sync: () => 0, fd_datasync: () => 0,
  path_create_directory(fd, p, n) { const d = at(fd, p, n); if (dirs.has(d)) return 20; parents(d); dirs.add(d); return 0; },
  path_remove_directory(fd, p, n) { const d = at(fd, p, n); if (children(d).length) return 55; dirs.delete(d); return 0; },
  path_unlink_file(fd, p, n) { const f = at(fd, p, n); if (!files.delete(f)) return 44; store(f); return 0; },
  path_rename(fd, p, n, fd2, p2, n2) {
    const a = at(fd, p, n), b = at(fd2, p2, n2);
    const move = (x, y) => { const d = files.get(x); files.delete(x); files.set(y, d); parents(y); store(x); store(y, d.slice()); };
    if (files.has(a)) { move(a, b); return 0; }
    if (!dirs.has(a)) return 44;
    for (const k of [...files.keys()]) if (k.startsWith(a + '/')) move(k, b + k.slice(a.length));
    for (const k of [...dirs]) if (k === a || k.startsWith(a + '/')) { dirs.delete(k); dirs.add(b + k.slice(a.length)); }
    return 0;
  },
  clock_time_get(id, _, out) { const ms = id === 0 ? Date.now() : performance.now(); dv().setBigUint64(out, BigInt(Math.round(ms * 1e6)), true); return 0; },
  random_get(p, n) { for (let i = 0; i < n; i += 65536) crypto.getRandomValues(u8().subarray(p + i, p + Math.min(n, i + 65536))); return 0; },
  environ_sizes_get(a, b) { dv().setUint32(a, 0, true); dv().setUint32(b, 0, true); return 0; },
  environ_get: () => 0, sched_yield: () => 0, sock_accept: () => 58,
  proc_exit(c) { throw new Error('o jogo saiu (' + c + ')'); },
};

// ---- WebGL (mesmos nomes do OpenGL ES 2 que o backend Rust chama)
const useSoft = location.search.includes('soft');
const gl = useSoft ? null : cv.getContext('webgl', {antialias: false, alpha: false});
if (gl) { gl.getExtension('OES_element_index_uint'); gl.getExtension('OES_standard_derivatives'); }
const ctx = gl ? null : cv.getContext('2d');
const ids = [null]; const put = o => ids.push(o) - 1;
const bpp = f => f === 0x1908 ? 4 : f === 0x1907 ? 3 : f === 0x190A ? 2 : 1;
const px = (p, w, h, f) => p ? u8().subarray(p, p + w * h * bpp(f)) : null;
const log = (s, max, len, out) => { const b = te.encode(s || '').subarray(0, Math.max(0, max - 1)); u8().set(b, out); u8()[out + b.length] = 0; if (len) dv().setInt32(len, b.length, true); };
const gen = (n, p, make) => { for (let i = 0; i < n; i++) dv().setUint32(p + i * 4, put(make()), true); };
const gli = {
  glGetError: () => gl.getError(),
  glViewport: (...a) => gl.viewport(...a), glClearColor: (...a) => gl.clearColor(...a), glClear: a => gl.clear(a),
  glEnable: a => a === 0x809D || gl.enable(a), glDisable: a => a === 0x809D || gl.disable(a), glDepthMask: a => gl.depthMask(!!a), glDepthFunc: a => gl.depthFunc(a),
  glCullFace: a => gl.cullFace(a), glFrontFace: a => gl.frontFace(a), glBlendFunc: (a, b) => gl.blendFunc(a, b),
  glCreateShader: t => put(gl.createShader(t)),
  glShaderSource(s, n, pp, pl) { let src = ''; for (let i = 0; i < n; i++) { const p = dv().getUint32(pp + i * 4, true), l = pl ? dv().getInt32(pl + i * 4, true) : -1; src += l < 0 ? cstr(p) : str(p, l); } gl.shaderSource(ids[s], src); },
  glCompileShader: s => gl.compileShader(ids[s]),
  glGetShaderiv: (s, e, p) => dv().setInt32(p, +gl.getShaderParameter(ids[s], e), true),
  glGetShaderInfoLog: (s, max, len, out) => log(gl.getShaderInfoLog(ids[s]), max, len, out),
  glCreateProgram: () => put(gl.createProgram()), glAttachShader: (p, s) => gl.attachShader(ids[p], ids[s]),
  glBindAttribLocation: (p, i, n) => gl.bindAttribLocation(ids[p], i, cstr(n)), glLinkProgram: p => gl.linkProgram(ids[p]),
  glGetProgramiv: (p, e, o) => dv().setInt32(o, +gl.getProgramParameter(ids[p], e), true),
  glGetProgramInfoLog: (p, max, len, out) => log(gl.getProgramInfoLog(ids[p]), max, len, out),
  glUseProgram: p => gl.useProgram(ids[p]),
  glGetUniformLocation: (p, n) => { const l = gl.getUniformLocation(ids[p], cstr(n)); return l ? put(l) : -1; },
  glUniform1i: (l, a) => gl.uniform1i(ids[l] || null, a), glUniform1f: (l, a) => gl.uniform1f(ids[l] || null, a),
  glUniform2f: (l, a, b) => gl.uniform2f(ids[l] || null, a, b), glUniform3f: (l, a, b, c) => gl.uniform3f(ids[l] || null, a, b, c),
  glUniform4f: (l, a, b, c, d) => gl.uniform4f(ids[l] || null, a, b, c, d),
  glUniformMatrix4fv: (l, n, t, p) => gl.uniformMatrix4fv(ids[l] || null, !!t, new Float32Array(mem.buffer, p, n * 16)),
  glGenBuffers: (n, p) => gen(n, p, () => gl.createBuffer()),
  glDeleteBuffers(n, p) { for (let i = 0; i < n; i++) { const k = dv().getUint32(p + i * 4, true); gl.deleteBuffer(ids[k]); ids[k] = null; } },
  glBindBuffer: (t, b) => gl.bindBuffer(t, ids[b]),
  glBufferData: (t, n, p, u) => gl.bufferData(t, p ? u8().subarray(p, p + n) : n, u),
  glBufferSubData: (t, o, n, p) => gl.bufferSubData(t, o, u8().subarray(p, p + n)),
  glEnableVertexAttribArray: i => gl.enableVertexAttribArray(i), glDisableVertexAttribArray: i => gl.disableVertexAttribArray(i),
  glCopyTexSubImage2D: (t, l, x, y, sx, sy, w, h) => gl.copyTexSubImage2D(t, l, x, y, sx, sy, w, h),
  glVertexAttribPointer: (i, s, t, n, st, o) => gl.vertexAttribPointer(i, s, t, !!n, st, o),
  glDrawElements: (m, c, t, o) => gl.drawElements(m, c, t, o),
  glGenTextures: (n, p) => gen(n, p, () => gl.createTexture()),
  glActiveTexture: a => gl.activeTexture(a), glBindTexture: (t, x) => gl.bindTexture(t, ids[x]),
  glTexImage2D: (t, l, i, w, h, b, f, ty, p) => gl.texImage2D(t, l, i, w, h, b, f, ty, px(p, w, h, f)),
  glTexSubImage2D: (t, l, x, y, w, h, f, ty, p) => gl.texSubImage2D(t, l, x, y, w, h, f, ty, px(p, w, h, f)),
  glTexParameteri: (a, b, c) => gl.texParameteri(a, b, c), glPixelStorei: (a, b) => gl.pixelStorei(a, b),
  glReadPixels: (x, y, w, h, f, t, p) => gl.readPixels(x, y, w, h, f, t, u8().subarray(p, p + w * h * 4)),
};

// ---- entrada
const queue = [];
const ev = (k, a = 0, b = 0, x = 0, y = 0) => queue.push([k, a, b, x, y]);
const size = () => { const h = 480, w = Math.round(h * innerWidth / innerHeight) & ~1; cv.width = w; cv.height = h; ev(6, w, h); };
let lift = 0;   // quanto o canvas subiu para o teclado virtual não cobrir o texto
const pos = e => [e.clientX * cv.width / innerWidth, (e.clientY + lift) * cv.height / innerHeight];
let actx = null;
const wake = () => { actx ||= new (window.AudioContext || window.webkitAudioContext)(); if (actx.state !== 'running') actx.resume(); };
const isMouse = e => e.pointerType === 'mouse';
cv.addEventListener('pointerdown', e => { e.preventDefault(); wake(); const [x, y] = pos(e);
  if (!isMouse(e)) return ev(10, e.pointerId & 0xffff, 0, x, y);
  if (wantGrab && !document.pointerLockElement) cv.requestPointerLock?.();
  if (!wantGrab) ev(8, 0, 0, x, y); ev(4, [0, 2, 1][e.button] || 0, 1); });
cv.addEventListener('pointermove', e => { const [x, y] = pos(e);
  if (!isMouse(e)) return ev(11, e.pointerId & 0xffff, 0, x, y);
  document.pointerLockElement ? ev(3, 0, 0, e.movementX, e.movementY) : ev(8, 0, 0, x, y); });
for (const t of ['pointerup', 'pointercancel']) cv.addEventListener(t, e => isMouse(e) ? ev(4, [0, 2, 1][e.button] || 0, 0) : ev(12, e.pointerId & 0xffff, t === 'pointercancel'));
addEventListener('contextmenu', e => e.preventDefault());
addEventListener('wheel', e => ev(5, e.deltaY < 0 ? 1 : -1), {passive: true});
addEventListener('keydown', e => { wake(); if (e.target.id === 'kb' && ![9, 13, 27, 38, 40].includes(e.keyCode)) return; ev(2, e.keyCode, 1); if (e.key.length === 1) ev(9, e.key.codePointAt(0)); e.preventDefault(); });
addEventListener('keyup', e => ev(2, e.keyCode, 0));
addEventListener('resize', size);
// ---- tela cheia (o navegador só permite a partir de um toque)
const $ = id => document.getElementById(id), root = document.documentElement;
const fsReq = root.requestFullscreen || root.webkitRequestFullscreen;
const fsOn = () => document.fullscreenElement || document.webkitFullscreenElement;
const standalone = navigator.standalone || matchMedia('(display-mode: fullscreen), (display-mode: standalone)').matches;
const goFull = () => { if (!fsReq || fsOn()) return; Promise.resolve(fsReq.call(root)).then(() => screen.orientation?.lock?.('landscape')).catch(() => {}); };
$('f').onclick = () => { wake();
  if (!fsReq) return alert('Neste navegador: toque em Compartilhar → "Adicionar à Tela de Início" e abra o jogo pelo ícone.');
  fsOn() ? (document.exitFullscreen || document.webkitExitFullscreen).call(document) : goFull(); };
let first = true;   // o primeiro toque no jogo já entra em tela cheia
cv.addEventListener('pointerup', e => { if (first && !isMouse(e)) { first = false; goFull(); } });
const onFs = () => { $('f').textContent = fsOn() ? '⛶' : '⛶ TELA CHEIA'; size(); };
for (const t of ['fullscreenchange', 'webkitfullscreenchange']) document.addEventListener(t, onFs);
if (standalone) $('f').hidden = true;
// ---- teclado virtual (celular): o texto entra por um campo escondido
const kb = $('kb'); let prev = ' ';
const kbReset = () => { kb.value = prev = ' '; };   // o espaço-sentinela faz o apagar funcionar com o campo vazio
const tap = c => { ev(2, c, 1); ev(2, c, 0); };
kb.addEventListener('input', () => { const a = [...prev], b = [...kb.value]; let i = 0; while (i < a.length && a[i] === b[i]) i++;
  for (let n = i; n < a.length; n++) tap(8); for (const ch of b.slice(i)) ev(9, ch.codePointAt(0)); prev = kb.value; if (!prev) kbReset(); });
kb.addEventListener('keydown', e => { if (e.key === 'Enter') kbReset(); });
$('k').addEventListener('pointerdown', e => e.preventDefault());
$('k').onclick = () => { if (!ex) return; if (document.activeElement === kb) return kb.blur();
  if (ex.web_typing() === 0) ev(9, 116);   // 't' abre o chat
  kbReset(); kb.focus(); };
const vv = window.visualViewport;
const place = () => { const h = vv && document.activeElement === kb ? innerHeight - vv.height : 0; lift = h > 80 ? h : 0; cv.style.transform = lift ? `translateY(${-lift}px)` : ''; };
vv?.addEventListener('resize', place); kb.addEventListener('blur', place);
let typed = -1;
const keyboard = () => { const t = ex.web_typing(); $('k').hidden = !(navigator.maxTouchPoints > 0) || t < 0; if (t < 0 || (typed === 1 && t === 0)) kb.blur(); typed = t; };
// ---- modo de jogo
$('g').onclick = () => ex?.web_toggle_mode();
$('v').onclick = () => { ev(2, 70, 1); ev(2, 70, 0); };
let shown = null;
const bar = () => { const m = ex.web_mode(); if (m === shown) return; shown = m;
  $('g').hidden = m < 0; $('v').hidden = m !== 1; $('g').textContent = m === 1 ? 'MODO: CRIATIVO' : 'MODO: SOBREVIVÊNCIA'; };
document.addEventListener('visibilitychange', () => { const on = !document.hidden; ev(7, +on); if (!on && ex) ex.web_save(); });

// ---- som e música
const sounds = new Map(); let music = null;
// ---- multiplayer: WebSockets até o servidor do PC (mesmos ids do lado Rust: 0 = anfitrião visto pelo convidado, -1 = sala)
const peers = new Map(); let room = null, joins = [], hosted = 0;
const wsUrl = p => (location.protocol === 'https:' ? 'wss://' : 'ws://') + location.host + p;
const pollHost = () => fetch('/hosted', {cache: 'no-store'}).then(r => r.text()).then(t => hosted = +(t === '1')).catch(() => hosted = 0);
setInterval(pollHost, 1500); pollHost();
const peer = () => ({in: [], closed: false});
function openWs(path, onData) { const w = new WebSocket(wsUrl(path)); w.binaryType = 'arraybuffer'; w.queue = []; w.onopen = () => { w.queue.forEach(d => w.send(d)); w.queue = []; }; w.onmessage = e => onData(new Uint8Array(e.data)); return w; }
const wsSend = (w, d) => w.readyState === 1 ? w.send(d) : w.readyState === 0 && w.queue.push(d);
const net = {
  js_net_found: () => hosted,
  js_net_host() { peers.clear(); joins = [];
    room = openWs('/host', d => { const [type, id] = d; if (type === 1) { peers.set(id, peer()); joins.push(id); } else { const p = peers.get(id); if (p) type === 2 ? p.closed = true : p.in.push(d.slice(2)); } });
    room.onclose = () => peers.forEach(p => p.closed = true); },
  js_net_join() { const p = peer(); p.ws = openWs('/join', d => p.in.push(d)); p.ws.onclose = () => p.closed = true; peers.set(0, p); return 1; },
  js_net_accept: () => joins.length ? joins.shift() : -1,
  js_net_recv(id, ptr, n) { const p = peers.get(id); if (!p) return -1; const d = p.in[0]; if (!d) return p.closed ? -1 : 0;
    const k = Math.min(n, d.length); u8().set(d.subarray(0, k), ptr); k < d.length ? p.in[0] = d.subarray(k) : p.in.shift(); return k; },
  js_net_send(id, ptr, n) { const data = u8().slice(ptr, ptr + n);
    if (id === 0) { const p = peers.get(0); if (p) wsSend(p.ws, data); } else if (room) { const m = new Uint8Array(n + 2); m[1] = id; m.set(data, 2); wsSend(room, m); } },
  js_net_close(id) {
    if (id === -1) { room?.close(); room = null; hosted = 0; }
    else if (id === 0) peers.get(0)?.ws?.close();
    else if (room) wsSend(room, new Uint8Array([2, id]));
    peers.delete(id); },
};

const env = {
  ...net,
  js_now: () => performance.now() / 1000,
  js_poll(p) { const e = queue.shift(); if (!e) return 0; new Float32Array(mem.buffer, p, 5).set(e); return 1; },
  js_grab(on) { wantGrab = !!on; if (!on && document.pointerLockElement) document.exitPointerLock(); },
  js_touch: () => +(navigator.maxTouchPoints > 0),
  js_gl: () => +!!gl,
  js_blit(w, h, p) { if (!ctx) return; if (cv.width !== w || cv.height !== h) { cv.width = w; cv.height = h; }
    const s = new Uint32Array(mem.buffer, p, w * h), img = ctx.createImageData(w, h), d = new Uint32Array(img.data.buffer);
    for (let i = 0; i < s.length; i++) { const c = s[i]; d[i] = 0xff000000 | (c & 0xff00) | (c >> 16 & 0xff) | (c & 0xff) << 16; }
    ctx.putImageData(img, 0, 0); },
  js_sound(p, n, rate, l, r) { if (!actx || actx.state !== 'running' || !n) return;
    const key = p + ':' + n; let b = sounds.get(key);
    if (!b) { b = actx.createBuffer(1, n, rate); const s = new Int16Array(mem.buffer, p, n), o = b.getChannelData(0); for (let i = 0; i < n; i++) o[i] = s[i] / 32768; sounds.set(key, b); }
    const src = actx.createBufferSource(), m = actx.createChannelMerger(2); src.buffer = b;
    [l, r].forEach((v, i) => { const g = actx.createGain(); g.gain.value = v; src.connect(g); g.connect(m, 0, i); });
    m.connect(actx.destination); src.start(); },
  js_music(p, n, vol) { music = new Audio('/' + norm(str(p, n))); music.volume = vol / 100; const a = music; a.onerror = () => a.failed = true; a.play()?.catch(() => a.failed = true); },
  js_music_stop() { music?.pause(); music = null; },
  js_music_playing: () => +!!(music && !music.ended && !music.failed),
};

const fail = e => { msg.style.display = 'flex'; msg.textContent = 'Erro: ' + (e.message || e); console.error(e); };
async function main() {
  const get = async u => { const r = await fetch(u); if (!r.ok) throw new Error(u + ': ' + r.status); return r.arrayBuffer(); };
  const [wasm, pack] = await Promise.all([get('/game.wasm'), get('/assets.pack')]);
  const v = new DataView(pack);
  for (let o = 0; o < pack.byteLength;) {
    const n = v.getUint16(o, true); const name = td.decode(new Uint8Array(pack, o + 2, n)); o += 2 + n;
    const l = v.getUint32(o, true); files.set(name, new Uint8Array(pack.slice(o + 4, o + 4 + l))); parents(name); o += 4 + l;
  }
  await openDB();
  const {instance} = await WebAssembly.instantiate(wasm, {env, gl: gli, wasi_snapshot_preview1: new Proxy(wasi, {get: (t, k) => t[k] || (() => 52)})});
  ex = instance.exports; mem = ex.memory;
  size(); ex._initialize?.(); ex.web_init();
  msg.style.display = 'none';
  const loop = () => { try { if (ex.web_frame()) { bar(); keyboard(); requestAnimationFrame(loop); } else location.reload(); } catch (e) { ex = null; fail(e); } };
  requestAnimationFrame(loop);
}
main().catch(fail);
