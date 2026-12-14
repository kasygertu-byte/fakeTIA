/* FakeTIA LAD (ladder) model, layout, rendering, editing and execution */
(function () {
'use strict';
const FT = window.FT, T = FT.types;
const L = FT.lad = {};

/* ---------------- Instruction specs ---------------- */
const B = (n, type, extra) => Object.assign({ n, type }, extra || {});
const RUNG = (n) => ({ n, rung: true });
const MATH2 = (name, desc, dt = 'Int') => ({ cls: 'box', name, desc, en: true, dt, inputs: [RUNG('EN'), B('IN1', 'num', { req: true }), B('IN2', 'num', { req: true })], outputs: [RUNG('ENO'), B('OUT', 'num', { req: true, w: true })] });
const MATH1 = (name, desc, dt = 'Int') => ({ cls: 'box', name, desc, en: true, dt, inputs: [RUNG('EN'), B('IN', 'num', { req: true })], outputs: [RUNG('ENO'), B('OUT', 'num', { req: true, w: true })] });
L.SPECS = {
  NO: { cls: 'contact', name: 'Normally open contact', short: '-| |-', icon: 'lad-no' },
  NC: { cls: 'contact', name: 'Normally closed contact', short: '-|/|-', icon: 'lad-nc' },
  NOT: { cls: 'contact', name: 'Invert RLO', short: '-|NOT|-', noop: true },
  P: { cls: 'contact', name: 'Scan operand for positive signal edge', short: '-|P|-', edge: true },
  N: { cls: 'contact', name: 'Scan operand for negative signal edge', short: '-|N|-', edge: true },
  COIL: { cls: 'coil', name: 'Assignment', short: '-( )-', icon: 'lad-coil' },
  NCOIL: { cls: 'coil', name: 'Negate assignment', short: '-(/)-' },
  SCOIL: { cls: 'coil', name: 'Set output', short: '-(S)-' },
  RCOIL: { cls: 'coil', name: 'Reset output', short: '-(R)-' },
  SR: { cls: 'box', name: 'SR', desc: 'Set/reset flip-flop', top: true, inputs: [RUNG('S'), B('R1', 'Bool')], outputs: [RUNG('Q')] },
  RS: { cls: 'box', name: 'RS', desc: 'Reset/set flip-flop', top: true, inputs: [RUNG('R'), B('S1', 'Bool')], outputs: [RUNG('Q')] },
  R_TRIG: { cls: 'box', name: 'R_TRIG', desc: 'Detect positive signal edge', inst: 'R_TRIG', inputs: [RUNG('CLK')], outputs: [RUNG('Q')] },
  F_TRIG: { cls: 'box', name: 'F_TRIG', desc: 'Detect negative signal edge', inst: 'F_TRIG', inputs: [RUNG('CLK')], outputs: [RUNG('Q')] },
  TP: { cls: 'box', name: 'TP', desc: 'Generate pulse', inst: 'IEC_TIMER', sub: 'Time', inputs: [RUNG('IN'), B('PT', 'Time', { req: true })], outputs: [RUNG('Q'), B('ET', 'Time', { w: true })] },
  TON: { cls: 'box', name: 'TON', desc: 'Generate on-delay', inst: 'IEC_TIMER', sub: 'Time', inputs: [RUNG('IN'), B('PT', 'Time', { req: true })], outputs: [RUNG('Q'), B('ET', 'Time', { w: true })] },
  TOF: { cls: 'box', name: 'TOF', desc: 'Generate off-delay', inst: 'IEC_TIMER', sub: 'Time', inputs: [RUNG('IN'), B('PT', 'Time', { req: true })], outputs: [RUNG('Q'), B('ET', 'Time', { w: true })] },
  TONR: { cls: 'box', name: 'TONR', desc: 'Time accumulator', inst: 'IEC_TIMER', sub: 'Time', inputs: [RUNG('IN'), B('R', 'Bool'), B('PT', 'Time', { req: true })], outputs: [RUNG('Q'), B('ET', 'Time', { w: true })] },
  CTU: { cls: 'box', name: 'CTU', desc: 'Count up', inst: 'IEC_COUNTER', sub: 'Int', inputs: [RUNG('CU'), B('R', 'Bool'), B('PV', 'Int', { req: true })], outputs: [RUNG('Q'), B('CV', 'Int', { w: true })] },
  CTD: { cls: 'box', name: 'CTD', desc: 'Count down', inst: 'IEC_COUNTER', sub: 'Int', inputs: [RUNG('CD'), B('LD', 'Bool'), B('PV', 'Int', { req: true })], outputs: [RUNG('Q'), B('CV', 'Int', { w: true })] },
  CTUD: { cls: 'box', name: 'CTUD', desc: 'Count up and down', inst: 'IEC_COUNTER', sub: 'Int', inputs: [RUNG('CU'), B('CD', 'Bool'), B('R', 'Bool'), B('LD', 'Bool'), B('PV', 'Int', { req: true })], outputs: [RUNG('QU'), B('QD', 'Bool', { w: true }), B('CV', 'Int', { w: true })] },
  CMP_EQ: { cls: 'cmp', sym: '==', name: 'CMP ==', desc: 'Equal' },
  CMP_NE: { cls: 'cmp', sym: '<>', name: 'CMP <>', desc: 'Not equal' },
  CMP_GE: { cls: 'cmp', sym: '>=', name: 'CMP >=', desc: 'Greater or equal' },
  CMP_LE: { cls: 'cmp', sym: '<=', name: 'CMP <=', desc: 'Less or equal' },
  CMP_GT: { cls: 'cmp', sym: '>', name: 'CMP >', desc: 'Greater than' },
  CMP_LT: { cls: 'cmp', sym: '<', name: 'CMP <', desc: 'Less than' },
  IN_RANGE: { cls: 'box', name: 'IN_RANGE', desc: 'Value within range', dt: 'Int', inputs: [RUNG(''), B('MIN', 'num', { req: true }), B('VAL', 'num', { req: true }), B('MAX', 'num', { req: true })], outputs: [RUNG('')] },
  OUT_RANGE: { cls: 'box', name: 'OUT_RANGE', desc: 'Value outside range', dt: 'Int', inputs: [RUNG(''), B('MIN', 'num', { req: true }), B('VAL', 'num', { req: true }), B('MAX', 'num', { req: true })], outputs: [RUNG('')] },
  MOVE: { cls: 'box', name: 'MOVE', desc: 'Move value', en: true, inputs: [RUNG('EN'), B('IN', 'any', { req: true })], outputs: [RUNG('ENO'), B('OUT1', 'any', { req: true, w: true })] },
  ADD: MATH2('ADD', 'Add'), SUB: MATH2('SUB', 'Subtract'), MUL: MATH2('MUL', 'Multiply'), DIV: MATH2('DIV', 'Divide'), MOD: MATH2('MOD', 'Return remainder of division'),
  MIN: MATH2('MIN', 'Get minimum'), MAX: MATH2('MAX', 'Get maximum'),
  NEG: MATH1('NEG', 'Create twos complement'), ABS: MATH1('ABS', 'Form absolute value'), SQRT: MATH1('SQRT', 'Form square root', 'Real'),
  INC: { cls: 'box', name: 'INC', desc: 'Increment', en: true, dt: 'Int', inputs: [RUNG('EN'), B('IN/OUT', 'num', { req: true, w: true })], outputs: [RUNG('ENO')] },
  DEC: { cls: 'box', name: 'DEC', desc: 'Decrement', en: true, dt: 'Int', inputs: [RUNG('EN'), B('IN/OUT', 'num', { req: true, w: true })], outputs: [RUNG('ENO')] },
  LIMIT: { cls: 'box', name: 'LIMIT', desc: 'Set limit value', en: true, dt: 'Int', inputs: [RUNG('EN'), B('MN', 'num', { req: true }), B('IN', 'num', { req: true }), B('MX', 'num', { req: true })], outputs: [RUNG('ENO'), B('OUT', 'num', { req: true, w: true })] },
  CONV: { cls: 'box', name: 'CONV', desc: 'Convert value', en: true, inputs: [RUNG('EN'), B('IN', 'any', { req: true })], outputs: [RUNG('ENO'), B('OUT', 'any', { req: true, w: true })] },
  ROUND: { cls: 'box', name: 'ROUND', desc: 'Round numerical value', en: true, inputs: [RUNG('EN'), B('IN', 'num', { req: true })], outputs: [RUNG('ENO'), B('OUT', 'num', { req: true, w: true })] },
  TRUNC: { cls: 'box', name: 'TRUNC', desc: 'Truncate numerical value', en: true, inputs: [RUNG('EN'), B('IN', 'num', { req: true })], outputs: [RUNG('ENO'), B('OUT', 'num', { req: true, w: true })] },
  NORM_X: { cls: 'box', name: 'NORM_X', desc: 'Normalize', en: true, dt: 'Int', sub2: 'to Real', inputs: [RUNG('EN'), B('MIN', 'num', { req: true }), B('VALUE', 'num', { req: true }), B('MAX', 'num', { req: true })], outputs: [RUNG('ENO'), B('OUT', 'num', { req: true, w: true })] },
  SCALE_X: { cls: 'box', name: 'SCALE_X', desc: 'Scale', en: true, dt: 'Int', sub2: 'Real to', inputs: [RUNG('EN'), B('MIN', 'num', { req: true }), B('VALUE', 'num', { req: true }), B('MAX', 'num', { req: true })], outputs: [RUNG('ENO'), B('OUT', 'num', { req: true, w: true })] },
  AND: MATH2('AND', 'AND logic operation', 'Word'), OR: MATH2('OR', 'OR logic operation', 'Word'), XOR: MATH2('XOR', 'EXCLUSIVE OR logic operation', 'Word'),
  INV: MATH1('INV', 'Create ones complement', 'Word'),
  SHL: { cls: 'box', name: 'SHL', desc: 'Shift left', en: true, dt: 'Word', inputs: [RUNG('EN'), B('IN', 'num', { req: true }), B('N', 'num', { req: true })], outputs: [RUNG('ENO'), B('OUT', 'num', { req: true, w: true })] },
  SHR: { cls: 'box', name: 'SHR', desc: 'Shift right', en: true, dt: 'Word', inputs: [RUNG('EN'), B('IN', 'num', { req: true }), B('N', 'num', { req: true })], outputs: [RUNG('ENO'), B('OUT', 'num', { req: true, w: true })] },
  EMPTY: { cls: 'box', name: '??', desc: 'Empty box', en: true, inputs: [RUNG('EN')], outputs: [RUNG('ENO')] },
  CALL: { cls: 'box', name: 'CALL', desc: 'Block call', en: true },
};
L.CATEGORIES = [
  { name: 'General', items: ['EMPTY'] },
  { name: 'Bit logic operations', items: ['NO', 'NC', 'NOT', 'COIL', 'NCOIL', 'SCOIL', 'RCOIL', 'SR', 'RS', 'P', 'N', 'R_TRIG', 'F_TRIG'] },
  { name: 'Timer operations', items: ['TP', 'TON', 'TOF', 'TONR'] },
  { name: 'Counter operations', items: ['CTU', 'CTD', 'CTUD'] },
  { name: 'Comparator operations', items: ['CMP_EQ', 'CMP_NE', 'CMP_GE', 'CMP_LE', 'CMP_GT', 'CMP_LT', 'IN_RANGE', 'OUT_RANGE'] },
  { name: 'Math functions', items: ['ADD', 'SUB', 'MUL', 'DIV', 'MOD', 'NEG', 'INC', 'DEC', 'ABS', 'MIN', 'MAX', 'LIMIT', 'SQRT'] },
  { name: 'Move operations', items: ['MOVE'] },
  { name: 'Conversion operations', items: ['CONV', 'ROUND', 'TRUNC', 'SCALE_X', 'NORM_X'] },
  { name: 'Word logic operations', items: ['AND', 'OR', 'XOR', 'INV'] },
  { name: 'Shift and rotate', items: ['SHR', 'SHL'] },
];
L.BOX_KINDS = Object.keys(L.SPECS).filter(k => L.SPECS[k].cls === 'box' && k !== 'EMPTY' && k !== 'CALL');

L.newElem = function (k) {
  const e = { t: 'E', id: FT.uid(), k, ops: {} };
  const sp = L.SPECS[k];
  if (sp.dt) e.dt = sp.dt;
  if (k === 'CONV') { e.dt = 'Int'; e.dt2 = 'Real'; }
  return e;
};

/* pins of a box element (CALL uses the called block interface) */
L.pins = function (e, dev) {
  const sp = L.SPECS[e.k];
  if (e.k !== 'CALL') return { inputs: sp.inputs, outputs: sp.outputs };
  const blk = dev && FT.model.block(dev, e.block);
  const ins = [RUNG('EN')], outs = [RUNG('ENO')];
  if (blk) {
    blk.iface.Input.forEach(v => ins.push(B(v.name, v.type, { req: blk.type === 'FC' })));
    blk.iface.InOut.forEach(v => ins.push(B(v.name, v.type, { req: true, w: true })));
    blk.iface.Output.forEach(v => outs.push(B(v.name, v.type, { req: blk.type === 'FC', w: true })));
  }
  return { inputs: ins, outputs: outs };
};
L.isOutput = function (n) {
  if (!n) return false;
  if (n.t === 'P') return n.branches.every(b => b.items.length && L.isOutput(b.items[b.items.length - 1]));
  if (n.t !== 'E') return false;
  const c = L.SPECS[n.k].cls;
  return c === 'coil' || c === 'box';
};

/* ---------------- Tree helpers ---------------- */
L.find = function (root, id) {
  const st = [root];
  while (st.length) {
    const s = st.pop();
    if (s.id === id) return { series: s, node: s };
    for (let i = 0; i < s.items.length; i++) {
      const it = s.items[i];
      if (it.id === id) return { series: s, index: i, node: it };
      if (it.t === 'P') for (const b of it.branches) st.push(b);
    }
  }
  return null;
};
L.parentPar = function (root, sid) {
  const st = [root];
  while (st.length) {
    const s = st.pop();
    for (let i = 0; i < s.items.length; i++) {
      const it = s.items[i];
      if (it.t === 'P') for (let bi = 0; bi < it.branches.length; bi++) {
        if (it.branches[bi].id === sid) return { par: it, series: s, index: i, bi };
        st.push(it.branches[bi]);
      }
    }
  }
  return null;
};
L.elems = function (root, out = []) {
  for (const it of root.items) {
    if (it.t === 'E') out.push(it);
    else if (it.t === 'P') it.branches.forEach(b => L.elems(b, out));
  }
  return out;
};
L.normalize = function (root) {
  const fix = s => {
    for (let i = 0; i < s.items.length; i++) {
      const it = s.items[i];
      if (it.t !== 'P') continue;
      it.branches.forEach(fix);
      it.branches = it.branches.filter(b => b.items.length);
      if (it.branches.length === 0) { s.items.splice(i, 1); i--; }
      else if (it.branches.length === 1) { s.items.splice(i, 1, ...it.branches[0].items); i--; }
    }
  };
  fix(root);
};
L.remove = function (root, id) {
  const f = L.find(root, id);
  if (!f || f.index == null) return false;
  f.series.items.splice(f.index, 1);
  L.normalize(root);
  return true;
};
L.reId = function (n) {
  n.id = FT.uid();
  if (n.t === 'S') n.items.forEach(L.reId);
  if (n.t === 'P') n.branches.forEach(L.reId);
  return n;
};

/* ---------------- Layout ---------------- */
const GAP = 16, PIN = 26;
L.GAP = GAP;
function tw(s, b) { return FT.textW(s, 11, b); }

L.measure = function (n, o) {
  if (n.t === 'S') {
    if (!n.items.length) return (n._m = { w: o.root === n ? 220 : 56, h: 56, ry: 40 });
    const ms = n.items.map(c => L.measure(c, o));
    const ry = Math.max(...ms.map(m => m.ry));
    let w = GAP, h = 0;
    for (const m of ms) { w += m.w + GAP; h = Math.max(h, ry - m.ry + m.h); }
    return (n._m = { w, h: Math.max(h, ry + 18), ry });
  }
  if (n.t === 'P') {
    const ms = n.branches.map(b => L.measure(b, o));
    return (n._m = { w: Math.max(...ms.map(m => m.w)), h: ms.reduce((a, m) => a + m.h, 0), ry: ms[0].ry });
  }
  return (n._m = measureElem(n, o));
};

// operand display text
function disp(e, key, o, pinType, req) {
  const txt = e.ops[key];
  if (!txt) {
    const ph = req === false ? '...' : (pinType === 'Bool' ? '<??.?>' : '<???>');
    return { sym: ph, addr: '', cls: req === false ? 'opt' : 'ph' };
  }
  const r = o.resolve ? o.resolve(txt) : null;
  if (r && r.err) return { sym: txt, addr: '', cls: 'bad', tip: r.err };
  return { sym: txt, addr: (r && r.addr) || '', cls: '' };
}

function measureElem(e, o) {
  const sp = L.SPECS[e.k];
  if (sp.cls === 'contact' || sp.cls === 'coil') {
    if (sp.noop) return { w: 54, h: 58, ry: 40 };
    const d = disp(e, 'op', o, 'Bool');
    let w = Math.max(64, tw(d.sym) + 16, tw(d.addr) + 16);
    let h = 58;
    if (sp.edge) { const dm = disp(e, 'mem', o, 'Bool'); w = Math.max(w, tw(dm.sym) + 16); h = 88; }
    return { w, h, ry: 40 };
  }
  if (sp.cls === 'cmp') {
    const d1 = disp(e, 'in1', o, 'num'), d2 = disp(e, 'in2', o, 'num');
    return { w: Math.max(70, tw(d1.sym) + 16, tw(d2.sym) + 16, tw(d1.addr) + 16), h: 40 + 52, ry: 40 };
  }
  // box
  const { inputs, outputs } = L.pins(e, o.dev);
  const g = { inputs, outputs };
  const hasTop = !!(sp.inst || sp.top || (e.k === 'CALL' && e.inst));
  const sub = boxSub(e, o);
  const labelH = hasTop ? 32 : 4;
  const headerH = sub ? 34 : 22;
  const ry = Math.max(40, labelH + headerH + 12);
  const n = Math.max(inputs.length, outputs.length);
  g.boxTop = ry - headerH - 12;
  g.boxBot = ry + (n - 1) * PIN + 12;
  const name = boxName(e, o);
  const pinW = arr => Math.max(0, ...arr.map(p => tw(p.n, false) * 0.92));
  g.bw = Math.max(92, tw(name, true) + 24, tw(sub || '') + 20, pinW(inputs) + pinW(outputs) + 28);
  let lw = 20, rw = 20;
  g.inD = inputs.map((p, i) => { if (i === 0 && p.rung) return null; const d = disp(e, p.n, o, p.type, p.req ? true : false); lw = Math.max(lw, tw(d.sym) + 22); return d; });
  g.outD = outputs.map((p, i) => { if (i === 0 && p.rung) return null; const d = disp(e, p.n, o, p.type, p.req ? true : false); rw = Math.max(rw, tw(d.sym) + 22); return d; });
  if (o.mon) { lw += 6; rw += 6; }
  g.lw = lw; g.rw = rw;
  if (hasTop) {
    const key = sp.top ? 'op' : 'inst';
    g.topD = disp(e, key, o, sp.top ? 'Bool' : 'inst', true);
    const need = tw(g.topD.sym) + 10;
    if (need > g.bw) g.bw = need;
  }
  g.w = lw + g.bw + rw;
  e._g = g;
  return { w: g.w, h: g.boxBot + 8, ry };
}
function boxName(e, o) {
  if (e.k === 'CALL') { const b = o.dev && FT.model.block(o.dev, e.block); return b ? '"' + b.name + '"' : '<???>'; }
  return L.SPECS[e.k].name;
}
function boxSub(e, o) {
  const sp = L.SPECS[e.k];
  if (sp.sub) return sp.sub;
  if (e.k === 'CONV') return `${e.dt || '???'} to ${e.dt2 || '???'}`;
  if (e.k === 'NORM_X') return `${e.dt || '???'} to Real`;
  if (e.k === 'SCALE_X') return `Real to ${e.dt || '???'}`;
  if (e.k === 'CALL') { const b = o.dev && FT.model.block(o.dev, e.block); return b ? `${b.type}${b.number}` : ''; }
  if (sp.dt) return e.dt || 'Auto';
  return '';
}

/* ---------------- Render ---------------- */
function mvText(v, type) {
  if (v === undefined) return '';
  if (typeof v === 'boolean') return v ? 'TRUE' : 'FALSE';
  if (type === 'Time') return T.fmtTime(v);
  if (typeof v === 'number' && !Number.isInteger(v)) return T.fmtReal(v);
  return String(v);
}
L.render = function (net, o) {
  o.root = net.rung;
  L.measure(net.rung, o);
  const X0 = 16, Y0 = 4, m = net.rung._m;
  const W = Math.max(o.minW || 400, X0 + m.w + 120), H = Y0 + m.h + 4;
  const out = [];
  const mon = o.mon;
  const pc = k => !mon ? '' : (mon[k] ? ' on' : ' off');
  const sel = o.sel || {};
  const isSel = id => sel.kind === 'elem' && sel.ids && sel.ids.includes(id);
  const c = {
    wire(x1, y1, x2, y2, k) { if (x1 === x2 && y1 === y2) return; out.push(`<line class="lw${pc(k)}" x1="${x1}" y1="${y1}" x2="${x2}" y2="${y2}"/>`); },
    slot(sid, i, x, ry, w) {
      const s = sel.kind === 'slot' && sel.sid === sid && sel.idx === i;
      out.push(`<rect class="slot${s ? ' sel' : ''}" data-slot="${sid}:${i}" x="${x}" y="${ry - 7}" width="${Math.max(w, 6)}" height="14"/>`);
    }
  };
  const txt = (x, y, s, cls, attrs = '', anchor = 'middle') => out.push(`<text x="${x}" y="${y}" text-anchor="${anchor}" class="${cls}" ${attrs}>${FT.esc(s)}</text>`);
  const opText = (x, y, d, eid, key, anchor = 'middle') => {
    txt(x, y, d.sym, 'op ' + d.cls, `data-op="${eid}:${key}"${d.tip ? '' : ''}`, anchor);
    if (d.tip) out[out.length - 1] = out[out.length - 1].replace('>', `><title>${FT.esc(d.tip)}</title>`);
  };
  const monVal = (x, y, v, type, anchor) => {
    const s = mvText(v, type); if (!s) return;
    const w = tw(s) * 0.95 + 6;
    const bx = anchor === 'end' ? x - w : anchor === 'middle' ? x - w / 2 : x;
    const f = v === false ? ' f' : '';
    out.push(`<rect class="mvbg${f}" x="${bx}" y="${y - 9}" width="${w}" height="12" rx="2"/>`);
    out.push(`<text class="mv${f}" x="${bx + 3}" y="${y}">${FT.esc(s)}</text>`);
  };

  function rSeries(s, x, y, inKey, term, extendTo) {
    const m = s._m, ry = y + m.ry, n = s.items.length;
    let cx = x, key = inKey;
    for (let i = 0; i < n; i++) {
      const it = s.items[i];
      c.wire(cx, ry, cx + GAP, ry, key);
      c.slot(s.id, i, cx, ry, GAP);
      cx += GAP;
      key = rNode(it, cx, ry - it._m.ry, key, term && i === n - 1);
      cx += it._m.w;
    }
    const last = s.items[n - 1];
    if (!(term && last && L.isOutput(last))) c.wire(cx, ry, x + m.w, ry, key);
    c.slot(s.id, n, cx, ry, (extendTo || x + m.w) - cx);
    return key;
  }
  function rNode(n, x, y, inKey, term) {
    if (n.t === 'P') return rPar(n, x, y, inKey, term);
    return rElem(n, x, y, inKey);
  }
  function rPar(p, x, y, inKey, term) {
    let by = y; const ys = [];
    p.branches.forEach(b => {
      const bry = by + b._m.ry; ys.push(bry);
      const ok = rSeries(b, x, by, inKey, term);
      if (!term && b._m.w < p._m.w) c.wire(x + b._m.w, bry, x + p._m.w, bry, ok);
      by += b._m.h;
    });
    const y1 = ys[0], y2 = ys[ys.length - 1];
    c.wire(x, y1, x, y2, inKey);
    if (!term) c.wire(x + p._m.w, y1, x + p._m.w, y2, 'o' + p.id);
    const ps = sel.kind === 'par' && sel.pid === p.id;
    out.push(`<rect class="phit${ps ? ' sel' : ''}" data-pid="${p.id}" x="${x - 4}" y="${y1 + 4}" width="8" height="${Math.max(y2 - y1 - 8, 4)}"><title>Branch (click to select)</title></rect>`);
    if (!term) out.push(`<rect class="phit${ps ? ' sel' : ''}" data-pid="${p.id}" x="${x + p._m.w - 4}" y="${y1 + 4}" width="8" height="${Math.max(y2 - y1 - 8, 4)}"/>`);
    return 'o' + p.id;
  }
  function rElem(e, x, y, inKey) {
    const sp = L.SPECS[e.k], m = e._m, ry = y + m.ry, ok = 'o' + e.id;
    out.push(`<rect class="hit${isSel(e.id) ? ' sel' : ''}" data-eid="${e.id}" x="${x}" y="${y}" width="${m.w}" height="${m.h}"/>`);
    const cx = x + m.w / 2;
    if (sp.cls === 'contact') {
      c.wire(x, ry, cx - 8, ry, inKey); c.wire(cx + 8, ry, x + m.w, ry, ok);
      const st = mon ? (mon['c' + e.id] ? ' on' : ' off') : '';
      if (mon && mon['c' + e.id]) out.push(`<rect class="lsf" x="${cx - 7}" y="${ry - 10}" width="14" height="20" opacity=".25"/>`);
      out.push(`<path class="ls${st}" d="M${cx - 8} ${ry - 11}v22M${cx + 8} ${ry - 11}v22"/>`);
      if (e.k === 'NC') out.push(`<path class="ls${st}" d="M${cx - 11} ${ry + 9}L${cx + 11} ${ry - 9}"/>`);
      if (e.k === 'P' || e.k === 'N') txt(cx, ry + 4, e.k, 'lname');
      if (e.k === 'NOT') txt(cx, ry + 4, 'NOT', 'lname', 'font-size="9"');
      if (!sp.noop) {
        const d = disp(e, 'op', o, 'Bool');
        if (d.addr) txt(cx, y + 11, d.addr, 'addr');
        opText(cx, y + 25, d, e.id, 'op');
        if (sp.edge) { const dm = disp(e, 'mem', o, 'Bool'); if (dm.addr) txt(cx, ry + 26, dm.addr, 'addr'); opText(cx, ry + 39, dm, e.id, 'mem'); }
      }
      return ok;
    }
    if (sp.cls === 'coil') {
      c.wire(x, ry, cx - 9, ry, inKey); c.wire(cx + 9, ry, x + m.w, ry, ok);
      const st = mon ? (mon['c' + e.id] ? ' on' : ' off') : '';
      out.push(`<path class="ls${st}" d="M${cx - 5} ${ry - 11}A13 13 0 0 0 ${cx - 5} ${ry + 11}M${cx + 5} ${ry - 11}A13 13 0 0 1 ${cx + 5} ${ry + 11}"/>`);
      if (e.k === 'SCOIL') txt(cx, ry + 4, 'S', 'lname');
      if (e.k === 'RCOIL') txt(cx, ry + 4, 'R', 'lname');
      if (e.k === 'NCOIL') out.push(`<path class="ls${st}" d="M${cx - 5} ${ry + 8}L${cx + 5} ${ry - 8}"/>`);
      const d = disp(e, 'op', o, 'Bool');
      if (d.addr) txt(cx, y + 11, d.addr, 'addr');
      opText(cx, y + 25, d, e.id, 'op');
      return ok;
    }
    if (sp.cls === 'cmp') {
      c.wire(x, ry, cx - 22, ry, inKey); c.wire(cx + 22, ry, x + m.w, ry, ok);
      const st = mon ? (mon['c' + e.id] ? ' on' : ' off') : '';
      out.push(`<rect class="lbox${st}" x="${cx - 22}" y="${ry - 15}" width="44" height="30"/>`);
      txt(cx, ry - 2, sp.sym, 'lname');
      txt(cx, ry + 11, e.dt || 'Auto', 'ldt', `data-dt="${e.id}"`);
      const d1 = disp(e, 'in1', o, 'num'), d2 = disp(e, 'in2', o, 'num');
      if (mon) monVal(cx, y + 10, mon['v' + e.id + '.in1'], e._dt, 'middle'); else if (d1.addr) txt(cx, y + 11, d1.addr, 'addr');
      opText(cx, y + 24, d1, e.id, 'in1');
      opText(cx, ry + 29, d2, e.id, 'in2');
      if (mon) monVal(cx, ry + 44, mon['v' + e.id + '.in2'], e._dt, 'middle'); else if (d2.addr) txt(cx, ry + 42, d2.addr, 'addr');
      return ok;
    }
    // box
    const g = e._g, bx = x + g.lw, top = y + g.boxTop, bot = y + g.boxBot;
    const bst = mon ? (mon[inKey] ? ' on' : ' off') : '';
    out.push(`<rect class="lbox${bst}" x="${bx}" y="${top}" width="${g.bw}" height="${bot - top}"/>`);
    const name = boxName(e, o);
    txt(bx + g.bw / 2, top + 15, name, 'lname', (e.k === 'EMPTY') ? `data-boxname="${e.id}" style="cursor:pointer;fill:#c00"` : '');
    const sub = boxSub(e, o);
    if (sub) txt(bx + g.bw / 2, top + 29, sub, 'ldt', (L.SPECS[e.k].dt || e.k === 'CONV') ? `data-dt="${e.id}"` : 'style="cursor:default"');
    if (g.topD) {
      const sp2 = L.SPECS[e.k];
      if (g.topD.addr) txt(bx + g.bw / 2, top - 18, g.topD.addr, 'addr');
      opText(bx + g.bw / 2, top - 5, g.topD, e.id, sp2.top ? 'op' : 'inst');
    }
    g.inputs.forEach((p, i) => {
      const py = ry + i * PIN;
      if (p.n) txt(bx + 4, py + 4, p.n, 'lpin', '', 'start');
      if (i === 0 && p.rung) { c.wire(x, py, bx, py, inKey); return; }
      out.push(`<line class="lw" x1="${bx - 12}" y1="${py}" x2="${bx}" y2="${py}"/>`);
      opText(bx - 14, py + 4, g.inD[i], e.id, p.n, 'end');
      if (mon) monVal(bx - 14, py - 9, mon['v' + e.id + '.' + p.n], p.type === 'num' || p.type === 'any' ? e._dt : p.type, 'end');
    });
    g.outputs.forEach((p, i) => {
      const py = ry + i * PIN;
      if (p.n) txt(bx + g.bw - 4, py + 4, p.n, 'lpin', '', 'end');
      if (i === 0 && p.rung) { c.wire(bx + g.bw, py, x + m.w, py, ok); return; }
      out.push(`<line class="lw" x1="${bx + g.bw}" y1="${py}" x2="${bx + g.bw + 12}" y2="${py}"/>`);
      opText(bx + g.bw + 14, py + 4, g.outD[i], e.id, p.n, 'start');
      if (mon) monVal(bx + g.bw + 14, py - 9, mon['v' + e.id + '.' + p.n], p.type === 'num' || p.type === 'any' ? e._dt : p.type, 'start');
    });
    return ok;
  }

  out.push(`<line class="rail${mon && mon['r' + net.id] ? ' on' : ''}" x1="${X0}" y1="${Y0}" x2="${X0}" y2="${Y0 + m.h}"/>`);
  rSeries(net.rung, X0, Y0, 'r' + net.id, true, W - 10);
  return { svg: `<svg width="${W}" height="${H}" xmlns="http://www.w3.org/2000/svg">${out.join('')}</svg>`, w: W, h: H };
};

/* ---------------- Execution ---------------- */
L.timer = function (k, t, IN, now, R) {
  if (k === 'TON') {
    if (IN) { if (!t._r) { t._r = true; t._s = now; } t.ET = Math.min(now - t._s, t.PT); t.Q = t.ET >= t.PT; }
    else { t._r = false; t.ET = 0; t.Q = false; }
  } else if (k === 'TOF') {
    if (IN) { t.Q = true; t.ET = 0; t._r = false; }
    else {
      if (t._p) { t._r = true; t._s = now; }
      if (t._r) { t.ET = Math.min(now - t._s, t.PT); if (t.ET >= t.PT) { t._r = false; t.Q = false; } else t.Q = true; }
      else t.Q = false;
    }
  } else if (k === 'TP') {
    if (IN && !t._p && !t._r) { t._r = true; t._s = now; }
    if (t._r) { t.ET = Math.min(now - t._s, t.PT); if (t.ET >= t.PT) { t._r = false; t.Q = false; } else t.Q = true; }
    else { t.Q = false; if (!IN) t.ET = 0; }
  } else if (k === 'TONR') {
    if (R) { t.ET = 0; t._r = false; }
    else if (IN) { if (!t._r) { t._r = true; t._s = now - t.ET; } t.ET = Math.min(now - t._s, t.PT); }
    else t._r = false;
    t.Q = !R && t.ET >= t.PT;
  }
  t._p = IN; t.IN = IN;
  return t.Q;
};
L.counter = function (k, c, a) {
  const cu = !!a.CU, cd = !!a.CD;
  if (k === 'CTU') {
    if (a.R) c.CV = 0; else if (cu && !c._pu && c.CV < 32767) c.CV++;
    c.Q = c.CV >= c.PV;
  } else if (k === 'CTD') {
    if (a.LD) c.CV = c.PV; else if (cd && !c._pd && c.CV > -32768) c.CV--;
    c.Q = c.CV <= 0;
  } else {
    if (a.R) c.CV = 0; else if (a.LD) c.CV = c.PV;
    else { if (cu && !c._pu && c.CV < 32767) c.CV++; if (cd && !c._pd && c.CV > -32768) c.CV--; }
    c.QU = c.CV >= c.PV; c.QD = c.CV <= 0; c.Q = c.QU;
  }
  c._pu = cu; c._pd = cd; c.CU = cu; c.CD = cd; c.R = !!a.R; c.LD = !!a.LD;
};
L.arith = function (k, a, b, dt) {
  const isI = T.isInt(dt);
  let r, ok = true;
  switch (k) {
    case 'ADD': r = a + b; break;
    case 'SUB': r = a - b; break;
    case 'MUL': r = a * b; break;
    case 'DIV': if (b === 0) return { r: 0, ok: false }; r = isI ? Math.trunc(a / b) : a / b; break;
    case 'MOD': if (b === 0) return { r: 0, ok: false }; r = a % b; break;
    case 'MIN': r = Math.min(a, b); break;
    case 'MAX': r = Math.max(a, b); break;
    case 'AND': r = (a & b) >>> 0; break;
    case 'OR': r = (a | b) >>> 0; break;
    case 'XOR': r = (a ^ b) >>> 0; break;
    case 'SHL': r = (a << b) >>> 0; break;
    case 'SHR': r = (a >>> b); break;
  }
  if (isI) { const c = T.coerce(dt, r); if (c !== r && !T.isBitStr(dt)) ok = false; r = c; }
  else if (dt === 'Real') r = Math.fround(r);
  return { r, ok };
};

L.exec = function (s, pin, X) {
  for (const it of s.items) {
    if (it.t === 'P') {
      let o = false;
      for (const b of it.branches) o = L.exec(b, pin, X) || o;
      if (X.mon) X.mon['o' + it.id] = o;
      pin = o;
    } else {
      pin = execElem(it, pin, X);
      if (X.mon) X.mon['o' + it.id] = pin;
    }
  }
  if (X.mon) X.mon['o' + s.id] = pin;
  return pin;
};
function execElem(e, pin, X) {
  const r = e._r || {}, M = X.mon, k = e.k;
  const rd = ref => ref ? X.rd(ref) : undefined;
  const mv = (n, v) => { if (M) M['v' + e.id + '.' + n] = v; };
  switch (k) {
    case 'NO': { const v = !!rd(r.op); if (M) M['c' + e.id] = v; return pin && v; }
    case 'NC': { const v = !rd(r.op); if (M) M['c' + e.id] = v; return pin && v; }
    case 'NOT': return !pin;
    case 'P': case 'N': {
      const v = !!rd(r.op), m = !!rd(r.mem); X.wr(r.mem, v);
      const ed = k === 'P' ? (v && !m) : (!v && m);
      if (M) M['c' + e.id] = ed; return pin && ed;
    }
    case 'COIL': X.wr(r.op, pin); if (M) M['c' + e.id] = pin; return pin;
    case 'NCOIL': X.wr(r.op, !pin); if (M) M['c' + e.id] = pin; return pin;
    case 'SCOIL': if (pin) X.wr(r.op, true); if (M) M['c' + e.id] = pin; return pin;
    case 'RCOIL': if (pin) X.wr(r.op, false); if (M) M['c' + e.id] = pin; return pin;
    case 'SR': { let q = !!rd(r.op); if (pin) q = true; if (rd(r.R1)) q = false; X.wr(r.op, q); return q; }
    case 'RS': { let q = !!rd(r.op); if (pin) q = false; if (rd(r.S1)) q = true; X.wr(r.op, q); return q; }
    case 'R_TRIG': case 'F_TRIG': {
      const t = X.obj(r.inst); if (!t) return false;
      const q = k === 'R_TRIG' ? (pin && !t._m) : (!pin && !!t._m);
      t._m = pin; t.CLK = pin; t.Q = q; return q;
    }
    case 'TP': case 'TON': case 'TOF': case 'TONR': {
      const t = X.obj(r.inst); if (!t) return false;
      if (r.PT) t.PT = rd(r.PT);
      L.timer(k, t, pin, X.now, k === 'TONR' ? !!rd(r.R) : false);
      if (r.ET) X.wr(r.ET, t.ET);
      mv('PT', t.PT); mv('ET', t.ET); if (k === 'TONR') mv('R', !!rd(r.R));
      return t.Q;
    }
    case 'CTU': case 'CTD': case 'CTUD': {
      const c = X.obj(r.inst); if (!c) return false;
      if (r.PV) c.PV = rd(r.PV);
      const a = { R: !!rd(r.R), LD: !!rd(r.LD) };
      if (k === 'CTD') a.CD = pin; else a.CU = pin;
      if (k === 'CTUD') a.CD = !!rd(r.CD);
      L.counter(k, c, a);
      if (r.CV) X.wr(r.CV, c.CV);
      if (r.QD) X.wr(r.QD, c.QD);
      mv('PV', c.PV); mv('CV', c.CV); mv('R', a.R); mv('LD', a.LD); mv('CD', a.CD); mv('QD', c.QD);
      return k === 'CTUD' ? c.QU : c.Q;
    }
  }
  const sp = L.SPECS[k];
  if (sp.cls === 'cmp') {
    const a = rd(r.in1), b = rd(r.in2);
    mv('in1', a); mv('in2', b);
    let v;
    switch (sp.sym) { case '==': v = a === b; break; case '<>': v = a !== b; break; case '>=': v = a >= b; break; case '<=': v = a <= b; break; case '>': v = a > b; break; case '<': v = a < b; break; }
    if (M) M['c' + e.id] = v;
    return pin && v;
  }
  if (k === 'IN_RANGE' || k === 'OUT_RANGE') {
    const mn = rd(r.MIN), v = rd(r.VAL), mx = rd(r.MAX);
    mv('MIN', mn); mv('VAL', v); mv('MAX', mx);
    const inr = v >= mn && v <= mx;
    return pin && (k === 'IN_RANGE' ? inr : !inr);
  }
  if (k === 'CALL') return X.call(e, pin);
  if (k === 'EMPTY') return pin;
  // EN/ENO boxes
  if (!pin) return false;
  const dt = e._dt;
  let eno = true;
  const out = (n, v) => { X.wr(r[n], v); mv(n, rd(r[n])); };
  switch (k) {
    case 'MOVE': { const v = rd(r.IN); mv('IN', v); out('OUT1', v); break; }
    case 'ADD': case 'SUB': case 'MUL': case 'DIV': case 'MOD': case 'MIN': case 'MAX': case 'AND': case 'OR': case 'XOR': case 'SHL': case 'SHR': {
      const a = rd(r.IN1 || r.IN), b = rd(r.IN2 || r.N);
      if (r.IN1) { mv('IN1', a); mv('IN2', b); } else { mv('IN', a); mv('N', b); }
      const res = L.arith(k, Number(a), Number(b), dt); eno = res.ok; out('OUT', res.r); break;
    }
    case 'NEG': { const a = rd(r.IN); mv('IN', a); out('OUT', -a); break; }
    case 'ABS': { const a = rd(r.IN); mv('IN', a); out('OUT', Math.abs(a)); break; }
    case 'SQRT': { const a = rd(r.IN); mv('IN', a); if (a < 0) eno = false; out('OUT', Math.sqrt(Math.max(0, a))); break; }
    case 'INV': { const a = rd(r.IN); mv('IN', a); out('OUT', T.coerce(dt, ~a)); break; }
    case 'INC': case 'DEC': { const a = rd(r['IN/OUT']); const res = T.coerce(dt, a + (k === 'INC' ? 1 : -1)); X.wr(r['IN/OUT'], res); mv('IN/OUT', res); break; }
    case 'LIMIT': { const mn = rd(r.MN), v = rd(r.IN), mx = rd(r.MX); mv('MN', mn); mv('IN', v); mv('MX', mx); out('OUT', Math.min(mx, Math.max(mn, v))); break; }
    case 'CONV': case 'ROUND': { const v = rd(r.IN); mv('IN', v); out('OUT', typeof v === 'number' ? Math.round(v) === v ? v : (T.isInt(r.OUT && r.OUT.type) ? Math.round(v) : v) : v); break; }
    case 'TRUNC': { const v = rd(r.IN); mv('IN', v); out('OUT', Math.trunc(v)); break; }
    case 'NORM_X': {
      const mn = rd(r.MIN), v = rd(r.VALUE), mx = rd(r.MAX); mv('MIN', mn); mv('VALUE', v); mv('MAX', mx);
      if (mx === mn) { eno = false; out('OUT', 0); } else out('OUT', (v - mn) / (mx - mn)); break;
    }
    case 'SCALE_X': {
      const mn = rd(r.MIN), v = rd(r.VALUE), mx = rd(r.MAX); mv('MIN', mn); mv('VALUE', v); mv('MAX', mx);
      let res = v * (mx - mn) + mn; if (r.OUT && T.isInt(r.OUT.type)) res = Math.round(res);
      out('OUT', res); break;
    }
  }
  return eno;
}
})();
