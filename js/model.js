/* FakeTIA model: device catalog, project structure, app state, undo, persistence */
(function () {
'use strict';
const FT = window.FT;

/* ---------------- Catalog ---------------- */
FT.catalog = {
  plc: [
    { group: 'S7-1200', sub: 'CPU', items: [
      { model: 'CPU 1211C DC/DC/DC', order: '6ES7 211-1AE40-0XB0', fw: 'V4.4', di: 6, dq: 4, ai: 2, aq: 0, desc: 'Compact CPU, 6 digital inputs, 4 digital outputs, 2 analog inputs, 50 KB work memory.' },
      { model: 'CPU 1212C DC/DC/DC', order: '6ES7 212-1AE40-0XB0', fw: 'V4.4', di: 8, dq: 6, ai: 2, aq: 0, desc: 'Compact CPU, 8 DI / 6 DQ / 2 AI onboard, 75 KB work memory.' },
      { model: 'CPU 1214C DC/DC/DC', order: '6ES7 214-1AG40-0XB0', fw: 'V4.4', di: 14, dq: 10, ai: 2, aq: 0, desc: 'Compact CPU, 14 DI 24V DC, 10 DQ 24V DC, 2 AI 0-10V; 100 KB work memory; PROFINET interface.' },
      { model: 'CPU 1214C AC/DC/Rly', order: '6ES7 214-1BG40-0XB0', fw: 'V4.4', di: 14, dq: 10, ai: 2, aq: 0, desc: 'Compact CPU, 14 DI, 10 relay outputs, 2 AI; 100 KB work memory.' },
      { model: 'CPU 1215C DC/DC/DC', order: '6ES7 215-1AG40-0XB0', fw: 'V4.4', di: 14, dq: 10, ai: 2, aq: 2, desc: 'Compact CPU, 14 DI, 10 DQ, 2 AI, 2 AQ; 125 KB work memory; 2 PROFINET ports.' },
    ] },
    { group: 'S7-1500', sub: 'CPU', items: [
      { model: 'CPU 1511-1 PN', order: '6ES7 511-1AK02-0AB0', fw: 'V2.9', di: 0, dq: 0, ai: 0, aq: 0, desc: 'CPU with display; 150 KB program memory, 1 MB data memory. No onboard I/O.' },
      { model: 'CPU 1513-1 PN', order: '6ES7 513-1AL02-0AB0', fw: 'V2.9', di: 0, dq: 0, ai: 0, aq: 0, desc: 'CPU with display; 300 KB program memory, 1.5 MB data memory.' },
    ] },
  ],
  hmi: [
    { group: 'Basic Panels', sub: '4" Display', items: [{ model: 'KTP400 Basic', order: '6AV2 123-2DB03-0AX0', fw: '17.0', w: 480, h: 272, keys: 4, desc: '4.3" TFT touch display, 4 function keys, 480x272 pixels, PROFINET.' }] },
    { group: 'Basic Panels', sub: '7" Display', items: [{ model: 'KTP700 Basic', order: '6AV2 123-2GB03-0AX0', fw: '17.0', w: 800, h: 480, keys: 8, desc: '7" TFT touch display, 8 function keys, 800x480 pixels, PROFINET.' }] },
    { group: 'Basic Panels', sub: '9" Display', items: [{ model: 'KTP900 Basic', order: '6AV2 123-2JB03-0AX0', fw: '17.0', w: 800, h: 480, keys: 8, desc: '9" TFT touch display, 8 function keys, 800x480 pixels.' }] },
    { group: 'Basic Panels', sub: '12" Display', items: [{ model: 'KTP1200 Basic', order: '6AV2 123-2MB03-0AX0', fw: '17.0', w: 1280, h: 800, keys: 10, desc: '12" TFT touch display, 10 function keys, 1280x800 pixels.' }] },
    { group: 'Comfort Panels', sub: '7" Display', items: [{ model: 'TP700 Comfort', order: '6AV2 124-0GC01-0AX0', fw: '17.0', w: 800, h: 480, keys: 0, desc: '7" widescreen touch display, 800x480 pixels.' }] },
  ],
  find(kind, model) {
    for (const g of this[kind]) for (const it of g.items) if (it.model === model) return it;
    return null;
  }
};

/* ---------------- Model helpers ---------------- */
const M = FT.model = {};
M.uniqueName = function (names, base) {
  const set = new Set(names.map(n => n.toLowerCase()));
  if (!set.has(base.toLowerCase())) return base;
  const m = /^(.*?)(_?)(\d+)$/.exec(base);
  let stem = m ? m[1] + m[2] : base + '_', n = m ? +m[3] : 0;
  while (set.has((stem + (++n)).toLowerCase()));
  return stem + n;
};
M.newSeries = items => ({ t: 'S', id: FT.uid(), items: items || [] });
M.newNetwork = () => ({ id: FT.uid(), title: '', comment: '', rung: M.newSeries() });

M.newProject = function (o) {
  return {
    format: 'fakeTIA', version: 1, id: FT.uid(),
    name: o.name || 'Project1', path: o.path || '~/Documents/Automation',
    author: o.author || 'user', comment: o.comment || '',
    created: new Date().toISOString(), modified: new Date().toISOString(),
    devices: []
  };
};
M.devNames = p => p.devices.map(d => d.name);

M.newPlc = function (p, cat, name) {
  const dev = {
    id: FT.uid(), kind: 'plc', name: name || M.uniqueName(M.devNames(p), 'PLC_1'),
    model: cat.model, order: cat.order, fw: cat.fw,
    io: { di: cat.di, dq: cat.dq, ai: cat.ai, aq: cat.aq, diStart: 0, dqStart: 0, aiStart: 64, aqStart: 64 },
    ip: '192.168.0.' + (1 + p.devices.length), subnet: '255.255.255.0', networked: false,
    clockMem: { on: false, byte: 0 }, sysMem: { on: false, byte: 1 }, cycleMax: 150,
    tagTables: [{ id: FT.uid(), name: 'Default tag table', tags: [], consts: [] }],
    blocks: [], watchTables: [], comment: ''
  };
  const ob = M.newBlock(dev, { type: 'OB', name: 'Main', lang: 'LAD', obKind: 'ProgramCycle', number: 1 });
  ob.title = 'Main Program Sweep (Cycle)';
  p.devices.push(dev);
  return dev;
};
M.newHmi = function (p, cat, name) {
  const dev = {
    id: FT.uid(), kind: 'hmi', name: name || M.uniqueName(M.devNames(p), 'HMI_1'),
    model: cat.model, order: cat.order, fw: cat.fw, w: cat.w, h: cat.h, keys: cat.keys,
    ip: '192.168.0.' + (1 + p.devices.length), networked: false,
    connections: [],
    tagTables: [{ id: FT.uid(), name: 'Default tag table', tags: [] }],
    screens: [], alarms: [], startScreen: null, comment: ''
  };
  const s = { id: FT.uid(), name: 'Root screen', number: 1, bg: '#d6dde3', items: [] };
  dev.screens.push(s); dev.startScreen = s.id;
  p.devices.push(dev);
  return dev;
};
M.nextNumber = function (dev, type) {
  const used = new Set(dev.blocks.filter(b => b.type === type).map(b => b.number));
  let n = type === 'OB' ? 123 : 1;
  while (used.has(n)) n++;
  return n;
};
M.blockNames = dev => dev.blocks.map(b => b.name);
M.newBlock = function (dev, o) {
  const b = {
    id: FT.uid(), type: o.type, number: o.number || M.nextNumber(dev, o.type),
    name: o.name || M.uniqueName(M.blockNames(dev), 'Block_1'), lang: o.lang || 'LAD',
    title: '', comment: '', created: new Date().toISOString()
  };
  if (o.type === 'DB') {
    b.lang = 'DB'; b.vars = []; b.instanceOf = o.instanceOf || null; b.system = !!o.system;
  } else {
    b.iface = { Input: [], Output: [], InOut: [], Static: [], Temp: [], Constant: [] };
    if (o.type === 'OB') {
      b.obKind = o.obKind || 'ProgramCycle'; b.cycleTime = o.cycleTime || 100;
      if (b.obKind === 'ProgramCycle' || b.obKind === 'Startup')
        b.iface.Input = [
          { id: FT.uid(), name: 'Initial_Call', type: 'Bool', comment: 'Initial call of this OB', sys: true },
          { id: FT.uid(), name: 'Remanence', type: 'Bool', comment: '=True, if remanent data are available', sys: true }];
    }
    b.networks = [M.newNetwork()];
    b.scl = '';
  }
  dev.blocks.push(b);
  return b;
};
M.ifaceSections = b => b.type === 'OB' ? ['Input', 'Temp', 'Constant'] : b.type === 'FC' ? ['Input', 'Output', 'InOut', 'Temp', 'Constant'] : ['Input', 'Output', 'InOut', 'Static', 'Temp', 'Constant'];
M.dev = (p, id) => p && p.devices.find(d => d.id === id);
M.plcs = p => p ? p.devices.filter(d => d.kind === 'plc') : [];
M.hmis = p => p ? p.devices.filter(d => d.kind === 'hmi') : [];
M.block = (dev, id) => dev && dev.blocks && dev.blocks.find(b => b.id === id);
M.blockByName = (dev, name) => dev.blocks.find(b => b.name.toLowerCase() === String(name).toLowerCase());
M.allTags = dev => dev.tagTables.flatMap(t => t.tags.map(tag => Object.assign(tag, { _table: t })));
M.allConsts = dev => dev.tagTables.flatMap(t => (t.consts || []));
M.findTag = (dev, name) => { name = String(name).toLowerCase(); for (const t of dev.tagTables) for (const g of t.tags) if (g.name.toLowerCase() === name) return g; return null; };
M.findTagByAddr = (dev, addr) => { const a = FT.addr.norm(addr); for (const t of dev.tagTables) for (const g of t.tags) if (FT.addr.norm(g.addr) === a) return g; return null; };
M.blockLabel = b => b.type === 'DB' ? `${b.name} [DB${b.number}]` : `${b.name} [${b.type}${b.number}]`;
M.devLabel = d => `${d.name} [${d.model}]`;

// Instance variables (FB interface or system types) used to create instance DB contents
M.instanceVars = function (dev, db) {
  if (!db.instanceOf) return db.vars;
  const k = FT.types.sysKind(db.instanceOf);
  if (k) return Object.entries(FT.types.MEMBERS[k]).map(([n, t]) => ({ name: n, type: t, sect: 'Static' }));
  const fb = M.block(dev, db.instanceOf);
  if (!fb) return [];
  return ['Input', 'Output', 'InOut', 'Static'].flatMap(s => fb.iface[s].map(v => Object.assign({}, v, { sect: s })));
};

/* ---------------- App state ---------------- */
const APP = FT.app = {
  project: null, dirty: false, undoStack: [], redoStack: [], _snap: null, rev: 0, messages: [],
  setProject(p) {
    this.project = p; this.undoStack = []; this.redoStack = []; this._snap = p ? FT.json(p) : null; this.dirty = false; this.rev++;
    FT.bus.emit('project', p);
  },
  commit(label, source) {
    if (!this.project) return;
    const s = FT.json(this.project);
    if (s === this._snap) return;
    this.undoStack.push(this._snap); if (this.undoStack.length > 80) this.undoStack.shift();
    this.redoStack = []; this._snap = s; this.dirty = true; this.rev++;
    this.project.modified = new Date().toISOString();
    FT.bus.emit('changed', { label, source });
  },
  undo() {
    if (!this.undoStack.length) return;
    this.redoStack.push(this._snap);
    this._snap = this.undoStack.pop();
    this.project = JSON.parse(this._snap); this.dirty = true; this.rev++;
    FT.bus.emit('changed', { label: 'undo', source: null, reload: true });
    this.status('Undo.', 'info');
  },
  redo() {
    if (!this.redoStack.length) return;
    this.undoStack.push(this._snap);
    this._snap = this.redoStack.pop();
    this.project = JSON.parse(this._snap); this.dirty = true; this.rev++;
    FT.bus.emit('changed', { label: 'redo', source: null, reload: true });
    this.status('Redo.', 'info');
  },
  status(msg, type = 'ok') {
    this.messages.push({ msg, type, time: new Date() });
    if (this.messages.length > 300) this.messages.shift();
    FT.bus.emit('status', msg, type);
  },
  /* persistence (browser localStorage) */
  index() { try { return JSON.parse(localStorage.getItem('fakeTIA.index') || '[]'); } catch (e) { return []; } },
  save() {
    const p = this.project; if (!p) return;
    const idx = this.index().filter(e => e.id !== p.id);
    idx.unshift({ id: p.id, name: p.name, path: p.path, modified: new Date().toISOString() });
    try {
      localStorage.setItem('fakeTIA.proj.' + p.id, FT.json(p));
      localStorage.setItem('fakeTIA.index', JSON.stringify(idx));
      this.dirty = false;
      this.status(`Project ${p.name} saved.`);
      FT.bus.emit('saved');
    } catch (e) { FT.ui.alert('Saving failed: ' + e.message); }
  },
  load(id) {
    const s = localStorage.getItem('fakeTIA.proj.' + id);
    if (!s) return null;
    return JSON.parse(s);
  },
  remove(id) {
    localStorage.removeItem('fakeTIA.proj.' + id);
    localStorage.setItem('fakeTIA.index', JSON.stringify(this.index().filter(e => e.id !== id)));
  },
  exportFile() {
    const p = this.project; if (!p) return;
    const blob = new Blob([FT.json(p, 1)], { type: 'application/json' });
    const a = FT.h('a', { href: URL.createObjectURL(blob), download: p.name.replace(/[^\w.-]+/g, '_') + '.ftia' });
    document.body.append(a); a.click(); a.remove();
    this.status(`Project exported to ${a.download}.`);
  },
  importFile(cb) {
    const inp = FT.h('input', { type: 'file', accept: '.ftia,.json' });
    inp.onchange = () => {
      const f = inp.files[0]; if (!f) return;
      f.text().then(t => {
        try {
          const p = JSON.parse(t);
          if (p.format !== 'fakeTIA') throw new Error('Not a FakeTIA project file');
          cb(p);
        } catch (e) { FT.ui.alert('Could not open file: ' + e.message); }
      });
    };
    inp.click();
  }
};
window.addEventListener('beforeunload', e => { if (APP.project && APP.dirty) { e.preventDefault(); e.returnValue = ''; } });
})();
