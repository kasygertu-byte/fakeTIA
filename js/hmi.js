/* FakeTIA HMI: screen editor, toolbox, HMI tags, connections, alarms, compile and runtime simulation */
(function () {
'use strict';
const FT = window.FT, h = FT.h, M = FT.model, T = FT.types, APP = FT.app;
const HM = FT.hmi = { lastCompile: {} };
const SH = () => FT.shell;
const ED = FT.ED;

/* ======================= Graphics ======================= */
HM.GRAPHICS = {
  motor: (c, w, hh) => `<svg viewBox="0 0 100 100" width="${w}" height="${hh}" preserveAspectRatio="xMidYMid meet"><rect x="8" y="28" width="62" height="44" rx="6" fill="${c}" stroke="#333" stroke-width="2"/><path d="M14 28v44M22 28v44M30 28v44M38 28v44M46 28v44M54 28v44M62 28v44" stroke="#0003" stroke-width="2"/><rect x="70" y="44" width="22" height="12" fill="#999" stroke="#333" stroke-width="2"/><rect x="16" y="72" width="46" height="10" fill="#666"/><circle cx="39" cy="50" r="13" fill="#fff" stroke="#333" stroke-width="2"/><text x="39" y="56" font-size="16" text-anchor="middle" font-family="Arial" font-weight="bold">M</text></svg>`,
  pump: (c, w, hh) => `<svg viewBox="0 0 100 100" width="${w}" height="${hh}" preserveAspectRatio="xMidYMid meet"><circle cx="50" cy="50" r="38" fill="${c}" stroke="#333" stroke-width="3"/><path d="M30 24L84 50 30 76z" fill="#fff8" stroke="#333" stroke-width="3"/></svg>`,
  valve: (c, w, hh) => `<svg viewBox="0 0 100 100" width="${w}" height="${hh}" preserveAspectRatio="xMidYMid meet"><path d="M8 30L50 52 8 74zM92 30L50 52 92 74z" fill="${c}" stroke="#333" stroke-width="3"/><path d="M50 52V20" stroke="#333" stroke-width="3"/><rect x="34" y="10" width="32" height="12" fill="${c}" stroke="#333" stroke-width="3"/></svg>`,
  tank: (c, w, hh) => `<svg viewBox="0 0 100 100" width="${w}" height="${hh}" preserveAspectRatio="none"><path d="M10 12Q50 0 90 12V88Q50 100 10 88z" fill="${c}" stroke="#333" stroke-width="2.5"/><path d="M10 12Q50 24 90 12" fill="none" stroke="#333" stroke-width="1.5"/></svg>`,
  fan: (c, w, hh) => `<svg viewBox="0 0 100 100" width="${w}" height="${hh}" preserveAspectRatio="xMidYMid meet"><circle cx="50" cy="50" r="44" fill="${c}" stroke="#333" stroke-width="3"/><path d="M50 50C40 20 60 14 62 24S56 44 50 50C80 42 84 62 74 64S54 56 50 50C34 76 18 64 24 56S44 54 50 50" fill="#fff9" stroke="#333" stroke-width="2"/><circle cx="50" cy="50" r="6" fill="#333"/></svg>`,
  lamp: (c, w, hh) => `<svg viewBox="0 0 100 100" width="${w}" height="${hh}" preserveAspectRatio="xMidYMid meet"><circle cx="50" cy="50" r="44" fill="#555" stroke="#222" stroke-width="3"/><circle cx="50" cy="50" r="34" fill="${c}" stroke="#222" stroke-width="2"/><ellipse cx="40" cy="38" rx="12" ry="8" fill="#fff6"/></svg>`,
  conveyor: (c, w, hh) => `<svg viewBox="0 0 200 60" width="${w}" height="${hh}" preserveAspectRatio="none"><rect x="4" y="14" width="192" height="32" rx="16" fill="${c}" stroke="#333" stroke-width="3"/>${[20, 60, 100, 140, 180].map(x => `<circle cx="${x}" cy="30" r="10" fill="#ddd" stroke="#333" stroke-width="2"/>`).join('')}</svg>`,
  pipe: (c, w, hh) => `<svg viewBox="0 0 100 20" width="${w}" height="${hh}" preserveAspectRatio="none"><rect x="0" y="2" width="100" height="16" fill="${c}" stroke="#333" stroke-width="2"/><rect x="0" y="5" width="100" height="4" fill="#fff5"/></svg>`,
  sensor: (c, w, hh) => `<svg viewBox="0 0 100 100" width="${w}" height="${hh}" preserveAspectRatio="xMidYMid meet"><rect x="20" y="30" width="60" height="40" rx="6" fill="${c}" stroke="#333" stroke-width="3"/><path d="M80 50h16M86 40l8 10-8 10" stroke="#d42020" stroke-width="3" fill="none"/></svg>`,
};

/* ======================= Item types ======================= */
const COMMON = { visible: true };
HM.TYPES = {
  line: { name: 'Line', icon: 'tb-line', cat: 'Basic objects', w: 120, h: 4, p: { color: '#000000', width: 2 } },
  ellipse: { name: 'Ellipse', icon: 'tb-ellipse', cat: 'Basic objects', w: 100, h: 60, p: { fill: '#9fc6e7', border: '#000000', bw: 1 } },
  circle: { name: 'Circle', icon: 'tb-circle', cat: 'Basic objects', w: 50, h: 50, p: { fill: '#9fc6e7', border: '#000000', bw: 1 } },
  rect: { name: 'Rectangle', icon: 'tb-rect', cat: 'Basic objects', w: 120, h: 70, p: { fill: '#9fc6e7', border: '#000000', bw: 1, radius: 0 } },
  text: { name: 'Text field', icon: 'tb-text', cat: 'Basic objects', w: 120, h: 26, p: { text: 'Text', size: 16, color: '#000000', fill: 'transparent', bold: false, align: 'left' } },
  graphic: { name: 'Graphic view', icon: 'tb-graphic', cat: 'Basic objects', w: 80, h: 80, p: { shape: 'motor', color: '#9aa4ad' } },
  iofield: { name: 'I/O field', icon: 'tb-io', cat: 'Elements', w: 110, h: 30, p: { tag: '', mode: 'io', fmt: 'dec', dec: 0, unit: '', size: 16, fill: '#ffffff', color: '#000000', align: 'right' } },
  button: { name: 'Button', icon: 'tb-button', cat: 'Elements', w: 110, h: 44, p: { text: 'Text', size: 15, fill: '#dfe5ea', color: '#000000' } },
  symio: { name: 'Symbolic I/O field', icon: 'tb-symio', cat: 'Elements', w: 130, h: 30, p: { tag: '', list: '0=Off\n1=On', mode: 'out', size: 15, fill: '#ffffff', color: '#000000' } },
  switch: { name: 'Switch', icon: 'tb-switch', cat: 'Elements', w: 100, h: 36, p: { tag: '', on: 'ON', off: 'OFF' } },
  bar: { name: 'Bar', icon: 'tb-bar', cat: 'Elements', w: 44, h: 150, p: { tag: '', min: 0, max: 100, color: '#2fae2f', fill: '#e7ebef', dir: 'up' } },
  gauge: { name: 'Gauge', icon: 'tb-gauge', cat: 'Elements', comfort: true, w: 160, h: 160, p: { tag: '', min: 0, max: 100, unit: '', title: '' } },
  slider: { name: 'Slider', icon: 'tb-slider', cat: 'Elements', comfort: true, w: 200, h: 40, p: { tag: '', min: 0, max: 100 } },
  datetime: { name: 'Date/time field', icon: 'tb-date', cat: 'Elements', w: 170, h: 30, p: { size: 14, fill: '#ffffff', color: '#000000' } },
  alarmview: { name: 'Alarm view', icon: 'tb-alarm', cat: 'Controls', w: 520, h: 200, p: {} },
  trendview: { name: 'Trend view', icon: 'tb-trend', cat: 'Controls', w: 400, h: 220, p: { tags: '', min: 0, max: 100, span: 60 } },
};
// Basic Panels (KTP400/700/900/1200 Basic) do not offer Gauge and Slider; Comfort panels do.
HM.isBasic = dev => /Basic/.test(dev.model || '');
HM.FUNCS = {
  SetBit: { tag: true }, ResetBit: { tag: true }, InvertBit: { tag: true }, SetBitWhileKeyPressed: { tag: true },
  SetValue: { tag: true, value: true }, IncreaseValue: { tag: true, value: true }, DecreaseValue: { tag: true, value: true },
  ActivateScreen: { screen: true }, StopRuntime: {},
};
HM.newItem = function (dev, scr, type, x, y) {
  const d = HM.TYPES[type];
  const names = dev.screens.flatMap(s => s.items.map(i => i.name));
  const it = { id: FT.uid(), type, name: M.uniqueName(names, d.name + '_1'), x: Math.round(x), y: Math.round(y), w: d.w, h: d.h, p: Object.assign({}, d.p), anim: {}, ev: { click: [], press: [], release: [] } };
  return it;
};

/* ======================= Connections and tags ======================= */
HM.ensureConnection = function (hmi, plc) {
  if (!plc) return null;
  let c = hmi.connections.find(x => x.plcId === plc.id);
  if (!c) { c = { id: FT.uid(), name: M.uniqueName(hmi.connections.map(x => x.name), 'HMI_Connection_1'), plcId: plc.id, driver: /\b15\d\d/.test(plc.model) ? 'SIMATIC S7 1500' : 'SIMATIC S7 1200' }; hmi.connections.push(c); }
  hmi.networked = plc.networked = true;
  return c;
};
HM.allTags = dev => dev.tagTables.flatMap(t => t.tags);
HM.findTag = (dev, name) => HM.allTags(dev).find(t => t.name.toLowerCase() === String(name).toLowerCase());
HM.plcOf = (dev, tag) => { const c = dev.connections.find(x => x.name === tag.conn); return c ? M.dev(APP.project, c.plcId) : null; };
// List for tag pickers: HMI tags plus PLC tags (which are created as HMI tags when picked)
HM.tagPickList = function (dev) {
  return () => {
    const out = HM.allTags(dev).map(t => ({ v: t.name, t: `${t.type}  ${t.conn ? '(' + t.plcTag + ')' : '<Internal>'}` }));
    for (const c of dev.connections) {
      const pl = M.dev(APP.project, c.plcId); if (!pl) continue;
      for (const g of M.allTags(pl)) if (g.hmiAccess !== false && !HM.allTags(dev).some(t => t.plcTag === '"' + g.name + '"')) out.push({ v: `${pl.name}."${g.name}"`, t: `${g.type} ${g.addr} - PLC tag`, plc: pl, op: '"' + g.name + '"', type: g.type });
      for (const b of pl.blocks) if (b.type === 'DB' && !b.instanceOf) for (const v of b.vars) if (T.isElementary(v.type)) out.push({ v: `${pl.name}."${b.name}".${v.name}`, t: `${v.type} - DB`, plc: pl, op: `"${b.name}".${v.name}`, type: v.type });
    }
    return out;
  };
};
// Resolve user input to an HMI tag name; PLC references create an HMI tag automatically.
HM.bindTag = function (dev, text) {
  text = String(text || '').trim();
  if (!text) return '';
  if (HM.findTag(dev, text)) return HM.findTag(dev, text).name;
  let m = /^([^.]+)\.(".+)$/.exec(text);
  let plc = null, op = null;
  if (m) { plc = M.plcs(APP.project).find(p => p.name === m[1]); op = m[2]; }
  if (!plc) {
    const conn = dev.connections[0];
    plc = conn && M.dev(APP.project, conn.plcId);
    op = text.startsWith('"') ? text : '"' + text + '"';
    if (plc && FT.plc.resolve(plc, null, op).err) plc = null;
  }
  if (!plc) {
    FT.ui.alert(`"${text}" is neither an HMI tag nor a PLC tag. Create it in the HMI tags table, or connect the HMI to a PLC.`);
    return null;
  }
  const r = FT.plc.resolve(plc, null, op);
  if (r.err) { FT.ui.alert(r.err); return null; }
  const conn = HM.ensureConnection(dev, plc);
  const name = M.uniqueName(HM.allTags(dev).map(t => t.name), op.replace(/"/g, '').replace(/\./g, '_'));
  dev.tagTables[0].tags.push({ id: FT.uid(), name, type: r.type, conn: conn.name, plcTag: op, acq: '100 ms', comment: '' });
  APP.status(`HMI tag "${name}" created and connected to ${plc.name} tag ${op}.`, 'info');
  return name;
};
function tagField(dev, get, set, label = 'Tag') {
  const inp = h('input', { type: 'text', value: get() || '', placeholder: '<none>' });
  const apply = v => { const n = HM.bindTag(dev, v); if (n == null) { inp.value = get() || ''; return; } inp.value = n; set(n); };
  FT.ui.autocomplete(inp, HM.tagPickList(dev), it => apply(it.v));
  inp.onchange = () => apply(inp.value);
  inp.onkeydown = e => { e.stopPropagation(); if (e.key === 'Enter') inp.blur(); };
  return { label, type: 'custom', el: inp };
}

/* ======================= Item rendering ======================= */
function fmtNum(v, p, type) {
  if (v === undefined) return '#####';
  if (typeof v === 'boolean') v = v ? 1 : 0;
  if (p.fmt === 'string') return String(v);
  if (p.fmt === 'hex') return (Number(v) >>> 0).toString(16).toUpperCase();
  if (p.fmt === 'bin') return (Number(v) >>> 0).toString(2);
  if (type === 'Time') return T.fmtTime(v);
  if (typeof v === 'string') return v;
  return Number(v).toFixed(Math.max(0, Math.min(6, p.dec | 0))) + (p.unit ? ' ' + p.unit : '');
}
const INT_LIMITS = { SInt: [-128, 127], Int: [-32768, 32767], DInt: [-2147483648, 2147483647], USInt: [0, 255], UInt: [0, 65535], UDInt: [0, 4294967295], Byte: [0, 255], Word: [0, 65535], DWord: [0, 4294967295] };
function fmtShort(v) { v = Number(v); return String(Math.round(v * 10) / 10); }
function parseList(s) { return String(s || '').split('\n').map(l => { const m = /^\s*(-?\d+)\s*=\s*(.*)$/.exec(l); return m ? { v: +m[1], t: m[2] } : null; }).filter(Boolean); }
function animState(it, val) {
  const out = { visible: true };
  const ap = it.anim && it.anim.appearance;
  if (ap && ap.tag) {
    const v = val(ap.tag);
    if (v !== undefined) {
      const nv = typeof v === 'boolean' ? (v ? 1 : 0) : Number(v);
      for (const r of ap.rows || []) {
        const m = /^\s*(-?[\d.]+)\s*(?:-\s*(-?[\d.]+))?\s*$/.exec(String(r.v));
        if (!m) continue;
        const lo = +m[1], hi = m[2] != null ? +m[2] : lo;
        if (nv >= lo && nv <= hi) { if (r.bg) out.bg = r.bg; if (r.fg) out.fg = r.fg; out.flash = !!r.flash; break; }
      }
    }
  }
  const vi = it.anim && it.anim.visibility;
  if (vi && vi.tag) {
    const v = val(vi.tag);
    if (v !== undefined) { const nv = typeof v === 'boolean' ? +v : Number(v); const inr = nv >= Number(vi.min || 0) && nv <= Number(vi.max == null || vi.max === '' ? 1 : vi.max); out.visible = vi.hide ? !inr : inr; }
  }
  return out;
}
// Returns {el, update()}; ctx: {mode:'edit'|'rt', val(name), write(name,v), type(name), rt}
HM.render = function (it, ctx) {
  const p = it.p, rt = ctx.mode === 'rt';
  const el = h('div', { class: 'hi' + (rt ? '' : ' edit'), 'data-iid': it.id, style: { left: it.x + 'px', top: it.y + 'px', width: it.w + 'px', height: Math.max(it.h, 1) + 'px' } });
  let update = () => {};
  const val = name => rt ? ctx.val(name) : undefined;
  const applyAnim = (target, bgKey, fgKey) => {
    if (!rt) return;
    const a = animState(it, ctx.val);
    el.style.visibility = a.visible ? '' : 'hidden';
    const bg = a.bg || (bgKey && p[bgKey]);
    if (target && bgKey) target.style[bgKey === 'color' && it.type !== 'graphic' ? 'color' : 'background'] = bg;
    if (a.fg && target) target.style.color = a.fg;
    el.style.animation = a.flash ? 'blink 0.8s steps(1) infinite' : '';
    return a;
  };
  switch (it.type) {
    case 'rect': case 'circle': case 'ellipse': {
      const s = h('div', { style: { width: '100%', height: '100%', background: p.fill, border: `${p.bw}px solid ${p.border}`, borderRadius: it.type === 'rect' ? (p.radius || 0) + 'px' : '50%' } });
      el.append(s);
      update = () => { const a = applyAnim(null); if (a) s.style.background = a.bg || p.fill; };
      break;
    }
    case 'line': {
      el.innerHTML = `<svg width="100%" height="100%" style="overflow:visible"><line x1="0" y1="${it.h / 2}" x2="${it.w}" y2="${it.h / 2}" stroke="${p.color}" stroke-width="${p.width}"/></svg>`;
      update = () => applyAnim(null);
      break;
    }
    case 'text': {
      const s = h('div', { style: { width: '100%', height: '100%', display: 'flex', alignItems: 'center', justifyContent: { left: 'flex-start', center: 'center', right: 'flex-end' }[p.align], fontSize: p.size + 'px', color: p.color, background: p.fill, fontWeight: p.bold ? 'bold' : 'normal', whiteSpace: 'pre', padding: '0 2px' } }, p.text);
      el.append(s);
      update = () => { const a = applyAnim(null); if (a) { s.style.background = a.bg || p.fill; s.style.color = a.fg || p.color; } };
      break;
    }
    case 'graphic': {
      const draw = c => { el.innerHTML = (HM.GRAPHICS[p.shape] || HM.GRAPHICS.motor)(c, it.w, it.h); };
      draw(p.color);
      let last = p.color;
      update = () => { const a = applyAnim(null); if (a) { const c = a.bg || p.color; if (c !== last) { last = c; draw(c); } } };
      break;
    }
    case 'iofield': {
      const s = h('div', { class: 'hio' + (rt && p.mode !== 'out' ? ' in' : ''), style: { fontSize: p.size + 'px', background: p.fill, color: p.color, justifyContent: { left: 'flex-start', center: 'center', right: 'flex-end' }[p.align || 'right'] } }, rt ? '' : (p.tag ? fmtNum(p.fmt === 'string' ? 'Text' : 0, p) : '000'));
      el.append(s);
      if (rt) {
        update = () => { const a = applyAnim(null); if (a) { s.style.background = a.bg || p.fill; s.style.color = a.fg || p.color; } if (!s.querySelector('input')) s.textContent = fmtNum(ctx.val(p.tag), p, ctx.type(p.tag)); };
        if (p.mode !== 'out') s.onclick = () => {
          if (s.querySelector('input')) return;
          const cur = ctx.val(p.tag);
          const inp = h('input', { type: 'text', value: cur === undefined ? '' : (typeof cur === 'number' && p.fmt === 'dec' ? Number(cur.toFixed(p.dec | 0)) : cur), style: { width: '100%', height: '100%', border: 'none', font: 'inherit', textAlign: 'right', outline: '2px solid #f5c518' } });
          s.textContent = ''; s.append(inp); inp.focus(); inp.select();
          let closed = false;
          const done = ok => { if (closed) return; closed = true; if (ok) { const ty = ctx.type(p.tag); try { let v = inp.value.trim(); if (p.fmt === 'hex') v = parseInt(v, 16); else if (p.fmt === 'bin') v = parseInt(v, 2); const lim = INT_LIMITS[ty]; if (lim && (Number(v) < lim[0] || Number(v) > lim[1])) throw new Error(`value ${v} is outside the limits of ${ty} (${lim[0]} .. ${lim[1]})`); ctx.write(p.tag, ty === 'String' ? inp.value : T.parseValue(ty || 'Real', String(v))); } catch (e) { ctx.rt.flashMsg('Invalid input: ' + e.message); } } inp.remove(); update(); };
          inp.onkeydown = e => { e.stopPropagation(); if (e.key === 'Enter') done(true); if (e.key === 'Escape') done(false); };
          inp.onblur = () => done(false);
        };
      }
      break;
    }
    case 'button': {
      const b = h('div', { class: 'hbtn', style: { fontSize: p.size + 'px', background: p.fill !== '#dfe5ea' ? p.fill : '', color: p.color } }, p.text);
      el.append(b);
      update = () => { const a = applyAnim(null); if (a && a.bg) b.style.background = a.bg; else b.style.background = p.fill !== '#dfe5ea' ? p.fill : ''; if (a && a.fg) b.style.color = a.fg; };
      break;
    }
    case 'symio': {
      const list = parseList(p.list);
      const s = h('div', { class: 'hio' + (rt && p.mode === 'io' ? ' in' : ''), style: { fontSize: p.size + 'px', background: p.fill, color: p.color, justifyContent: 'space-between' } }, h('span'), rt && p.mode === 'io' ? h('span', null, '▾') : null);
      el.append(s);
      const lbl = s.firstChild;
      lbl.textContent = rt ? '' : (list[0] ? list[0].t : 'Text');
      if (rt) {
        update = () => { applyAnim(null); const v = ctx.val(p.tag); const nv = typeof v === 'boolean' ? +v : v; const e = list.find(x => x.v === nv); lbl.textContent = v === undefined ? '#####' : (e ? e.t : String(v)); };
        if (p.mode === 'io') s.onclick = e => { const r = s.getBoundingClientRect(); FT.ui.menu(r.left, r.bottom, list.map(x => ({ label: x.t, action: () => ctx.write(p.tag, ctx.type(p.tag) === 'Bool' ? !!x.v : x.v) }))); };
      }
      break;
    }
    case 'switch': {
      const s = h('div', { class: 'hsw' }, h('div', { class: 'k' }), h('div', { class: 't' }, p.off));
      el.append(s);
      if (rt) {
        update = () => { applyAnim(null); const v = !!ctx.val(p.tag); s.classList.toggle('on', v); s.lastChild.textContent = v ? p.on : p.off; };
        s.onclick = () => ctx.write(p.tag, !ctx.val(p.tag));
      }
      break;
    }
    case 'bar': {
      const f = h('div', { class: 'f', style: { background: p.color } });
      const lab = h('div', { style: { position: 'absolute', left: 0, right: 0, top: '2px', textAlign: 'center', fontSize: '11px', color: '#333' } });
      const b = h('div', { class: 'hbar', style: { background: p.fill } }, f, lab);
      el.append(b);
      const setv = v => { const r = Math.max(0, Math.min(1, (Number(v) - p.min) / ((p.max - p.min) || 1))); if (p.dir === 'right') { f.style.height = '100%'; f.style.width = r * 100 + '%'; } else { f.style.width = '100%'; f.style.height = r * 100 + '%'; } };
      setv(rt ? 0 : (p.min + p.max) / 2);
      if (rt) update = () => { const a = applyAnim(null); if (a && a.bg) f.style.background = a.bg; else f.style.background = p.color; const v = ctx.val(p.tag); setv(v || 0); lab.textContent = v === undefined ? '###' : fmtShort(v); };
      break;
    }
    case 'gauge': {
      const draw = v => {
        const r = v === undefined ? 0 : Math.max(0, Math.min(1, (Number(v) - p.min) / ((p.max - p.min) || 1)));
        const ang = -135 + r * 270;
        let ticks = '';
        for (let i = 0; i <= 10; i++) { const a = (-135 + i * 27) * Math.PI / 180; ticks += `<line x1="${50 + 36 * Math.sin(a)}" y1="${50 - 36 * Math.cos(a)}" x2="${50 + 42 * Math.sin(a)}" y2="${50 - 42 * Math.cos(a)}" stroke="#333" stroke-width="${i % 5 ? 1 : 2}"/>`; if (i % 5 === 0) ticks += `<text x="${50 + 28 * Math.sin(a)}" y="${53 - 28 * Math.cos(a)}" font-size="7" text-anchor="middle">${p.min + (p.max - p.min) * i / 10}</text>`; }
        el.innerHTML = `<svg viewBox="0 0 100 100" width="100%" height="100%"><circle cx="50" cy="50" r="47" fill="#f4f6f8" stroke="#555" stroke-width="2"/>${ticks}<text x="50" y="72" font-size="8" text-anchor="middle">${FT.esc(p.title || '')}</text><text x="50" y="84" font-size="9" text-anchor="middle" font-weight="bold">${v === undefined ? (rt ? '###' : '') : fmtShort(v)} ${FT.esc(p.unit || '')}</text><line x1="50" y1="50" x2="${50 + 34 * Math.sin(ang * Math.PI / 180)}" y2="${50 - 34 * Math.cos(ang * Math.PI / 180)}" stroke="#d42020" stroke-width="2.5"/><circle cx="50" cy="50" r="4" fill="#333"/></svg>`;
      };
      draw(rt ? undefined : (p.min + p.max) / 2);
      if (rt) { let last; update = () => { applyAnim(null); const v = ctx.val(p.tag); if (v !== last) { last = v; draw(v); } }; }
      break;
    }
    case 'slider': {
      const r = h('input', { type: 'range', min: p.min, max: p.max, step: 'any', style: { width: '100%', height: '100%' }, disabled: !rt });
      el.append(r);
      if (rt) { let drag = false; r.onpointerdown = () => drag = true; r.onpointerup = () => drag = false; r.oninput = () => ctx.write(p.tag, +r.value); update = () => { applyAnim(null); if (!drag) { const v = ctx.val(p.tag); if (v !== undefined) r.value = v; } }; }
      break;
    }
    case 'datetime': {
      const fmt = () => { const d = new Date(); return d.toLocaleDateString() + ' ' + d.toLocaleTimeString(); };
      const s = h('div', { class: 'hio', style: { fontSize: p.size + 'px', background: p.fill, color: p.color, justifyContent: 'center', whiteSpace: 'nowrap', overflow: 'hidden' } }, fmt());
      el.append(s);
      update = () => { s.textContent = fmt(); };
      break;
    }
    case 'alarmview': {
      const box = h('div', { class: 'alv' });
      el.append(box);
      const draw = () => {
        box.innerHTML = '';
        const t = h('table', null, h('tr', null, h('th', null, 'No.'), h('th', null, 'Time'), h('th', null, 'Date'), h('th', null, 'Status'), h('th', null, 'Text')));
        const list = rt ? ctx.rt.alarmList() : [{ a: { id: 1, text: 'Alarm text' }, st: 'I', t: new Date() }];
        list.forEach(x => t.append(h('tr', { class: x.a.cls === 'Errors' && x.st !== 'IA' ? 'err' : 'ack' }, h('td', null, String(x.a.id)), h('td', null, x.t.toLocaleTimeString()), h('td', null, x.t.toLocaleDateString()), h('td', null, x.st), h('td', null, x.a.text))));
        const ack = h('button', { class: 'btn small' }, 'Ack');
        if (rt) ack.onclick = () => ctx.rt.ackAll();
        box.append(h('div', { style: { flex: 1, overflow: 'auto' } }, t), h('div', { class: 'ft' }, ack));
      };
      draw();
      if (rt) { let sig = ''; update = () => { const s = ctx.rt.alarmSig(); if (s !== sig) { sig = s; draw(); } }; }
      break;
    }
    case 'trendview': {
      const cv = h('canvas', { width: it.w, height: it.h, style: { background: '#fff', border: '1px solid #66737f', width: '100%', height: '100%' } });
      el.append(cv);
      const tags = String(p.tags || '').split(',').map(s => s.trim()).filter(Boolean);
      const cols = ['#d42020', '#2c64a8', '#19a019', '#c08000'];
      const draw = data => {
        const g = cv.getContext('2d'), W = cv.width, H = cv.height;
        g.clearRect(0, 0, W, H);
        g.strokeStyle = '#e2e6ea'; g.lineWidth = 1;
        for (let i = 1; i < 5; i++) { g.beginPath(); g.moveTo(0, H * i / 5); g.lineTo(W, H * i / 5); g.stroke(); g.beginPath(); g.moveTo(W * i / 5, 0); g.lineTo(W * i / 5, H); g.stroke(); }
        g.fillStyle = '#555'; g.font = '10px sans-serif'; g.fillText(String(p.max), 2, 10); g.fillText(String(p.min), 2, H - 3);
        tags.forEach((tg, ti) => {
          g.fillStyle = cols[ti % 4]; g.fillText(tg, W - 8 - g.measureText(tg).width, 12 + ti * 12);
          const arr = data && data[tg]; if (!arr || arr.length < 2) return;
          g.strokeStyle = cols[ti % 4]; g.lineWidth = 2; g.beginPath();
          const now = performance.now(), span = (p.span || 60) * 1000;
          arr.forEach(([t, v], i) => { const x = W - (now - t) / span * W; const y = H - (Number(v) - p.min) / ((p.max - p.min) || 1) * H; if (i) g.lineTo(x, y); else g.moveTo(x, y); });
          g.stroke();
        });
      };
      draw(null);
      if (rt) {
        const data = {}; let last = 0;
        update = () => { const now = performance.now(); if (now - last < 200) return; last = now; for (const tg of tags) { const v = ctx.val(tg); if (v === undefined) continue; (data[tg] = data[tg] || []).push([now, typeof v === 'boolean' ? +v : v]); while (data[tg].length && now - data[tg][0][0] > (p.span || 60) * 1000 + 2000) data[tg].shift(); } draw(data); };
      }
      break;
    }
  }
  if (it.visible === false && rt) el.style.display = 'none';
  return { el, update };
};

/* ======================= Screen editor ======================= */
ED.screen = {
  obj: ed => ed.dev().screens.find(s => s.id === ed.objId),
  exists: ed => !!(ed.dev() && ED.screen.obj(ed)),
  title: ed => ED.screen.obj(ed).name, icon: () => 'screen', crumbs: ed => ['Screens', ED.screen.title(ed)],
  taskcards: () => ['toolbox', 'tasks', 'libraries'],
  mount(ed) {
    ed.state = { sel: [], zoom: 1, grid: true };
    ed.tools = h('div', { class: 'ed-tools' });
    ed.body = h('div', { class: 'ed-body', style: { background: '#c9d2db' } });
    ed.el.append(ed.tools, ed.body);
    ED.screen.refresh(ed);
    SH().select(ED.screen.screenSel(ed));
  },
  show(ed) { const s = ed.state.sel; SH().select(s.length === 1 ? ED.screen.itemSel(ed, ED.screen.obj(ed).items.find(i => i.id === s[0])) : ED.screen.screenSel(ed)); },
  refresh(ed) {
    const dev = ed.dev(), scr = ED.screen.obj(ed);
    ed.tools.innerHTML = '';
    const zs = h('select', { style: { height: '22px' } }, [0.5, 0.75, 1, 1.25, 1.5].map(z => h('option', { value: z, selected: z === ed.state.zoom }, (z * 100) + '%')));
    zs.onchange = () => { ed.state.zoom = +zs.value; ED.screen.refresh(ed); };
    const tb = (ic, t, f, on) => { const b = h('div', { class: 'tb-btn' + (on ? ' on' : ''), title: t, html: FT.icon(ic) }); b.onclick = f; return b; };
    ed.tools.append(tb('grid', 'Show/snap to grid', () => { ed.state.grid = !ed.state.grid; ED.screen.refresh(ed); }, ed.state.grid), tb('front', 'Bring to front', () => ED.screen.order(ed, 1)), tb('back', 'Send to back', () => ED.screen.order(ed, -1)),
      tb('del', 'Delete', () => ED.screen.cmd(ed, 'delete')), h('div', { class: 'tb-sep' }), h('span', null, 'Zoom '), zs, h('div', { class: 'tb-sep' }),
      tb('simstart', 'Start runtime simulation', () => HM.startRuntime(dev)), h('span', { class: 'hint', style: { marginLeft: '8px' } }, 'Drag objects from the Toolbox task card onto the screen.'));
    ed.body.innerHTML = '';
    const z = ed.state.zoom;
    const scrEl = h('div', { class: 'scr', style: { width: dev.w + 'px', height: dev.h + 'px', background: scr.bg, transform: `scale(${z})`, transformOrigin: '0 0', backgroundImage: ed.state.grid ? 'radial-gradient(#0002 1px, transparent 1px)' : '', backgroundSize: '10px 10px' } });
    const holder = h('div', { style: { width: dev.w * z + 'px', height: dev.h * z + 'px', overflow: 'hidden', position: 'relative' } }, scrEl);
    const keys = dev.keys ? h('div', { class: 'keys' }, Array.from({ length: dev.keys }, (_, i) => h('div', { class: 'fkey' }, 'F' + (i + 1)))) : null;
    ed.body.append(h('div', { class: 'hmi-wrap' }, h('div', { class: 'bezel' }, holder, keys, h('div', { class: 'lbl' }, dev.model.toUpperCase()))));
    ed.scrEl = scrEl;
    for (const it of scr.items) scrEl.append(HM.render(it, { mode: 'edit' }).el);
    ED.screen.drawSel(ed);
    scrEl.onmousedown = e => ED.screen.onMouse(ed, e);
    scrEl.oncontextmenu = e => {
      e.preventDefault();
      const iel = e.target.closest('[data-iid]');
      if (iel && !ed.state.sel.includes(iel.dataset.iid)) { ed.state.sel = [iel.dataset.iid]; ED.screen.drawSel(ed); }
      FT.ui.menu(e.clientX, e.clientY, [{ label: 'Copy', icon: 'copy', sc: 'Ctrl+C', action: () => ED.screen.cmd(ed, 'copy') }, { label: 'Paste', icon: 'paste', sc: 'Ctrl+V', action: () => ED.screen.cmd(ed, 'paste') },
        { label: 'Delete', icon: 'del', sc: 'Del', action: () => ED.screen.cmd(ed, 'delete') }, '-', { label: 'Bring to front', icon: 'front', action: () => ED.screen.order(ed, 1) }, { label: 'Send to back', icon: 'back', action: () => ED.screen.order(ed, -1) }]);
    };
  },
  drawSel(ed) {
    ed.scrEl.querySelectorAll('.hsel').forEach(x => x.remove());
    const scr = ED.screen.obj(ed);
    for (const id of ed.state.sel) {
      const it = scr.items.find(i => i.id === id); if (!it) continue;
      const s = h('div', { class: 'hsel', style: { left: it.x - 1 + 'px', top: it.y - 1 + 'px', width: it.w + 2 + 'px', height: Math.max(it.h, 1) + 2 + 'px' } });
      if (ed.state.sel.length === 1) for (const [hx, hy, c] of [[0, 0, 'nw'], [.5, 0, 'n'], [1, 0, 'ne'], [0, .5, 'w'], [1, .5, 'e'], [0, 1, 'sw'], [.5, 1, 's'], [1, 1, 'se']])
        s.append(h('div', { class: 'hh', 'data-h': c, style: { left: `calc(${hx * 100}% - 4px)`, top: `calc(${hy * 100}% - 4px)`, cursor: c + '-resize' } }));
      ed.scrEl.append(s);
    }
  },
  snap(ed, v) { return ed.state.grid ? Math.round(v / 5) * 5 : Math.round(v); },
  onMouse(ed, e) {
    if (e.button !== 0) return;
    const scr = ED.screen.obj(ed), z = ed.state.zoom;
    const hd = e.target.closest('[data-h]');
    if (hd) {
      e.preventDefault();
      const it = scr.items.find(i => i.id === ed.state.sel[0]);
      const o = { x: it.x, y: it.y, w: it.w, h: it.h }, sx = e.clientX, sy = e.clientY, c = hd.dataset.h;
      const mv = ev => {
        const dx = (ev.clientX - sx) / z, dy = (ev.clientY - sy) / z;
        if (c.includes('e')) it.w = Math.max(4, ED.screen.snap(ed, o.w + dx));
        if (c.includes('s')) it.h = Math.max(it.type === 'line' ? 1 : 4, ED.screen.snap(ed, o.h + dy));
        if (c.includes('w')) { const nw = Math.max(4, ED.screen.snap(ed, o.w - dx)); it.x = o.x + o.w - nw; it.w = nw; }
        if (c.includes('n')) { const nh = Math.max(4, ED.screen.snap(ed, o.h - dy)); it.y = o.y + o.h - nh; it.h = nh; }
        const el = ed.scrEl.querySelector(`[data-iid="${it.id}"]`); el.replaceWith(HM.render(it, { mode: 'edit' }).el); ED.screen.drawSel(ed);
      };
      const up = () => { removeEventListener('mousemove', mv); removeEventListener('mouseup', up); APP.commit('Resize', ed); SH().select(ED.screen.itemSel(ed, it)); };
      addEventListener('mousemove', mv); addEventListener('mouseup', up);
      return;
    }
    const iel = e.target.closest('[data-iid]');
    if (!iel) { ed.state.sel = []; ED.screen.drawSel(ed); SH().select(ED.screen.screenSel(ed)); return; }
    e.preventDefault();
    const id = iel.dataset.iid;
    if (e.shiftKey || e.ctrlKey) { ed.state.sel = ed.state.sel.includes(id) ? ed.state.sel.filter(x => x !== id) : ed.state.sel.concat(id); }
    else if (!ed.state.sel.includes(id)) ed.state.sel = [id];
    ED.screen.drawSel(ed);
    const items = ed.state.sel.map(i => scr.items.find(x => x.id === i)).filter(Boolean);
    const orig = items.map(i => [i.x, i.y]);
    const sx = e.clientX, sy = e.clientY; let moved = false;
    const mv = ev => {
      const dx = (ev.clientX - sx) / z, dy = (ev.clientY - sy) / z;
      if (!moved && Math.abs(dx) + Math.abs(dy) < 3) return;
      moved = true;
      items.forEach((it, i) => { it.x = ED.screen.snap(ed, orig[i][0] + dx); it.y = ED.screen.snap(ed, orig[i][1] + dy); const el = ed.scrEl.querySelector(`[data-iid="${it.id}"]`); el.style.left = it.x + 'px'; el.style.top = it.y + 'px'; });
      ED.screen.drawSel(ed);
    };
    const up = () => { removeEventListener('mousemove', mv); removeEventListener('mouseup', up); if (moved) APP.commit('Move', ed); SH().select(items.length === 1 ? ED.screen.itemSel(ed, items[0]) : { title: items.length + ' objects', groups: [] }); };
    addEventListener('mousemove', mv); addEventListener('mouseup', up);
  },
  addAt(ed, type, cx, cy) {
    const dev = ed.dev(), scr = ED.screen.obj(ed);
    let x = 20, y = 20;
    if (cx != null) { const r = ed.scrEl.getBoundingClientRect(); x = (cx - r.left) / ed.state.zoom; y = (cy - r.top) / ed.state.zoom; }
    const it = HM.newItem(dev, scr, type, ED.screen.snap(ed, x), ED.screen.snap(ed, y));
    if (type === 'graphic' && FT.TC.toolbox._shape) it.p.shape = FT.TC.toolbox._shape;
    scr.items.push(it);
    ed.state.sel = [it.id];
    APP.commit('Add ' + type, ed);
    ED.screen.refresh(ed);
    SH().select(ED.screen.itemSel(ed, it));
  },
  order(ed, dir) {
    const scr = ED.screen.obj(ed);
    const sel = scr.items.filter(i => ed.state.sel.includes(i.id));
    scr.items = scr.items.filter(i => !ed.state.sel.includes(i.id));
    scr.items = dir > 0 ? scr.items.concat(sel) : sel.concat(scr.items);
    APP.commit('Order', ed); ED.screen.refresh(ed);
  },
  cmd(ed, c) {
    const scr = ED.screen.obj(ed);
    if (c === 'delete') { scr.items = scr.items.filter(i => !ed.state.sel.includes(i.id)); ed.state.sel = []; APP.commit('Delete', ed); ED.screen.refresh(ed); SH().select(ED.screen.screenSel(ed)); }
    if (c === 'copy' || c === 'cut') { FT.clipboard = { kind: 'hmi', data: FT.clone(scr.items.filter(i => ed.state.sel.includes(i.id))) }; if (c === 'cut') ED.screen.cmd(ed, 'delete'); }
    if (c === 'paste' && FT.clipboard && FT.clipboard.kind === 'hmi') {
      const names = ed.dev().screens.flatMap(s => s.items.map(i => i.name));
      const items = FT.clone(FT.clipboard.data).map(i => { i.id = FT.uid(); i.x += 20; i.y += 20; i.name = M.uniqueName(names, i.name); names.push(i.name); return i; });
      scr.items.push(...items); ed.state.sel = items.map(i => i.id); FT.clipboard.data = FT.clone(items);
      APP.commit('Paste', ed); ED.screen.refresh(ed);
    }
  },
  onKey(ed, e) {
    const k = e.key.toLowerCase();
    if (e.key === 'Delete') { ED.screen.cmd(ed, 'delete'); return; }
    if (e.ctrlKey && (k === 'c' || k === 'x' || k === 'v')) { ED.screen.cmd(ed, { c: 'copy', x: 'cut', v: 'paste' }[k]); return; }
    if (e.key.startsWith('Arrow') && ed.state.sel.length) {
      e.preventDefault();
      const scr = ED.screen.obj(ed), d = e.shiftKey ? 10 : 1;
      scr.items.filter(i => ed.state.sel.includes(i.id)).forEach(it => { if (e.key === 'ArrowLeft') it.x -= d; if (e.key === 'ArrowRight') it.x += d; if (e.key === 'ArrowUp') it.y -= d; if (e.key === 'ArrowDown') it.y += d; });
      APP.commit('Nudge', ed); ED.screen.refresh(ed);
    }
  },
  screenSel(ed) {
    const dev = ed.dev(), scr = ED.screen.obj(ed);
    return { title: scr.name + ' [Screen]', groups: [{ name: 'General', render: el => el.append(FT.ui.form([
      { label: 'Name', get: () => scr.name, set: v => { scr.name = v; APP.commit('Screen', ed); SH().renderEdHead(ed); } },
      { label: 'Number', type: 'number', get: () => scr.number, set: v => { scr.number = v; APP.commit('Screen', ed); } },
      { label: 'Background color', type: 'color', get: () => scr.bg, set: v => { scr.bg = v; APP.commit('Screen', ed); ED.screen.refresh(ed); } },
      { label: 'Start screen', type: 'check', get: () => dev.startScreen === scr.id, set: v => { if (v) dev.startScreen = scr.id; APP.commit('Start screen', ed); } }])) }] };
  },
  itemSel(ed, it) {
    if (!it) return null;
    const dev = ed.dev(), t = HM.TYPES[it.type], p = it.p;
    const re = () => { APP.commit('Property', ed); ED.screen.refresh(ed); };
    const F = (label, key, type, extra) => Object.assign({ label, type, get: () => p[key], set: v => { p[key] = v; re(); } }, extra || {});
    const general = [{ label: 'Name', get: () => it.name, set: v => { it.name = v; APP.commit('Name', ed); } }, { label: 'Type', type: 'ro', value: t.name }];
    const tagF = (lbl, key) => tagField(dev, () => p[key], v => { p[key] = v; re(); }, lbl);
    if (['iofield', 'symio', 'switch', 'bar', 'gauge', 'slider'].includes(it.type)) general.push(tagF('Process tag', 'tag'));
    if (it.type === 'iofield') general.push(F('Mode', 'mode', 'select', { options: [['io', 'Input/output'], ['out', 'Output'], ['in', 'Input']] }), F('Display format', 'fmt', 'select', { options: [['dec', 'Decimal'], ['hex', 'Hexadecimal'], ['bin', 'Binary'], ['string', 'String']] }), F('Decimal places', 'dec', 'number'), F('Unit', 'unit', 'text'));
    if (it.type === 'symio') general.push(F('Mode', 'mode', 'select', { options: [['out', 'Output'], ['io', 'Input/output']] }), F('Text list (value=text per line)', 'list', 'textarea'));
    if (it.type === 'switch') general.push(F('Text ON', 'on', 'text'), F('Text OFF', 'off', 'text'));
    if (['bar', 'gauge', 'slider', 'trendview'].includes(it.type)) general.push(F('Minimum', 'min', 'number'), F('Maximum', 'max', 'number'));
    if (it.type === 'gauge') general.push(F('Unit', 'unit', 'text'), F('Title', 'title', 'text'));
    if (it.type === 'bar') general.push(F('Direction', 'dir', 'select', { options: [['up', 'Bottom to top'], ['right', 'Left to right']] }));
    if (it.type === 'trendview') general.push(F('Tags (comma separated HMI tags)', 'tags', 'text'), F('Time span (s)', 'span', 'number'));
    if (it.type === 'text' || it.type === 'button') general.push(F('Text', 'text', 'textarea'));
    if (it.type === 'graphic') general.push(F('Graphic', 'shape', 'select', { options: Object.keys(HM.GRAPHICS) }));
    const appearance = [];
    if ('fill' in p) appearance.push(F('Background color', 'fill', 'color'));
    if ('color' in p) appearance.push(F(it.type === 'graphic' ? 'Color' : it.type === 'bar' ? 'Bar color' : 'Text / line color', 'color', 'color'));
    if ('border' in p) appearance.push(F('Border color', 'border', 'color'), F('Border width', 'bw', 'number'));
    if ('radius' in p) appearance.push(F('Corner radius', 'radius', 'number'));
    if ('size' in p) appearance.push(F('Font size', 'size', 'number'));
    if ('bold' in p) appearance.push(F('Bold', 'bold', 'check'));
    if ('align' in p) appearance.push(F('Alignment', 'align', 'select', { options: ['left', 'center', 'right'] }));
    if ('width' in p) appearance.push(F('Line width', 'width', 'number'));
    const layout = ['x', 'y', 'w', 'h'].map(k => ({ label: { x: 'Position X', y: 'Position Y', w: 'Width', h: 'Height' }[k], type: 'number', get: () => it[k], set: v => { it[k] = v; APP.commit('Layout', ed); ED.screen.refresh(ed); } }));
    const groups = [{ name: 'General', render: el => el.append(FT.ui.form(general)) }];
    if (appearance.length) groups.push({ name: 'Appearance', render: el => el.append(FT.ui.form(appearance)) });
    groups.push({ name: 'Layout', render: el => el.append(FT.ui.form(layout)) });
    const anim = [{ name: 'Appearance', render: el => ED.screen.animAppearance(ed, it, el) }, { name: 'Visibility', render: el => ED.screen.animVisibility(ed, it, el) }];
    const evs = ['click', 'press', 'release'].map(k => ({ name: { click: 'Click', press: 'Press', release: 'Release' }[k], render: el => ED.screen.eventEditor(ed, it, k, el) }));
    return { title: `${it.name} [${t.name}]`, subtabs: [{ name: 'Properties', groups }, { name: 'Animations', groups: anim }, { name: 'Events', groups: evs }] };
  },
  animAppearance(ed, it, el) {
    const dev = ed.dev();
    it.anim = it.anim || {};
    const a = it.anim.appearance = it.anim.appearance || { tag: '', rows: [] };
    const re = () => { APP.commit('Animation', ed); SH().renderInspector(); };
    el.append(FT.ui.form([tagField(dev, () => a.tag, v => { a.tag = v; re(); }, 'Tag')]));
    const t = h('table', { class: 'fnlist' }, h('tr', null, h('th', null, 'Value / range (e.g. 0, 1 or 10-20)'), h('th', null, 'Background color'), h('th', null, 'Foreground color'), h('th', null, 'Flashing'), h('th')));
    a.rows.forEach((r, i) => {
      const v = h('input', { type: 'text', value: r.v }); v.onchange = () => { r.v = v.value; APP.commit('Animation', ed); };
      const bg = h('input', { type: 'color', value: r.bg || '#00ff00' }); bg.onchange = () => { r.bg = bg.value; APP.commit('Animation', ed); };
      const fg = h('input', { type: 'color', value: r.fg || '#000000' }); fg.onchange = () => { r.fg = fg.value; APP.commit('Animation', ed); };
      const fl = h('input', { type: 'checkbox', checked: !!r.flash }); fl.onchange = () => { r.flash = fl.checked; APP.commit('Animation', ed); };
      t.append(h('tr', null, h('td', null, v), h('td', null, bg), h('td', null, fg), h('td', { style: { textAlign: 'center' } }, fl), h('td', null, h('span', { style: { cursor: 'pointer', color: '#c00' }, onclick: () => { a.rows.splice(i, 1); re(); } }, '✕'))));
    });
    el.append(t, h('button', { class: 'btn small', style: { marginTop: '6px' }, onclick: () => { a.rows.push({ v: String(a.rows.length), bg: a.rows.length ? '#19c219' : '#8a949c', fg: '' }); re(); } }, 'Add value'),
      h('div', { class: 'hint', style: { marginTop: '6px' } }, 'Example "lamp": tag = Motor, value 0 → grey, value 1 → green. Bool tags use 0 and 1.'));
  },
  animVisibility(ed, it, el) {
    const dev = ed.dev();
    it.anim = it.anim || {};
    const v = it.anim.visibility = it.anim.visibility || { tag: '', min: 1, max: 1, hide: false };
    const re = () => APP.commit('Animation', ed);
    el.append(FT.ui.form([tagField(dev, () => v.tag, x => { v.tag = x; re(); SH().renderInspector(); }, 'Tag'),
      { label: 'Range from', type: 'number', get: () => v.min, set: x => { v.min = x; re(); } }, { label: 'Range to', type: 'number', get: () => v.max, set: x => { v.max = x; re(); } },
      { label: 'Within range', type: 'select', options: [['show', 'Visible'], ['hide', 'Invisible']], get: () => v.hide ? 'hide' : 'show', set: x => { v.hide = x === 'hide'; re(); } }]));
  },
  eventEditor(ed, it, key, el) {
    const dev = ed.dev();
    it.ev = it.ev || { click: [], press: [], release: [] };
    const list = it.ev[key] = it.ev[key] || [];
    const re = () => { APP.commit('Event', ed); SH().renderInspector(); };
    const t = h('table', { class: 'fnlist' }, h('tr', null, h('th', { style: { width: '200px' } }, 'Function'), h('th', null, 'Tag (input/output)'), h('th', { style: { width: '110px' } }, 'Value / Screen'), h('th', { style: { width: '24px' } })));
    list.forEach((f, i) => {
      const fs = h('select', null, Object.keys(HM.FUNCS).map(n => h('option', { value: n, selected: n === f.fn }, n)));
      fs.onchange = () => { f.fn = fs.value; re(); };
      const spec = HM.FUNCS[f.fn] || {};
      let tagEl = h('span', { class: 'hint' }, '-');
      if (spec.tag) { const fld = tagField(dev, () => f.tag, v => { f.tag = v; APP.commit('Event', ed); }); tagEl = fld.el; }
      let valEl = h('span', { class: 'hint' }, '-');
      if (spec.value) { valEl = h('input', { type: 'text', value: f.value == null ? '' : f.value }); valEl.onchange = () => { f.value = valEl.value; APP.commit('Event', ed); }; }
      if (spec.screen) { valEl = h('select', null, h('option', { value: '' }, '<select>'), dev.screens.map(s => h('option', { value: s.id, selected: s.id === f.screen }, s.name))); valEl.onchange = () => { f.screen = valEl.value; APP.commit('Event', ed); }; }
      t.append(h('tr', null, h('td', null, fs), h('td', null, tagEl), h('td', null, valEl), h('td', null, h('span', { style: { cursor: 'pointer', color: '#c00' }, onclick: () => { list.splice(i, 1); re(); } }, '✕'))));
    });
    const add = h('select', null, h('option', { value: '' }, '<Add function>'), Object.keys(HM.FUNCS).map(n => h('option', { value: n }, n)));
    add.onchange = () => { if (!add.value) return; list.push({ fn: add.value, tag: '', value: '' }); re(); };
    t.append(h('tr', null, h('td', null, add), h('td'), h('td'), h('td')));
    el.append(t, h('div', { class: 'hint', style: { marginTop: '8px', lineHeight: 1.5 } },
      key === 'press' ? 'Tip: for a momentary push button use "SetBitWhileKeyPressed" on Press - the bit is reset automatically on release.' : key === 'click' ? 'Click = press and release on the object. Use ActivateScreen for navigation buttons.' : 'Release is executed when the button is released.'));
  },
};

/* ======================= Toolbox task card ======================= */
FT.TC.toolbox = { title: 'Toolbox', render(el, ed) {
  if (!ed || ed.type !== 'screen') { el.append(h('div', { class: 'tc-note' }, 'Open an HMI screen to use the toolbox.')); return; }
  const cats = ['Basic objects', 'Elements', 'Controls'];
  for (const c of cats) {
    el.append(h('div', { class: 'pane-head' }, h('span', { class: 'tg' }, '◢'), c));
    const body = h('div', { class: 'pane-body hmi-tb' });
    for (const k in HM.TYPES) {
      const t = HM.TYPES[k]; if (t.cat !== c) continue;
      if (t.comfort && HM.isBasic(ed.dev())) continue;
      const row = h('div', { class: 'ins', title: 'Drag onto the screen or double-click' }, FT.iconEl(t.icon), h('span', null, t.name));
      row.onmousedown = e => { FT.TC.toolbox._shape = null; const a = SH().active; FT.ui.drag(e, { label: t.name, icon: t.icon, onDrop: (tg, x, y) => { if (a && a.scrEl && tg && a.scrEl.parentNode.contains(tg)) ED.screen.addAt(a, k, x, y); } }); };
      row.ondblclick = () => { FT.TC.toolbox._shape = null; ED.screen.addAt(SH().active, k); };
      body.append(row);
    }
    el.append(body);
  }
  el.append(h('div', { class: 'pane-head' }, h('span', { class: 'tg' }, '◢'), 'Graphics'));
  const gb = h('div', { class: 'pane-body', style: { display: 'flex', flexWrap: 'wrap', gap: '4px', padding: '6px' } });
  for (const g in HM.GRAPHICS) {
    const cell = h('div', { title: g, style: { width: '58px', height: '58px', border: '1px solid #c3ccd5', background: '#fff', display: 'flex', alignItems: 'center', justifyContent: 'center', cursor: 'grab' }, html: HM.GRAPHICS[g]('#9aa4ad', 46, 46) });
    cell.onmousedown = e => { const a = SH().active; FT.ui.drag(e, { label: g, icon: 'tb-graphic', onDrop: (tg, x, y) => { if (a && a.scrEl && tg && a.scrEl.parentNode.contains(tg)) { FT.TC.toolbox._shape = g; ED.screen.addAt(a, 'graphic', x, y); } } }); };
    cell.ondblclick = () => { FT.TC.toolbox._shape = g; ED.screen.addAt(SH().active, 'graphic'); };
    gb.append(cell);
  }
  el.append(gb);
} };

HM.addScreen = function (dev) {
  const s = { id: FT.uid(), name: M.uniqueName(dev.screens.map(x => x.name), 'Screen_1'), number: Math.max(0, ...dev.screens.map(x => x.number)) + 1, bg: '#d6dde3', items: [] };
  dev.screens.push(s);
  SH().expanded.add('screens:' + dev.id);
  APP.commit('Add screen');
  SH().openEditor('screen', dev.id, s.id);
};

/* ======================= HMI tags editor ======================= */
ED.hmitags = {
  exists: ed => !!ed.dev() && (ed.objId === '*' || ed.dev().tagTables.some(t => t.id === ed.objId)),
  title: ed => ed.objId === '*' ? 'HMI tags' : ed.dev().tagTables.find(t => t.id === ed.objId).name, icon: () => 'hmitags', crumbs: ed => ['HMI tags', ED.hmitags.title(ed)],
  mount(ed) { ed.body = h('div', { class: 'ed-body' }); ed.el.append(ed.body); ED.hmitags.refresh(ed); },
  refresh(ed) {
    const dev = ed.dev();
    const tables = ed.objId === '*' ? dev.tagTables : dev.tagTables.filter(t => t.id === ed.objId);
    const t = h('table', { class: 'grid' }, h('colgroup', null, ...[30, 170, 90, 150, 90, 190, 100, 90, null].map(x => h('col', { style: x ? { width: x + 'px' } : {} }))),
      h('tr', null, ...['', 'Name', 'Data type', 'Connection', 'PLC name', 'PLC tag', 'Address', 'Acq. cycle', 'Comment'].map(x => h('th', null, x))));
    for (const tb of tables) tb.tags.forEach((g, i) => {
      const pl = HM.plcOf(dev, g);
      const res = pl && g.plcTag ? FT.plc.resolve(pl, null, g.plcTag) : null;
      const nm = h('input', { type: 'text', value: g.name }); nm.onchange = () => { const v = nm.value.trim(); if (!v || (HM.findTag(dev, v) && HM.findTag(dev, v) !== g)) { FT.ui.alert('Invalid or duplicate name.'); nm.value = g.name; return; } ED.hmitags.renameRefs(dev, g.name, v); g.name = v; APP.commit('HMI tag', ed); };
      const ty = h('input', { type: 'text', value: g.type, disabled: !!g.conn }); FT.ui.autocomplete(ty, () => T.ELEMENTARY.map(v => ({ v })));
      ty.onchange = () => { const v = T.ELEMENTARY.find(x => x.toLowerCase() === ty.value.trim().toLowerCase()); if (!v) { ty.value = g.type; return; } g.type = v; APP.commit('HMI tag', ed); };
      const cs = h('select', null, h('option', { value: '' }, '<Internal tag>'), dev.connections.map(c => h('option', { value: c.name, selected: c.name === g.conn }, c.name)));
      cs.onchange = () => { g.conn = cs.value; if (!g.conn) g.plcTag = ''; APP.commit('HMI tag', ed); ED.hmitags.refresh(ed); };
      const pt = h('input', { type: 'text', value: g.plcTag || '', disabled: !g.conn });
      if (pl) FT.ui.autocomplete(pt, () => FT.ED.operandList(pl, null)());
      pt.onchange = () => { const v = FT.ED.normOperand(pl, null, pt.value); const r = FT.plc.resolve(pl, null, v); g.plcTag = v; if (!r.err) g.type = r.type; APP.commit('HMI tag', ed); ED.hmitags.refresh(ed); };
      const acq = h('select', null, ['100 ms', '500 ms', '1 s', '2 s'].map(a => h('option', { selected: a === g.acq }, a))); acq.onchange = () => { g.acq = acq.value; APP.commit('HMI tag', ed); };
      const cm = h('input', { type: 'text', value: g.comment || '' }); cm.onchange = () => { g.comment = cm.value; APP.commit('HMI tag', ed); };
      t.append(h('tr', null, h('td', { class: 'num', style: { cursor: 'pointer' }, title: 'Delete', onclick: () => { tb.tags.splice(i, 1); APP.commit('HMI tag', ed); ED.hmitags.refresh(ed); } }, String(i + 1)),
        h('td', null, nm), h('td', null, ty), h('td', null, cs), h('td', { class: 'ro' }, pl ? pl.name : ''), h('td', { class: res && res.err ? 'bad' : '' }, pt), h('td', { class: 'ro' }, res && !res.err ? (res.addr || '<symbolic access>') : ''), h('td', null, acq), h('td', null, cm)));
    });
    const add = h('input', { type: 'text', placeholder: '<Add new>' });
    add.onchange = () => { const v = add.value.trim(); if (!v || HM.findTag(dev, v)) return; (tables[0] || dev.tagTables[0]).tags.push({ id: FT.uid(), name: v, type: 'Int', conn: '', plcTag: '', acq: '100 ms', comment: '' }); APP.commit('HMI tag', ed); ED.hmitags.refresh(ed); };
    t.append(h('tr', { class: 'addnew' }, h('td'), h('td', null, add), ...Array.from({ length: 7 }, () => h('td'))));
    ed.body.innerHTML = '';
    ed.body.append(t, h('div', { class: 'hint', style: { padding: '6px' } }, 'HMI tags connect screen objects to PLC tags. They are also created automatically when you pick a PLC tag in an object\'s properties. Internal tags exist only in the HMI.'));
  },
  renameRefs(dev, from, to) {
    const fix = o => { if (!o || typeof o !== 'object') return; for (const k in o) { if ((k === 'tag') && o[k] === from) o[k] = to; else if (k === 'tags' && typeof o[k] === 'string') o[k] = o[k].split(',').map(s => s.trim() === from ? to : s.trim()).join(', '); else fix(o[k]); } };
    dev.screens.forEach(fix); dev.alarms.forEach(a => { if (a.tag === from) a.tag = to; });
  },
};

/* ======================= Connections editor ======================= */
ED.hmiconn = {
  exists: ed => !!ed.dev(), title: () => 'Connections', icon: () => 'conn', crumbs: () => ['Connections'],
  mount(ed) { ed.body = h('div', { class: 'ed-body' }); ed.el.append(ed.body); ED.hmiconn.refresh(ed); },
  refresh(ed) {
    const dev = ed.dev(), plcs = M.plcs(APP.project);
    const t = h('table', { class: 'grid' }, h('colgroup', null, ...[30, 180, 200, 160, 140, null].map(x => h('col', { style: x ? { width: x + 'px' } : {} }))),
      h('tr', null, ...['', 'Name', 'Communication driver', 'Partner (PLC)', 'Address', 'Comment'].map(x => h('th', null, x))));
    dev.connections.forEach((c, i) => {
      const nm = h('input', { type: 'text', value: c.name }); nm.onchange = () => { const old = c.name; c.name = nm.value.trim() || old; HM.allTags(dev).forEach(g => { if (g.conn === old) g.conn = c.name; }); APP.commit('Connection', ed); };
      const ps = h('select', null, plcs.map(p => h('option', { value: p.id, selected: p.id === c.plcId }, p.name))); ps.onchange = () => { c.plcId = ps.value; APP.commit('Connection', ed); ED.hmiconn.refresh(ed); };
      const pl = M.dev(APP.project, c.plcId);
      t.append(h('tr', null, h('td', { class: 'num', style: { cursor: 'pointer' }, title: 'Delete', onclick: () => { dev.connections.splice(i, 1); APP.commit('Connection', ed); ED.hmiconn.refresh(ed); } }, String(i + 1)), h('td', null, nm), h('td', { class: 'ro' }, c.driver), h('td', null, ps), h('td', { class: 'ro' }, pl ? pl.ip : '?'), h('td')));
    });
    ed.body.innerHTML = '';
    ed.body.append(t, h('div', { style: { padding: '8px', display: 'flex', gap: '8px', alignItems: 'center' } }, h('button', { class: 'btn', disabled: !plcs.length, onclick: () => { HM.ensureConnection(dev, plcs.find(p => !dev.connections.some(c => c.plcId === p.id)) || plcs[0]); APP.commit('Connection', ed); ED.hmiconn.refresh(ed); } }, 'Add new connection'), h('span', { class: 'hint' }, plcs.length ? 'The HMI reads and writes PLC tags through these connections.' : 'Add a PLC to the project first.')));
  },
};

/* ======================= Alarms editor ======================= */
ED.alarms = {
  exists: ed => !!ed.dev(), title: () => 'HMI alarms', icon: () => 'alarm', crumbs: () => ['HMI alarms'],
  mount(ed) { ed.sub = h('div', { class: 'subtabs' }, h('div', { class: 'subtab active' }, 'Discrete alarms')); ed.body = h('div', { class: 'ed-body' }); ed.el.append(ed.sub, ed.body); ED.alarms.refresh(ed); },
  refresh(ed) {
    const dev = ed.dev();
    const t = h('table', { class: 'grid' }, h('colgroup', null, ...[30, 50, 150, 260, 110, 170, 80, null].map(x => h('col', { style: x ? { width: x + 'px' } : {} }))),
      h('tr', null, ...['', 'ID', 'Name', 'Alarm text', 'Alarm class', 'Trigger tag', 'Trigger bit', 'Trigger address'].map(x => h('th', null, x))));
    dev.alarms.forEach((a, i) => {
      const inp = k => { const x = h('input', { type: 'text', value: a[k] == null ? '' : a[k] }); x.onchange = () => { a[k] = k === 'bit' || k === 'id' ? (+x.value || 0) : x.value; APP.commit('Alarm', ed); ED.alarms.refresh(ed); }; return h('td', null, x); };
      const cls = h('select', null, ['Errors', 'Warnings'].map(c => h('option', { selected: c === a.cls }, c))); cls.onchange = () => { a.cls = cls.value; APP.commit('Alarm', ed); };
      const tf = tagField(dev, () => a.tag, v => { a.tag = v; APP.commit('Alarm', ed); ED.alarms.refresh(ed); });
      t.append(h('tr', null, h('td', { class: 'num', style: { cursor: 'pointer' }, title: 'Delete', onclick: () => { dev.alarms.splice(i, 1); APP.commit('Alarm', ed); ED.alarms.refresh(ed); } }, String(i + 1)), inp('id'), inp('name'), inp('text'), h('td', null, cls), h('td', null, tf.el), inp('bit'), h('td', { class: 'ro' }, HM.triggerAddr(dev, a))));
    });
    const add = h('input', { type: 'text', placeholder: '<Add new>' });
    add.onchange = () => { const v = add.value.trim(); if (!v) return; dev.alarms.push({ id: Math.max(0, ...dev.alarms.map(a => a.id)) + 1, name: v, text: v, cls: 'Errors', tag: '', bit: 0 }); APP.commit('Alarm', ed); ED.alarms.refresh(ed); };
    t.append(h('tr', { class: 'addnew' }, h('td'), h('td'), h('td', null, add), ...Array.from({ length: 5 }, () => h('td'))));
    ed.body.innerHTML = '';
    ed.body.append(t, h('div', { class: 'hint', style: { padding: '6px' } }, 'A discrete alarm comes in when the trigger bit of the trigger tag is 1 (for a Bool tag: when the tag is TRUE). "Errors" must be acknowledged; show alarms with an Alarm view on a screen.'));
  },
};

HM.triggerAddr = function (dev, a) {
  const g = a.tag && HM.findTag(dev, a.tag); if (!g) return '';
  const pl = g.conn && HM.plcOf(dev, g); if (!pl) return '';
  const r = FT.plc.resolve(pl, null, g.plcTag); if (r.err || !r.ref || r.ref.k !== 'm') return '<symbolic access>';
  const m = r.ref, bit = a.bit || 0, n = FT.addr.bytes(m.size);
  if (m.size === 'X') return `%${m.area}${m.byte}.${m.bit}`;
  return `%${m.area}${m.byte + n - 1 - Math.floor(bit / 8)}.${bit % 8}`;
};

/* ======================= Runtime settings ======================= */
ED.rtset = {
  exists: ed => !!ed.dev(), title: () => 'Runtime settings', icon: () => 'gear', crumbs: () => ['Runtime settings'],
  mount(ed) { ed.body = h('div', { class: 'ed-body', style: { padding: '14px' } }); ed.el.append(ed.body); ED.rtset.refresh(ed); },
  refresh(ed) {
    const dev = ed.dev();
    ed.body.innerHTML = '';
    ed.body.append(h('h3', { style: { color: '#0d4a55', marginTop: 0 } }, 'General'), FT.ui.form([
      { label: 'Start screen', type: 'select', options: dev.screens.map(s => [s.id, s.name]), get: () => dev.startScreen, set: v => { dev.startScreen = v; APP.commit('Start screen', ed); } },
      { label: 'Resolution', type: 'ro', value: `${dev.w} x ${dev.h}` }]));
  },
};

/* ======================= Compile ======================= */
HM.compile = function (dev) {
  const msgs = []; let errors = 0, warnings = 0;
  const add = (type, path, text, go) => { msgs.push({ type, path, text, go }); if (type === 'err') errors++; if (type === 'warn') warnings++; };
  add('info', dev.name, 'Compiling started...');
  for (const g of HM.allTags(dev)) {
    if (!g.conn) continue;
    const c = dev.connections.find(x => x.name === g.conn);
    const pl = c && M.dev(APP.project, c.plcId);
    if (!pl) { add('err', `${dev.name} > HMI tags`, `Tag "${g.name}": connection "${g.conn}" does not exist.`, { kind: 'hmitags', id: '*' }); continue; }
    const r = FT.plc.resolve(pl, null, g.plcTag);
    if (r.err) add('err', `${dev.name} > HMI tags`, `Tag "${g.name}": PLC tag ${g.plcTag || '(empty)'} - ${r.err}`, { kind: 'hmitags', id: '*' });
  }
  const chk = (scr, it, tag, what) => { if (tag && !HM.findTag(dev, tag)) add('err', `${dev.name} > Screens > ${scr.name}`, `${it.name}: ${what} tag "${tag}" does not exist.`, { kind: 'screen', id: scr.id }); };
  for (const scr of dev.screens) for (const it of scr.items) {
    if (HM.TYPES[it.type].comfort && HM.isBasic(dev)) add('err', `${dev.name} > Screens > ${scr.name}`, `${it.name}: the object type "${HM.TYPES[it.type].name}" is not supported by ${dev.model}. Use a Comfort panel or replace it (e.g. Bar + I/O field).`, { kind: 'screen', id: scr.id });
    if (['iofield', 'symio', 'switch', 'bar', 'gauge', 'slider'].includes(it.type)) { if (!it.p.tag) add('warn', `${dev.name} > Screens > ${scr.name}`, `${it.name}: no process tag configured.`, { kind: 'screen', id: scr.id }); else chk(scr, it, it.p.tag, 'process'); }
    if (it.anim) { if (it.anim.appearance) chk(scr, it, it.anim.appearance.tag, 'animation'); if (it.anim.visibility) chk(scr, it, it.anim.visibility.tag, 'visibility'); }
    for (const k in (it.ev || {})) for (const f of it.ev[k]) {
      const sp = HM.FUNCS[f.fn] || {};
      if (sp.tag) { if (!f.tag) add('err', `${dev.name} > Screens > ${scr.name}`, `${it.name}: ${f.fn} has no tag.`, { kind: 'screen', id: scr.id }); else chk(scr, it, f.tag, f.fn); }
      if (sp.screen && !dev.screens.some(s => s.id === f.screen)) add('err', `${dev.name} > Screens > ${scr.name}`, `${it.name}: ActivateScreen has no valid screen.`, { kind: 'screen', id: scr.id });
    }
  }
  msgs.push({ type: errors ? 'err' : 'ok', path: dev.name, text: `Compiling finished (errors: ${errors}; warnings: ${warnings})` });
  const r = { ok: !errors, errors, warnings, msgs, time: new Date(), prog: { id: dev.id } };
  HM.lastCompile[dev.id] = r;
  FT.plc._lastCompileShown = true;
  FT.bus.emit('compiled', dev, r);
  APP.status(`HMI compiling finished (errors: ${errors}; warnings: ${warnings})`, errors ? 'err' : warnings ? 'warn' : 'ok');
  return r;
};

/* ======================= Runtime ======================= */
HM.runtimes = {};
HM.stopRuntime = function (dev) { for (const id of dev ? [dev.id] : Object.keys(HM.runtimes)) { const r = HM.runtimes[id]; if (r) r.win.close(); } };
HM.startRuntime = function (dev) {
  if (!dev) return;
  const r = HM.compile(dev);
  FT.shell.showInfo('Compile');
  if (!r.ok) { FT.ui.alert('The HMI could not be started because the compilation contains errors. See Inspector > Info > Compile.', 'Start runtime', 'err'); return; }
  if (HM.runtimes[dev.id]) HM.runtimes[dev.id].win.close();
  const snap = FT.clone(dev);
  const plcsNoSim = snap.connections.map(c => M.dev(APP.project, c.plcId)).filter(p => p && !FT.plc.sims[p.id]);
  const rt = { dev: snap, internal: {}, alarms: {}, screenId: snap.startScreen || snap.screens[0].id, items: [], prevScreen: null };
  HM.runtimes[dev.id] = rt;
  const scr = h('div', { class: 'scr', style: { width: snap.w + 'px', height: snap.h + 'px' } });
  const msg = h('div', { style: { position: 'absolute', left: '50%', top: '8px', transform: 'translateX(-50%)', background: '#fff3cd', border: '1px solid #c90', padding: '3px 10px', zIndex: 100, display: 'none', fontSize: '12px' } });
  scr.append(msg);
  const keys = snap.keys ? h('div', { class: 'keys' }, Array.from({ length: snap.keys }, (_, i) => h('div', { class: 'fkey' }, 'F' + (i + 1)))) : null;
  const status = h('div', { style: { padding: '3px 8px', fontSize: '11px', color: '#333', background: '#e7ecf0', borderTop: '1px solid #c3ccd5' } });
  const content = h('div', null, h('div', { style: { padding: '10px', background: '#8d99a4' } }, h('div', { class: 'bezel' }, scr, keys, h('div', { class: 'lbl' }, snap.model.toUpperCase()))), status);
  const maxScale = Math.min(1, (innerWidth - 80) / (snap.w + 60), (innerHeight - 120) / (snap.h + 140));
  if (maxScale < 1) { scr.style.zoom = maxScale; }
  rt.win = FT.ui.window({ title: `RT Simulator - ${snap.name}`, icon: 'hmi', content, x: 60, y: 50, onClose: () => { clearInterval(rt.iv); delete HM.runtimes[dev.id]; } });
  // tag access
  const refCache = {};
  const tagDef = name => snap.tagTables.flatMap(t => t.tags).find(t => t.name === name);
  rt.type = name => { const g = tagDef(name); return g ? g.type : undefined; };
  const plcAccess = g => {
    const c = snap.connections.find(x => x.name === g.conn); if (!c) return null;
    const sim = FT.plc.sims[c.plcId]; if (!sim) return null;
    const src = sim.prog || M.dev(APP.project, c.plcId); if (!src) return null;
    const key = c.plcId + '|' + g.plcTag + '|' + (sim.prog ? sim.scan > 0 : 0) + (sim.prog ? sim.prog.id : '');
    let r = refCache[key];
    if (!r) { r = FT.plc.resolve(src, null, g.plcTag); refCache[key] = r; }
    if (r.err) return null;
    return { sim, ref: r.ref };
  };
  rt.val = name => {
    const g = tagDef(name); if (!g) return undefined;
    if (!g.conn) { if (!(name in rt.internal)) rt.internal[name] = T.def(g.type); return rt.internal[name]; }
    const a = plcAccess(g); if (!a) return undefined;
    const v = a.sim.rd(a.ref, null);
    return typeof v === 'object' ? undefined : v;
  };
  rt.write = (name, v) => {
    const g = tagDef(name); if (!g) return;
    if (!g.conn) { rt.internal[name] = T.coerce(g.type, v); return; }
    const a = plcAccess(g); if (!a) { rt.flashMsg('No connection to the PLC.'); return; }
    a.sim.extWrite(a.ref, v);
  };
  rt.flashMsg = t => { msg.textContent = t; msg.style.display = ''; clearTimeout(rt._mt); rt._mt = setTimeout(() => msg.style.display = 'none', 2500); };
  rt.alarmList = () => Object.values(rt.alarms).sort((a, b) => b.t - a.t);
  rt.alarmSig = () => rt.alarmList().map(x => x.a.id + x.st).join(',');
  rt.ackAll = () => { for (const k in rt.alarms) { const x = rt.alarms[k]; if (x.st === 'I') x.st = 'IA'; else if (x.st === 'IO') delete rt.alarms[k]; } };
  const runFns = (list, phase) => {
    for (const f of list || []) {
      const cur = f.tag ? rt.val(f.tag) : undefined;
      switch (f.fn) {
        case 'SetBit': rt.write(f.tag, true); break;
        case 'ResetBit': rt.write(f.tag, false); break;
        case 'InvertBit': rt.write(f.tag, !cur); break;
        case 'SetBitWhileKeyPressed': rt.write(f.tag, phase !== 'release'); break;
        case 'SetValue': rt.write(f.tag, T.parseLiteral(f.value) ? T.parseLiteral(f.value).value : f.value); break;
        case 'IncreaseValue': rt.write(f.tag, Number(cur || 0) + Number(f.value || 1)); break;
        case 'DecreaseValue': rt.write(f.tag, Number(cur || 0) - Number(f.value || 1)); break;
        case 'ActivateScreen': if (f.screen) { rt.screenId = f.screen; draw(); } return;
        case 'StopRuntime': rt.win.close(); return;
      }
    }
  };
  const ctx = { mode: 'rt', val: rt.val, write: rt.write, type: rt.type, rt };
  const draw = () => {
    [...scr.children].forEach(c => { if (c !== msg) c.remove(); });
    const s = snap.screens.find(x => x.id === rt.screenId) || snap.screens[0];
    scr.style.background = s.bg;
    rt.items = [];
    for (const it of s.items) {
      const r2 = HM.render(it, ctx);
      const ev = it.ev || {};
      const hasPress = (ev.press || []).length, hasRel = (ev.release || []).length, hasClick = (ev.click || []).length;
      const sbwp = (ev.press || []).filter(f => f.fn === 'SetBitWhileKeyPressed');
      if (hasPress || hasRel || hasClick || it.type === 'button') {
        r2.el.style.cursor = 'pointer';
        r2.el.onpointerdown = e => {
          r2.el.setPointerCapture(e.pointerId);
          const b = r2.el.querySelector('.hbtn'); if (b) b.classList.add('down');
          runFns(ev.press, 'press');
          const up = ue => {
            r2.el.removeEventListener('pointerup', up); r2.el.removeEventListener('pointercancel', up);
            if (b) b.classList.remove('down');
            runFns(sbwp, 'release');
            runFns(ev.release, 'release');
            const rc = r2.el.getBoundingClientRect();
            if (ue.type === 'pointerup' && ue.clientX >= rc.left && ue.clientX <= rc.right && ue.clientY >= rc.top && ue.clientY <= rc.bottom) runFns(ev.click, 'click');
          };
          r2.el.addEventListener('pointerup', up); r2.el.addEventListener('pointercancel', up);
        };
      }
      scr.insertBefore(r2.el, msg);
      rt.items.push(r2);
    }
    tick();
  };
  const tick = () => {
    // alarms
    for (const a of snap.alarms) {
      if (!a.tag) continue;
      const v = rt.val(a.tag);
      if (v === undefined) continue;
      const on = typeof v === 'boolean' ? v : !!((Number(v) >> (a.bit || 0)) & 1);
      const cur = rt.alarms[a.id];
      if (on && (!cur || cur.st === 'IO')) rt.alarms[a.id] = { a, st: 'I', t: new Date() };
      else if (!on && cur) {
        if (cur.st === 'IA' || a.cls !== 'Errors') delete rt.alarms[a.id];
        else if (cur.st === 'I') cur.st = 'IO';
      }
    }
    for (const it of rt.items) { try { it.update(); } catch (err) { console.error(err); } }
    const conns = snap.connections.map(c => { const pl = M.dev(APP.project, c.plcId); const sim = pl && FT.plc.sims[pl.id]; return `${c.name} → ${pl ? pl.name : '?'}: ${sim ? (sim.state === 'RUN' ? 'connected (CPU RUN)' : 'connected (CPU STOP)') : 'NO CONNECTION - start the PLC simulation'}`; });
    status.textContent = conns.join('   |   ') || 'No PLC connection configured (internal tags only).';
  };
  rt.iv = setInterval(tick, 100);
  draw();
  APP.status(`HMI runtime simulation of ${dev.name} started.`);
  if (plcsNoSim.length) rt.flashMsg(`PLC ${plcsNoSim.map(p => p.name).join(', ')} is not simulated - values show #####. Start the PLC simulation.`);
};

/* ======================= Example HMI ======================= */
HM.buildExample = function (hmi, plc) {
  const conn = hmi.connections[0].name;
  const tag = (name, type, op) => hmi.tagTables[0].tags.push({ id: FT.uid(), name, type, conn, plcTag: op || '"' + name + '"', acq: '100 ms', comment: '' });
  ['HMI_Start', 'HMI_Stop', 'HMI_Reset', 'Motor', 'Lamp_Running', 'Lamp_Batch_Done', 'Start_PB'].forEach(n => tag(n, 'Bool'));
  tag('Parts_Count', 'Int'); tag('Level_Percent', 'Real');
  const s = hmi.screens[0];
  const add = (type, x, y, w, hh, p, extra) => { const it = HM.newItem(hmi, s, type, x, y); it.w = w; it.h = hh; Object.assign(it.p, p); Object.assign(it, extra || {}); s.items.push(it); return it; };
  add('rect', 0, 0, 800, 50, { fill: '#2d4a5c', bw: 0 });
  add('text', 16, 10, 500, 30, { text: 'Conveyor control', size: 22, color: '#ffffff', bold: true });
  add('datetime', 600, 12, 180, 26, { size: 13 });
  add('button', 40, 90, 140, 56, { text: 'START', fill: '#7bd07b', size: 18 }, { ev: { press: [{ fn: 'SetBitWhileKeyPressed', tag: 'HMI_Start' }], release: [], click: [] } });
  add('button', 40, 160, 140, 56, { text: 'STOP', fill: '#f08080', size: 18 }, { ev: { press: [{ fn: 'SetBitWhileKeyPressed', tag: 'HMI_Stop' }], release: [], click: [] } });
  const m = add('graphic', 230, 80, 120, 110, { shape: 'motor', color: '#9aa4ad' });
  m.anim = { appearance: { tag: 'Motor', rows: [{ v: '0', bg: '#9aa4ad' }, { v: '1', bg: '#22c022' }] } };
  add('graphic', 360, 120, 260, 60, { shape: 'conveyor', color: '#7d8a96' });
  add('text', 230, 195, 200, 22, { text: 'Conveyor motor', size: 14 });
  const lamp = add('circle', 660, 90, 50, 50, { fill: '#5b646b', border: '#222222', bw: 2 });
  lamp.anim = { appearance: { tag: 'Lamp_Running', rows: [{ v: '0', bg: '#5b646b' }, { v: '1', bg: '#33ff33' }] } };
  add('text', 625, 145, 130, 22, { text: 'Running', size: 14, align: 'center' });
  add('text', 40, 260, 170, 30, { text: 'Parts counted:', size: 16 });
  add('iofield', 210, 260, 100, 30, { tag: 'Parts_Count', mode: 'out', size: 16 });
  add('button', 330, 255, 130, 40, { text: 'Reset counter', size: 14 }, { ev: { press: [{ fn: 'SetBitWhileKeyPressed', tag: 'HMI_Reset' }], release: [], click: [] } });
  const bd = add('circle', 480, 258, 34, 34, { fill: '#5b646b', border: '#222222', bw: 2 });
  bd.anim = { appearance: { tag: 'Lamp_Batch_Done', rows: [{ v: '0', bg: '#5b646b' }, { v: '1', bg: '#ffcc00', flash: true }] } };
  add('text', 520, 262, 150, 26, { text: 'Batch done', size: 14 });
  add('text', 40, 320, 170, 26, { text: 'Tank level:', size: 16 });
  add('iofield', 210, 318, 100, 30, { tag: 'Level_Percent', mode: 'out', dec: 1, unit: '%', size: 16 });
  add('graphic', 660, 220, 110, 230, { shape: 'tank', color: '#cfd9e2' });
  add('bar', 695, 250, 40, 170, { tag: 'Level_Percent', min: 0, max: 100, color: '#2c74c9' });
  const s2 = { id: FT.uid(), name: 'Alarms', number: 2, bg: '#d6dde3', items: [] };
  hmi.screens.push(s2);
  const nav1 = add('button', 40, 420, 140, 44, { text: 'Alarms ▸', size: 15 }, { ev: { click: [{ fn: 'ActivateScreen', screen: s2.id }], press: [], release: [] } });
  const av = HM.newItem(hmi, s2, 'alarmview', 20, 60); av.w = 760; av.h = 330; s2.items.push(av);
  const t2 = HM.newItem(hmi, s2, 'text', 20, 15); t2.p.text = 'Alarms'; t2.p.size = 22; t2.p.bold = true; t2.w = 300; t2.h = 34; s2.items.push(t2);
  const back = HM.newItem(hmi, s2, 'button', 20, 410); back.p.text = '◂ Back'; back.ev.click = [{ fn: 'ActivateScreen', screen: s.id }]; s2.items.push(back);
  hmi.alarms.push({ id: 1, name: 'Batch_done', text: 'Batch of 10 parts completed - reset the counter', cls: 'Warnings', tag: 'Lamp_Batch_Done', bit: 0 });
  hmi.alarms.push({ id: 2, name: 'Start_pressed', text: 'Start push button pressed (field)', cls: 'Errors', tag: 'Start_PB', bit: 0 });
  void nav1;
};
})();
