/* FakeTIA PLC: operand resolution, compiler, runtime simulation, PLCSIM window, download & online */
(function () {
'use strict';
const FT = window.FT, T = FT.types, M = FT.model, h = FT.h;
const P = FT.plc = {};

/* ---------------- Operand resolution ---------------- */
function splitGlobal(s) {
  const m = /^(?:"([^"]+)"|([A-Za-z_]\w*))((?:\.(?:"[^"]+"|[A-Za-z_]\w*))*)$/.exec(s);
  if (!m) return null;
  const rest = m[3] ? m[3].slice(1).match(/"[^"]+"|[A-Za-z_]\w*/g).map(x => x.replace(/"/g, '')) : [];
  return { name: m[1] || m[2], path: rest };
}
function memberType(dev, type, name) {
  const k = T.sysKind(type);
  if (k) { const mt = T.MEMBERS[k][Object.keys(T.MEMBERS[k]).find(x => x.toLowerCase() === name.toLowerCase())]; return mt ? { type: mt, name: Object.keys(T.MEMBERS[k]).find(x => x.toLowerCase() === name.toLowerCase()) } : null; }
  const fb = M.blockByName(dev, type);
  if (fb && fb.type === 'FB') {
    for (const s of ['Input', 'Output', 'InOut', 'Static']) { const v = fb.iface[s].find(x => x.name.toLowerCase() === name.toLowerCase()); if (v) return { type: v.type, name: v.name }; }
  }
  return null;
}
function walkPath(dev, type, path, label) {
  const names = [];
  for (const seg of path) {
    const mt = memberType(dev, type, seg);
    if (!mt) return { err: `"${seg}" is not a member of ${label} (${type}).` };
    names.push(mt.name); type = mt.type; label = seg;
  }
  return { type, names };
}
P.resolve = function (dev, blk, text, opt = {}) {
  const s = String(text || '').trim();
  if (!s) return { err: 'Operand missing.' };
  const lit = T.parseLiteral(s);
  if (lit) return { ref: { k: 'c', v: lit.value, type: lit.type }, type: lit.type, lit: true };
  const a = FT.addr.parse(s);
  if (a) {
    const tag = M.findTagByAddr(dev, s);
    const type = tag ? tag.type : FT.addr.defaultType(a.size);
    return { ref: Object.assign({ k: 'm', type }, a), type, addr: FT.addr.format(a) };
  }
  if (s[0] === '#') {
    if (!blk || !blk.iface) return { err: `Local tag ${s} not allowed here.` };
    const g = splitGlobal(s.slice(1)); if (!g) return { err: `Invalid operand ${s}.` };
    for (const sec of ['Input', 'Output', 'InOut', 'Static', 'Temp', 'Constant']) {
      const v = blk.iface[sec].find(x => x.name.toLowerCase() === g.name.toLowerCase());
      if (!v) continue;
      if (sec === 'Constant') {
        let val; try { val = T.parseValue(v.type, v.def || '0'); } catch (e) { val = T.def(v.type); }
        return { ref: { k: 'c', v: val, type: v.type }, type: v.type };
      }
      const w = walkPath(dev, v.type, g.path, '#' + v.name);
      if (w.err) return { err: w.err };
      const fb = M.blockByName(dev, w.type);
      return { ref: { k: 'p', root: 'loc', temp: sec === 'Temp', path: [v.name, ...w.names], type: w.type }, type: w.type, fb: fb && fb.type === 'FB' ? fb : null };
    }
    return { err: `Tag ${s} is not defined in the block interface.` };
  }
  const g = splitGlobal(s);
  if (!g) return { err: `Invalid operand ${s}.` };
  const tag = M.findTag(dev, g.name);
  if (tag) {
    if (g.path.length) return { err: `Tag "${tag.name}" has no members.` };
    const ad = FT.addr.parse(tag.addr);
    if (!ad) return { err: `Tag "${tag.name}" has an invalid address.` };
    return { ref: Object.assign({ k: 'm', type: tag.type }, ad), type: tag.type, addr: FT.addr.format(ad) };
  }
  const cst = M.allConsts(dev).find(c => c.name.toLowerCase() === g.name.toLowerCase());
  if (cst && !g.path.length) { let v; try { v = T.parseValue(cst.type, cst.value); } catch (e) { v = T.def(cst.type); } return { ref: { k: 'c', v, type: cst.type }, type: cst.type }; }
  const b = M.blockByName(dev, g.name);
  if (b && b.type === 'DB') {
    const vars = M.instanceVars(dev, b);
    if (!g.path.length) {
      const it = b.instanceOf ? (T.sysKind(b.instanceOf) ? b.instanceOf : (M.block(dev, b.instanceOf) || {}).name) : 'DB';
      const fb = !T.sysKind(b.instanceOf) && M.block(dev, b.instanceOf);
      return { ref: { k: 'p', root: 'db', db: b.name, path: [], type: it }, type: it, addr: '%DB' + b.number, fb: fb || null };
    }
    const v = vars.find(x => x.name.toLowerCase() === g.path[0].toLowerCase());
    if (!v) return { err: `"${g.path[0]}" is not defined in "${b.name}".` };
    const w = walkPath(dev, v.type, g.path.slice(1), v.name);
    if (w.err) return { err: w.err };
    const fb = M.blockByName(dev, w.type);
    return { ref: { k: 'p', root: 'db', db: b.name, path: [v.name, ...w.names], type: w.type }, type: w.type, fb: fb && fb.type === 'FB' ? fb : null };
  }
  if (b && opt.allowBlocks) return { block: b, type: b.type };
  return { err: `Tag "${g.name}" is not defined.` };
};

/* ---------------- Compiler ---------------- */
function compileElem(e, C) {
  const L = FT.lad, sp = L.SPECS[e.k]; e._r = {};
  const op = (key, want, o = {}) => {
    const txt = e.ops[key];
    if (!txt) { if (o.req) C.err(`Operand ${key === 'op' ? '' : '"' + key + '" '}of "${sp.short || sp.name}" is not specified.`); return null; }
    const r = P.resolve(C.dev, C.blk, txt);
    if (r.err) { C.err(r.err); return null; }
    if (o.w && r.ref.k === 'c') { C.err(`Operand ${txt} is a constant and cannot be written.`); return null; }
    if (want && !T.compatible(want, r.type)) C.err(`Operand ${txt} has data type ${r.type}; ${want === 'num' ? 'a number' : want} expected.`);
    return r.ref;
  };
  const types = [];
  const opT = (key, want, o) => { const r = op(key, want, o); if (r && r.k !== 'c' && T.isNum(r.type)) types.push(r.type); return r; };
  if (sp.cls === 'contact') { if (!sp.noop) e._r.op = op('op', 'Bool', { req: true }); if (sp.edge) e._r.mem = op('mem', 'Bool', { req: true, w: true }); return; }
  if (sp.cls === 'coil') { e._r.op = op('op', 'Bool', { req: true, w: true }); return; }
  if (sp.cls === 'cmp') { e._r.in1 = opT('in1', null, { req: true }); e._r.in2 = opT('in2', null, { req: true }); e._dt = (e.dt && e.dt !== 'Auto') ? e.dt : (types[0] || 'Int'); return; }
  if (e.k === 'EMPTY') { C.err('Empty box: click "??" and select an instruction.'); return; }
  if (sp.top) e._r.op = op('op', 'Bool', { req: true, w: true });
  if (sp.inst) {
    const r = op('inst', null, { req: true });
    if (r && T.sysKind(r.type) !== T.sysKind(sp.inst)) C.err(`Instance ${e.ops.inst} must be of type ${sp.inst}.`);
    e._r.inst = r;
  }
  if (e.k === 'CALL') {
    const b = M.block(C.dev, e.block);
    if (!b) { C.err('The called block does not exist anymore.'); return; }
    if (b.type === 'FB') {
      const r = P.resolve(C.dev, C.blk, e.ops.inst || '');
      if (r.err) C.err('Instance data block: ' + r.err);
      else if (!r.fb || r.fb.id !== b.id) C.err(`Instance ${e.ops.inst} does not belong to FB "${b.name}".`);
      else e._r.inst = r.ref;
    }
  }
  const { inputs, outputs } = L.pins(e, C.dev);
  inputs.forEach((p, i) => { if (i === 0 && p.rung) return; e._r[p.n] = opT(p.n, p.type === 'num' ? 'num' : p.type === 'any' ? null : p.type, { req: p.req, w: p.w }); });
  outputs.forEach((p, i) => { if (i === 0 && p.rung) return; e._r[p.n] = opT(p.n, p.type === 'num' ? 'num' : p.type === 'any' ? null : p.type, { req: p.req, w: true }); });
  e._dt = (e.dt && e.dt !== 'Auto') ? e.dt : (types[0] || 'Int');
  if (e.k === 'MOVE' && e._r.OUT1) e._dt = e._r.OUT1.type;
}

P.compile = function (srcDev) {
  const dev = FT.clone(srcDev);
  const msgs = [];
  let errors = 0, warnings = 0;
  const add = (type, path, text, go) => { msgs.push({ type, path, text, go }); if (type === 'err') errors++; if (type === 'warn') warnings++; };
  add('info', srcDev.name, 'Compiling started...');
  // tag tables
  const names = new Set();
  for (const tt of dev.tagTables) for (const t of tt.tags) {
    const path = `${srcDev.name} > PLC tags > ${tt.name}`;
    if (names.has(t.name.toLowerCase())) add('err', path, `Tag name "${t.name}" is used more than once.`, { kind: 'tags', id: tt.id });
    names.add(t.name.toLowerCase());
    const a = FT.addr.parse(t.addr);
    if (!a) add('err', path, `Tag "${t.name}": invalid address "${t.addr}".`, { kind: 'tags', id: tt.id });
    else if (FT.addr.sizeFor(t.type) !== a.size) add('err', path, `Tag "${t.name}": address ${t.addr} does not fit data type ${t.type}.`, { kind: 'tags', id: tt.id });
  }
  if (!dev.blocks.some(b => b.type === 'OB' && b.obKind === 'ProgramCycle')) add('warn', srcDev.name, 'No program cycle OB (e.g. Main [OB1]) found.');
  for (const b of dev.blocks) {
    const path = `${srcDev.name} > Program blocks > ${M.blockLabel(b)}`;
    let be = 0, bw = 0;
    if (b.type === 'DB') {
      if (b.instanceOf && !T.sysKind(b.instanceOf) && !M.block(dev, b.instanceOf)) { add('err', path, 'The function block of this instance DB does not exist.', { kind: 'block', id: b.id }); be++; }
      for (const v of b.vars || []) {
        if (v.start != null && v.start !== '' && T.isElementary(v.type)) { try { T.parseValue(v.type, v.start); } catch (e) { add('err', path, `${v.name}: invalid start value "${v.start}".`, { kind: 'block', id: b.id }); be++; } }
      }
    } else if (b.lang === 'SCL') {
      const C = { dev, blk: b, err: (t, o) => { add('err', path, t, { kind: 'block', id: b.id, line: o && o.line }); be++; }, warn: (t, o) => { add('warn', path, t, { kind: 'block', id: b.id, line: o && o.line }); bw++; } };
      b._ast = FT.scl.compile(b, C);
    } else {
      b.networks.forEach((net, ni) => {
        const C = { dev, blk: b, err: t => { add('err', path, `Network ${ni + 1}: ${t}`, { kind: 'block', id: b.id, net: net.id }); be++; } };
        for (const e of FT.lad.elems(net.rung)) compileElem(e, C);
        const items = net.rung.items;
        const term = n => n.t === 'P' ? n.branches.every(br => br.items.length && term(br.items[br.items.length - 1])) : FT.lad.isOutput(n);
        if (items.length && !term(items[items.length - 1])) C.err('The rung is not closed. End it with a coil or a box.');
        const emptyBr = (s) => s.items.some(it => it.t === 'P' && it.branches.some(br => !br.items.length || emptyBr(br)));
        if (emptyBr(net.rung)) { add('warn', path, `Network ${ni + 1}: Empty branch (acts as a bypass wire).`, { kind: 'block', id: b.id, net: net.id }); bw++; }
      });
    }
    if (!be) add('ok', path, 'Block was successfully compiled.' + (bw ? ` (${bw} warning${bw > 1 ? 's' : ''})` : ''), { kind: 'block', id: b.id });
  }
  msgs.push({ type: errors ? 'err' : 'ok', path: srcDev.name, text: `Compiling finished (errors: ${errors}; warnings: ${warnings})` });
  return { ok: !errors, errors, warnings, msgs, prog: dev, time: new Date() };
};
P.sig = b => FT.json(b);

/* ---------------- Runtime simulation ---------------- */
P.sims = {};
class Sim {
  constructor(dev) {
    this.devId = dev.id; this.name = dev.name; this.model = dev.model; this.ip = dev.ip;
    this.I = new Uint8Array(1024); this.Q = new Uint8Array(1024); this.M = new Uint8Array(8192);
    this.dv = { I: new DataView(this.I.buffer), Q: new DataView(this.Q.buffer), M: new DataView(this.M.buffer) };
    this.inputs = new Uint8Array(1024); this.inDv = new DataView(this.inputs.buffer);
    this.dbs = {}; this.state = 'STOP'; this.error = false; this.prog = null; this.sigs = {};
    this.mon = {}; this.scan = 0; this.t0 = performance.now(); this.cyc = { last: 0, min: 0, max: 0 };
    this.diag = []; this.cyclicLast = {}; this.first = true;
    this.log('Power on - CPU changes from operating mode POWER UP to STOP');
    this.timer = setInterval(() => this.tick(), 10);
  }
  log(text, type = 'info') { this.diag.unshift({ time: new Date(), text, type }); if (this.diag.length > 200) this.diag.pop(); FT.bus.emit('sim', this); }
  destroy() { clearInterval(this.timer); }
  get now() { return performance.now() - this.t0; }
  download(comp) {
    const wasRun = this.state === 'RUN';
    const old = this.dbs;
    this.prog = comp.prog; this.sigs = {};
    for (const b of this.prog.blocks) this.sigs[b.id] = P.sig(b);
    this.tagSig = FT.json(this.prog.tagTables);
    this.initData(old, true);
    this.log(`Download of ${this.prog.blocks.length} blocks completed`);
    return wasRun;
  }
  initVars(vars, prev) {
    const o = {};
    for (const v of vars) {
      const k = T.sysKind(v.type);
      if (k) { o[v.name] = prev && prev[v.name] && typeof prev[v.name] === 'object' ? prev[v.name] : T.newSys(k); continue; }
      const fb = M.blockByName(this.prog, v.type);
      if (fb && fb.type === 'FB') { o[v.name] = this.initVars(this.fbVars(fb), prev && prev[v.name]); continue; }
      if (prev && v.name in prev && typeof prev[v.name] === typeof T.def(v.type) && (v.retain || prev.__keep)) { o[v.name] = prev[v.name]; continue; }
      let val = T.def(v.type);
      const sv = v.start != null && v.start !== '' ? v.start : v.def;
      if (sv != null && sv !== '') { try { val = T.parseValue(v.type, sv); } catch (e) { /* keep default */ } }
      o[v.name] = val;
    }
    return o;
  }
  fbVars(fb) { return ['Input', 'Output', 'InOut', 'Static'].flatMap(s => fb.iface[s]); }
  initData(old, keepAll) {
    const dbs = {};
    for (const b of this.prog.blocks) if (b.type === 'DB') {
      const prev = old && old[b.name];
      if (prev && keepAll) prev.__keep = true;
      dbs[b.name] = this.initVars(M.instanceVars(this.prog, b), prev);
      if (prev) delete prev.__keep;
    }
    this.dbs = dbs;
  }
  setMode(mode) {
    if (mode === this.state) return;
    if (mode === 'RUN') {
      if (!this.prog) { this.log('No program loaded - CPU remains in STOP', 'warn'); }
      this.error = false;
      // warm restart: reset non-retentive data
      const keepM = new Uint8Array(this.M);
      this.M.fill(0);
      if (this.prog) {
        for (const t of M.allTags(this.prog)) if (t.retain) { const a = FT.addr.parse(t.addr); if (a && a.area === 'M') { const n = Math.max(FT.addr.bytes(a.size), 1); this.M.set(keepM.subarray(a.byte, a.byte + n), a.byte); } }
        this.initData(this.dbs, false);
      }
      this.first = true; this.cyclicLast = {}; this.cyc = { last: 0, min: 0, max: 0 };
      this.state = 'RUN';
      this.log('CPU changes from STOP to RUN mode');
    } else {
      this.state = 'STOP'; this.Q.fill(0);
      this.log(mode === 'ERROR' ? 'CPU changes to STOP mode due to an error' : 'CPU changes from RUN to STOP mode (operating mode switch)', mode === 'ERROR' ? 'err' : 'info');
    }
    FT.bus.emit('sim', this);
  }
  mres() {
    this.setMode('STOP'); this.M.fill(0); this.Q.fill(0); this.prog = null; this.sigs = {}; this.dbs = {}; this.error = false;
    this.log('Memory reset (MRES) executed'); FT.bus.emit('sim', this);
  }
  /* memory access */
  rdMem(r, area, dvr) {
    const a = area || this[r.area], dv = dvr || this.dv[r.area];
    switch (r.size) {
      case 'X': return !!((a[r.byte] >> r.bit) & 1);
      case 'B': return r.type === 'SInt' ? dv.getInt8(r.byte) : r.type === 'Char' ? String.fromCharCode(a[r.byte]) : a[r.byte];
      case 'W': return r.type === 'Int' ? dv.getInt16(r.byte) : dv.getUint16(r.byte);
      case 'D': return r.type === 'Real' ? dv.getFloat32(r.byte) : (r.type === 'DInt' || r.type === 'Time') ? dv.getInt32(r.byte) : dv.getUint32(r.byte);
    }
  }
  wrMem(r, v, arr, dvw) {
    const a = arr || this[r.area], dv = dvw || this.dv[r.area];
    switch (r.size) {
      case 'X': if (v) a[r.byte] |= (1 << r.bit); else a[r.byte] &= ~(1 << r.bit); return;
      case 'B': if (r.type === 'Char') a[r.byte] = String(v).charCodeAt(0) || 32; else a[r.byte] = T.coerce('Byte', v); return;
      case 'W': dv.setUint16(r.byte, T.coerce('Word', v)); return;
      case 'D': if (r.type === 'Real') dv.setFloat32(r.byte, Number(v) || 0); else dv.setUint32(r.byte, T.coerce('DWord', v) >>> 0); return;
    }
  }
  rd(ref, frame) {
    if (!ref) return undefined;
    if (ref.k === 'c') return ref.v;
    if (ref.k === 'm') return this.rdMem(ref);
    let o = ref.root === 'db' ? this.dbs[ref.db] : (ref.temp ? frame.temp : frame.vars);
    const p = ref.path;
    for (let i = 0; i < p.length - 1 && o; i++) o = o[p[i]];
    if (!o) return T.def(ref.type);
    return p.length ? o[p[p.length - 1]] : o;
  }
  wr(ref, v, frame) {
    if (!ref || ref.k === 'c') return;
    if (T.isElementary(ref.type)) v = T.coerce(ref.type, v);
    if (ref.k === 'm') return this.wrMem(ref, v);
    let o = ref.root === 'db' ? this.dbs[ref.db] : (ref.temp ? frame.temp : frame.vars);
    const p = ref.path;
    for (let i = 0; i < p.length - 1 && o; i++) o = o[p[i]];
    if (o && p.length) o[p[p.length - 1]] = v;
  }
  obj(ref, frame) {
    let o = ref.root === 'db' ? this.dbs[ref.db] : (ref.temp ? frame.temp : frame.vars);
    for (const k of ref.path) { if (!o) return null; o = o[k]; }
    return o;
  }
  /* write from outside (HMI / watch table) */
  extWrite(ref, v) {
    if (ref.k === 'm' && ref.area === 'I') { this.wrMem(ref, T.coerce(ref.type, v), this.inputs, this.inDv); this.wrMem(ref, T.coerce(ref.type, v)); return; }
    this.wr(ref, v, null);
  }
  setInput(ref, v) { this.wrMem(Object.assign({}, ref, { area: 'I' }), T.coerce(ref.type, v), this.inputs, this.inDv); }
  getInput(ref) { return this.rdMem(Object.assign({}, ref, { area: 'I' }), this.inputs, this.inDv); }
  /* execution */
  ctx(blk, frame, depth) {
    const sim = this;
    return {
      sim, frame, now: this.now, mon: this.mon, blkId: blk.id,
      rd: ref => sim.rd(ref, frame), wr: (ref, v) => sim.wr(ref, v, frame), obj: ref => sim.obj(ref, frame),
      check: () => { if (performance.now() - sim._scanStart > (sim.prog.cycleMax || 150)) throw new Error('Maximum cycle time exceeded'); },
      call(e, pin) {
        if (!pin) return false;
        const callee = sim.prog.blocks.find(b => b.id === e.block); if (!callee) return false;
        const ins = {}, outs = {};
        for (const sec of ['Input', 'InOut']) for (const v of callee.iface[sec]) if (e._r[v.name]) ins[v.name.toUpperCase()] = sim.rd(e._r[v.name], frame);
        for (const sec of ['Output', 'InOut']) for (const v of callee.iface[sec]) if (e._r[v.name]) outs[v.name.toUpperCase()] = { ref: e._r[v.name] };
        const inst = callee.type === 'FB' && e._r.inst ? sim.obj(e._r.inst, frame) : null;
        sim.callBlock(callee, inst, ins, outs, frame, depth + 1);
        if (sim.mon) for (const k in e._r) if (e._r[k] && k !== 'inst') sim.mon['v' + e.id + '.' + k] = sim.rd(e._r[k], frame);
        return true;
      },
      callBlock(id, inst, ins, outs) { const b = sim.prog.blocks.find(x => x.id === id); if (b) sim.callBlock(b, inst, ins, outs, frame, depth + 1); }
    };
  }
  callBlock(callee, inst, ins, outs, callerFrame, depth) {
    if (depth > 12) throw new Error('Block nesting depth exceeded');
    const temp = this.initVars(callee.iface.Temp, null);
    let vars;
    if (callee.type === 'FB') { vars = inst || this.initVars(this.fbVars(callee), null); }
    else { vars = this.initVars([...callee.iface.Input, ...callee.iface.Output, ...callee.iface.InOut], null); Object.assign(temp, vars); vars = temp; }
    for (const sec of ['Input', 'InOut']) for (const v of callee.iface[sec]) { const k = v.name.toUpperCase(); if (k in ins) vars[v.name] = T.isElementary(v.type) ? T.coerce(v.type, ins[k]) : ins[k]; }
    this.runBlock(callee, { vars, temp }, depth);
    for (const sec of ['Output', 'InOut']) for (const v of callee.iface[sec]) { const o = outs[v.name.toUpperCase()]; if (o && o.ref) this.wr(o.ref, vars[v.name], callerFrame); }
  }
  runBlock(blk, frame, depth = 0) {
    const X = this.ctx(blk, frame, depth);
    if (this.mon) this.mon['b' + blk.id] = this.scan;
    if (blk.lang === 'SCL') { if (blk._ast) FT.scl.exec(blk._ast, X); return; }
    for (const net of blk.networks) {
      if (this.mon) this.mon['r' + net.id] = true;
      FT.lad.exec(net.rung, true, X);
    }
  }
  runOB(ob) {
    const frame = { vars: { Initial_Call: this.first, Remanence: false }, temp: this.initVars(ob.iface.Temp, null) };
    frame.temp.Initial_Call = this.first;
    this.runBlock(ob, frame, 0);
  }
  tick() {
    const now = this.now;
    if (this.prog) {
      const cm = this.prog.clockMem, sm = this.prog.sysMem;
      if (cm && cm.on) { const per = [100, 200, 400, 500, 800, 1000, 1600, 2000]; let b = 0; per.forEach((p, i) => { if ((now % p) < p / 2) b |= 1 << i; }); this.M[cm.byte] = b; }
      if (sm && sm.on) this.M[sm.byte] = (this.state === 'RUN' && this.first ? 1 : 0) | 4;
    }
    if (this.state !== 'RUN' || !this.prog) { this.I.set(this.inputs); return; }
    const t0 = performance.now(); this._scanStart = t0;
    this.I.set(this.inputs);
    this.scan++;
    try {
      const obs = this.prog.blocks.filter(b => b.type === 'OB').sort((a, b) => a.number - b.number);
      if (this.first) for (const ob of obs) if (ob.obKind === 'Startup') this.runOB(ob);
      for (const ob of obs) if (ob.obKind === 'ProgramCycle') this.runOB(ob);
      for (const ob of obs) if (ob.obKind === 'CyclicInterrupt') {
        const last = this.cyclicLast[ob.id] || 0;
        if (now - last >= (ob.cycleTime || 100)) { this.cyclicLast[ob.id] = now; this.runOB(ob); }
      }
      if (this.prog.sysMem && this.prog.sysMem.on) this.M[this.prog.sysMem.byte] &= ~1;
    } catch (err) {
      this.error = true; this.log('Runtime error: ' + err.message, 'err'); this.setMode('ERROR'); this.error = true; return;
    }
    this.first = false;
    const dt = performance.now() - t0;
    this.cyc.last = dt; this.cyc.max = Math.max(this.cyc.max, dt); this.cyc.min = this.cyc.min ? Math.min(this.cyc.min, dt) : dt;
  }
}
P.Sim = Sim;
P.sim = devId => P.sims[devId] || null;

/* ---------------- Online state ---------------- */
P.online = new Set();
P.isOnline = devId => P.online.has(devId);
P.blockState = function (dev, blk) {
  const sim = P.sims[dev.id];
  if (!sim || !P.isOnline(dev.id)) return null;
  if (!sim.prog) return 'diff';
  const s = sim.sigs[blk.id];
  if (!s) return 'diff';
  return s === P.sig(blk) ? 'same' : 'diff';
};
P.goOnline = async function (dev) {
  if (!dev || dev.kind !== 'plc') { FT.ui.alert('Select a PLC in the project tree first.'); return; }
  const sim = P.sims[dev.id];
  if (!sim) {
    await FT.ui.alert(`No accessible device found for ${dev.name}.\n\nStart the PLC simulation first (Online > Simulation > Start, or the "Start simulation" toolbar button).`, 'Go online', 'warn');
    return;
  }
  P.online.add(dev.id);
  FT.app.status(`Connected to ${dev.name}, address IP=${dev.ip}.`);
  FT.bus.emit('online', dev.id);
};
P.goOffline = function (dev) {
  if (dev) P.online.delete(dev.id); else P.online.clear();
  FT.app.status(`Connection to ${dev ? dev.name : 'all devices'} terminated.`, 'info');
  FT.bus.emit('online', dev && dev.id);
};

/* ---------------- Compile command ---------------- */
P.lastCompile = {};
P.compileDev = function (dev, quiet) {
  const r = P.compile(dev);
  P.lastCompile[dev.id] = r;
  FT.bus.emit('compiled', dev, r);
  if (!quiet) FT.app.status(r.ok ? `Compiling finished (errors: 0; warnings: ${r.warnings})` : `Compiling finished with errors (errors: ${r.errors}; warnings: ${r.warnings})`, r.ok ? (r.warnings ? 'warn' : 'ok') : 'err');
  return r;
};

/* ---------------- Simulation start / PLCSIM window ---------------- */
P.startSim = async function (dev, autoDownload = true) {
  if (!dev || dev.kind !== 'plc') { FT.ui.alert('Select a PLC (e.g. PLC_1) in the project tree to start its simulation.'); return; }
  if (!P.sims[dev.id]) {
    const ok = await FT.ui.confirm('Starting the simulation will disable all other online interfaces.\n\nDo you want to start the PLC simulation (PLCSIM)?', 'Start simulation', 'OK', 'Cancel');
    if (!ok) return;
    P.sims[dev.id] = new Sim(dev);
    P.openSimWindow(dev);
    FT.app.status(`PLC simulation for ${dev.name} started.`);
    FT.bus.emit('sim', P.sims[dev.id]);
  } else P.openSimWindow(dev);
  if (autoDownload) P.download(dev);
};
P.stopSim = function (dev) {
  const ids = dev ? [dev.id] : Object.keys(P.sims);
  for (const id of ids) {
    const s = P.sims[id]; if (!s) continue;
    s.destroy(); delete P.sims[id]; P.online.delete(id);
    if (P.simWins[id]) { P.simWins[id].close(); delete P.simWins[id]; }
  }
  FT.app.status('PLC simulation stopped.', 'info');
  FT.bus.emit('online'); FT.bus.emit('sim', null);
};
P.simWins = {};
P.openSimWindow = function (dev) {
  if (P.simWins[dev.id] && !P.simWins[dev.id].closed) return;
  const sim = P.sims[dev.id];
  const root = h('div', { class: 'sim' });
  const w = FT.ui.window({ title: `PLCSIM - ${dev.name}`, icon: 'simstart', content: root, width: 380, height: 560, x: innerWidth - 410, y: 70, minimize: true,
    onClose: () => { clearInterval(iv); delete P.simWins[dev.id]; } });
  P.simWins[dev.id] = w;
  const ledRun = h('span', { class: 'led' }), ledStop = h('span', { class: 'led' }), ledErr = h('span', { class: 'led' }), ledMaint = h('span', { class: 'led' });
  const mode = h('div', { style: { fontSize: '18px', fontWeight: 600, marginTop: '4px' } });
  const cyc = h('div', { style: { fontSize: '10px', color: '#cfe' } });
  const bRun = h('button', { class: 'btn small', onclick: () => sim.setMode('RUN') }, 'RUN');
  const bStop = h('button', { class: 'btn small', onclick: () => sim.setMode('STOP') }, 'STOP');
  const bMres = h('button', { class: 'btn small', onclick: async () => { if (await FT.ui.confirm('Perform a memory reset (MRES)? The program will be deleted from the simulated CPU.')) sim.mres(); } }, 'MRES');
  root.append(h('div', { class: 'sim-top' },
    h('div', { html: FT.icon('plc', 40) }),
    h('div', { style: { flex: 1 } }, h('div', { style: { fontWeight: 600 } }, dev.name), h('div', { style: { fontSize: '11px', color: '#cfe' } }, dev.model), h('div', { style: { fontSize: '11px', color: '#cfe' } }, 'IP ' + dev.ip), mode, cyc),
    h('div', { class: 'sim-leds' }, h('div', null, ledRun, 'RUN/STOP'), h('div', null, ledErr, 'ERROR'), h('div', null, ledMaint, 'MAINT')),
    h('div', { class: 'sim-btns' }, bRun, bStop, bMres)));
  const io = h('div', { class: 'sim-io' });
  root.append(io);
  let rows = [];
  const build = () => {
    io.innerHTML = '';
    rows = [];
    const d = M.dev(FT.app.project, dev.id) || dev;
    const tags = M.allTags(d);
    const chans = { I: [], Q: [], IW: [], QW: [] };
    const seen = new Set();
    const addCh = (area, a, name, type) => { const k = FT.addr.format(a); if (seen.has(k)) return; seen.add(k); chans[area].push({ a, name, type, key: k }); };
    for (let i = 0; i < d.io.di; i++) { const a = { area: 'I', size: 'X', byte: d.io.diStart + (i >> 3), bit: i & 7 }; const t = M.findTagByAddr(d, FT.addr.format(a)); addCh('I', a, t ? t.name : '', 'Bool'); }
    for (let i = 0; i < d.io.dq; i++) { const a = { area: 'Q', size: 'X', byte: d.io.dqStart + (i >> 3), bit: i & 7 }; const t = M.findTagByAddr(d, FT.addr.format(a)); addCh('Q', a, t ? t.name : '', 'Bool'); }
    for (let i = 0; i < d.io.ai; i++) { const a = { area: 'I', size: 'W', byte: d.io.aiStart + i * 2, bit: 0 }; const t = M.findTagByAddr(d, FT.addr.format(a)); addCh('IW', a, t ? t.name : '', t ? t.type : 'Int'); }
    for (let i = 0; i < d.io.aq; i++) { const a = { area: 'Q', size: 'W', byte: d.io.aqStart + i * 2, bit: 0 }; const t = M.findTagByAddr(d, FT.addr.format(a)); addCh('QW', a, t ? t.name : '', t ? t.type : 'Int'); }
    for (const t of tags) {
      const a = FT.addr.parse(t.addr); if (!a || (a.area !== 'I' && a.area !== 'Q')) continue;
      addCh(a.area + (a.size === 'X' ? '' : 'W'), a, t.name, t.type);
    }
    const sec = (title, list, isIn) => {
      if (!list.length) return;
      io.append(h('h5', null, title));
      for (const c of list) {
        const ref = Object.assign({ k: 'm', type: c.type }, c.a);
        const row = h('div', { class: 'sim-row' }, h('span', { class: 'ad' }, c.key), h('span', { class: 'nm', title: c.name }, c.name ? `"${c.name}"` : ''));
        let upd;
        if (c.a.size === 'X' && isIn) {
          const sw = h('div', { class: 'sw', title: 'Toggle switch' });
          const pb = h('button', { class: 'pbtn', title: 'Push button (momentary)' }, 'push');
          sw.onclick = () => { sim.setInput(ref, !sim.getInput(ref)); upd(); };
          pb.onmousedown = () => { sim.setInput(ref, true); upd(); const up = () => { sim.setInput(ref, false); upd(); removeEventListener('mouseup', up); }; addEventListener('mouseup', up); };
          row.append(pb, sw);
          upd = () => { const v = !!sim.getInput(ref); sw.classList.toggle('on', v); pb.classList.toggle('on', v); };
        } else if (c.a.size === 'X') {
          const lamp = h('div', { class: 'lamp' }); row.append(lamp);
          upd = () => lamp.classList.toggle('on', !!sim.rdMem(ref));
        } else if (isIn) {
          const rng = h('input', { type: 'range', min: 0, max: 27648, step: 1, value: 0 });
          const num = h('input', { type: 'number', value: 0 });
          rng.oninput = () => { sim.setInput(ref, +rng.value); num.value = rng.value; };
          num.onchange = () => { sim.setInput(ref, +num.value); rng.value = num.value; };
          row.append(rng, num);
          upd = () => { if (document.activeElement !== num && document.activeElement !== rng) { const v = sim.getInput(ref); num.value = v; rng.value = v; } };
        } else {
          const val = h('span', { style: { fontFamily: 'monospace', color: '#0a7a0a', minWidth: '70px', textAlign: 'right' } }); row.append(val);
          upd = () => { val.textContent = T.format(c.type, sim.rdMem(ref)); };
        }
        rows.push(upd); upd(); io.append(row);
      }
    };
    sec('Digital inputs (click to switch)', chans.I, true);
    sec('Analog inputs (0..27648)', chans.IW, true);
    sec('Digital outputs', chans.Q, false);
    sec('Analog outputs', chans.QW, false);
    io.append(h('div', { class: 'hint', style: { marginTop: '8px' } }, 'Inputs shown here come from the CPU\'s onboard I/O and from PLC tags with %I / %Q addresses.'));
  };
  build();
  const rebuild = FT.debounce(build, 300);
  FT.bus.on('changed', rebuild);
  const iv = setInterval(() => {
    if (w.closed) { FT.bus.off('changed', rebuild); return; }
    const run = sim.state === 'RUN';
    ledRun.className = 'led ' + (run ? 'green' : 'yellow');
    ledErr.className = 'led ' + (sim.error ? 'red blink' : '');
    ledMaint.className = 'led';
    mode.textContent = run ? 'RUN' : 'STOP';
    mode.style.color = run ? '#5f5' : '#fc4';
    cyc.textContent = run ? `Cycle: ${sim.cyc.last.toFixed(2)} ms  (max ${sim.cyc.max.toFixed(2)} ms)  Scans: ${sim.scan}` : (sim.prog ? 'Program loaded' : 'No program loaded');
    bRun.disabled = run; bStop.disabled = !run;
    rows.forEach(u => u());
  }, 100);
};

/* ---------------- Download dialog ---------------- */
P.download = function (dev) {
  if (!dev || dev.kind !== 'plc') { FT.ui.alert('Select a PLC in the project tree to download.'); return; }
  const body = h('div', { class: 'dlg-pad', style: { minHeight: '300px' } });
  const btnLoad = { label: 'Load', primary: true, close: false };
  const btnCancel = { label: 'Cancel' };
  const win = FT.ui.window({ title: 'Extended download to device', modal: true, width: 720, content: body, buttons: [btnLoad, btnCancel] });
  let found = null;
  const step1 = () => {
    body.innerHTML = '';
    body.append(
      h('div', { style: { fontWeight: 600, marginBottom: '6px' } }, 'Configured access nodes of "' + dev.name + '"'),
      h('table', { class: 'dl-table' }, h('tr', null, ...['Device', 'Device type', 'Slot', 'Interface type', 'Address', 'Subnet'].map(x => h('th', null, x))),
        h('tr', null, ...[dev.name, dev.model, '1 X1', 'PN/IE', dev.ip, 'PN/IE_1'].map(x => h('td', null, x)))),
      h('div', { class: 'frm', style: { marginTop: '10px' } },
        h('label', null, 'Type of the PG/PC interface:'), h('select', null, h('option', null, 'PN/IE')),
        h('label', null, 'PG/PC interface:'), h('select', null, h('option', null, 'PLCSIM')),
        h('label', null, 'Connection to interface/subnet:'), h('select', null, h('option', null, 'PN/IE_1'))));
    const tbl = h('table', { class: 'dl-table' }, h('tr', null, ...['Device', 'Device type', 'Interface type', 'Address', 'Target device'].map(x => h('th', null, x))));
    const graphic = h('div', { class: 'dl-graphic' }, FT.iconEl('compile', 32), h('div', { class: 'ln' }), FT.iconEl('plc', 32));
    const msg = h('div', { class: 'hint' });
    const search = h('button', { class: 'btn' }, 'Start search');
    search.onclick = async () => {
      search.disabled = true; msg.textContent = 'Searching for accessible devices...';
      await FT.ui.sleep(700);
      search.disabled = false;
      while (tbl.rows.length > 1) tbl.deleteRow(1);
      const sim = P.sims[dev.id];
      if (!sim) { msg.innerHTML = ''; msg.append(h('span', { style: { color: '#b00' } }, 'No compatible devices found. '), h('a', { href: '#', onclick: e => { e.preventDefault(); win.close(); P.startSim(dev); } }, 'Start the PLC simulation (PLCSIM)')); btnLoad.el.disabled = true; return; }
      const tr = h('tr', { class: 'sel' }, ...['CPUcommon', dev.model, 'PN/IE', dev.ip, dev.name].map(x => h('td', null, x)));
      tbl.append(tr); found = sim;
      graphic.querySelector('.ln').classList.add('ok');
      msg.textContent = 'Scan completed. 1 compatible device of 1 accessible device found.';
      btnLoad.el.disabled = false;
    };
    body.append(h('div', { style: { display: 'flex', justifyContent: 'space-between', alignItems: 'center', marginTop: '10px' } }, h('b', null, 'Select target device:'), search), tbl, graphic, msg);
    btnLoad.el.disabled = true;
    btnLoad.action = () => { step2(); return false; };
    setTimeout(() => search.click(), 50);
  };
  const step2 = () => {
    const comp = P.compileDev(dev, true);
    win.setTitle('Load preview');
    body.innerHTML = '';
    const sim = found;
    const rows = [];
    if (!comp.ok) {
      rows.push(['err', dev.name, 'Download cannot be performed: the software contains errors. See Info > Compile.', '']);
      comp.msgs.filter(m => m.type === 'err').slice(0, 12).forEach(m => rows.push(['err', m.path.split(' > ').pop(), m.text, '']));
    } else {
      rows.push(['ok', dev.name, 'Ready for loading.', '']);
      if (sim.state === 'RUN') rows.push(['warn', 'Stop modules', 'The modules are stopped for downloading to device.', 'Stop all']);
      rows.push(['ok', 'Software', 'Download software to device', 'Consistent download']);
      if (comp.warnings) rows.push(['warn', 'Warnings', `${comp.warnings} warning(s) - see Info > Compile.`, '']);
    }
    const tbl = h('table', { class: 'dl-table' }, h('tr', null, h('th', { style: { width: '24px' } }, 'Status'), h('th', null, 'Target'), h('th', null, 'Message'), h('th', null, 'Action')),
      rows.map(r => h('tr', null, h('td', { html: FT.icon(r[0]) }), h('td', null, r[1]), h('td', null, r[2]), h('td', null, r[3] ? h('select', null, h('option', null, r[3])) : ''))));
    body.append(h('div', { style: { fontWeight: 600, marginBottom: '6px' } }, 'Check before loading'), tbl);
    btnLoad.el.disabled = !comp.ok;
    btnLoad.action = () => { step3(comp); return false; };
  };
  const step3 = async (comp) => {
    btnLoad.el.disabled = true; btnCancel.el.disabled = true;
    const bar = h('div', { class: 'progress' }, h('div'));
    const lbl = h('div', { style: { margin: '6px 0' } }, 'Downloading to device...');
    body.innerHTML = ''; body.append(lbl, bar);
    const sim = found;
    if (sim.state === 'RUN') sim.setMode('STOP');
    for (let i = 1; i <= 10; i++) { await FT.ui.sleep(70); bar.firstChild.style.width = (i * 10) + '%'; if (i === 4) lbl.textContent = 'Loading software...'; }
    sim.download(comp);
    win.setTitle('Load results');
    const start = h('select', null, h('option', { value: 'start' }, 'Start all'), h('option', { value: 'none' }, 'No action'));
    body.innerHTML = '';
    body.append(h('div', { style: { fontWeight: 600, marginBottom: '6px' } }, 'Status and actions after downloading to device'),
      h('table', { class: 'dl-table' }, h('tr', null, h('th', null, 'Status'), h('th', null, 'Target'), h('th', null, 'Message'), h('th', null, 'Action')),
        h('tr', null, h('td', { html: FT.icon('ok') }), h('td', null, dev.name), h('td', null, 'Downloading to device completed without error.'), h('td')),
        h('tr', null, h('td', { html: FT.icon('ok') }), h('td', null, 'Start modules'), h('td', null, 'Start modules after downloading to device.'), h('td', null, start))));
    btnCancel.el.disabled = false;
    btnLoad.el.disabled = false; btnLoad.el.textContent = 'Finish';
    btnLoad.action = () => {
      if (start.value === 'start') sim.setMode('RUN');
      FT.app.status(`Loading completed (errors: 0; warnings: ${comp.warnings}).`);
      FT.bus.emit('online');
      win.close();
      return false;
    };
  };
  step1();
};
})();
