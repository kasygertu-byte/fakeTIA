/* FakeTIA editors: PLC tags, LAD / SCL blocks, data blocks, watch tables, device & network views, diagnostics */
(function () {
'use strict';
const FT = window.FT, h = FT.h, M = FT.model, T = FT.types, APP = FT.app, L = FT.lad;
const ED = FT.ED = {};
FT.TC = FT.TC || {};
const SH = () => FT.shell;
const proj = () => APP.project;

/* ======================= shared helpers ======================= */
function toolBtn(icon, title, fn, on) { const b = h('div', { class: 'tb-btn' + (on ? ' on' : ''), title, html: FT.icon(icon) }); b.onclick = fn; return b; }
function onlineSim(dev) { const s = dev && FT.plc.sims[dev.id]; return s && FT.plc.isOnline(dev.id) ? s : null; }
FT.ED.onlineSim = onlineSim;
const ALLTYPES = () => T.ELEMENTARY.concat(T.SYSTEM);
function typeList(dev) { return () => ALLTYPES().concat(dev ? dev.blocks.filter(b => b.type === 'FB').map(b => b.name) : []).map(v => ({ v, t: '' })); }
// Operand suggestions for autocomplete
FT.ED.operandList = function (dev, blk) {
  return () => {
    const out = [];
    for (const t of M.allTags(dev)) out.push({ v: '"' + t.name + '"', t: `${t.type}  ${t.addr}` });
    for (const c of M.allConsts(dev)) out.push({ v: '"' + c.name + '"', t: `${c.type} constant` });
    if (blk && blk.iface) for (const s of ['Input', 'Output', 'InOut', 'Static', 'Temp', 'Constant']) for (const v of blk.iface[s]) out.push({ v: '#' + v.name, t: `${v.type}  (${s})` });
    for (const b of dev.blocks) if (b.type === 'DB') {
      if (b.instanceOf && T.sysKind(b.instanceOf)) { out.push({ v: '"' + b.name + '"', t: b.instanceOf }); for (const v of M.instanceVars(dev, b)) out.push({ v: `"${b.name}".${v.name}`, t: v.type }); }
      else for (const v of M.instanceVars(dev, b)) out.push({ v: `"${b.name}".${v.name}`, t: v.type });
    }
    return out;
  };
};
// Normalize what the user typed into an operand field. May create a tag for a bare address.
FT.ED.normOperand = function (dev, blk, text, pinType) {
  let s = String(text || '').trim();
  if (!s) return '';
  const a = FT.addr.parse(s);
  if (a) {
    const ex = M.findTagByAddr(dev, s);
    if (ex) return '"' + ex.name + '"';
    let type = FT.addr.defaultType(a.size);
    if (pinType && pinType !== 'num' && pinType !== 'any' && FT.addr.sizeFor(pinType) === a.size) type = pinType;
    else if (a.size === 'W' && (pinType === 'num' || pinType === 'any')) type = 'Int';
    else if (a.size === 'D' && (pinType === 'num' || pinType === 'any')) type = 'DInt';
    const name = M.uniqueName(M.allTags(dev).map(t => t.name), 'Tag_1');
    dev.tagTables[0].tags.push({ id: FT.uid(), name, type, addr: FT.addr.format(a), retain: false, hmiAccess: true, hmiWrite: true, hmiVisible: true, comment: '' });
    APP.status(`Tag "${name}" (${FT.addr.format(a)}) was created in the default tag table.`, 'info');
    return '"' + name + '"';
  }
  const lit = T.parseLiteral(s);
  if (lit) return lit.type === 'Time' ? T.fmtTime(lit.value) : s.toUpperCase() === 'TRUE' || s.toUpperCase() === 'FALSE' ? s.toUpperCase() : s;
  if (s[0] === '#') return s;
  const m = /^"?([^".]+)"?((?:\..+)?)$/.exec(s);
  if (m) {
    const tag = M.findTag(dev, m[1]);
    if (tag && !m[2]) return '"' + tag.name + '"';
    const db = M.blockByName(dev, m[1]);
    if (db) return '"' + db.name + '"' + m[2];
    const cst = M.allConsts(dev).find(c => c.name.toLowerCase() === m[1].toLowerCase());
    if (cst) return '"' + cst.name + '"';
    return '"' + m[1] + '"' + m[2];
  }
  return s;
};

/* ---------- Call options dialog (instances for timers, counters, FBs) ---------- */
FT.ED.callOptions = function (dev, blk, kind, fbBlock) {
  return new Promise(res => {
    const sysType = fbBlock ? null : kind;
    const base = fbBlock ? fbBlock.name + '_DB' : (T.sysKind(kind.inst) === 'counter' ? 'IEC_Counter_0_DB' : T.sysKind(kind.inst) === 'trig' ? (kind.k === 'R_TRIG' ? 'R_TRIG_DB' : 'F_TRIG_DB') : 'IEC_Timer_0_DB');
    const single = h('input', { type: 'text', value: M.uniqueName(M.blockNames(dev), base) });
    const multi = h('input', { type: 'text', value: (fbBlock ? fbBlock.name : base.replace(/_DB$/, '')) + '_Instance' });
    const rs = h('input', { type: 'radio', name: 'co', checked: true }), rm = h('input', { type: 'radio', name: 'co', disabled: !blk || blk.type !== 'FB' });
    const num = h('input', { type: 'number', value: M.nextNumber(dev, 'DB'), style: { width: '80px' } });
    const content = h('div', { class: 'dlg-pad' },
      h('div', { style: { display: 'flex', gap: '16px' } },
        h('div', { style: { width: '150px', display: 'flex', flexDirection: 'column', gap: '10px' } },
          h('label', { class: 'cat', style: { height: '70px', border: '1px solid #b4c0cb', padding: '6px', display: 'flex', gap: '6px', alignItems: 'center' } }, rs, FT.iconEl('db', 24), 'Single instance'),
          h('label', { class: 'cat', style: { height: '70px', border: '1px solid #b4c0cb', padding: '6px', display: 'flex', gap: '6px', alignItems: 'center', opacity: rm.disabled ? .5 : 1 } }, rm, FT.iconEl('fb', 24), 'Multi instance')),
        h('div', { style: { flex: 1 } },
          h('div', { class: 'frm' }, h('label', null, 'Name (single instance):'), single, h('label', null, 'Number:'), num, h('label', null, 'Name (multi instance):'), multi),
          h('div', { class: 'hint', style: { lineHeight: 1.5 } }, 'Single instance: the called function block saves its data in its own instance data block.', h('br'), 'Multi instance: the data is saved in the instance of the calling function block (Static section). Only available inside an FB.'))));
    FT.ui.window({ title: 'Call options', modal: true, width: 640, content, buttons: [
      { label: 'OK', primary: true, action: () => {
        if (rm.checked) {
          const nm = multi.value.trim();
          if (!/^[A-Za-z_]\w*$/.test(nm)) { FT.ui.alert('Invalid name.'); return false; }
          if (blk.iface.Static.some(v => v.name.toLowerCase() === nm.toLowerCase())) { FT.ui.alert('This name already exists in the interface.'); return false; }
          blk.iface.Static.push({ id: FT.uid(), name: nm, type: fbBlock ? fbBlock.name : ({ TON: 'TON_TIME', TOF: 'TOF_TIME', TP: 'TP_TIME', TONR: 'TONR_TIME', CTU: 'CTU_INT', CTD: 'CTD_INT', CTUD: 'CTUD_INT', R_TRIG: 'R_TRIG', F_TRIG: 'F_TRIG' }[kind.k] || 'IEC_TIMER'), def: '', comment: '' });
          res('#' + nm);
        } else {
          const nm = single.value.trim();
          if (!nm) return false;
          if (M.blockByName(dev, nm)) { const ex = M.blockByName(dev, nm); if (ex.type === 'DB' && (ex.instanceOf === (fbBlock ? fbBlock.id : sysType.inst))) { res('"' + nm + '"'); return; } FT.ui.alert('A block with this name already exists.'); return false; }
          const n = +num.value;
          if (dev.blocks.some(b => b.type === 'DB' && b.number === n)) { FT.ui.alert(`DB${n} already exists.`); return false; }
          M.newBlock(dev, { type: 'DB', name: nm, number: n, instanceOf: fbBlock ? fbBlock.id : sysType.inst, system: !fbBlock });
          res('"' + nm + '"');
        }
      } }, { label: 'Cancel', action: () => res(null) }], onCancel: () => res(null) });
  });
};

/* ======================= Block interface editor ======================= */
function ifaceEditor(ed, dev, blk, onChange) {
  const wrap = h('div', { class: 'iface' });
  const open = ed.state.ifaceOpen;
  const head = h('div', { class: 'net-head', style: { background: '#e8edf2', borderBottom: '1px solid #d0d8e0' } }, h('span', { class: 'tg' }, open ? '◢' : '▷'), h('b', null, 'Block interface'));
  head.onclick = () => { ed.state.ifaceOpen = !ed.state.ifaceOpen; onChange(true); };
  wrap.append(head);
  if (!open) return wrap;
  const t = h('table', { class: 'grid', style: { tableLayout: 'fixed' } }, h('colgroup', null, h('col', { style: { width: '28px' } }), h('col', { style: { width: '220px' } }), h('col', { style: { width: '140px' } }), h('col', { style: { width: '110px' } }), h('col')),
    h('tr', null, h('th'), h('th', null, 'Name'), h('th', null, 'Data type'), h('th', null, 'Default value'), h('th', null, 'Comment')));
  const sim = onlineSim(dev);
  for (const sec of M.ifaceSections(blk)) {
    t.append(h('tr', { class: 'sect' }, h('td', { class: 'num' }, '◢'), h('td', { colspan: 4 }, sec)));
    const list = blk.iface[sec];
    list.forEach((v, i) => {
      const ro = v.sys;
      const nm = h('input', { type: 'text', value: v.name, disabled: ro });
      const ty = h('input', { type: 'text', value: v.type, disabled: ro });
      const dv = h('input', { type: 'text', value: v.def || '', disabled: ro || !T.isElementary(v.type) });
      const cm = h('input', { type: 'text', value: v.comment || '' });
      FT.ui.autocomplete(ty, typeList(dev));
      nm.onchange = () => { const n = nm.value.trim(); if (!/^[A-Za-z_]\w*$/.test(n)) { FT.ui.alert('Invalid name.'); nm.value = v.name; return; } if (Object.values(blk.iface).flat().some(x => x !== v && x.name.toLowerCase() === n.toLowerCase())) { FT.ui.alert('Name already exists.'); nm.value = v.name; return; } v.name = n; APP.commit('Interface', ed); onChange(); };
      ty.onchange = () => { const n = ty.value.trim(); const ok = ALLTYPES().find(x => x.toLowerCase() === n.toLowerCase()) || (dev.blocks.find(b => b.type === 'FB' && b.name.toLowerCase() === n.toLowerCase()) || {}).name; if (!ok) { FT.ui.alert(`Unknown data type "${n}".`); ty.value = v.type; return; } v.type = ok; APP.commit('Interface', ed); onChange(); };
      dv.onchange = () => { v.def = dv.value.trim(); APP.commit('Interface', ed); };
      cm.onchange = () => { v.comment = cm.value; APP.commit('Interface', ed); };
      const tr = h('tr', null, h('td', { class: 'num' }, ro ? '' : h('span', { style: { cursor: 'pointer', color: '#c00' }, title: 'Delete', onclick: () => { list.splice(i, 1); APP.commit('Interface', ed); onChange(); } }, '✕')), h('td', null, nm), h('td', null, ty), h('td', null, dv), h('td', null, cm));
      t.append(tr);
    });
    const add = h('input', { type: 'text', value: '', placeholder: '<Add new>' });
    add.onchange = () => {
      const n = add.value.trim(); if (!n) return;
      if (!/^[A-Za-z_]\w*$/.test(n)) { FT.ui.alert('Invalid name.'); return; }
      if (Object.values(blk.iface).flat().some(x => x.name.toLowerCase() === n.toLowerCase())) { FT.ui.alert('Name already exists.'); return; }
      list.push({ id: FT.uid(), name: n, type: 'Bool', def: '', comment: '' });
      APP.commit('Interface', ed); onChange();
    };
    t.append(h('tr', { class: 'addnew' }, h('td'), h('td', null, add), h('td'), h('td'), h('td')));
  }
  wrap.append(h('div', { style: { maxHeight: '260px', overflow: 'auto', borderBottom: '2px solid #c5ced7' } }, t));
  return wrap;
}

/* ======================= LAD editor ======================= */
const LADE = ED.lad = {
  obj: ed => M.block(ed.dev(), ed.objId),
  exists: ed => !!(ed.dev() && M.block(ed.dev(), ed.objId)),
  title: ed => { const b = ed.obj(); return b ? M.blockLabel(b) : '?'; },
  icon: ed => { const b = ed.obj(); return b ? b.type.toLowerCase() : 'ob'; },
  crumbs: ed => ['Program blocks', LADE.title(ed)],
  taskcards: () => ['instructions', 'testing', 'tasks', 'libraries'],
  mount(ed) {
    ed.state = { sel: {}, mon: false, ifaceOpen: false, collapsed: new Set() };
    const tools = h('div', { class: 'ed-tools' });
    ed.tools = tools;
    ed.banner = h('div', { class: 'ed-banner hidden' });
    ed.body = h('div', { class: 'ed-body' });
    ed.el.append(tools, ed.banner, ed.body);
    LADE.renderTools(ed);
    LADE.render(ed);
    ed.body.addEventListener('mousedown', e => LADE.onMouse(ed, e));
    ed.body.addEventListener('dblclick', e => { const op = e.target.closest('[data-op]'); if (op) return; const eid = e.target.closest('[data-eid]'); if (eid) { const t = eid.parentNode.querySelector(`[data-op^="${eid.dataset.eid}:"]`); if (t) LADE.editOperand(ed, t); } });
    ed.body.addEventListener('contextmenu', e => LADE.onCtx(ed, e));
    ed._treedrop = (data, tgt, x, y) => { if (SH().active === ed && tgt && ed.body.contains(tgt)) LADE.onTreeDrop(ed, data, tgt); };
    FT.bus.on('treedrop', ed._treedrop);
  },
  destroy(ed) { FT.bus.off('treedrop', ed._treedrop); },
  refresh(ed) { LADE.renderTools(ed); LADE.render(ed); },
  online(ed) { LADE.renderTools(ed); LADE.render(ed); },
  renderTools(ed) {
    const t = ed.tools; t.innerHTML = '';
    t.append(toolBtn('lad-net', 'Insert network (Ctrl+R)', () => LADE.cmd(ed, 'insertNetwork')), toolBtn('net-del', 'Delete network', () => LADE.cmd(ed, 'deleteNetwork')),
      h('div', { class: 'tb-sep' }),
      toolBtn('compile', 'Compile (Ctrl+B)', () => FT.cmd.compile(ed.dev())),
      toolBtn('glasses', 'Monitoring on/off', () => LADE.toggleMon(ed), ed.state.mon));
    const fav = h('div', { class: 'lad-fav' });
    [['NO', 'lad-no', 'Normally open contact (Shift+F2)'], ['NC', 'lad-nc', 'Normally closed contact (Shift+F3)'], ['COIL', 'lad-coil', 'Assignment (Shift+F7)'], ['EMPTY', 'lad-box', 'Empty box (Shift+F5)']].forEach(([k, ic, tip]) => {
      const b = toolBtn(ic, tip, null);
      b.onmousedown = e => FT.ui.drag(e, { label: L.SPECS[k].name, icon: ic, onClick: () => LADE.insert(ed, k), onOver: (tg) => LADE.dragOver(ed, tg), onDrop: (tg) => LADE.drop(ed, { kind: 'instr', k }, tg) });
      fav.append(b);
    });
    fav.append(toolBtn('lad-open', 'Open branch (Shift+F8)', () => LADE.openBranch(ed)), toolBtn('lad-close', 'Close branch / extend branch to the right (Shift+F9)', () => LADE.closeBranch(ed)));
    t.append(fav);
  },
  blk: ed => ed.obj(),
  monData(ed) {
    if (!ed.state.mon) return null;
    const sim = onlineSim(ed.dev()); if (!sim) return null;
    const b = ed.obj();
    if (FT.plc.blockState(ed.dev(), b) !== 'same') return null;
    if (sim.state !== 'RUN' || (sim.mon['b' + b.id] || 0) < sim.scan - 50) return {};
    return sim.mon;
  },
  render(ed) {
    const dev = ed.dev(), b = ed.obj(); if (!b) return;
    const st = ed.body.scrollTop;
    ed.body.innerHTML = '';
    LADE.updBanner(ed);
    ed.body.append(ifaceEditor(ed, dev, b, full => LADE.render(ed)));
    const ttl = h('input', { type: 'text', value: b.title || '', placeholder: 'Block title' });
    ttl.onchange = () => { b.title = ttl.value; APP.commit('Title', ed); };
    const cmt = h('input', { type: 'text', value: b.comment || '', placeholder: 'Comment', class: 'cmt' });
    cmt.onchange = () => { b.comment = cmt.value; APP.commit('Comment', ed); };
    ed.body.append(h('div', { class: 'blk-head' }, h('div', { class: 'ttl' }, h('b', null, 'Block title:'), ttl), h('div', { class: 'ttl', style: { marginLeft: '64px' } }, cmt)));
    ed.nets = {};
    b.networks.forEach((net, i) => {
      const coll = ed.state.collapsed.has(net.id);
      const netEl = h('div', { class: 'net' + (ed.state.sel.kind === 'net' && ed.state.sel.nid === net.id ? ' sel' : ''), 'data-nid': net.id });
      const tg = h('span', { class: 'tg' }, coll ? '▷' : '◢');
      tg.onclick = () => { if (coll) ed.state.collapsed.delete(net.id); else ed.state.collapsed.add(net.id); LADE.render(ed); };
      const ti = h('input', { type: 'text', value: net.title || '', placeholder: '.....' });
      ti.onchange = () => { net.title = ti.value; APP.commit('Network title', ed); };
      const head = h('div', { class: 'net-head' }, tg, h('b', null, `Network ${i + 1}:`), ti);
      head.onmousedown = e => { if (e.target === ti || e.target === tg) return; ed.state.sel = { kind: 'net', nid: net.id }; LADE.render(ed); SH().select(LADE.netSel(ed, net, i)); };
      netEl.append(head);
      if (!coll) {
        const ci = h('input', { type: 'text', value: net.comment || '', placeholder: 'Comment' });
        ci.onchange = () => { net.comment = ci.value; APP.commit('Network comment', ed); };
        netEl.append(h('div', { class: 'net-cmt' }, ci));
        const rung = h('div', { class: 'rung', 'data-nid': net.id });
        netEl.append(rung);
        ed.nets[net.id] = rung;
      }
      ed.body.append(netEl);
    });
    ed.body.append(h('div', { style: { height: '60px' } }));
    LADE.renderRungs(ed);
    ed.body.scrollTop = st;
  },
  renderRungs(ed) {
    const dev = ed.dev(), b = ed.obj(); if (!b) return;
    const mon = LADE.monData(ed);
    const resolve = FT.debounce ? (txt => FT.plc.resolve(dev, b, txt)) : null;
    const cache = {};
    const minW = ed.body.clientWidth - 20;
    for (const net of b.networks) {
      const rung = ed.nets[net.id]; if (!rung) continue;
      const r = L.render(net, { dev, blk: b, mon, sel: ed.state.sel.nid === net.id || ed.state.sel.kind === 'elem' ? ed.state.sel : (ed.state.sel.kind === 'slot' || ed.state.sel.kind === 'par' ? ed.state.sel : {}), resolve: txt => cache[txt] || (cache[txt] = resolve(txt)), minW });
      const edit = rung.querySelector('.opedit');
      rung.innerHTML = r.svg;
      if (edit) rung.append(edit);
    }
  },
  updBanner(ed) {
    const dev = ed.dev(), b = ed.obj(), sim = onlineSim(dev);
    const bn = ed.banner;
    bn.classList.add('hidden'); bn.classList.remove('err');
    if (!ed.state.mon) return;
    if (!sim) { bn.textContent = 'Monitoring requires an online connection. Click "Go online" in the toolbar.'; bn.classList.remove('hidden'); return; }
    const s = FT.plc.blockState(dev, b);
    if (s !== 'same') { bn.textContent = 'The online and offline versions of the block are different. Compile and download the program (Download to device) to monitor this block.'; bn.classList.add('err'); bn.classList.remove('hidden'); return; }
    if (sim.state !== 'RUN') { bn.textContent = 'The CPU is in STOP mode.'; bn.classList.remove('hidden'); }
  },
  toggleMon(ed) {
    const dev = ed.dev();
    if (!ed.state.mon && !onlineSim(dev)) { FT.plc.goOnline(dev).then(() => { if (onlineSim(dev)) { ed.state.mon = true; LADE.renderTools(ed); LADE.render(ed); } }); return; }
    ed.state.mon = !ed.state.mon; LADE.renderTools(ed); LADE.render(ed);
  },
  tick(ed) { if (ed.state.mon) { LADE.updBanner(ed); LADE.renderRungs(ed); } },
  focusNet(ed, nid) { ed.state.sel = { kind: 'net', nid }; LADE.render(ed); const el = ed.body.querySelector(`.net[data-nid="${nid}"]`); if (el) el.scrollIntoView({ block: 'center' }); },
  netSel(ed, net, i) {
    return { title: `Network ${i + 1}`, groups: [{ name: 'General', render: el => el.append(FT.ui.form([
      { label: 'Title', get: () => net.title, set: v => { net.title = v; APP.commit('Network', ed); LADE.render(ed); } },
      { label: 'Comment', type: 'textarea', get: () => net.comment, set: v => { net.comment = v; APP.commit('Network', ed); LADE.render(ed); } },
      { label: 'Language', type: 'ro', value: 'LAD' }])) }] };
  },
  elemSel(ed, e) {
    const sp = L.SPECS[e.k];
    const fields = [{ label: 'Instruction', type: 'ro', value: e.k === 'CALL' ? 'Block call' : (sp.name + (sp.desc ? ' - ' + sp.desc : '')) }];
    if (sp.dt || sp.cls === 'cmp' || e.k === 'CONV') fields.push({ label: 'Data type', type: 'select', options: ['Auto', 'Int', 'DInt', 'Real', 'SInt', 'UInt', 'USInt', 'UDInt', 'Byte', 'Word', 'DWord', 'Time', 'LReal'], get: () => e.dt || 'Auto', set: v => { e.dt = v === 'Auto' ? null : v; APP.commit('Data type', ed); LADE.render(ed); } });
    if (e.k === 'CONV') fields.push({ label: 'Target data type', type: 'select', options: ['Int', 'DInt', 'Real', 'SInt', 'UInt', 'USInt', 'UDInt', 'Byte', 'Word', 'DWord', 'LReal'], get: () => e.dt2 || 'Real', set: v => { e.dt2 = v; APP.commit('Data type', ed); LADE.render(ed); } });
    for (const k in e.ops) fields.push({ label: 'Operand ' + (k === 'op' ? '' : k), get: () => e.ops[k], set: v => { e.ops[k] = FT.ED.normOperand(ed.dev(), ed.obj(), v); APP.commit('Operand', ed); LADE.render(ed); }, list: FT.ED.operandList(ed.dev(), ed.obj()) });
    return { title: e.k === 'CALL' ? 'Block call' : sp.name, groups: [{ name: 'General', render: el => el.append(FT.ui.form(fields)) }] };
  },
  /* --- mouse handling --- */
  onMouse(ed, e) {
    if (e.button !== 0) return;
    const t = e.target;
    const rungEl = t.closest('.rung'); if (!rungEl) return;
    const nid = rungEl.dataset.nid;
    const b = ed.obj(), net = b.networks.find(n => n.id === nid);
    if (t.closest('.opedit')) return;
    if (ed._opFinish) ed._opFinish(true, 0, true);
    const opEl = t.closest('[data-op]');
    if (opEl) { e.preventDefault(); const [eid] = opEl.dataset.op.split(':'); LADE.selectElem(ed, nid, eid, false); setTimeout(() => LADE.editOperand(ed, ed.nets[nid].querySelector(`[data-op="${opEl.dataset.op}"]`)), 0); return; }
    const dtEl = t.closest('[data-dt]');
    if (dtEl) { e.preventDefault(); const f = L.find(net.rung, dtEl.dataset.dt); if (f) LADE.dtMenu(ed, f.node, e); return; }
    const bn = t.closest('[data-boxname]');
    if (bn) { e.preventDefault(); const f = L.find(net.rung, bn.dataset.boxname); if (f) LADE.boxMenu(ed, net, f.node, e); return; }
    const hit = t.closest('[data-eid]');
    if (hit) {
      e.preventDefault();
      LADE.selectElem(ed, nid, hit.dataset.eid, e.shiftKey);
      const f = L.find(net.rung, hit.dataset.eid);
      FT.ui.drag(e, { label: L.SPECS[f.node.k].name, icon: 'instr', onOver: tg => LADE.dragOver(ed, tg), onDrop: tg => LADE.drop(ed, { kind: 'move', nid, id: f.node.id }, tg) });
      return;
    }
    const slot = t.closest('[data-slot]');
    if (slot) { const [sid, idx] = slot.dataset.slot.split(':'); ed.state.sel = { kind: 'slot', nid, sid, idx: +idx }; LADE.renderRungs(ed); SH().select(LADE.netSel(ed, net, b.networks.indexOf(net))); return; }
    const ph = t.closest('[data-pid]');
    if (ph) { ed.state.sel = { kind: 'par', nid, pid: ph.dataset.pid }; LADE.renderRungs(ed); return; }
    ed.state.sel = { kind: 'net', nid }; LADE.render(ed);
  },
  selectElem(ed, nid, eid, add) {
    const b = ed.obj(), net = b.networks.find(n => n.id === nid);
    const f = L.find(net.rung, eid); if (!f) return;
    const s = ed.state.sel;
    if (add && s.kind === 'elem' && s.nid === nid && s.sid === f.series.id) {
      const i0 = Math.min(s.i, f.index), i1 = Math.max(s.j, f.index);
      ed.state.sel = { kind: 'elem', nid, sid: f.series.id, i: i0, j: i1, ids: f.series.items.slice(i0, i1 + 1).map(x => x.id) };
    } else ed.state.sel = { kind: 'elem', nid, sid: f.series.id, i: f.index, j: f.index, ids: [eid] };
    LADE.renderRungs(ed);
    if (f.node.t === 'E') SH().select(LADE.elemSel(ed, f.node));
  },
  dtMenu(ed, e, ev) {
    const list = e.k === 'CONV' ? ['Int', 'DInt', 'Real', 'UInt', 'USInt', 'SInt', 'UDInt', 'Byte', 'Word', 'DWord'] : ['Auto', 'Int', 'DInt', 'Real', 'SInt', 'UInt', 'USInt', 'UDInt', 'Byte', 'Word', 'DWord', 'Time'];
    FT.ui.menu(ev.clientX, ev.clientY, list.map(t => ({ label: t, action: () => { e.dt = t === 'Auto' ? null : t; APP.commit('Data type', ed); LADE.render(ed); } })));
  },
  boxMenu(ed, net, e, ev) {
    const items = L.CATEGORIES.flatMap(c => c.items).filter(k => L.SPECS[k].cls === 'box' || L.SPECS[k].cls === 'cmp').filter(k => k !== 'EMPTY');
    const inp = h('input', { type: 'text', class: 'opedit', placeholder: 'Instruction name...', style: { position: 'fixed', left: ev.clientX + 'px', top: ev.clientY + 'px', width: '160px' } });
    document.body.append(inp);
    const done = k => {
      inp.remove();
      if (!k) return;
      const nk = items.find(x => x.toLowerCase() === k.toLowerCase() || L.SPECS[x].name.toLowerCase() === k.toLowerCase());
      if (!nk) return;
      const f = L.find(net.rung, e.id);
      const ne = L.newElem(nk); ne.id = e.id;
      const fin = () => { f.series.items[f.index] = ne; APP.commit('Replace box', ed); LADE.render(ed); LADE.focusFirstOperand(ed, net.id, ne); };
      if (L.SPECS[nk].inst) FT.ED.callOptions(ed.dev(), ed.obj(), { inst: L.SPECS[nk].inst, k: nk }).then(op => { if (op) { ne.ops.inst = op; fin(); } });
      else fin();
    };
    FT.ui.autocomplete(inp, () => items.map(k => ({ v: L.SPECS[k].cls === 'cmp' ? L.SPECS[k].name : k, t: L.SPECS[k].desc || '' })), it => done(it.v));
    inp.onkeydown = ke => { if (ke.key === 'Enter') done(inp.value.trim()); if (ke.key === 'Escape') done(null); };
    inp.onblur = () => setTimeout(() => inp.isConnected && inp.remove(), 200);
    setTimeout(() => inp.focus(), 0);
  },
  onCtx(ed, e) {
    e.preventDefault();
    const t = e.target, rungEl = t.closest('.rung');
    const b = ed.obj();
    const opEl = t.closest('[data-op]'), hit = t.closest('[data-eid]'), ph = t.closest('[data-pid]');
    const sim = onlineSim(ed.dev());
    const items = [];
    if (rungEl && (hit || opEl)) {
      const eid = (opEl ? opEl.dataset.op.split(':')[0] : hit.dataset.eid);
      if (!(ed.state.sel.ids || []).includes(eid)) LADE.selectElem(ed, rungEl.dataset.nid, eid, false);
      const net = b.networks.find(n => n.id === rungEl.dataset.nid);
      const el = L.find(net.rung, eid).node;
      if (opEl) {
        const key = opEl.dataset.op.split(':')[1];
        const txt = el.ops[key];
        const r = txt ? FT.plc.resolve(ed.dev(), b, txt) : null;
        if (r && r.err && /not defined/.test(r.err) && txt[0] === '"') items.push({ label: 'Define tag...', icon: 'tags', action: () => LADE.defineTag(ed, txt.replace(/"/g, ''), el, key) });
        if (sim && ed.state.mon && r && !r.err && r.ref.k !== 'c') {
          const s2 = FT.plc.resolve(sim.prog, b, txt);
          if (!s2.err) {
            if (r.type === 'Bool') items.push({ label: 'Modify ▸ Modify to 1', icon: 'modify', sc: 'Ctrl+F2', action: () => sim.extWrite(s2.ref, true) }, { label: 'Modify ▸ Modify to 0', icon: 'modify', sc: 'Ctrl+F3', action: () => sim.extWrite(s2.ref, false) });
            else items.push({ label: 'Modify ▸ Modify operand...', icon: 'modify', action: async () => { const v = await FT.ui.prompt(`New value for ${txt} (${r.type}):`, '', 'Modify'); if (v == null) return; try { sim.extWrite(s2.ref, T.parseValue(r.type, v)); } catch (err) { FT.ui.alert(err.message); } } });
          }
        }
        if (items.length) items.push('-');
      }
      items.push({ label: 'Copy', icon: 'copy', sc: 'Ctrl+C', action: () => LADE.cmd(ed, 'copy') }, { label: 'Paste', icon: 'paste', sc: 'Ctrl+V', action: () => LADE.cmd(ed, 'paste') }, { label: 'Delete', icon: 'del', sc: 'Del', action: () => LADE.cmd(ed, 'delete') }, '-',
        { label: 'Open branch', icon: 'lad-open', action: () => LADE.openBranch(ed) });
      if (el.k === 'CALL') items.push({ label: 'Open called block', action: () => { const cb = M.block(ed.dev(), el.block); if (cb) SH().openBlock(ed.dev(), cb); } });
    } else if (ph) {
      ed.state.sel = { kind: 'par', nid: rungEl.dataset.nid, pid: ph.dataset.pid }; LADE.renderRungs(ed);
      items.push({ label: 'Add branch', icon: 'lad-open', action: () => LADE.openBranch(ed) }, { label: 'Extend branch to the right', icon: 'lad-close', action: () => LADE.closeBranch(ed) },
        { label: 'Shrink branch from the right', action: () => LADE.shrinkBranch(ed) }, { label: 'Delete branch (keep upper path)', icon: 'del', action: () => LADE.cmd(ed, 'delete') });
    } else {
      const netEl = t.closest('.net');
      if (netEl) { ed.state.sel = { kind: 'net', nid: netEl.dataset.nid }; LADE.render(ed); }
      items.push({ label: 'Insert network', icon: 'lad-net', sc: 'Ctrl+R', action: () => LADE.cmd(ed, 'insertNetwork') }, { label: 'Delete network', icon: 'net-del', action: () => LADE.cmd(ed, 'deleteNetwork') },
        { label: 'Copy network', icon: 'copy', action: () => LADE.cmd(ed, 'copy') }, { label: 'Paste', icon: 'paste', action: () => LADE.cmd(ed, 'paste') });
    }
    FT.ui.menu(e.clientX, e.clientY, items);
  },
  defineTag(ed, name, el, key) {
    const dev = ed.dev();
    const sp = L.SPECS[el.k];
    let type = 'Bool';
    if (sp.cls === 'box' || sp.cls === 'cmp') { const pins = sp.cls === 'cmp' ? [] : L.pins(el, dev).inputs.concat(L.pins(el, dev).outputs); const p = pins.find(x => x.n === key); type = p && T.isElementary(p.type) ? p.type : (el.dt || 'Int'); }
    const tName = h('input', { type: 'text', value: name });
    const tType = h('input', { type: 'text', value: type });
    FT.ui.autocomplete(tType, () => T.ELEMENTARY.map(v => ({ v })));
    const used = M.allTags(dev).map(t => FT.addr.parse(t.addr)).filter(Boolean);
    const suggest = ty => { const sz = FT.addr.sizeFor(ty) || 'X'; for (let by = 10; by < 1000; by++) for (let bit = 0; bit < (sz === 'X' ? 8 : 1); bit++) { const a = { area: 'M', size: sz, byte: by, bit }; if (!used.some(u => FT.addr.overlaps(u, a))) return FT.addr.format(a); } return '%M100.0'; };
    const tAddr = h('input', { type: 'text', value: suggest(type) });
    tType.onchange = () => { tAddr.value = suggest(tType.value); };
    const tbl = h('select', null, dev.tagTables.map(t => h('option', { value: t.id }, t.name)));
    FT.ui.window({ title: 'Define tag', modal: true, width: 460, content: h('div', { class: 'dlg-pad' }, h('div', { class: 'frm' }, h('label', null, 'Name'), tName, h('label', null, 'Section'), h('select', null, h('option', null, 'Global Memory')), h('label', null, 'Address'), tAddr, h('label', null, 'Data type'), tType, h('label', null, 'PLC tag table'), tbl)),
      buttons: [{ label: 'Define', primary: true, action: () => {
        const ty = T.ELEMENTARY.find(x => x.toLowerCase() === tType.value.trim().toLowerCase());
        if (!ty) { FT.ui.alert('Unknown data type.'); return false; }
        const a = FT.addr.parse(tAddr.value);
        if (!a || FT.addr.sizeFor(ty) !== a.size) { FT.ui.alert('The address does not match the data type.'); return false; }
        if (M.findTag(dev, tName.value.trim())) { FT.ui.alert('Tag already exists.'); return false; }
        dev.tagTables.find(t => t.id === tbl.value).tags.push({ id: FT.uid(), name: tName.value.trim(), type: ty, addr: FT.addr.format(a), retain: false, hmiAccess: true, hmiWrite: true, hmiVisible: true, comment: '' });
        el.ops[key] = '"' + tName.value.trim() + '"';
        APP.commit('Define tag', ed); LADE.render(ed);
      } }, { label: 'Cancel' }] });
  },
  /* --- operand editing --- */
  editOperand(ed, textEl) {
    if (!textEl) return;
    const [eid, key] = textEl.dataset.op.split(':');
    const rung = textEl.closest('.rung');
    const b = ed.obj(), net = b.networks.find(n => n.id === rung.dataset.nid);
    const f = L.find(net.rung, eid); if (!f) return;
    const e = f.node;
    if (ed._opFinish) ed._opFinish(true, 0, true);
    rung.querySelectorAll('.opedit').forEach(x => x.remove());
    const rr = textEl.getBoundingClientRect(), rc = rung.getBoundingClientRect();
    const w = Math.max(130, rr.width + 30);
    const anchor = textEl.getAttribute('text-anchor');
    let left = anchor === 'end' ? rr.right - rc.left + rung.scrollLeft - w : anchor === 'middle' ? rr.left - rc.left + rung.scrollLeft + rr.width / 2 - w / 2 : rr.left - rc.left + rung.scrollLeft;
    const inp = h('input', { type: 'text', class: 'opedit', value: e.ops[key] || '', style: { left: Math.max(0, left) + 'px', top: (rr.top - rc.top - 4) + 'px', width: w + 'px' } });
    rung.append(inp);
    let pinType = 'Bool';
    const sp = L.SPECS[e.k];
    if (sp.cls === 'box') { const p = L.pins(e, ed.dev()); const pp = p.inputs.concat(p.outputs).find(x => x.n === key); pinType = pp ? pp.type : (key === 'inst' ? null : 'Bool'); }
    if (sp.cls === 'cmp') pinType = 'num';
    let closed = false;
    const ac = FT.ui.autocomplete(inp, FT.ED.operandList(ed.dev(), b), it => { inp.value = it.v; finish(true); });
    const finish = (ok, next, noRender) => {
      if (closed) return; closed = true;
      if (ed._opFinish === finish) ed._opFinish = null;
      ac.close();
      if (ok) {
        const v = FT.ED.normOperand(ed.dev(), b, inp.value, pinType);
        if (v) e.ops[key] = v; else delete e.ops[key];
        APP.commit('Operand', ed);
      }
      inp.remove();
      if (noRender) return;
      LADE.render(ed);
      if (next) {
        const all = [...ed.nets[net.id].querySelectorAll('[data-op]')];
        const idx = all.findIndex(x => x.dataset.op === eid + ':' + key);
        const nx = all[idx + (next > 0 ? 1 : -1)];
        if (nx) LADE.editOperand(ed, nx);
      }
    };
    inp.onkeydown = ev => {
      ev.stopPropagation();
      if (ev.key === 'Enter') { ev.preventDefault(); finish(true); }
      else if (ev.key === 'Escape') finish(false);
      else if (ev.key === 'Tab') { ev.preventDefault(); finish(true, ev.shiftKey ? -1 : 1); }
    };
    inp.onblur = () => setTimeout(() => finish(true), 150);
    ed._opFinish = finish;
    setTimeout(() => { inp.focus(); inp.select(); }, 0);
  },
  focusFirstOperand(ed, nid, e) {
    setTimeout(() => {
      const rung = ed.nets[nid]; if (!rung) return;
      const els = [...rung.querySelectorAll(`[data-op^="${e.id}:"]`)];
      const t = els.find(x => x.classList.contains('ph')) || els[0];
      if (t) LADE.editOperand(ed, t);
    }, 30);
  },
  /* --- structural editing --- */
  targetPoint(ed) {
    const b = ed.obj(); const s = ed.state.sel;
    const netOf = nid => b.networks.find(n => n.id === nid);
    if (s.kind === 'slot') return { net: netOf(s.nid), sid: s.sid, idx: s.idx };
    if (s.kind === 'elem') { const net = netOf(s.nid); const f = L.find(net.rung, s.ids[s.ids.length - 1]); if (f) return { net, sid: f.series.id, idx: f.index + 1 }; }
    if (s.kind === 'par') { const net = netOf(s.nid); const f = L.find(net.rung, s.pid); if (f) return { net, sid: f.series.id, idx: f.index + 1 }; }
    const net = (s.nid && netOf(s.nid)) || b.networks[b.networks.length - 1];
    if (!net) return null;
    return { net, sid: net.rung.id, idx: net.rung.items.length };
  },
  async makeElem(ed, k, extra) {
    const e = L.newElem(k);
    const sp = L.SPECS[k];
    if (sp.inst) { const op = await FT.ED.callOptions(ed.dev(), ed.obj(), { inst: sp.inst, k }); if (!op) return null; e.ops.inst = op; }
    if (k === 'CALL') {
      const cb = M.block(ed.dev(), extra.block);
      e.block = cb.id;
      if (cb.type === 'FB') { const op = await FT.ED.callOptions(ed.dev(), ed.obj(), null, cb); if (!op) return null; e.ops.inst = op; }
    }
    return e;
  },
  async insert(ed, k, at, extra) {
    if (ed.state.mon && FT.plc.blockState(ed.dev(), ed.obj()) === 'same') { /* editing allowed, block becomes different */ }
    at = at || LADE.targetPoint(ed);
    if (!at) { LADE.cmd(ed, 'insertNetwork'); at = LADE.targetPoint(ed); }
    const e = await LADE.makeElem(ed, k, extra); if (!e) return;
    const f = L.find(at.net.rung, at.sid); if (!f) return;
    f.series.items.splice(Math.min(at.idx, f.series.items.length), 0, e);
    ed.state.sel = { kind: 'elem', nid: at.net.id, sid: at.sid, i: at.idx, j: at.idx, ids: [e.id] };
    APP.commit('Insert ' + k, ed);
    LADE.render(ed);
    SH().select(LADE.elemSel(ed, e));
    LADE.focusFirstOperand(ed, at.net.id, e);
  },
  openBranch(ed) {
    const b = ed.obj(), s = ed.state.sel;
    const net = b.networks.find(n => n.id === s.nid);
    if (!net) return FT.ui.alert('Select an element (or a range with Shift+click) around which the branch should be opened.');
    if (s.kind === 'par') { const f = L.find(net.rung, s.pid); const nb = M.newSeries(); f.node.branches.push(nb); APP.commit('Add branch', ed); ed.state.sel = { kind: 'slot', nid: net.id, sid: nb.id, idx: 0 }; LADE.render(ed); return; }
    let sid, i, j;
    if (s.kind === 'elem') { sid = s.sid; i = s.i; j = s.j; }
    else if (s.kind === 'slot') { const f = L.find(net.rung, s.sid); if (!f.series.items.length) return; sid = s.sid; i = j = Math.max(0, s.idx - 1); }
    else return FT.ui.alert('Select an element first.');
    const f = L.find(net.rung, sid);
    const moved = f.series.items.splice(i, j - i + 1);
    const nb = M.newSeries();
    const par = { t: 'P', id: FT.uid(), branches: [M.newSeries(moved), nb] };
    f.series.items.splice(i, 0, par);
    ed.state.sel = { kind: 'slot', nid: net.id, sid: nb.id, idx: 0 };
    APP.commit('Open branch', ed);
    LADE.render(ed);
    APP.status('Branch opened. Now insert an element into the new (lower) branch.', 'info');
  },
  parOfSel(ed, net) {
    const s = ed.state.sel;
    if (s.kind === 'par') return L.find(net.rung, s.pid);
    const sid = s.kind === 'elem' || s.kind === 'slot' ? s.sid : null;
    if (!sid) return null;
    const pp = L.parentPar(net.rung, sid);
    return pp ? { node: pp.par, series: pp.series, index: pp.index } : null;
  },
  closeBranch(ed) {
    const b = ed.obj(), s = ed.state.sel, net = b.networks.find(n => n.id === s.nid);
    if (!net) return;
    const f = LADE.parOfSel(ed, net);
    if (!f) return FT.ui.alert('Select a branch (click its vertical line) or an element inside a branch.');
    const next = f.series.items[f.index + 1];
    if (!next) return FT.ui.alert('There is no element to the right of the branch.');
    f.series.items.splice(f.index + 1, 1);
    f.node.branches[0].items.push(next);
    APP.commit('Close branch', ed); LADE.render(ed);
  },
  shrinkBranch(ed) {
    const b = ed.obj(), s = ed.state.sel, net = b.networks.find(n => n.id === s.nid);
    const f = net && LADE.parOfSel(ed, net); if (!f) return;
    const br0 = f.node.branches[0];
    if (br0.items.length < 2) return;
    const last = br0.items.pop();
    f.series.items.splice(f.index + 1, 0, last);
    APP.commit('Shrink branch', ed); LADE.render(ed);
  },
  dragOver(ed, tg) {
    ed.body.querySelectorAll('.hot').forEach(x => x.classList.remove('hot'));
    if (!tg || !ed.body.contains(tg)) return;
    const t = tg.closest('[data-slot],[data-eid],[data-op]');
    if (t) (t.dataset.op ? t.parentNode.querySelector(`[data-eid="${t.dataset.op.split(':')[0]}"]`) : t)?.classList.add('hot');
  },
  dropPoint(ed, tg) {
    const b = ed.obj();
    const rung = tg && tg.closest('.rung'); const netEl = tg && tg.closest('.net');
    if (!netEl) return null;
    const net = b.networks.find(n => n.id === netEl.dataset.nid);
    if (!rung) return { net, sid: net.rung.id, idx: net.rung.items.length };
    const sl = tg.closest('[data-slot]');
    if (sl) { const [sid, idx] = sl.dataset.slot.split(':'); return { net, sid, idx: +idx }; }
    const hit = tg.closest('[data-eid]') || (tg.closest('[data-op]') && rung.querySelector(`[data-eid="${tg.closest('[data-op]').dataset.op.split(':')[0]}"]`));
    if (hit) { const f = L.find(net.rung, hit.dataset.eid); return { net, sid: f.series.id, idx: f.index + 1 }; }
    return { net, sid: net.rung.id, idx: net.rung.items.length };
  },
  drop(ed, data, tg) {
    ed.body.querySelectorAll('.hot').forEach(x => x.classList.remove('hot'));
    if (!tg || !ed.body.contains(tg)) return;
    const at = LADE.dropPoint(ed, tg); if (!at) return;
    if (data.kind === 'instr') return LADE.insert(ed, data.k, at);
    if (data.kind === 'move') {
      const b = ed.obj(), src = b.networks.find(n => n.id === data.nid);
      const f = L.find(src.rung, data.id); if (!f) return;
      if (f.node.id === at.sid) return;
      const tf = L.find(at.net.rung, at.sid); if (!tf) return;
      let idx = at.idx;
      if (tf.series === f.series && f.index < idx) idx--;
      if (tf.series === f.series && f.index === idx) return;
      f.series.items.splice(f.index, 1);
      tf.series.items.splice(idx, 0, f.node);
      L.normalize(src.rung); if (src !== at.net) L.normalize(at.net.rung);
      APP.commit('Move element', ed); ed.state.sel = {}; LADE.render(ed);
    }
  },
  onTreeDrop(ed, data, tg) {
    if (data.kind === 'operand') {
      const opEl = tg.closest('[data-op]');
      if (!opEl) return;
      const [eid, key] = opEl.dataset.op.split(':');
      const net = ed.obj().networks.find(n => n.id === opEl.closest('.rung').dataset.nid);
      const f = L.find(net.rung, eid); f.node.ops[key] = data.op;
      APP.commit('Operand', ed); LADE.render(ed);
    } else if (data.kind === 'block' && data.devId === ed.devId) {
      const cb = M.block(ed.dev(), data.id);
      if (!cb || cb.type === 'OB') return FT.ui.alert('Organization blocks cannot be called.');
      if (cb.type === 'DB') return;
      if (cb.id === ed.objId) return FT.ui.alert('A block cannot call itself.');
      LADE.insert(ed, 'CALL', LADE.dropPoint(ed, tg), { block: cb.id });
    }
  },
  cmd(ed, c) {
    const b = ed.obj(), s = ed.state.sel;
    const net = b.networks.find(n => n.id === s.nid);
    switch (c) {
      case 'insertNetwork': {
        const n = M.newNetwork();
        const i = net ? b.networks.indexOf(net) + 1 : b.networks.length;
        b.networks.splice(i, 0, n);
        ed.state.sel = { kind: 'slot', nid: n.id, sid: n.rung.id, idx: 0 };
        APP.commit('Insert network', ed); LADE.render(ed);
        const el = ed.body.querySelector(`.net[data-nid="${n.id}"]`); el && el.scrollIntoView({ block: 'nearest' });
        return;
      }
      case 'deleteNetwork':
        if (!net) return FT.ui.alert('Select a network first.');
        b.networks.splice(b.networks.indexOf(net), 1);
        if (!b.networks.length) b.networks.push(M.newNetwork());
        ed.state.sel = {}; APP.commit('Delete network', ed); LADE.render(ed); return;
      case 'delete':
        if (s.kind === 'elem') { for (const id of s.ids) L.remove(net.rung, id); ed.state.sel = {}; APP.commit('Delete', ed); LADE.render(ed); }
        else if (s.kind === 'par') { const f = L.find(net.rung, s.pid); if (f) { f.series.items.splice(f.index, 1, ...f.node.branches[0].items); APP.commit('Delete branch', ed); ed.state.sel = {}; LADE.render(ed); } }
        else if (s.kind === 'net') LADE.cmd(ed, 'deleteNetwork');
        return;
      case 'copy': case 'cut':
        if (s.kind === 'elem') { const f = L.find(net.rung, s.sid); FT.clipboard = { kind: 'lad-elems', data: FT.clone(f.series.items.slice(s.i, s.j + 1)) }; APP.status('Copied.', 'info'); }
        else if (s.kind === 'net') { FT.clipboard = { kind: 'lad-net', data: FT.clone(net) }; APP.status('Network copied.', 'info'); }
        if (c === 'cut') LADE.cmd(ed, 'delete');
        return;
      case 'paste': {
        const cb = FT.clipboard; if (!cb) return;
        if (cb.kind === 'lad-net') {
          const n = L.reId(Object.assign(FT.clone(cb.data), {}));
          n.id = FT.uid(); L.reId(n.rung);
          const i = net ? b.networks.indexOf(net) + 1 : b.networks.length;
          b.networks.splice(i, 0, n); ed.state.sel = { kind: 'net', nid: n.id };
        } else if (cb.kind === 'lad-elems') {
          const at = LADE.targetPoint(ed); if (!at) return;
          const f = L.find(at.net.rung, at.sid);
          const items = FT.clone(cb.data).map(L.reId);
          f.series.items.splice(at.idx, 0, ...items);
        } else return;
        APP.commit('Paste', ed); LADE.render(ed); return;
      }
    }
  },
  onKey(ed, e) {
    if (e.key === 'Delete') { e.preventDefault(); LADE.cmd(ed, 'delete'); }
    else if (e.ctrlKey && e.key.toLowerCase() === 'c') { LADE.cmd(ed, 'copy'); }
    else if (e.ctrlKey && e.key.toLowerCase() === 'x') { LADE.cmd(ed, 'cut'); }
    else if (e.ctrlKey && e.key.toLowerCase() === 'v') { LADE.cmd(ed, 'paste'); }
    else if (e.ctrlKey && e.key.toLowerCase() === 'r') { e.preventDefault(); LADE.cmd(ed, 'insertNetwork'); }
    else if (e.shiftKey && /^F\d$/.test(e.key)) {
      e.preventDefault();
      ({ F2: () => LADE.insert(ed, 'NO'), F3: () => LADE.insert(ed, 'NC'), F7: () => LADE.insert(ed, 'COIL'), F5: () => LADE.insert(ed, 'EMPTY'), F8: () => LADE.openBranch(ed), F9: () => LADE.closeBranch(ed) }[e.key] || (() => 0))();
    }
  },
};

/* ======================= Instructions task card ======================= */
FT.TC.instructions = { title: 'Instructions', render(el, ed) {
  const isScl = ed && ed.type === 'scl';
  const pane = (title, key, fill, open = true) => {
    const st = FT.TC.instructions.open = FT.TC.instructions.open || { fav: true, basic: true };
    if (!(key in st)) st[key] = open;
    const body = h('div', { class: 'pane-body' + (st[key] ? '' : ' hidden') });
    const hd = h('div', { class: 'pane-head' }, h('span', { class: 'tg' }, st[key] ? '◢' : '▷'), title);
    hd.onclick = () => { st[key] = !st[key]; SH().renderTaskcards(); };
    el.append(hd, body); fill(body);
  };
  const instrRow = (k, depth) => {
    const sp = L.SPECS[k];
    const ic = sp.icon || (sp.cls === 'contact' ? 'lad-no' : sp.cls === 'coil' ? 'lad-coil' : 'lad-box');
    const row = h('div', { class: 'ins', style: { paddingLeft: (6 + depth * 14) + 'px' }, title: sp.desc || sp.name }, FT.iconEl(ic), h('span', null, sp.cls === 'box' || sp.cls === 'cmp' ? (sp.cls === 'cmp' ? sp.name : k) : sp.short), h('span', { class: 'd' }, sp.cls === 'box' || sp.cls === 'cmp' ? (sp.desc || '') : sp.name));
    row.onmousedown = e => {
      const a = SH().active;
      if (!a || (a.type !== 'lad' && a.type !== 'scl')) return;
      if (a.type === 'scl') { FT.ui.drag(e, { label: k, icon: ic, onClick: () => {}, onDrop: tg => { if (tg && a.el.contains(tg)) ED.scl.insertInstr(a, k); } }); return; }
      FT.ui.drag(e, { label: sp.cls === 'box' ? k : sp.name, icon: ic, onOver: tg => LADE.dragOver(a, tg), onDrop: tg => LADE.drop(a, { kind: 'instr', k }, tg) });
    };
    row.ondblclick = () => { const a = SH().active; if (!a) return; if (a.type === 'lad') LADE.insert(a, k); else if (a.type === 'scl') ED.scl.insertInstr(a, k); };
    return row;
  };
  if (!ed || (ed.type !== 'lad' && ed.type !== 'scl')) { el.append(h('div', { class: 'tc-note' }, 'Open a program block (e.g. Main [OB1]) to use instructions.')); return; }
  if (!isScl) pane('Favorites', 'fav', b => {
    const row = h('div', { class: 'fav-row' });
    [['NO', 'lad-no'], ['NC', 'lad-nc'], ['COIL', 'lad-coil'], ['EMPTY', 'lad-box']].forEach(([k, ic]) => {
      const bt = h('div', { class: 'tb-btn', title: L.SPECS[k].name, html: FT.icon(ic) });
      bt.onmousedown = e => { const a = SH().active; FT.ui.drag(e, { label: L.SPECS[k].name, icon: ic, onClick: () => LADE.insert(a, k), onOver: tg => LADE.dragOver(a, tg), onDrop: tg => LADE.drop(a, { kind: 'instr', k }, tg) }); };
      row.append(bt);
    });
    const ob = h('div', { class: 'tb-btn', title: 'Open branch', html: FT.icon('lad-open') }); ob.onclick = () => LADE.openBranch(SH().active);
    const cb = h('div', { class: 'tb-btn', title: 'Close branch', html: FT.icon('lad-close') }); cb.onclick = () => LADE.closeBranch(SH().active);
    row.append(ob, cb); b.append(row);
  });
  pane('Basic instructions', 'basic', b => {
    const st = FT.TC.instructions.cats = FT.TC.instructions.cats || new Set(['Bit logic operations', 'Timer operations']);
    for (const c of L.CATEGORIES) {
      if (isScl && c.name === 'General') continue;
      const open = st.has(c.name);
      const f = h('div', { class: 'ins folder' }, h('span', { style: { width: '10px', fontSize: '9px', color: '#567' } }, open ? '◢' : '▷'), FT.iconEl('folder'), h('span', null, c.name));
      f.onclick = () => { if (open) st.delete(c.name); else st.add(c.name); SH().renderTaskcards(); };
      b.append(f);
      if (open) c.items.filter(k => !isScl || ED.scl.TEMPLATES[k]).forEach(k => b.append(instrRow(k, 1)));
    }
  });
  pane('Extended instructions', 'ext', b => b.append(h('div', { class: 'tc-note' }, 'To call your own FC/FB, drag the block from the project tree (Program blocks) into a network.')), false);
} };

/* ======================= Testing task card (CPU operator panel) ======================= */
FT.TC.testing = { title: 'Testing', render(el, ed) {
  const dev = SH().curPlc();
  el.append(h('div', { class: 'pane-head' }, h('span', { class: 'tg' }, '◢'), 'CPU operator panel'));
  if (!dev) { el.append(h('div', { class: 'tc-note' }, 'No PLC.')); return; }
  const sim = FT.plc.sims[dev.id];
  const on = sim && FT.plc.isOnline(dev.id);
  const led = (c) => h('span', { class: 'led ' + c });
  el.append(h('div', { style: { padding: '8px 10px' } },
    h('div', { style: { fontWeight: 600, marginBottom: '6px' } }, M.devLabel(dev)),
    h('div', { style: { display: 'grid', gridTemplateColumns: '1fr 80px', gap: '6px', alignItems: 'center' } },
      h('div', null, led(on ? (sim.state === 'RUN' ? 'green' : 'yellow') : ''), 'RUN / STOP'), h('button', { class: 'btn small', disabled: !on || sim.state === 'RUN', onclick: () => { sim.setMode('RUN'); SH().renderTaskcards(); } }, 'RUN'),
      h('div', null, led(on && sim.error ? 'red' : ''), 'ERROR'), h('button', { class: 'btn small', disabled: !on || sim.state !== 'RUN', onclick: () => { sim.setMode('STOP'); SH().renderTaskcards(); } }, 'STOP'),
      h('div', null, led(''), 'MAINT'), h('button', { class: 'btn small', disabled: !on, onclick: async () => { if (await FT.ui.confirm('Memory reset?')) { sim.mres(); SH().renderTaskcards(); } } }, 'MRES')),
    h('div', { class: 'hint', style: { marginTop: '8px' } }, on ? '' : 'Go online to operate the CPU.')));
  el.append(h('div', { class: 'pane-head' }, h('span', { class: 'tg' }, '◢'), 'Cycle time'));
  el.append(h('div', { class: 'tc-note' }, sim && on ? `Shortest: ${sim.cyc.min.toFixed(3)} ms\nCurrent: ${sim.cyc.last.toFixed(3)} ms\nLongest: ${sim.cyc.max.toFixed(3)} ms` : 'Offline'));
} };

/* ======================= PLC tag table ======================= */
ED.tags = {
  exists: ed => !!ed.dev() && (ed.objId === '*' || ed.dev().tagTables.some(t => t.id === ed.objId)),
  table: ed => ed.dev().tagTables.find(t => t.id === ed.objId),
  title: ed => ed.objId === '*' ? 'PLC tags' : (ED.tags.table(ed) || {}).name,
  icon: () => 'tags',
  crumbs: ed => ['PLC tags', ED.tags.title(ed)],
  mount(ed) {
    ed.state = { tab: 'Tags', mon: false };
    ed.tools = h('div', { class: 'ed-tools' });
    ed.sub = h('div', { class: 'subtabs' });
    ed.body = h('div', { class: 'ed-body' });
    ed.el.append(ed.sub, ed.tools, ed.body);
    ED.tags.refresh(ed);
  },
  refresh(ed) {
    ed.sub.innerHTML = '';
    ['Tags', 'User constants'].forEach(t => ed.sub.append(h('div', { class: 'subtab' + (ed.state.tab === t ? ' active' : ''), onclick: () => { ed.state.tab = t; ED.tags.refresh(ed); } }, t)));
    ed.tools.innerHTML = '';
    ed.tools.append(toolBtn('add', 'Add row', () => { const inp = ed.body.querySelector('.addnew input'); inp && inp.focus(); }), toolBtn('glasses', 'Monitor all', () => { ed.state.mon = !ed.state.mon; ED.tags.refresh(ed); }, ed.state.mon));
    const st = ed.body.scrollTop;
    ed.body.innerHTML = '';
    ed.body.append(ed.state.tab === 'Tags' ? ED.tags.tagGrid(ed) : ED.tags.constGrid(ed));
    ed.body.scrollTop = st;
  },
  tagGrid(ed) {
    const dev = ed.dev(), all = ed.objId === '*';
    const rows = all ? M.allTags(dev) : ED.tags.table(ed).tags.map(t => Object.assign(t, { _table: ED.tags.table(ed) }));
    const sim = onlineSim(dev);
    const mon = ed.state.mon && sim;
    const t = h('table', { class: 'grid' });
    const cols = [['', 30], ['Name', 200], ['Tag table', all ? 130 : 0], ['Data type', 100], ['Address', 90], ['Retain', 50], ['Acces-\nsible', 55], ['Writ-\nable', 50], ['Visible', 50], ['Monitor value', mon ? 120 : 0], ['Comment', null]].filter(c => c[1] !== 0);
    t.append(h('colgroup', null, cols.map(c => h('col', { style: c[1] ? { width: c[1] + 'px' } : {} }))));
    t.append(h('tr', null, cols.map(c => h('th', { title: c[0] }, c[0].replace('\n', '')))));
    ed.monCells = [];
    const commit = () => { APP.commit('Tag', ed); };
    rows.forEach((g, i) => {
      const nm = h('input', { type: 'text', value: g.name });
      nm.onchange = () => {
        const v = nm.value.trim();
        if (!v) { nm.value = g.name; return; }
        if (M.findTag(dev, v) && M.findTag(dev, v) !== g) { FT.ui.alert(`The tag name "${v}" already exists.`); nm.value = g.name; return; }
        // update references in LAD operands
        const old = '"' + g.name + '"';
        for (const b of dev.blocks) if (b.networks) for (const n of b.networks) for (const e of L.elems(n.rung)) for (const k in e.ops) if (e.ops[k] === old) e.ops[k] = '"' + v + '"';
        g.name = v; commit(); ED.tags.refresh(ed);
      };
      const ty = h('input', { type: 'text', value: g.type });
      FT.ui.autocomplete(ty, () => T.ELEMENTARY.filter(x => x !== 'String' && x !== 'LReal').map(v => ({ v })));
      ty.onchange = () => { const v = T.ELEMENTARY.find(x => x.toLowerCase() === ty.value.trim().toLowerCase()); if (!v || !FT.addr.sizeFor(v)) { FT.ui.alert('Invalid data type for a PLC tag.'); ty.value = g.type; return; } g.type = v; g.addr = FT.addr.retype(g.addr, v); commit(); ED.tags.refresh(ed); };
      const ad = h('input', { type: 'text', value: g.addr });
      const a = FT.addr.parse(g.addr);
      const bad = !a || FT.addr.sizeFor(g.type) !== a.size;
      ad.onchange = () => {
        const v = ad.value.trim();
        const pa = FT.addr.parse(v);
        if (!pa) { FT.ui.alert('Invalid address. Examples: %I0.0, %Q0.1, %M10.0, %MW20, %MD24, %IW64'); ad.value = g.addr; return; }
        g.addr = FT.addr.format(pa);
        if (FT.addr.sizeFor(g.type) !== pa.size) g.type = FT.addr.defaultType(pa.size) === 'Word' && g.type !== 'Bool' ? (FT.addr.sizeFor(g.type) ? FT.addr.defaultType(pa.size) : g.type) : FT.addr.defaultType(pa.size);
        commit(); ED.tags.refresh(ed);
      };
      const cb = (k, dis) => { const c = h('input', { type: 'checkbox', checked: !!g[k], disabled: dis }); c.onchange = () => { g[k] = c.checked; commit(); }; return h('td', { class: 'c' }, c); };
      const cm = h('input', { type: 'text', value: g.comment || '' }); cm.onchange = () => { g.comment = cm.value; commit(); };
      const del = h('td', { class: 'num', title: 'Click to delete', style: { cursor: 'pointer' } }, String(i + 1));
      del.oncontextmenu = e => { e.preventDefault(); FT.ui.menu(e.clientX, e.clientY, [{ label: 'Delete', icon: 'del', action: () => { g._table.tags = g._table.tags.filter(x => x !== g); commit(); ED.tags.refresh(ed); } }, { label: 'Insert row', action: () => { const tb = g._table; const ix = tb.tags.indexOf(g); tb.tags.splice(ix, 0, { id: FT.uid(), name: M.uniqueName(M.allTags(dev).map(x => x.name), 'Tag_1'), type: 'Bool', addr: '%M0.0', retain: false, hmiAccess: true, hmiWrite: true, hmiVisible: true, comment: '' }); commit(); ED.tags.refresh(ed); } }]); };
      del.onclick = async () => { if (await FT.ui.confirm(`Delete tag "${g.name}"?`)) { g._table.tags = g._table.tags.filter(x => x !== g); commit(); ED.tags.refresh(ed); } };
      const tr = h('tr', null, del, h('td', null, nm), all ? h('td', { class: 'ro' }, g._table.name) : null, h('td', null, ty), h('td', { class: bad ? 'bad' : '' }, ad), cb('retain', !a || a.area !== 'M'), cb('hmiAccess'), cb('hmiWrite'), cb('hmiVisible'));
      if (mon) { const mc = h('td', { class: 'mon' }); tr.append(mc); ed.monCells.push({ el: mc, g }); }
      tr.append(h('td', null, cm));
      t.append(tr);
    });
    if (!all) {
      const add = h('input', { type: 'text', placeholder: '<Add new>' });
      add.onchange = () => {
        const n = add.value.trim(); if (!n) return;
        if (M.findTag(dev, n)) { FT.ui.alert(`The tag name "${n}" already exists.`); return; }
        const tb = ED.tags.table(ed);
        const prev = tb.tags[tb.tags.length - 1] || M.allTags(dev).slice(-1)[0];
        const type = prev ? prev.type : 'Bool';
        let addr = prev ? FT.addr.next(prev.addr, type) : '%I0.0';
        const used = M.allTags(dev).map(x => FT.addr.parse(x.addr));
        let guard = 0; while (used.some(u => FT.addr.overlaps(u, FT.addr.parse(addr))) && guard++ < 500) addr = FT.addr.next(addr, type);
        tb.tags.push({ id: FT.uid(), name: n, type, addr, retain: false, hmiAccess: true, hmiWrite: true, hmiVisible: true, comment: '' });
        commit(); ED.tags.refresh(ed);
        setTimeout(() => { const i2 = ed.body.querySelector('.addnew input'); i2 && i2.focus(); }, 0);
      };
      t.append(h('tr', { class: 'addnew' }, h('td'), h('td', null, add), h('td'), h('td'), h('td'), h('td'), h('td'), h('td'), mon ? h('td') : null, h('td')));
    }
    return h('div', null, t, h('div', { class: 'hint', style: { padding: '6px' } }, 'Tip: type a name in <Add new>; the address continues from the previous tag. Click the row number to delete a tag. Addresses: %I = inputs, %Q = outputs, %M = bit memory; W = word (Int), D = double word (Real/DInt).'));
  },
  constGrid(ed) {
    const dev = ed.dev();
    const tbl = ed.objId === '*' ? dev.tagTables[0] : ED.tags.table(ed);
    tbl.consts = tbl.consts || [];
    const t = h('table', { class: 'grid' }, h('colgroup', null, h('col', { style: { width: '30px' } }), h('col', { style: { width: '200px' } }), h('col', { style: { width: '100px' } }), h('col', { style: { width: '120px' } }), h('col')),
      h('tr', null, h('th'), h('th', null, 'Name'), h('th', null, 'Data type'), h('th', null, 'Value'), h('th', null, 'Comment')));
    tbl.consts.forEach((c, i) => {
      const f = (k) => { const inp = h('input', { type: 'text', value: c[k] || '' }); inp.onchange = () => { c[k] = inp.value.trim(); APP.commit('Constant', ed); }; return h('td', null, inp); };
      t.append(h('tr', null, h('td', { class: 'num', style: { cursor: 'pointer' }, onclick: () => { tbl.consts.splice(i, 1); APP.commit('Constant', ed); ED.tags.refresh(ed); } }, String(i + 1)), f('name'), f('type'), f('value'), f('comment')));
    });
    const add = h('input', { type: 'text', placeholder: '<Add new>' });
    add.onchange = () => { tbl.consts.push({ id: FT.uid(), name: add.value.trim(), type: 'Int', value: '0', comment: '' }); APP.commit('Constant', ed); ED.tags.refresh(ed); };
    t.append(h('tr', { class: 'addnew' }, h('td'), h('td', null, add), h('td'), h('td'), h('td')));
    return t;
  },
  tick(ed) {
    if (!ed.state.mon || !ed.monCells) return;
    const sim = onlineSim(ed.dev()); if (!sim) return;
    for (const c of ed.monCells) { const a = FT.addr.parse(c.g.addr); if (!a) continue; c.el.textContent = T.format(c.g.type, sim.rdMem(Object.assign({ type: c.g.type }, a))); }
  },
  online(ed) { ED.tags.refresh(ed); },
};

/* ======================= Data block editor ======================= */
ED.db = {
  obj: ed => M.block(ed.dev(), ed.objId),
  exists: ed => !!(ed.dev() && M.block(ed.dev(), ed.objId)),
  title: ed => M.blockLabel(ed.obj()), icon: () => 'db', crumbs: ed => ['Program blocks', ED.db.title(ed)],
  mount(ed) { ed.state = { mon: false }; ed.tools = h('div', { class: 'ed-tools' }); ed.banner = h('div', { class: 'ed-banner hidden' }); ed.body = h('div', { class: 'ed-body' }); ed.el.append(ed.tools, ed.banner, ed.body); ED.db.refresh(ed); },
  refresh(ed) {
    const dev = ed.dev(), b = ed.obj();
    ed.tools.innerHTML = '';
    ed.tools.append(toolBtn('glasses', 'Monitor all', () => { ed.state.mon = !ed.state.mon; ED.db.refresh(ed); }, ed.state.mon));
    const sim = onlineSim(dev);
    const mon = ed.state.mon && sim && FT.plc.blockState(dev, b) === 'same';
    ed.banner.classList.toggle('hidden', !(ed.state.mon && !mon));
    ed.banner.textContent = !sim ? 'Go online to monitor values.' : 'Online and offline versions differ - download the program first.';
    const ro = !!b.instanceOf;
    const vars = M.instanceVars(dev, b);
    const cols = [['', 30], ['Name', 200], ['Data type', 120], ['Start value', 110], ['Monitor value', mon ? 120 : 0], ['Retain', 50], ['Accessible', 70], ['Comment', null]].filter(c => c[1] !== 0);
    const t = h('table', { class: 'grid' }, h('colgroup', null, cols.map(c => h('col', { style: c[1] ? { width: c[1] + 'px' } : {} }))), h('tr', null, cols.map(c => h('th', null, c[0]))));
    t.append(h('tr', { class: 'sect' }, h('td', { class: 'num' }, '◢'), h('td', { colspan: cols.length - 1 }, ro ? `Instance of ${T.sysKind(b.instanceOf) ? b.instanceOf : (M.block(dev, b.instanceOf) || {}).name}` : 'Static')));
    ed.monCells = [];
    vars.forEach((v, i) => {
      const inp = (k, dis) => { const x = h('input', { type: 'text', value: v[k] == null ? '' : v[k], disabled: ro || dis }); x.onchange = () => { v[k] = x.value.trim(); APP.commit('DB', ed); ED.db.refresh(ed); }; return h('td', null, x); };
      const tyIn = h('input', { type: 'text', value: v.type, disabled: ro }); FT.ui.autocomplete(tyIn, typeList(dev));
      tyIn.onchange = () => { const n = ALLTYPES().concat(dev.blocks.filter(x => x.type === 'FB').map(x => x.name)).find(x => x.toLowerCase() === tyIn.value.trim().toLowerCase()); if (!n) { FT.ui.alert('Unknown data type.'); tyIn.value = v.type; return; } v.type = n; APP.commit('DB', ed); ED.db.refresh(ed); };
      const nmIn = h('input', { type: 'text', value: v.name, disabled: ro });
      nmIn.onchange = () => { const n = nmIn.value.trim(); if (!/^[A-Za-z_]\w*$/.test(n) || vars.some(x => x !== v && x.name.toLowerCase() === n.toLowerCase())) { FT.ui.alert('Invalid or duplicate name.'); nmIn.value = v.name; return; } v.name = n; APP.commit('DB', ed); };
      const rt = h('input', { type: 'checkbox', checked: !!v.retain, disabled: ro }); rt.onchange = () => { v.retain = rt.checked; APP.commit('DB', ed); };
      const tr = h('tr', null, h('td', { class: 'num', style: { cursor: ro ? '' : 'pointer' }, title: ro ? '' : 'Click to delete', onclick: () => { if (ro) return; b.vars.splice(i, 1); APP.commit('DB', ed); ED.db.refresh(ed); } }, String(i + 1)), h('td', null, nmIn), h('td', null, tyIn), inp('start', !T.isElementary(v.type)));
      if (mon) { const mc = h('td', { class: 'mon' }); tr.append(mc); ed.monCells.push({ el: mc, v }); }
      tr.append(h('td', { class: 'c' }, rt), h('td', { class: 'c' }, h('input', { type: 'checkbox', checked: true, disabled: true })), inp('comment'));
      t.append(tr);
    });
    if (!ro) {
      const add = h('input', { type: 'text', placeholder: '<Add new>' });
      add.onchange = () => { const n = add.value.trim(); if (!/^[A-Za-z_]\w*$/.test(n) || b.vars.some(x => x.name.toLowerCase() === n.toLowerCase())) { FT.ui.alert('Invalid or duplicate name.'); return; } const prev = b.vars[b.vars.length - 1]; b.vars.push({ id: FT.uid(), name: n, type: prev ? prev.type : 'Bool', start: '', retain: false, comment: '' }); APP.commit('DB', ed); ED.db.refresh(ed); setTimeout(() => { const i2 = ed.body.querySelector('.addnew input'); i2 && i2.focus(); }, 0); };
      t.append(h('tr', { class: 'addnew' }, h('td'), h('td', null, add), ...cols.slice(2).map(() => h('td'))));
    }
    ed.body.innerHTML = '';
    ed.body.append(t, h('div', { class: 'hint', style: { padding: '6px' } }, ro ? 'Instance data blocks are generated from their function block / system type and cannot be edited.' : 'Access variables in the program as "' + b.name + '".VariableName'));
  },
  tick(ed) {
    if (!ed.monCells || !ed.monCells.length) return;
    const sim = onlineSim(ed.dev()); if (!sim) return;
    const o = sim.dbs[ed.obj().name]; if (!o) return;
    for (const c of ed.monCells) { const v = o[c.v.name]; c.el.textContent = typeof v === 'object' ? (v && 'Q' in v ? `Q=${v.Q ? 1 : 0} ${'ET' in v ? 'ET=' + T.fmtTime(v.ET) : 'CV=' + v.CV}` : '...') : T.format(c.v.type, v); }
  },
  online(ed) { ED.db.refresh(ed); },
};

/* ======================= Watch table ======================= */
ED.watch = {
  obj: ed => ed.dev().watchTables.find(w => w.id === ed.objId),
  exists: ed => !!(ed.dev() && ED.watch.obj(ed)),
  title: ed => ED.watch.obj(ed).name, icon: () => 'watch', crumbs: ed => ['Watch and force tables', ED.watch.title(ed)],
  taskcards: () => ['testing', 'tasks'],
  mount(ed) { ed.state = { mon: false }; ed.tools = h('div', { class: 'ed-tools' }); ed.body = h('div', { class: 'ed-body' }); ed.el.append(ed.tools, ed.body); ED.watch.refresh(ed); },
  refresh(ed) {
    const dev = ed.dev(), w = ED.watch.obj(ed);
    ed.tools.innerHTML = '';
    ed.tools.append(toolBtn('glasses', 'Monitor all', () => { if (!onlineSim(dev)) return FT.ui.alert('Go online first.'); ed.state.mon = !ed.state.mon; ED.watch.refresh(ed); }, ed.state.mon),
      toolBtn('modify', 'Modify all selected values once and now', () => ED.watch.modify(ed)));
    const t = h('table', { class: 'grid' }, h('colgroup', null, ...[30, 200, 90, 110, 130, 120, 30, null].map(x => h('col', { style: x ? { width: x + 'px' } : {} }))),
      h('tr', null, ...['i', 'Name', 'Address', 'Display format', 'Monitor value', 'Modify value', '⚡', 'Comment'].map(x => h('th', null, x))));
    ed.monCells = [];
    const rowsAll = w.rows.concat([{ _new: true, op: '' }]);
    rowsAll.forEach((r, i) => {
      const res = r.op ? FT.plc.resolve(dev, null, r.op) : null;
      const nm = h('input', { type: 'text', value: r.op || '', placeholder: r._new ? '<Add new>' : '' });
      FT.ui.autocomplete(nm, FT.ED.operandList(dev, null));
      nm.onchange = () => { const v = FT.ED.normOperand(dev, null, nm.value); if (r._new) { if (!v) return; w.rows.push({ id: FT.uid(), op: v, fmt: '', mod: '', chk: false, comment: '' }); } else r.op = v; APP.commit('Watch', ed); ED.watch.refresh(ed); };
      if (r._new) { t.append(h('tr', { class: 'addnew' }, h('td'), h('td', null, nm), h('td'), h('td'), h('td'), h('td'), h('td'), h('td'))); return; }
      const md = h('input', { type: 'text', value: r.mod || '' }); md.onchange = () => { r.mod = md.value; r.chk = true; APP.commit('Watch', ed); ED.watch.refresh(ed); };
      const ck = h('input', { type: 'checkbox', checked: !!r.chk }); ck.onchange = () => { r.chk = ck.checked; APP.commit('Watch', ed); };
      const cm = h('input', { type: 'text', value: r.comment || '' }); cm.onchange = () => { r.comment = cm.value; APP.commit('Watch', ed); };
      const mc = h('td', { class: 'mon' });
      const fmt = res && !res.err ? (res.type === 'Bool' ? 'Bool' : T.isBitStr(res.type) ? 'Hex' : res.type === 'Time' ? 'Time' : T.isReal(res.type) ? 'Floating-point' : 'DEC+/-') : '';
      t.append(h('tr', null, h('td', { class: 'num', style: { cursor: 'pointer' }, title: 'Delete row', onclick: () => { w.rows.splice(i, 1); APP.commit('Watch', ed); ED.watch.refresh(ed); }, html: res && res.err ? FT.icon('err') : String(i + 1) }),
        h('td', { class: res && res.err ? 'bad' : '' }, nm), h('td', { class: 'ro' }, res && res.addr || ''), h('td', { class: 'ro' }, fmt), mc, h('td', null, md), h('td', { class: 'c' }, ck), h('td', null, cm)));
      ed.monCells.push({ el: mc, r });
    });
    ed.body.innerHTML = '';
    ed.body.append(t, h('div', { class: 'hint', style: { padding: '6px' } }, 'Enter tags or addresses (e.g. "Motor", %MW20, "Data".Speed). "Monitor all" shows live values when online; enter a modify value, tick ⚡ and click "Modify now" to write it.'));
  },
  modify(ed) {
    const dev = ed.dev(), sim = onlineSim(dev);
    if (!sim) return FT.ui.alert('Go online first.');
    let n = 0;
    for (const r of ED.watch.obj(ed).rows) {
      if (!r.chk || r.mod === '' || r.mod == null) continue;
      const res = FT.plc.resolve(sim.prog || dev, null, r.op); if (res.err) continue;
      try { sim.extWrite(res.ref, T.parseValue(res.type, r.mod)); n++; } catch (e) { FT.ui.alert(`${r.op}: ${e.message}`); }
    }
    APP.status(`${n} value(s) modified.`, 'info');
  },
  tick(ed) {
    if (!ed.state.mon || !ed.monCells) return;
    const sim = onlineSim(ed.dev()); if (!sim) return;
    for (const c of ed.monCells) {
      const res = FT.plc.resolve(sim.prog || ed.dev(), null, c.r.op);
      if (res.err) { c.el.textContent = '#####'; continue; }
      const v = sim.rd(res.ref, null);
      c.el.textContent = typeof v === 'object' ? '...' : T.format(res.type, v);
    }
  },
  online(ed) { if (!onlineSim(ed.dev())) ed.state.mon = false; ED.watch.refresh(ed); },
};

/* ======================= SCL editor ======================= */
ED.scl = {
  obj: ed => M.block(ed.dev(), ed.objId),
  exists: ed => !!(ed.dev() && M.block(ed.dev(), ed.objId)),
  title: ed => M.blockLabel(ed.obj()), icon: ed => ed.obj().type.toLowerCase(), crumbs: ed => ['Program blocks', ED.scl.title(ed)],
  taskcards: () => ['instructions', 'testing', 'tasks', 'libraries'],
  TEMPLATES: {
    TON: '%I.TON(IN := _bool_in_, PT := T#5S, Q => _bool_out_, ET => _time_out_);', TOF: '%I.TOF(IN := _bool_in_, PT := T#5S, Q => _bool_out_, ET => _time_out_);',
    TP: '%I.TP(IN := _bool_in_, PT := T#5S, Q => _bool_out_, ET => _time_out_);', TONR: '%I.TONR(IN := _bool_in_, R := _bool_in_, PT := T#5S, Q => _bool_out_, ET => _time_out_);',
    CTU: '%I.CTU(CU := _bool_in_, R := _bool_in_, PV := 10, Q => _bool_out_, CV => _int_out_);', CTD: '%I.CTD(CD := _bool_in_, LD := _bool_in_, PV := 10, Q => _bool_out_, CV => _int_out_);',
    CTUD: '%I.CTUD(CU := _bool_in_, CD := _bool_in_, R := _bool_in_, LD := _bool_in_, PV := 10, QU => _bool_out_, QD => _bool_out_, CV => _int_out_);',
    R_TRIG: '%I(CLK := _bool_in_);', F_TRIG: '%I(CLK := _bool_in_);',
    NO: 'IF _bool_in_ THEN\n    ;\nEND_IF;', NC: 'IF NOT _bool_in_ THEN\n    ;\nEND_IF;', COIL: '_bool_out_ := _bool_in_;', SCOIL: 'IF _bool_in_ THEN\n    _bool_out_ := TRUE;\nEND_IF;', RCOIL: 'IF _bool_in_ THEN\n    _bool_out_ := FALSE;\nEND_IF;',
    CMP_EQ: '_in1_ = _in2_', CMP_NE: '_in1_ <> _in2_', CMP_GT: '_in1_ > _in2_', CMP_LT: '_in1_ < _in2_', CMP_GE: '_in1_ >= _in2_', CMP_LE: '_in1_ <= _in2_',
    MOVE: '_out_ := _in_;', ADD: '_out_ := _in1_ + _in2_;', SUB: '_out_ := _in1_ - _in2_;', MUL: '_out_ := _in1_ * _in2_;', DIV: '_out_ := _in1_ / _in2_;', MOD: '_out_ := _in1_ MOD _in2_;',
    ABS: 'ABS(_in_)', SQRT: 'SQRT(_in_)', MIN: 'MIN(IN1 := _in1_, IN2 := _in2_)', MAX: 'MAX(IN1 := _in1_, IN2 := _in2_)', LIMIT: 'LIMIT(MN := _min_, IN := _in_, MX := _max_)',
    NORM_X: 'NORM_X(MIN := 0, VALUE := _in_, MAX := 27648)', SCALE_X: 'SCALE_X(MIN := 0.0, VALUE := _in_, MAX := 100.0)', ROUND: 'ROUND(_in_)', TRUNC: 'TRUNC(_in_)', CONV: 'INT_TO_REAL(_in_)',
    SHL: 'SHL(IN := _in_, N := 1)', SHR: 'SHR(IN := _in_, N := 1)', INC: '_inout_ := _inout_ + 1;', DEC: '_inout_ := _inout_ - 1;',
    AND: '_in1_ AND _in2_', OR: '_in1_ OR _in2_', XOR: '_in1_ XOR _in2_',
  },
  mount(ed) {
    ed.state = { mon: false, ifaceOpen: true };
    ed.tools = h('div', { class: 'ed-tools' });
    ed.banner = h('div', { class: 'ed-banner hidden' });
    ed.ifc = h('div');
    ed.body = h('div', { class: 'ed-body' });
    ed.el.append(ed.tools, ed.banner, ed.ifc, ed.body);
    ED.scl.refresh(ed);
  },
  refresh(ed) {
    const dev = ed.dev(), b = ed.obj();
    ed.tools.innerHTML = '';
    ed.tools.append(toolBtn('compile', 'Compile (Ctrl+B)', () => FT.cmd.compile(dev)), toolBtn('glasses', 'Monitoring on/off', () => { if (!ed.state.mon && !onlineSim(dev)) { FT.plc.goOnline(dev); return; } ed.state.mon = !ed.state.mon; ED.scl.refresh(ed); }, ed.state.mon));
    ed.ifc.innerHTML = '';
    ed.ifc.append(ifaceEditor(ed, dev, b, () => ED.scl.refresh(ed)));
    if (ed.ta && document.activeElement === ed.ta) return;
    ed.body.innerHTML = '';
    const ln = h('div', { class: 'scl-ln' });
    const pre = h('pre');
    const ta = h('textarea', { spellcheck: 'false', value: b.scl || '' });
    const monCol = h('div', { class: 'scl-mon' + (ed.state.mon ? '' : ' hidden') });
    const edw = h('div', { class: 'scl-ed' }, pre, ta);
    ed.body.append(h('div', { class: 'scl' }, ln, edw, monCol));
    ed.ta = ta; ed.pre = pre; ed.ln = ln; ed.monCol = monCol;
    const upd = () => {
      const lines = ta.value.split('\n').length;
      ln.textContent = Array.from({ length: Math.max(lines, 30) }, (_, i) => i + 1).join('\n');
      pre.innerHTML = FT.scl.highlight(ta.value, ed.state.errLine);
      const H = Math.max(lines, 30) * 18 + 30;
      edw.style.height = H + 'px'; ln.style.height = H + 'px'; monCol.style.minHeight = H + 'px';
    };
    upd();
    const save = FT.debounce(() => { if (b.scl !== ta.value) { b.scl = ta.value; APP.commit('SCL', ed); SH().renderTree(); } }, 600);
    ta.oninput = () => { ed.state.errLine = null; upd(); save(); };
    ta.onblur = () => { if (b.scl !== ta.value) { b.scl = ta.value; APP.commit('SCL', ed); } };
    ta.onkeydown = e => {
      e.stopPropagation();
      if (e.key === 'Tab') { e.preventDefault(); const s = ta.selectionStart; ta.setRangeText('    ', s, ta.selectionEnd, 'end'); ta.oninput(); }
      if (e.ctrlKey && e.key.toLowerCase() === 's') { e.preventDefault(); b.scl = ta.value; APP.commit('SCL', ed); APP.save(); }
      if (e.ctrlKey && e.key.toLowerCase() === 'b') { e.preventDefault(); b.scl = ta.value; APP.commit('SCL', ed); FT.cmd.compile(dev); }
      if (e.key === 'Enter') { const s = ta.selectionStart; const lineStart = ta.value.lastIndexOf('\n', s - 1) + 1; const ind = /^\s*/.exec(ta.value.slice(lineStart, s))[0]; const extra = /\b(THEN|DO|ELSE|OF|REPEAT)\s*$/i.test(ta.value.slice(lineStart, s)) ? '    ' : ''; e.preventDefault(); ta.setRangeText('\n' + ind + extra, s, ta.selectionEnd, 'end'); ta.oninput(); }
    };
    if (!b.scl) ta.placeholder = '// Write SCL code here, e.g.\n"Motor" := ("Start" OR "Motor") AND NOT "Stop";';
    ED.scl.updBanner(ed);
  },
  focusLine(ed, line) { ed.state.errLine = line; ED.scl.refresh(ed); const lines = ed.ta.value.split('\n'); let pos = 0; for (let i = 0; i < line - 1 && i < lines.length; i++) pos += lines[i].length + 1; ed.ta.focus(); ed.ta.setSelectionRange(pos, pos + (lines[line - 1] || '').length); ed.body.scrollTop = Math.max(0, (line - 5) * 18); },
  insertInstr(ed, k) {
    let tpl = ED.scl.TEMPLATES[k]; if (!tpl) return;
    const sp = L.SPECS[k];
    const put = txt => { const ta = ed.ta; ta.focus(); ta.setRangeText(txt, ta.selectionStart, ta.selectionEnd, 'end'); ta.oninput(); };
    if (tpl.includes('%I')) {
      FT.ED.callOptions(ed.dev(), ed.obj(), { inst: sp.inst, k }).then(op => { if (!op) return; put(tpl.replace('%I', op)); APP.commit('Instance', ed); SH().renderTree(); ED.scl.refresh(ed); });
    } else put(tpl);
  },
  updBanner(ed) {
    const dev = ed.dev(), b = ed.obj(), sim = onlineSim(dev);
    ed.banner.classList.add('hidden'); ed.banner.classList.remove('err');
    if (!ed.state.mon) return;
    if (!sim) { ed.banner.textContent = 'Go online to monitor.'; ed.banner.classList.remove('hidden'); return; }
    if (FT.plc.blockState(dev, b) !== 'same') { ed.banner.textContent = 'The online and offline versions of the block are different. Compile and download to monitor.'; ed.banner.classList.add('err'); ed.banner.classList.remove('hidden'); }
  },
  tick(ed) {
    if (!ed.state.mon || !ed.monCol) return;
    ED.scl.updBanner(ed);
    const dev = ed.dev(), sim = onlineSim(dev), b = ed.obj();
    if (!sim || FT.plc.blockState(dev, b) !== 'same' || !sim.prog) { ed.monCol.textContent = ''; return; }
    const pb = sim.prog.blocks.find(x => x.id === b.id);
    if (!pb || !pb._ast) return;
    const lines = {};
    const visit = n => {
      if (!n || typeof n !== 'object') return;
      if (Array.isArray(n)) { n.forEach(visit); return; }
      if (n.n === 'lv' && n.ref) { const v = sim.mon['s' + b.id + '.' + n.nid]; if (v !== undefined) { const L2 = lines[n.line] = lines[n.line] || new Map(); L2.set(n.text, T.format(n.type, v)); } }
      for (const k in n) if (k !== 'ref' && n[k] && typeof n[k] === 'object') visit(n[k]);
    };
    visit(pb._ast.body);
    const count = ed.ta.value.split('\n').length;
    const out = [];
    for (let i = 1; i <= count; i++) out.push(lines[i] ? [...lines[i]].map(([k, v]) => `${k}=${v}`).join('  ') : '');
    ed.monCol.textContent = out.join('\n');
  },
  online(ed) { if (!onlineSim(ed.dev())) ed.state.mon = false; ED.scl.refresh(ed); },
};

/* ======================= Device configuration ======================= */
ED.devcfg = {
  exists: ed => !!ed.dev(), title: ed => ed.dev().name, icon: () => 'devcfg', crumbs: () => ['Device configuration'],
  plcSvg(dev, scale = 1, sim) {
    const io = dev.io || {};
    const di = io.di || 0, dq = io.dq || 0;
    const big = /15\d\d/.test(dev.model);
    const W = big ? 150 : 210, H = 270;
    const inState = i => sim ? !!((sim.I[(io.diStart || 0) + (i >> 3)] >> (i & 7)) & 1) : false;
    const outState = i => sim ? !!((sim.Q[(io.dqStart || 0) + (i >> 3)] >> (i & 7)) & 1) : false;
    const run = sim && sim.state === 'RUN';
    let s = `<svg width="${W * scale}" height="${H * scale}" viewBox="0 0 ${W} ${H}" xmlns="http://www.w3.org/2000/svg">`;
    s += `<rect x="1" y="1" width="${W - 2}" height="${H - 2}" rx="4" fill="#d9dee3" stroke="#5f6b75" stroke-width="2"/>`;
    s += `<rect x="1" y="1" width="${W - 2}" height="36" rx="4" fill="#3c464e"/>`;
    for (let i = 0; i < Math.min(14, Math.floor((W - 20) / 13)); i++) s += `<rect x="${10 + i * 13}" y="8" width="9" height="22" fill="#6d7780" stroke="#222"/>`;
    s += `<rect x="1" y="${H - 37}" width="${W - 2}" height="36" rx="4" fill="#3c464e"/>`;
    for (let i = 0; i < Math.min(14, Math.floor((W - 20) / 13)); i++) s += `<rect x="${10 + i * 13}" y="${H - 30}" width="9" height="22" fill="#6d7780" stroke="#222"/>`;
    s += `<rect x="10" y="48" width="${W - 20}" height="${big ? 80 : 30}" fill="${big ? '#20262b' : '#c9cfd4'}" stroke="#8a949c"/>`;
    if (big) s += `<text x="${W / 2}" y="92" text-anchor="middle" font-size="11" fill="#7fd" font-family="monospace">${run ? 'RUN' : 'STOP'}</text>`;
    const leds = [['RUN/STOP', run ? '#3e3' : (sim ? '#fb0' : '#556')], ['ERROR', sim && sim.error ? '#f33' : '#556'], ['MAINT', '#556']];
    leds.forEach(([n, c], i) => { const y = big ? 140 + i * 16 : 58 + i * 0; const x = big ? 16 : 16 + i * 62; s += `<rect x="${x}" y="${big ? y : 54}" width="12" height="7" fill="${c}" stroke="#222"/><text x="${x + 16}" y="${(big ? y : 54) + 7}" font-size="8" fill="#333" font-family="Arial">${n}</text>`; });
    if (!big) {
      s += `<text x="${W / 2}" y="110" text-anchor="middle" font-size="12" font-weight="bold" fill="#2b3944" font-family="Arial">${FT.esc(dev.model.split(' ').slice(0, 2).join(' '))}</text>`;
      s += `<text x="${W / 2}" y="124" text-anchor="middle" font-size="9" fill="#2b3944" font-family="Arial">${FT.esc(dev.model.split(' ').slice(2).join(' '))}</text>`;
      const ledRow = (y, n, st, lbl) => { let r = `<text x="12" y="${y + 7}" font-size="8" fill="#333" font-family="Arial">${lbl}</text>`; for (let i = 0; i < n; i++) { const col = (i % 8), row = i >> 3; r += `<rect x="${32 + col * 20 + (row ? 0 : 0)}" y="${y + row * 14}" width="12" height="8" fill="${st(i) ? '#3e3' : '#7a858d'}" stroke="#222"/><text x="${38 + col * 20}" y="${y + row * 14 + 16}" font-size="6" text-anchor="middle" fill="#444" font-family="Arial">${row ? 'b' : 'a'}.${col}</text>`; } return r; };
      s += ledRow(140, di, inState, 'DI');
      s += ledRow(186, dq, outState, 'DQ');
      s += `<rect x="${W - 40}" y="88" width="28" height="22" fill="#9aa3aa" stroke="#444"/><text x="${W - 26}" y="118" text-anchor="middle" font-size="7" fill="#333" font-family="Arial">X1 P1</text>`;
    } else {
      s += `<text x="${W / 2}" y="210" text-anchor="middle" font-size="11" font-weight="bold" fill="#2b3944" font-family="Arial">${FT.esc(dev.model)}</text>`;
    }
    return s + '</svg>';
  },
  hmiSvg(cat, scale = 0.5) {
    const W = cat.w + 60, H = cat.h + (cat.keys ? 90 : 60);
    let s = `<svg width="${W * scale}" height="${H * scale}" viewBox="0 0 ${W} ${H}" xmlns="http://www.w3.org/2000/svg"><rect width="${W}" height="${H}" rx="16" fill="#3a4248"/><rect x="30" y="30" width="${cat.w}" height="${cat.h}" fill="#7ab4e0"/>`;
    s += `<rect x="50" y="50" width="${cat.w * 0.3}" height="${cat.h * 0.12}" fill="#fff" opacity=".8"/><rect x="50" y="${50 + cat.h * 0.2}" width="${cat.w * 0.5}" height="${cat.h * 0.08}" fill="#fff" opacity=".5"/>`;
    for (let i = 0; i < (cat.keys || 0); i++) s += `<rect x="${30 + i * (cat.w / cat.keys) + 10}" y="${cat.h + 45}" width="${cat.w / cat.keys - 20}" height="30" rx="4" fill="#555e64" stroke="#222"/>`;
    return s + '</svg>';
  },
  mount(ed) { ed.body = h('div', { class: 'ed-body' }); ed.subs = h('div', { class: 'subtabs' }); ed.el.append(ed.subs, ed.body); ED.devcfg.refresh(ed); SH().select(ED.devcfg.selection(ed.dev())); },
  show(ed) { SH().select(ED.devcfg.selection(ed.dev())); },
  refresh(ed) {
    const d = ed.dev();
    ed.subs.innerHTML = '';
    ['Topology view', 'Network view', 'Device view'].forEach(t => ed.subs.append(h('div', { class: 'subtab' + (t === 'Device view' ? ' active' : ''), onclick: () => { if (t !== 'Device view') SH().openEditor('netview'); } }, t)));
    ed.body.innerHTML = '';
    const canvas = h('div', { class: 'dev-canvas' });
    if (d.kind === 'plc') {
      ed.gfx = h('div', { style: { display: 'inline-block', cursor: 'pointer' }, title: 'Click to show properties', onclick: () => SH().select(ED.devcfg.selection(d)) });
      ed.gfx.innerHTML = ED.devcfg.plcSvg(d, 1.2, FT.plc.sims[d.id]);
      canvas.append(h('div', { style: { display: 'flex', alignItems: 'flex-start', gap: '20px' } },
        h('div', null, h('div', { class: 'hint', style: { marginBottom: '4px' } }, 'Rack_0'), h('div', { style: { padding: '10px', background: '#eef1f4', border: '1px solid #c3ccd5', display: 'inline-block' } }, h('div', { class: 'hint' }, 'Slot 1'), ed.gfx)),
        h('div', { style: { flex: 1 } }, h('b', null, 'Device overview'),
          h('table', { class: 'dl-table', style: { background: '#fff' } }, h('tr', null, ...['Module', 'Slot', 'I address', 'Q address', 'Type', 'Article no.', 'Firmware'].map(x => h('th', null, x))),
            h('tr', null, ...[d.name, '1', '', '', d.model, d.order, d.fw].map(x => h('td', null, x))),
            d.io.di ? h('tr', null, ...['DI ' + d.io.di + '/DQ ' + d.io.dq + '_1', '1 1', `${d.io.diStart}...${d.io.diStart + Math.ceil(d.io.di / 8) - 1}`, `${d.io.dqStart}...${d.io.dqStart + Math.ceil(d.io.dq / 8) - 1}`, 'DI ' + d.io.di + '/DQ ' + d.io.dq, '', ''].map(x => h('td', null, x))) : null,
            d.io.ai ? h('tr', null, ...['AI ' + d.io.ai + '_1', '1 2', `${d.io.aiStart}...${d.io.aiStart + d.io.ai * 2 - 1}`, '', 'AI ' + d.io.ai, '', ''].map(x => h('td', null, x))) : null,
            d.io.aq ? h('tr', null, ...['AQ ' + d.io.aq + '_1', '1 3', '', `${d.io.aqStart}...${d.io.aqStart + d.io.aq * 2 - 1}`, 'AQ ' + d.io.aq, '', ''].map(x => h('td', null, x))) : null,
            h('tr', null, ...['PROFINET interface_1', '1 X1', '', '', 'PROFINET interface', '', ''].map(x => h('td', null, x)))),
          h('div', { class: 'hint', style: { marginTop: '10px', lineHeight: 1.6 } }, `Onboard inputs: %I${d.io.diStart}.0 ... ; outputs: %Q${d.io.dqStart}.0 ...${d.io.ai ? `; analog inputs: %IW${d.io.aiStart}${d.io.ai > 1 ? ', %IW' + (d.io.aiStart + 2) : ''}` : ''}. When the simulation runs, the I/O LEDs on the graphic show the live states.`, h('br'), 'Edit IP address, I/O start addresses and clock memory in the Inspector window (Properties).'))));
    } else {
      canvas.append(h('div', { html: ED.devcfg.hmiSvg(d, 0.55), style: { cursor: 'pointer' }, onclick: () => SH().select(ED.devcfg.selection(d)) }),
        h('div', { class: 'hint', style: { marginTop: '10px' } }, `${d.model}: ${d.w} x ${d.h} pixels, ${d.keys || 'no'} function keys. Open "Screens" in the project tree to design the operator interface.`));
    }
    ed.body.append(canvas);
  },
  tick(ed) { const d = ed.dev(); if (d && d.kind === 'plc' && ed.gfx && FT.plc.sims[d.id]) ed.gfx.innerHTML = ED.devcfg.plcSvg(d, 1.2, FT.plc.sims[d.id]); },
  selection(d) {
    const c = (label, f) => ({ name: label, render: el => el.append(FT.ui.form(f)) });
    const cm = (txt) => () => { APP.commit(txt); };
    const groups = [c('General', [
      { label: 'Name', get: () => d.name, set: v => { if (M.devNames(APP.project).some(n => n !== d.name && n.toLowerCase() === v.toLowerCase())) return FT.ui.alert('Name already used.'); d.name = v; APP.commit('Rename device'); } },
      { label: 'Article number', type: 'ro', get: () => d.order }, { label: 'Firmware version', type: 'ro', get: () => d.fw }, { label: 'Device type', type: 'ro', get: () => d.model },
      { label: 'Comment', type: 'textarea', get: () => d.comment, set: v => { d.comment = v; APP.commit('Comment'); } }]),
    c('PROFINET interface [X1]', [
      { label: 'IP address', get: () => d.ip, set: v => { if (!/^\d{1,3}(\.\d{1,3}){3}$/.test(v)) return FT.ui.alert('Invalid IP address.'); d.ip = v; APP.commit('IP'); } },
      { label: 'Subnet mask', get: () => d.subnet || '255.255.255.0', set: v => { d.subnet = v; APP.commit('Subnet'); } },
      { label: 'Subnet', type: 'ro', get: () => d.networked ? 'PN/IE_1' : 'Not networked' }])];
    if (d.kind === 'plc') {
      if (d.io.di || d.io.dq) groups.push(c('DI ' + d.io.di + '/DQ ' + d.io.dq, [
        { label: 'Input start address', type: 'number', get: () => d.io.diStart, set: v => { d.io.diStart = Math.max(0, v | 0); APP.commit('I/O'); } },
        { label: 'Output start address', type: 'number', get: () => d.io.dqStart, set: v => { d.io.dqStart = Math.max(0, v | 0); APP.commit('I/O'); } }]));
      if (d.io.ai) groups.push(c('AI ' + d.io.ai, [{ label: 'Input start address', type: 'number', get: () => d.io.aiStart, set: v => { d.io.aiStart = Math.max(0, v | 0) & ~1; APP.commit('I/O'); } }, { label: 'Measuring range', type: 'ro', value: '0..10 V  =  0..27648' }]));
      groups.push(c('System and clock memory', [
        { type: 'head', label: 'System memory bits' },
        { label: 'Enable the use of system memory byte', type: 'check', get: () => d.sysMem.on, set: v => { d.sysMem.on = v; APP.commit('System memory'); } },
        { label: 'Address of system memory byte (MBx)', type: 'number', get: () => d.sysMem.byte, set: v => { d.sysMem.byte = v | 0; APP.commit('System memory'); } },
        { label: 'First cycle', type: 'ro', get: () => `%M${d.sysMem.byte}.0 (FirstScan)` }, { label: 'Always 1 (high)', type: 'ro', get: () => `%M${d.sysMem.byte}.2 (AlwaysTRUE)` }, { label: 'Always 0 (low)', type: 'ro', get: () => `%M${d.sysMem.byte}.3 (AlwaysFALSE)` },
        { type: 'head', label: 'Clock memory bits' },
        { label: 'Enable the use of clock memory byte', type: 'check', get: () => d.clockMem.on, set: v => { d.clockMem.on = v; APP.commit('Clock memory'); } },
        { label: 'Address of clock memory byte (MBx)', type: 'number', get: () => d.clockMem.byte, set: v => { d.clockMem.byte = v | 0; APP.commit('Clock memory'); } },
        { label: '10 Hz / 5 Hz / 2.5 Hz / 2 Hz', type: 'ro', get: () => `%M${d.clockMem.byte}.0 / .1 / .2 / .3` }, { label: '1.25 Hz / 1 Hz / 0.625 Hz / 0.5 Hz', type: 'ro', get: () => `%M${d.clockMem.byte}.4 / .5 / .6 / .7` },
        { label: '', type: 'custom', el: h('button', { class: 'btn small', onclick: () => ED.devcfg.addSysTags(d) }, 'Create tags for system/clock bits') }]));
      groups.push(c('Cycle', [{ label: 'Maximum cycle time (ms)', type: 'number', get: () => d.cycleMax || 150, set: v => { d.cycleMax = Math.max(1, v | 0); APP.commit('Cycle'); } }]));
    } else {
      groups.push(c('Display', [{ label: 'Resolution', type: 'ro', get: () => `${d.w} x ${d.h}` }, { label: 'Function keys', type: 'ro', get: () => d.keys }]));
    }
    return { title: M.devLabel(d) + ' - Properties', groups };
  },
  addSysTags(d) {
    const tt = d.tagTables[0]; let n = 0;
    const add = (name, addr) => { if (M.findTag(d, name) || M.findTagByAddr(d, addr)) return; tt.tags.push({ id: FT.uid(), name, type: 'Bool', addr, retain: false, hmiAccess: true, hmiWrite: true, hmiVisible: true, comment: 'System/clock memory' }); n++; };
    if (d.sysMem.on) { const b = d.sysMem.byte; add('FirstScan', `%M${b}.0`); add('DiagStatusUpdate', `%M${b}.1`); add('AlwaysTRUE', `%M${b}.2`); add('AlwaysFALSE', `%M${b}.3`); }
    if (d.clockMem.on) { const b = d.clockMem.byte; ['Clock_10Hz', 'Clock_5Hz', 'Clock_2.5Hz', 'Clock_2Hz', 'Clock_1.25Hz', 'Clock_1Hz', 'Clock_0.625Hz', 'Clock_0.5Hz'].forEach((nm, i) => add(nm.replace('.', '_'), `%M${b}.${i}`)); }
    APP.commit('System tags'); APP.status(`${n} tag(s) added to the default tag table.`, n ? 'ok' : 'info');
  },
};

/* ======================= Network view ======================= */
ED.netview = {
  title: () => 'Devices & networks', icon: () => 'network', crumbs: () => ['Devices & networks'],
  mount(ed) { ed.subs = h('div', { class: 'subtabs' }); ed.body = h('div', { class: 'ed-body' }); ed.el.append(ed.subs, ed.body); ED.netview.refresh(ed); },
  refresh(ed) {
    const p = APP.project;
    ed.subs.innerHTML = '';
    ['Topology view', 'Network view', 'Device view'].forEach(t => ed.subs.append(h('div', { class: 'subtab' + (t === 'Network view' ? ' active' : '') }, t)));
    ed.body.innerHTML = '';
    const canvas = h('div', { class: 'dev-canvas', style: { minHeight: '500px' } });
    const svg = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
    svg.setAttribute('style', 'position:absolute;left:0;top:0;width:100%;height:100%;pointer-events:none');
    canvas.append(svg);
    p.devices.forEach((d, i) => { if (!d.pos) d.pos = { x: 40 + i * 220, y: 40 }; });
    const boxes = {};
    p.devices.forEach(d => {
      const box = h('div', { class: 'netdev', style: { left: d.pos.x + 'px', top: d.pos.y + 'px' } }, h('div', { class: 'n' }, d.name), h('div', { class: 'm' }, d.model), h('div', { class: 'm' }, d.kind === 'plc' ? 'PLC' : 'HMI'), h('div', { class: 'port', title: 'Drag to another device to connect it to the PN/IE subnet' }));
      box.onmousedown = e => {
        if (e.target.classList.contains('port')) {
          e.stopPropagation();
          FT.ui.drag(e, { label: 'PN/IE_1', icon: 'network', onDrop: tg => { const b2 = tg && tg.closest('.netdev'); const d2 = b2 && p.devices.find(x => boxes[x.id] === b2); if (d2 && d2 !== d) { d.networked = d2.networked = true; if (d.kind !== d2.kind) { const hm = d.kind === 'hmi' ? d : d2, pl = d.kind === 'plc' ? d : d2; FT.hmi.ensureConnection(hm, pl); } APP.commit('Network'); APP.status(`${d.name} and ${d2.name} connected to PN/IE_1.`); } } });
          return;
        }
        SH().select(ED.devcfg.selection(d));
        const sx = e.clientX - d.pos.x, sy = e.clientY - d.pos.y; let moved = false;
        const mv = ev => { moved = true; d.pos.x = Math.max(0, ev.clientX - sx); d.pos.y = Math.max(0, ev.clientY - sy); box.style.left = d.pos.x + 'px'; box.style.top = d.pos.y + 'px'; lines(); };
        const up = () => { removeEventListener('mousemove', mv); removeEventListener('mouseup', up); if (moved) APP.commit('Move device', ed); };
        addEventListener('mousemove', mv); addEventListener('mouseup', up);
      };
      box.ondblclick = () => SH().openEditor('devcfg', d.id);
      boxes[d.id] = box; canvas.append(box);
    });
    const lines = () => {
      let s = '';
      const nd = p.devices.filter(d => d.networked);
      if (nd.length > 1) {
        const ys = Math.max(...nd.map(d => d.pos.y)) + 110;
        const xs = nd.map(d => d.pos.x + 26);
        s += `<line x1="${Math.min(...xs)}" y1="${ys}" x2="${Math.max(...xs)}" y2="${ys}" stroke="#19a019" stroke-width="4"/>`;
        nd.forEach(d => { s += `<line x1="${d.pos.x + 26}" y1="${d.pos.y + 72}" x2="${d.pos.x + 26}" y2="${ys}" stroke="#19a019" stroke-width="3"/>`; });
        s += `<text x="${Math.max(...xs) + 6}" y="${ys + 4}" font-size="11" fill="#19a019">PN/IE_1</text>`;
      }
      for (const hm of M.hmis(p)) for (const c of hm.connections) {
        const pl = M.dev(p, c.plcId); if (!pl) continue;
        s += `<line x1="${hm.pos.x + 75}" y1="${hm.pos.y + 30}" x2="${pl.pos.x + 75}" y2="${pl.pos.y + 30}" stroke="#2c74c9" stroke-width="2" stroke-dasharray="6 4"/>`;
        s += `<text x="${(hm.pos.x + pl.pos.x) / 2 + 75}" y="${Math.min(hm.pos.y, pl.pos.y) - 8}" font-size="11" fill="#2c74c9" text-anchor="middle">${FT.esc(c.name)}</text>`;
      }
      svg.innerHTML = s;
    };
    lines();
    ed.body.append(canvas, h('div', { class: 'hint', style: { position: 'absolute', bottom: '6px', left: '10px' } }, 'Drag the green port of a device onto another device to network them. HMI connections are shown dashed. Double-click a device to open its device view.'));
  },
};

/* ======================= Online & diagnostics ======================= */
ED.diag = {
  exists: ed => !!ed.dev(), title: ed => ed.dev().name + ' - Online & diagnostics', icon: () => 'diag', crumbs: () => ['Online & diagnostics'],
  taskcards: () => ['testing', 'tasks'],
  mount(ed) { ed.body = h('div', { class: 'ed-body', style: { padding: '14px' } }); ed.el.append(ed.body); ED.diag.refresh(ed); },
  refresh(ed) {
    const d = ed.dev(), sim = FT.plc.sims[d.id], on = FT.plc.isOnline(d.id);
    ed.body.innerHTML = '';
    ed.body.append(h('h3', { style: { color: '#0d4a55', margin: '0 0 10px' } }, 'Online access'),
      h('div', { class: 'frm' }, h('label', null, 'Status'), h('div', { style: { display: 'flex', gap: '6px', alignItems: 'center' } }, FT.iconEl(on ? 'same' : 'offl'), on ? 'Online' : 'Offline'),
        h('label', null, 'Type of PG/PC interface'), h('span', null, 'PN/IE'), h('label', null, 'PG/PC interface'), h('span', null, 'PLCSIM'),
        h('span'), h('div', { style: { display: 'flex', gap: '6px' } }, h('button', { class: 'btn', onclick: () => on ? FT.plc.goOffline(d) : FT.plc.goOnline(d) }, on ? 'Go offline' : 'Go online'), !sim ? h('button', { class: 'btn', onclick: () => FT.plc.startSim(d) }, 'Start simulation') : null)));
    if (!on) return;
    ed.st = h('div', { class: 'frm' });
    ed.buf = h('table', { class: 'dl-table', style: { background: '#fff' } });
    ed.body.append(h('h3', { style: { color: '#0d4a55' } }, 'Diagnostics'), ed.st, h('h3', { style: { color: '#0d4a55' } }, 'Diagnostics buffer'), ed.buf);
    ED.diag.tick(ed);
  },
  tick(ed) {
    const d = ed.dev(), sim = FT.plc.sims[d.id];
    if (!ed.st || !sim || !FT.plc.isOnline(d.id)) return;
    ed.st.innerHTML = '';
    [['Operating mode', sim.state + (sim.error ? ' (error)' : '')], ['CPU', d.model], ['Cycle time (current)', sim.cyc.last.toFixed(3) + ' ms'], ['Cycle time (longest)', sim.cyc.max.toFixed(3) + ' ms'], ['Scans since RUN', sim.scan], ['Program loaded', sim.prog ? `yes, ${sim.prog.blocks.length} blocks` : 'no']].forEach(([a, b]) => ed.st.append(h('label', null, a), h('span', null, String(b))));
    if (ed._diagLen !== sim.diag.length + ':' + (sim.diag[0] && sim.diag[0].time)) {
      ed._diagLen = sim.diag.length + ':' + (sim.diag[0] && sim.diag[0].time);
      ed.buf.innerHTML = '';
      ed.buf.append(h('tr', null, h('th', null, 'No.'), h('th', null, 'Date and time'), h('th', null, 'Event')));
      sim.diag.forEach((x, i) => ed.buf.append(h('tr', null, h('td', null, String(i + 1)), h('td', null, x.time.toLocaleString()), h('td', null, h('span', { html: FT.icon(x.type === 'err' ? 'err' : x.type === 'warn' ? 'warn' : 'info') }), ' ', x.text))));
    }
  },
  online(ed) { ED.diag.refresh(ed); },
};
})();
