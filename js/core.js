/* FakeTIA core: utilities, icons, data types, addresses */
(function () {
'use strict';
const FT = window.FT = window.FT || {};

FT.FONT = '"Segoe UI", "Noto Sans", "DejaVu Sans", "Liberation Sans", Arial, sans-serif';
FT.uid = () => Math.random().toString(36).slice(2, 10);
FT.esc = s => String(s == null ? '' : s).replace(/[&<>"']/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
FT.json = (o, sp) => JSON.stringify(o, (k, v) => (k && k[0] === '_') ? undefined : v, sp);
FT.clone = o => JSON.parse(FT.json(o));

FT.h = function (tag, attrs, ...kids) {
  const el = document.createElement(tag);
  if (attrs) for (const k in attrs) {
    const v = attrs[k];
    if (v == null || v === false) continue;
    if (k === 'class') el.className = v;
    else if (k === 'style' && typeof v === 'object') Object.assign(el.style, v);
    else if (k.startsWith('on') && typeof v === 'function') el.addEventListener(k.slice(2), v);
    else if (k === 'html') el.innerHTML = v;
    else if (k === 'text') el.textContent = v;
    else if (k === 'value' || k === 'checked' || k === 'disabled' || k === 'selected') el[k] = v;
    else el.setAttribute(k, v === true ? '' : v);
  }
  for (const kid of kids.flat(Infinity)) {
    if (kid == null || kid === false) continue;
    el.append(kid instanceof Node ? kid : document.createTextNode(String(kid)));
  }
  return el;
};

const _cv = document.createElement('canvas').getContext('2d');
const _twc = new Map();
FT.textW = function (s, px = 11, bold = false) {
  const key = px + (bold ? 'b' : '') + s;
  let w = _twc.get(key);
  if (w == null) { _cv.font = (bold ? 'bold ' : '') + px + 'px ' + FT.FONT; w = _cv.measureText(s).width; _twc.set(key, w); }
  return w;
};

FT.bus = {
  _h: {},
  on(e, f) { (this._h[e] = this._h[e] || []).push(f); },
  off(e, f) { this._h[e] = (this._h[e] || []).filter(x => x !== f); },
  emit(e, ...a) { (this._h[e] || []).slice().forEach(f => { try { f(...a); } catch (err) { console.error(err); } }); }
};

FT.debounce = (f, ms) => { let t; return (...a) => { clearTimeout(t); t = setTimeout(() => f(...a), ms); }; };

/* ---------------- Icons (16x16 SVG) ---------------- */
const I = {
  folder: '<path d="M1 3.5h5l1.5 1.5H15v9H1z" fill="#f3c859" stroke="#b98b16"/>',
  project: '<rect x="1.5" y="2.5" width="13" height="11" fill="#e9f2fb" stroke="#2c64a8"/><rect x="3" y="4" width="4" height="3" fill="#2c64a8"/><rect x="9" y="4" width="4" height="3" fill="#5aa0dc"/><rect x="3" y="9" width="10" height="3" fill="#7fb6e4"/>',
  add: '<rect x="2.5" y="2.5" width="9" height="11" fill="#fff" stroke="#7a8794"/><circle cx="11.5" cy="11.5" r="3.6" fill="#2fa83a"/><path d="M11.5 9.4v4.2M9.4 11.5h4.2" stroke="#fff" stroke-width="1.5"/>',
  plc: '<rect x="1.5" y="3.5" width="13" height="9" fill="#cfd5da" stroke="#59656f"/><rect x="1.5" y="3.5" width="13" height="2.5" fill="#3f4a53"/><rect x="3" y="7.5" width="2" height="1.5" fill="#2bd22b"/><rect x="6" y="7.5" width="2" height="1.5" fill="#f4b400"/><path d="M3 10.5h10" stroke="#8a959e"/>',
  hmi: '<rect x="1.5" y="2.5" width="13" height="10" rx="1" fill="#3b464f" stroke="#222"/><rect x="3" y="4" width="10" height="7" fill="#6db3e6"/><rect x="4" y="5" width="4" height="2" fill="#fff"/>',
  network: '<rect x="1" y="2" width="5" height="4" fill="#cfd5da" stroke="#59656f"/><rect x="10" y="2" width="5" height="4" fill="#cfd5da" stroke="#59656f"/><path d="M3.5 6v5h9V6" stroke="#19a019" stroke-width="1.6" fill="none"/>',
  devcfg: '<rect x="1.5" y="3.5" width="13" height="9" fill="#e6eaee" stroke="#59656f"/><path d="M5 3.5v9M8.5 3.5v9M12 3.5v9" stroke="#59656f"/><rect x="2" y="4" width="3" height="8" fill="#9fb0bf"/>',
  diag: '<circle cx="8" cy="8" r="6.5" fill="#e8f6e8" stroke="#2a8a2a"/><path d="M3 8h2.5l1.5-3 2 6 1.5-3H13" stroke="#2a8a2a" fill="none" stroke-width="1.3"/>',
  ob: '<rect x="1.5" y="2.5" width="13" height="11" rx="1.5" fill="#7a5bc0" stroke="#4d3486"/><text x="8" y="11" font-size="7" font-weight="bold" fill="#fff" text-anchor="middle" font-family="Arial">OB</text>',
  fb: '<rect x="1.5" y="2.5" width="13" height="11" rx="1.5" fill="#2f73cc" stroke="#1d4c8c"/><text x="8" y="11" font-size="7" font-weight="bold" fill="#fff" text-anchor="middle" font-family="Arial">FB</text>',
  fc: '<rect x="1.5" y="2.5" width="13" height="11" rx="1.5" fill="#3a9b52" stroke="#236a34"/><text x="8" y="11" font-size="7" font-weight="bold" fill="#fff" text-anchor="middle" font-family="Arial">FC</text>',
  db: '<rect x="1.5" y="2.5" width="13" height="11" rx="1.5" fill="#d3962a" stroke="#8d6015"/><text x="8" y="11" font-size="7" font-weight="bold" fill="#fff" text-anchor="middle" font-family="Arial">DB</text>',
  tags: '<rect x="1.5" y="2.5" width="13" height="11" fill="#fff" stroke="#6b7884"/><rect x="2" y="3" width="12" height="2.5" fill="#f2b632"/><path d="M2 8h12M2 10.7h12M6 5.5v8" stroke="#a6b1bb"/>',
  watch: '<rect x="1.5" y="2.5" width="13" height="11" fill="#fff" stroke="#6b7884"/><rect x="2" y="3" width="12" height="2.5" fill="#6aa8de"/><circle cx="5.5" cy="10" r="2" fill="none" stroke="#333"/><circle cx="10.5" cy="10" r="2" fill="none" stroke="#333"/><path d="M7.5 10h1" stroke="#333"/>',
  screen: '<rect x="1.5" y="2.5" width="13" height="11" fill="#fff" stroke="#3d6ea8"/><rect x="1.5" y="2.5" width="13" height="2.5" fill="#3d6ea8"/><rect x="3.5" y="7" width="4" height="4" fill="#a8cdf0"/><path d="M9 8h4M9 10h3" stroke="#8aa"/>',
  hmitags: '<rect x="1.5" y="2.5" width="13" height="11" fill="#fff" stroke="#6b7884"/><rect x="2" y="3" width="12" height="2.5" fill="#3d6ea8"/><path d="M2 8h12M2 10.7h12M6 5.5v8" stroke="#a6b1bb"/>',
  conn: '<path d="M2 8h4M10 8h4" stroke="#19a019" stroke-width="2"/><rect x="5" y="5.5" width="3" height="5" fill="#59656f"/><rect x="8" y="5.5" width="3" height="5" fill="#8a959e"/>',
  alarm: '<path d="M8 2c-2.5 0-4 2-4 4.5V10l-1.5 2h11L12 10V6.5C12 4 10.5 2 8 2z" fill="#f5c518" stroke="#9a7a00"/><circle cx="8" cy="13.5" r="1.3" fill="#9a7a00"/>',
  gear: '<circle cx="8" cy="8" r="5" fill="none" stroke="#5b6873" stroke-width="2.6" stroke-dasharray="2.2 1.7"/><circle cx="8" cy="8" r="3" fill="#cfd5da" stroke="#5b6873"/>',
  page: '<path d="M3.5 1.5h6l3 3v10h-9z" fill="#fff" stroke="#6b7884"/><path d="M5 7h6M5 9h6M5 11h4" stroke="#a6b1bb"/>',
  globe: '<circle cx="8" cy="8" r="6" fill="#dcecfb" stroke="#2c64a8"/><path d="M2 8h12M8 2c-3 3-3 9 0 12M8 2c3 3 3 9 0 12" stroke="#2c64a8" fill="none"/>',
  plug: '<path d="M6 2v4M10 2v4" stroke="#444" stroke-width="1.5"/><path d="M4 6h8v3a4 4 0 0 1-8 0z" fill="#8a959e" stroke="#444"/><path d="M8 13v2" stroke="#444" stroke-width="1.5"/>',
  card: '<path d="M4 1.5h6l2.5 2.5v10.5h-8.5z" fill="#3f4a53"/><path d="M6 2v2M7.5 2v2M9 2v2" stroke="#f3c859"/>',
  new: '<path d="M3.5 1.5h6l3 3v10h-9z" fill="#fff" stroke="#55626d"/><path d="M9.5 1.5v3h3" fill="none" stroke="#55626d"/><circle cx="12" cy="12" r="3" fill="#f5c518"/>',
  open: '<path d="M1 4h5l1.5 1.5H14v2H4L1.5 13z" fill="#f3c859" stroke="#b98b16"/><path d="M4 7.5h11.5l-3 6H1.5z" fill="#f8db86" stroke="#b98b16"/>',
  save: '<rect x="2" y="2" width="12" height="12" rx="1" fill="#3e6fb0" stroke="#24467a"/><rect x="4.5" y="2.5" width="7" height="4" fill="#e9eef4"/><rect x="4" y="9" width="8" height="4.5" fill="#fff"/>',
  print: '<rect x="4" y="2" width="8" height="4" fill="#fff" stroke="#55626d"/><rect x="2" y="6" width="12" height="5" fill="#9aa6b1" stroke="#55626d"/><rect x="4" y="9" width="8" height="5" fill="#fff" stroke="#55626d"/>',
  cut: '<circle cx="4.5" cy="12" r="2" fill="none" stroke="#333" stroke-width="1.3"/><circle cx="11.5" cy="12" r="2" fill="none" stroke="#333" stroke-width="1.3"/><path d="M6 10.5L11 2M10 10.5L5 2" stroke="#55626d" stroke-width="1.3"/>',
  copy: '<rect x="2.5" y="2.5" width="8" height="9" fill="#fff" stroke="#55626d"/><rect x="5.5" y="5.5" width="8" height="9" fill="#fff" stroke="#55626d"/>',
  paste: '<rect x="2.5" y="3" width="9" height="11" rx="1" fill="#c99a52" stroke="#7d5a22"/><rect x="5" y="1.5" width="4" height="3" fill="#ddd" stroke="#555"/><rect x="7" y="7" width="7" height="8" fill="#fff" stroke="#55626d"/>',
  del: '<path d="M3.5 3.5l9 9M12.5 3.5l-9 9" stroke="#d42020" stroke-width="2.4"/>',
  undo: '<path d="M5 4L2 7l3 3" fill="none" stroke="#2c64a8" stroke-width="1.6"/><path d="M2.5 7H10a3.5 3.5 0 0 1 0 7H7" fill="none" stroke="#2c64a8" stroke-width="1.6"/>',
  redo: '<path d="M11 4l3 3-3 3" fill="none" stroke="#2c64a8" stroke-width="1.6"/><path d="M13.5 7H6a3.5 3.5 0 0 0 0 7h3" fill="none" stroke="#2c64a8" stroke-width="1.6"/>',
  compile: '<rect x="1.5" y="2.5" width="9" height="11" fill="#fff" stroke="#55626d"/><path d="M3.5 5.5h5M3.5 8h5M3.5 10.5h3" stroke="#9aa6b1"/><path d="M9 9.5l2.5 3 4-6" fill="none" stroke="#19a019" stroke-width="2"/>',
  download: '<rect x="3" y="9" width="11" height="5.5" fill="#cfd5da" stroke="#59656f"/><rect x="3" y="9" width="11" height="1.8" fill="#3f4a53"/><path d="M8.5 1v6" stroke="#19a019" stroke-width="2.2"/><path d="M5.5 5l3 3.5 3-3.5" fill="#19a019"/>',
  upload: '<rect x="3" y="9" width="11" height="5.5" fill="#cfd5da" stroke="#59656f"/><path d="M8.5 8V2" stroke="#2c64a8" stroke-width="2.2"/><path d="M5.5 4.5l3-3.5 3 3.5" fill="#2c64a8"/>',
  simstart: '<rect x="1.5" y="2.5" width="11" height="8" fill="#e6eaee" stroke="#59656f"/><rect x="1.5" y="2.5" width="11" height="2" fill="#3f4a53"/><circle cx="11.5" cy="11.5" r="4" fill="#19a019"/><path d="M10.2 9.6v3.8l3.2-1.9z" fill="#fff"/>',
  simstop: '<rect x="1.5" y="2.5" width="11" height="8" fill="#e6eaee" stroke="#59656f"/><rect x="1.5" y="2.5" width="11" height="2" fill="#3f4a53"/><circle cx="11.5" cy="11.5" r="4" fill="#d42020"/><rect x="9.8" y="9.8" width="3.4" height="3.4" fill="#fff"/>',
  online: '<path d="M1 8h4M11 8h4" stroke="#f39c1f" stroke-width="2.2"/><rect x="4.5" y="5" width="3.5" height="6" fill="#f39c1f" stroke="#9a5a00"/><rect x="8" y="5" width="3.5" height="6" fill="#f39c1f" stroke="#9a5a00"/>',
  offline: '<path d="M1 8h3.5M11.5 8H15" stroke="#7b8894" stroke-width="2.2"/><rect x="3.5" y="5" width="3.5" height="6" fill="#aab4bd" stroke="#59656f"/><rect x="9" y="5" width="3.5" height="6" fill="#aab4bd" stroke="#59656f"/>',
  accdev: '<rect x="1.5" y="5" width="8" height="6" fill="#cfd5da" stroke="#59656f"/><circle cx="11" cy="6.5" r="3.5" fill="#fff" stroke="#2c64a8" stroke-width="1.5"/><path d="M13.5 9l2 2.5" stroke="#2c64a8" stroke-width="2"/>',
  cpurun: '<rect x="1.5" y="3.5" width="13" height="9" fill="#cfd5da" stroke="#59656f"/><path d="M6 5.5v5l4.5-2.5z" fill="#19a019"/>',
  cpustop: '<rect x="1.5" y="3.5" width="13" height="9" fill="#cfd5da" stroke="#59656f"/><rect x="5.5" y="5.5" width="5" height="5" fill="#d42020"/>',
  glasses: '<circle cx="4.5" cy="9" r="3" fill="#dff1ff" stroke="#222" stroke-width="1.3"/><circle cx="11.5" cy="9" r="3" fill="#dff1ff" stroke="#222" stroke-width="1.3"/><path d="M7.5 9h1M1.5 8l1-3M14.5 8l-1-3" stroke="#222" stroke-width="1.3"/>',
  modify: '<path d="M9 1L3 9h4l-1 6 6-8H8z" fill="#f5c518" stroke="#9a7a00"/>',
  ok: '<circle cx="8" cy="8" r="6.5" fill="#1ea51e"/><path d="M4.5 8.2l2.3 2.3 4.7-4.8" stroke="#fff" stroke-width="1.8" fill="none"/>',
  warn: '<path d="M8 1.5l7 12.5H1z" fill="#f5c518" stroke="#9a7a00"/><path d="M8 6v4" stroke="#333" stroke-width="1.6"/><circle cx="8" cy="12" r=".9" fill="#333"/>',
  err: '<circle cx="8" cy="8" r="6.5" fill="#d42020"/><path d="M5.3 5.3l5.4 5.4M10.7 5.3l-5.4 5.4" stroke="#fff" stroke-width="1.8"/>',
  info: '<circle cx="8" cy="8" r="6.5" fill="#2c74c9"/><path d="M8 7v5" stroke="#fff" stroke-width="1.8"/><circle cx="8" cy="4.6" r="1.1" fill="#fff"/>',
  diff: '<circle cx="8" cy="8" r="6" fill="#f39c1f"/><path d="M8 2a6 6 0 0 1 0 12z" fill="#2c74c9"/>',
  same: '<circle cx="8" cy="8" r="6" fill="#1ea51e"/><path d="M5 8.2l2 2 4-4.2" stroke="#fff" stroke-width="1.6" fill="none"/>',
  offl: '<circle cx="8" cy="8" r="6" fill="#2c74c9"/>',
  props: '<rect x="2.5" y="2.5" width="11" height="11" fill="#fff" stroke="#55626d"/><path d="M4.5 5.5h7M4.5 8h7M4.5 10.5h4" stroke="#2c64a8"/>',
  portal: '<path d="M10 3L5 8l5 5" stroke="#0d4a55" stroke-width="2" fill="none"/>',
  overview: '<rect x="2" y="2" width="5" height="5" fill="#9fb0bf"/><rect x="9" y="2" width="5" height="5" fill="#9fb0bf"/><rect x="2" y="9" width="5" height="5" fill="#9fb0bf"/><rect x="9" y="9" width="5" height="5" fill="#9fb0bf"/>',
  instr: '<path d="M1 8h3M12 8h3" stroke="#333"/><path d="M4.5 4v8M11.5 4v8" stroke="#333" stroke-width="1.6"/>',
  'lad-no': '<path d="M0 8h5M11 8h5" stroke="#222" stroke-width="1.2"/><path d="M5.5 3.5v9M10.5 3.5v9" stroke="#222" stroke-width="1.6"/>',
  'lad-nc': '<path d="M0 8h5M11 8h5" stroke="#222" stroke-width="1.2"/><path d="M5.5 3.5v9M10.5 3.5v9" stroke="#222" stroke-width="1.6"/><path d="M5 12.5l6-9" stroke="#222" stroke-width="1.2"/>',
  'lad-coil': '<path d="M0 8h4.5M11.5 8H16" stroke="#222" stroke-width="1.2"/><path d="M6.5 3.5a6 6 0 0 0 0 9M9.5 3.5a6 6 0 0 1 0 9" stroke="#222" stroke-width="1.5" fill="none"/>',
  'lad-box': '<path d="M0 6h3M13 6h3" stroke="#222"/><rect x="3" y="2.5" width="10" height="11" fill="#fff" stroke="#222"/><text x="8" y="10" font-size="6" text-anchor="middle" font-family="Arial" font-weight="bold">??</text>',
  'lad-open': '<path d="M1 4h14M4 4v8h8" stroke="#222" stroke-width="1.3" fill="none"/><path d="M11 10l2.5 2-2.5 2" stroke="#222" fill="none"/>',
  'lad-close': '<path d="M1 4h14M4 4v8h7M11 12V4" stroke="#222" stroke-width="1.3" fill="none"/><circle cx="11" cy="4" r="1.6" fill="#222"/>',
  'lad-net': '<rect x="1.5" y="2.5" width="13" height="11" fill="#fff" stroke="#55626d"/><path d="M3 8h10" stroke="#222"/><circle cx="12" cy="12" r="3" fill="#2fa83a"/><path d="M12 10.3v3.4M10.3 12h3.4" stroke="#fff" stroke-width="1.2"/>',
  'net-del': '<rect x="1.5" y="2.5" width="13" height="11" fill="#fff" stroke="#55626d"/><path d="M3 8h10" stroke="#222"/><circle cx="12" cy="12" r="3" fill="#d42020"/><path d="M10.3 12h3.4" stroke="#fff" stroke-width="1.4"/>',
  'tb-rect': '<rect x="2" y="4" width="12" height="8" fill="#a8cdf0" stroke="#2c64a8"/>',
  'tb-circle': '<circle cx="8" cy="8" r="5.5" fill="#a8cdf0" stroke="#2c64a8"/>',
  'tb-ellipse': '<ellipse cx="8" cy="8" rx="6.5" ry="4.5" fill="#a8cdf0" stroke="#2c64a8"/>',
  'tb-line': '<path d="M2 13L14 3" stroke="#2c64a8" stroke-width="1.6"/>',
  'tb-text': '<text x="8" y="12.5" font-size="12" font-family="Arial" font-weight="bold" text-anchor="middle" fill="#2c64a8">A</text>',
  'tb-graphic': '<rect x="1.5" y="2.5" width="13" height="11" fill="#e6f2fb" stroke="#2c64a8"/><circle cx="5" cy="6" r="1.5" fill="#f5c518"/><path d="M2 13l4-5 3 3 2-2 3 4z" fill="#3a9b52"/>',
  'tb-io': '<rect x="1.5" y="4.5" width="13" height="7" fill="#fff" stroke="#2c64a8"/><text x="8" y="10.5" font-size="6.5" font-family="monospace" text-anchor="middle">123</text>',
  'tb-button': '<rect x="1.5" y="4" width="13" height="8" rx="1.5" fill="#dfe5ea" stroke="#55626d"/><path d="M4 8h8" stroke="#55626d"/>',
  'tb-symio': '<rect x="1.5" y="4.5" width="13" height="7" fill="#fff" stroke="#2c64a8"/><path d="M10.5 7l1.5 2 1.5-2z" fill="#333"/><path d="M3.5 8h5" stroke="#555"/>',
  'tb-switch': '<rect x="1.5" y="5" width="13" height="6" rx="3" fill="#2fae2f"/><circle cx="11.5" cy="8" r="2.3" fill="#fff"/>',
  'tb-bar': '<rect x="5" y="1.5" width="6" height="13" fill="#fff" stroke="#2c64a8"/><rect x="5.5" y="7" width="5" height="7" fill="#3a9b52"/>',
  'tb-gauge': '<path d="M2 11a6 6 0 0 1 12 0" fill="#fff" stroke="#2c64a8" stroke-width="1.4"/><path d="M8 11l3-4" stroke="#d42020" stroke-width="1.4"/>',
  'tb-slider': '<path d="M1.5 8h13" stroke="#55626d" stroke-width="2"/><rect x="6" y="4" width="4" height="8" fill="#dfe5ea" stroke="#55626d"/>',
  'tb-date': '<rect x="1.5" y="2.5" width="13" height="11" fill="#fff" stroke="#2c64a8"/><rect x="1.5" y="2.5" width="13" height="3" fill="#d42020"/><path d="M4 8h2M7 8h2M10 8h2M4 11h2M7 11h2" stroke="#555"/>',
  'tb-alarm': '<rect x="1.5" y="2.5" width="13" height="11" fill="#fff" stroke="#2c64a8"/><path d="M3 5.5h10M3 8h10M3 10.5h10" stroke="#d42020"/>',
  'tb-trend': '<rect x="1.5" y="2.5" width="13" height="11" fill="#fff" stroke="#2c64a8"/><path d="M2.5 11l3-4 3 2 3-5 2 3" stroke="#3a9b52" fill="none" stroke-width="1.3"/>',
  front: '<rect x="1.5" y="1.5" width="8" height="8" fill="#dfe5ea" stroke="#55626d"/><rect x="6.5" y="6.5" width="8" height="8" fill="#6db3e6" stroke="#2c64a8"/>',
  back: '<rect x="6.5" y="6.5" width="8" height="8" fill="#dfe5ea" stroke="#55626d"/><rect x="1.5" y="1.5" width="8" height="8" fill="#6db3e6" stroke="#2c64a8"/>',
  grid: '<path d="M1 4h14M1 8h14M1 12h14M4 1v14M8 1v14M12 1v14" stroke="#8aa0b4"/>',
  cat_ctrl: '<rect x="1.5" y="3.5" width="13" height="9" fill="#cfd5da" stroke="#59656f"/><rect x="1.5" y="3.5" width="13" height="2.5" fill="#3f4a53"/><rect x="3" y="7.5" width="2" height="1.5" fill="#2bd22b"/>',
  start: '<circle cx="8" cy="8" r="6.5" fill="none" stroke="#fff" stroke-width="1.5"/><path d="M6 4.8v6.4l5-3.2z" fill="#fff"/>',
  'pv-dev': '<rect x="1" y="2" width="6" height="5" fill="none" stroke="#fff" stroke-width="1.3"/><rect x="9" y="9" width="6" height="5" fill="none" stroke="#fff" stroke-width="1.3"/><path d="M4 7v4.5h5" stroke="#fff" stroke-width="1.3" fill="none"/>',
  'pv-plc': '<path d="M1 4h3M12 4h3M1 12h3M12 12h3" stroke="#fff"/><path d="M4.5 1.5v5M11.5 1.5v5M4.5 9.5v5" stroke="#fff" stroke-width="1.4"/><path d="M9.5 10a3 3 0 0 0 0 4M13.5 10a3 3 0 0 1 0 4" stroke="#fff" fill="none"/><path d="M4 4h1M11 4h1" stroke="#fff"/>',
  'pv-hmi': '<rect x="1.5" y="2.5" width="13" height="10" rx="1" fill="none" stroke="#fff" stroke-width="1.3"/><rect x="4" y="5" width="4" height="3" fill="#fff"/>',
  'pv-diag': '<path d="M1 8h3l2-4 3 8 2-4h4" stroke="#fff" stroke-width="1.5" fill="none"/>',
  'pv-motion': '<circle cx="8" cy="8" r="5.5" fill="none" stroke="#fff" stroke-width="1.4"/><path d="M8 8l3-3" stroke="#fff" stroke-width="1.6"/><circle cx="8" cy="8" r="1.2" fill="#fff"/>',
};
FT.icon = function (name, size = 16) {
  const body = I[name] || I.page;
  return `<svg class="ico" width="${size}" height="${size}" viewBox="0 0 16 16" xmlns="http://www.w3.org/2000/svg">${body}</svg>`;
};
FT.iconEl = (name, size) => { const s = document.createElement('span'); s.style.display = 'inline-flex'; s.innerHTML = FT.icon(name, size); return s; };

/* ---------------- Data types ---------------- */
const T = FT.types = {};
T.ELEMENTARY = ['Bool', 'Byte', 'Word', 'DWord', 'SInt', 'Int', 'DInt', 'USInt', 'UInt', 'UDInt', 'Real', 'LReal', 'Time', 'Char', 'String'];
T.SYSTEM = ['IEC_TIMER', 'TON_TIME', 'TOF_TIME', 'TP_TIME', 'TONR_TIME', 'IEC_COUNTER', 'CTU_INT', 'CTD_INT', 'CTUD_INT', 'R_TRIG', 'F_TRIG'];
const INTS = { SInt: [8, true], Int: [16, true], DInt: [32, true], USInt: [8, false], UInt: [16, false], UDInt: [32, false], Byte: [8, false], Word: [16, false], DWord: [32, false], Time: [32, true] };
T.isInt = t => !!INTS[t];
T.isNum = t => !!INTS[t] || t === 'Real' || t === 'LReal';
T.isReal = t => t === 'Real' || t === 'LReal';
T.isBitStr = t => t === 'Byte' || t === 'Word' || t === 'DWord';
T.isElementary = t => T.ELEMENTARY.includes(t);
T.sysKind = function (t) {
  if (/^(IEC_TIMER|TON_TIME|TOF_TIME|TP_TIME|TONR_TIME)$/.test(t)) return 'timer';
  if (/^(IEC_COUNTER|CTU_INT|CTD_INT|CTUD_INT)$/.test(t)) return 'counter';
  if (t === 'R_TRIG' || t === 'F_TRIG') return 'trig';
  return null;
};
T.MEMBERS = {
  timer: { IN: 'Bool', PT: 'Time', Q: 'Bool', ET: 'Time' },
  counter: { CU: 'Bool', CD: 'Bool', R: 'Bool', LD: 'Bool', QU: 'Bool', QD: 'Bool', Q: 'Bool', PV: 'Int', CV: 'Int' },
  trig: { CLK: 'Bool', Q: 'Bool' },
};
T.newSys = function (k) {
  if (k === 'timer') return { IN: false, PT: 0, Q: false, ET: 0 };
  if (k === 'counter') return { CU: false, CD: false, R: false, LD: false, QU: false, QD: false, Q: false, PV: 0, CV: 0 };
  if (k === 'trig') return { CLK: false, Q: false };
  return {};
};
function wrap(n, bits, signed) {
  const m = Math.pow(2, bits);
  n = ((n % m) + m) % m;
  if (signed && n >= m / 2) n -= m;
  return n;
}
T.coerce = function (type, v) {
  if (type === 'Bool') {
    if (typeof v === 'string') return /^(true|1)$/i.test(v.trim());
    return !!v;
  }
  if (INTS[type]) {
    let n = typeof v === 'boolean' ? (v ? 1 : 0) : Number(v);
    if (!isFinite(n)) n = 0;
    n = Math.trunc(n);
    return wrap(n, INTS[type][0], INTS[type][1]);
  }
  if (type === 'Real') { const n = typeof v === 'boolean' ? +v : Number(v); return isFinite(n) ? Math.fround(n) : 0; }
  if (type === 'LReal') { const n = typeof v === 'boolean' ? +v : Number(v); return isFinite(n) ? n : 0; }
  if (type === 'Char') return String(v == null ? ' ' : v).slice(0, 1) || ' ';
  if (type === 'String') return String(v == null ? '' : v).slice(0, 254);
  return v;
};
T.def = function (type) {
  if (type === 'Bool') return false;
  if (type === 'String') return '';
  if (type === 'Char') return ' ';
  const k = T.sysKind(type);
  if (k) return T.newSys(k);
  return 0;
};
T.fmtTime = function (ms) {
  ms = Math.trunc(ms || 0);
  let s = ms < 0 ? '-' : ''; ms = Math.abs(ms);
  const parts = [];
  const d = Math.floor(ms / 86400000); ms %= 86400000;
  const h = Math.floor(ms / 3600000); ms %= 3600000;
  const m = Math.floor(ms / 60000); ms %= 60000;
  const sec = Math.floor(ms / 1000); ms %= 1000;
  if (d) parts.push(d + 'D'); if (h) parts.push(h + 'H'); if (m) parts.push(m + 'M'); if (sec) parts.push(sec + 'S'); if (ms) parts.push(ms + 'MS');
  return 'T#' + s + (parts.join('_') || '0MS');
};
T.parseTime = function (txt) {
  const m = /^(?:T|TIME)#(-)?([0-9a-z_.]+)$/i.exec(String(txt).trim());
  if (!m) return null;
  const re = /(\d+(?:\.\d+)?)(ms|d|h|m|s)/gi;
  let total = 0, mm, consumed = '';
  while ((mm = re.exec(m[2]))) {
    const v = parseFloat(mm[1]); const u = mm[2].toLowerCase();
    total += v * { ms: 1, s: 1000, m: 60000, h: 3600000, d: 86400000 }[u];
    consumed += mm[0];
  }
  if (consumed.length !== m[2].replace(/_/g, '').length) return null;
  return Math.round(m[1] ? -total : total);
};
T.fmtReal = function (v) {
  if (!isFinite(v)) return String(v);
  if (v === 0) return '0.0';
  const a = Math.abs(v);
  if (a >= 1e7 || a < 1e-5) return v.toExponential(6).replace(/\.?0+e/, 'e');
  let s = String(Number(v.toPrecision(7)));
  if (!/[.e]/.test(s)) s += '.0';
  return s;
};
T.format = function (type, v, fmt) {
  if (v === undefined) return '';
  if (type === 'Bool') return v ? 'TRUE' : 'FALSE';
  if (type === 'Time') return T.fmtTime(v);
  if (T.isReal(type)) return T.fmtReal(v);
  if (type === 'String') return "'" + v + "'";
  if (type === 'Char') return "'" + v + "'";
  if (T.isBitStr(type) && fmt !== 'dec') {
    const bits = INTS[type][0];
    return '16#' + (v >>> 0).toString(16).toUpperCase().padStart(bits / 4, '0');
  }
  if (typeof v === 'object') return '...';
  return String(v);
};
// Parse a user-entered value for a given data type (modify values, start values)
T.parseValue = function (type, txt) {
  txt = String(txt).trim();
  if (type === 'Bool') {
    if (/^(true|1)$/i.test(txt)) return true;
    if (/^(false|0)$/i.test(txt)) return false;
    throw new Error('Invalid Bool value');
  }
  if (type === 'Time') {
    const t = T.parseTime(txt);
    if (t != null) return t;
    if (/^-?\d+$/.test(txt)) return parseInt(txt, 10);
    throw new Error('Invalid Time value (e.g. T#5s)');
  }
  if (type === 'String' || type === 'Char') return T.coerce(type, txt.replace(/^'(.*)'$/, '$1'));
  const lit = T.parseLiteral(txt);
  if (!lit || !(T.isNum(lit.type) || lit.type === 'Bool')) throw new Error('Invalid numeric value');
  return T.coerce(type, lit.value);
};
// Literal constants: returns {type, value} or null
T.parseLiteral = function (txt) {
  const s = String(txt).trim();
  if (/^true$/i.test(s)) return { type: 'Bool', value: true };
  if (/^false$/i.test(s)) return { type: 'Bool', value: false };
  let m;
  if ((m = /^(?:(SINT|INT|DINT|USINT|UINT|UDINT|BYTE|WORD|DWORD|REAL|LREAL)#)?([+-]?)(?:(16|2|8)#([0-9a-f_]+)|(\d+(?:\.\d+)?(?:e[+-]?\d+)?|\.\d+))$/i.exec(s))) {
    let v;
    if (m[3]) v = parseInt(m[4].replace(/_/g, ''), +m[3]);
    else v = parseFloat(m[5]);
    if (m[2] === '-') v = -v;
    let type = m[1] ? ({ SINT: 'SInt', INT: 'Int', DINT: 'DInt', USINT: 'USInt', UINT: 'UInt', UDINT: 'UDInt', BYTE: 'Byte', WORD: 'Word', DWORD: 'DWord', REAL: 'Real', LREAL: 'LReal' })[m[1].toUpperCase()] : null;
    if (!type) {
      if (m[3]) type = v > 0xFFFF ? 'DWord' : v > 0xFF ? 'Word' : 'Byte';
      else if (/[.e]/i.test(m[5])) type = 'Real';
      else type = (v > 32767 || v < -32768) ? 'DInt' : 'Int';
    }
    return { type, value: v };
  }
  const t = T.parseTime(s);
  if (t != null) return { type: 'Time', value: t };
  if ((m = /^'(.*)'$/.exec(s))) return { type: m[1].length === 1 ? 'Char' : 'String', value: m[1] };
  return null;
};
T.compatible = function (want, have) {
  if (!want || !have || want === have) return true;
  if (want === 'num') return T.isNum(have);
  if (want === 'any') return true;
  if (want === 'Bool' || have === 'Bool') return false;
  if (want === 'Time') return have === 'DInt' || have === 'Time';
  if (T.isNum(want) && T.isNum(have)) return true;
  return false;
};

/* ---------------- Addresses ---------------- */
const A = FT.addr = {};
A.parse = function (s) {
  const m = /^%?([IQM])(?:([BWD])(\d+)|X?(\d+)\.([0-7]))$/i.exec(String(s).trim());
  if (!m) return null;
  if (m[2]) return { area: m[1].toUpperCase(), size: m[2].toUpperCase(), byte: +m[3], bit: 0 };
  return { area: m[1].toUpperCase(), size: 'X', byte: +m[4], bit: +m[5] };
};
A.format = a => '%' + a.area + (a.size === 'X' ? a.byte + '.' + a.bit : a.size + a.byte);
A.norm = s => { const a = A.parse(s); return a ? A.format(a) : s; };
A.sizeFor = function (type) {
  if (type === 'Bool') return 'X';
  if (/^(Byte|SInt|USInt|Char)$/.test(type)) return 'B';
  if (/^(Word|Int|UInt)$/.test(type)) return 'W';
  if (/^(DWord|DInt|UDInt|Real|Time)$/.test(type)) return 'D';
  return null;
};
A.bytes = sz => ({ X: 0, B: 1, W: 2, D: 4 })[sz];
A.defaultType = sz => ({ X: 'Bool', B: 'Byte', W: 'Word', D: 'DWord' })[sz];
// Re-type an address (e.g. %M0.0 -> %MW0 when switching Bool -> Int)
A.retype = function (s, type) {
  const a = A.parse(s); const sz = A.sizeFor(type);
  if (!a || !sz) return s;
  return A.format({ area: a.area, size: sz, byte: a.byte, bit: 0 });
};
A.next = function (s, type) {
  const a = A.parse(s); if (!a) return '';
  const sz = A.sizeFor(type) || a.size;
  if (a.size === 'X' && sz === 'X') {
    let bit = a.bit + 1, byte = a.byte;
    if (bit > 7) { bit = 0; byte++; }
    return A.format({ area: a.area, size: 'X', byte, bit });
  }
  const nb = a.byte + Math.max(A.bytes(a.size), 1);
  return A.format({ area: a.area, size: sz, byte: nb, bit: 0 });
};
A.overlaps = function (a, b) {
  if (!a || !b || a.area !== b.area) return false;
  const la = Math.max(A.bytes(a.size), 1), lb = Math.max(A.bytes(b.size), 1);
  if (a.size === 'X' && b.size === 'X') return a.byte === b.byte && a.bit === b.bit;
  return a.byte < b.byte + lb && b.byte < a.byte + la;
};
})();
