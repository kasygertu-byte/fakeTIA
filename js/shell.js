/* FakeTIA shell: portal view, project view chrome, tree, editors, inspector, task cards, dialogs, boot */
(function () {
'use strict';
const FT = window.FT, h = FT.h, M = FT.model, APP = FT.app;
const SH = FT.shell = { editors: [], active: null, expanded: new Set(['proj']), treeSel: null, sel: null, tcActive: null, inspTab: 'Properties', inspSub: null, inspGroup: null };
const $ = id => document.getElementById(id);
const proj = () => APP.project;

/* =================== Editors framework =================== */
SH.openEditor = function (type, devId, objId, opt = {}) {
  const key = `${type}:${devId || ''}:${objId || ''}`;
  let ed = SH.editors.find(e => e.key === key);
  if (!ed) {
    const def = FT.ED[type];
    if (!def) return;
    ed = { key, type, devId, objId, def, state: {}, el: h('div', { class: 'editor hidden' }) };
    ed.dev = () => M.dev(proj(), ed.devId);
    ed.obj = () => def.obj ? def.obj(ed) : null;
    SH.editors.push(ed);
    $('workarea').append(ed.el);
    def.mount(ed);
  }
  SH.activate(ed);
  if (opt.after) opt.after(ed);
  return ed;
};
SH.activate = function (ed) {
  if (SH.active && SH.active !== ed) { SH.active.el.classList.add('hidden'); SH.active.def.hide && SH.active.def.hide(SH.active); }
  SH.active = ed;
  if (ed) {
    ed.el.classList.remove('hidden');
    if (ed.rev !== APP.rev) refreshEd(ed);
    ed.def.show && ed.def.show(ed);
  }
  SH.renderEdHead(ed);
  SH.renderStatusBar(); SH.renderTaskcards(); renderWaEmpty();
};
SH.closeEditor = function (ed) {
  ed.def.destroy && ed.def.destroy(ed);
  ed.el.remove();
  SH.editors = SH.editors.filter(e => e !== ed);
  if (SH.active === ed) { SH.active = null; SH.activate(SH.editors[SH.editors.length - 1] || null); }
  else SH.renderStatusBar();
};
SH.closeAll = function () { SH.editors.slice().forEach(SH.closeEditor); };
function refreshEd(ed) {
  if (ed.def.exists && !ed.def.exists(ed)) { SH.closeEditor(ed); return; }
  ed.rev = APP.rev;
  ed.def.refresh ? ed.def.refresh(ed) : (ed.el.innerHTML = '', ed.def.mount(ed));
  SH.renderEdHead(ed);
}
SH.refreshEd = refreshEd;
function renderWaEmpty() {
  let e = $('workarea').querySelector('.wa-empty');
  if (!SH.active) { if (!e) $('workarea').append(h('div', { class: 'wa-empty' }, 'Double-click an object in the project tree to open it.')); }
  else if (e) e.remove();
}
// Editor head (breadcrumb + online color)
SH.renderEdHead = function (ed) {
  if (!ed) return;
  let head = ed.el.querySelector(':scope > .ed-head');
  if (!head) { head = h('div', { class: 'ed-head' }); ed.el.prepend(head); }
  head.innerHTML = '';
  const crumbs = ed.def.crumbs ? ed.def.crumbs(ed) : [];
  const dev = ed.dev();
  const parts = [proj().name, ...(dev ? [M.devLabel(dev)] : []), ...crumbs];
  parts.forEach((p, i) => { if (i) head.append(h('span', { class: 'crumb-sep' }, '▸')); head.append(h('span', null, p)); });
  head.classList.toggle('online', !!(dev && FT.plc.isOnline(dev.id)));
  head.append(h('span', { class: 'x', title: 'Close', onclick: () => SH.closeEditor(ed) }, '✕'));
};

/* =================== Selection / Inspector =================== */
SH.select = function (sel) { SH.sel = sel; if (!sel || SH.inspTab !== 'Properties') { SH.renderInspector(); return; } SH.inspSub = null; SH.inspGroup = null; SH.renderInspector(); };
SH.renderInspector = function () {
  const el = $('inspector'); if (!el) return;
  el.innerHTML = '';
  const sel = SH.sel;
  const tabs = h('div', { class: 'insp-tabs' });
  [['Properties', 'props'], ['Info', 'info'], ['Diagnostics', 'diag']].forEach(([t, ic]) => {
    tabs.append(h('div', { class: 'insp-tab' + (SH.inspTab === t ? ' active' : ''), onclick: () => { SH.inspTab = t; SH.inspSub = null; SH.renderInspector(); } }, FT.iconEl(ic), t));
  });
  el.append(h('div', { class: 'insp-head' }, h('span', { class: 'obj' }, sel ? sel.title : ''), tabs));
  let subs = [];
  if (SH.inspTab === 'Properties') subs = sel ? (sel.subtabs || [{ name: 'General', groups: sel.groups || [] }]) : [];
  else if (SH.inspTab === 'Info') subs = [{ name: 'General', info: 'general' }, { name: 'Compile', info: 'compile' }];
  else subs = [{ name: 'Device information', info: 'devinfo' }];
  const cur = subs.find(s => s.name === SH.inspSub) || (SH.inspTab === 'Info' && SH.inspSub == null && FT.plc._lastCompileShown ? subs[1] : subs[0]);
  if (subs.length) {
    const st = h('div', { class: 'subtabs' });
    subs.forEach(s => st.append(h('div', { class: 'subtab' + (s === cur ? ' active' : ''), onclick: () => { SH.inspSub = s.name; SH.inspGroup = null; SH.renderInspector(); } }, s.name)));
    el.append(st);
  }
  const body = h('div', { class: 'insp-body' });
  el.append(body);
  if (!cur) { body.append(h('div', { class: 'insp-form hint' }, 'Select an object to display its properties.')); return; }
  if (cur.info) { body.append(renderInfo(cur.info)); return; }
  const groups = cur.groups || [];
  if (!groups.length) { body.append(h('div', { class: 'insp-form hint' }, 'No properties.')); return; }
  const g = groups.find(x => x.name === SH.inspGroup) || groups[0];
  if (groups.length > 1) {
    const gl = h('div', { class: 'insp-groups' });
    groups.forEach(x => gl.append(h('div', { class: 'insp-group' + (x === g ? ' active' : ''), onclick: () => { SH.inspGroup = x.name; SH.renderInspector(); } }, x.name)));
    body.append(gl);
  }
  const form = h('div', { class: 'insp-form' });
  form.append(h('h4', null, g.name));
  g.render(form);
  body.append(form);
};
SH.refreshInspector = () => SH.renderInspector();
function renderInfo(kind) {
  const wrap = h('div', { class: 'insp-form', style: { padding: 0 } });
  if (kind === 'general') {
    const t = h('table', { class: 'msgs' }, h('tr', null, h('th', null, ''), h('th', null, 'Message'), h('th', null, 'Date'), h('th', null, 'Time')));
    APP.messages.slice().reverse().forEach(m => t.append(h('tr', null, h('td', { class: 'ic', html: FT.icon(m.type === 'ok' ? 'ok' : m.type) }), h('td', null, m.msg), h('td', null, m.time.toLocaleDateString()), h('td', null, m.time.toLocaleTimeString()))));
    wrap.append(t);
  } else if (kind === 'compile') {
    const last = Object.values(Object.assign({}, FT.plc.lastCompile, FT.hmi && FT.hmi.lastCompile || {})).sort((a, b) => b.time - a.time)[0];
    if (!last) { wrap.append(h('div', { class: 'hint', style: { padding: '8px' } }, 'No compilation yet. Use the "Compile" toolbar button (Ctrl+B).')); return wrap; }
    const t = h('table', { class: 'msgs' }, h('tr', null, h('th', null, ''), h('th', null, 'Path'), h('th', null, 'Description'), h('th', null, 'Go to')));
    last.msgs.forEach(m => {
      const tr = h('tr', { class: m.go ? 'link' : '' }, h('td', { class: 'ic', html: FT.icon(m.type === 'ok' ? 'ok' : m.type) }), h('td', null, m.path), h('td', null, m.text), h('td', null, m.go ? '↗' : ''));
      if (m.go) tr.ondblclick = tr.onclick = () => SH.goTo(last.prog ? last.prog.id : null, m.go);
      t.append(tr);
    });
    wrap.append(t);
  } else {
    const t = h('table', { class: 'msgs' }, h('tr', null, h('th', null, ''), h('th', null, 'Device'), h('th', null, 'Status'), h('th', null, 'Details')));
    for (const d of M.plcs(proj())) {
      const sim = FT.plc.sims[d.id];
      t.append(h('tr', null, h('td', { class: 'ic', html: FT.icon(sim ? (sim.error ? 'err' : 'ok') : 'offl') }), h('td', null, d.name),
        h('td', null, sim ? (FT.plc.isOnline(d.id) ? 'Online' : 'Simulation running (offline)') : 'Offline'),
        h('td', null, sim ? `Operating mode: ${sim.state}${sim.error ? ' (error)' : ''}` : '')));
      if (sim) sim.diag.slice(0, 8).forEach(x => t.append(h('tr', null, h('td', { class: 'ic', html: FT.icon(x.type === 'err' ? 'err' : 'info') }), h('td'), h('td', null, x.time.toLocaleTimeString()), h('td', null, x.text))));
    }
    wrap.append(t);
  }
  return wrap;
}
SH.showInfo = function (sub) { SH.inspTab = 'Info'; SH.inspSub = sub; SH.renderInspector(); };
SH.goTo = function (devId, go) {
  const p = proj();
  let dev = M.dev(p, devId);
  if (!dev) dev = p.devices.find(d => (d.blocks || []).some(b => b.id === go.id) || (d.tagTables || []).some(t => t.id === go.id));
  if (!dev) return;
  if (go.kind === 'block') { const b = M.block(dev, go.id); if (b) SH.openBlock(dev, b, { net: go.net, line: go.line }); }
  if (go.kind === 'tags') SH.openEditor('tags', dev.id, go.id);
  if (go.kind === 'screen') SH.openEditor('screen', dev.id, go.id);
  if (go.kind === 'hmitags') SH.openEditor('hmitags', dev.id, go.id);
};
SH.openBlock = function (dev, b, opt = {}) {
  const type = b.type === 'DB' ? 'db' : (b.lang === 'SCL' ? 'scl' : 'lad');
  SH.openEditor(type, dev.id, b.id, { after: ed => { if (opt.net && ed.def.focusNet) ed.def.focusNet(ed, opt.net); if (opt.line && ed.def.focusLine) ed.def.focusLine(ed, opt.line); } });
};

/* =================== Project tree =================== */
function treeNodes() {
  const p = proj(); if (!p) return [];
  const kids = [{ key: 'adddev', label: 'Add new device', icon: 'add', open: () => SH.addDeviceDialog() },
    { key: 'devnet', label: 'Devices & networks', icon: 'network', open: () => SH.openEditor('netview') }];
  for (const d of p.devices) kids.push(d.kind === 'plc' ? plcNode(d) : hmiNode(d));
  kids.push({ key: 'common', label: 'Common data', icon: 'folder', kids: [] }, { key: 'docset', label: 'Documentation settings', icon: 'folder', kids: [] }, { key: 'lang', label: 'Languages & resources', icon: 'globe', kids: [] });
  return [{ key: 'proj', label: p.name, icon: 'project', kids, sel: () => SH.select(projSel()), ctx: () => [{ label: 'Rename', action: () => renameNode('proj') }, { label: 'Properties...', action: () => SH.select(projSel()) }] },
    { key: 'onacc', label: 'Online access', icon: 'plug', kids: [{ key: 'plcsim', label: 'PLCSIM (virtual Ethernet adapter)', icon: 'simstart', open: () => SH.accessibleDevices() }] },
    { key: 'card', label: 'Card Reader/USB memory', icon: 'card', kids: [] }];
}
function devCtx(d) {
  return [{ label: 'Open', action: () => SH.openEditor('devcfg', d.id) },
    { label: 'Rename', sc: 'F2', action: () => renameNode('dev:' + d.id) },
    { label: 'Delete', sc: 'Del', icon: 'del', action: () => SH.deleteDevice(d) }, '-',
    d.kind === 'plc' ? { label: 'Compile', icon: 'compile', sc: 'Ctrl+B', action: () => FT.cmd.compile(d) } : { label: 'Compile', icon: 'compile', action: () => FT.cmd.compile(d) },
    d.kind === 'plc' ? { label: 'Download to device', icon: 'download', sc: 'Ctrl+L', action: () => FT.plc.download(d) } : null,
    { label: 'Start simulation', icon: 'simstart', sc: 'Ctrl+Shift+X', action: () => FT.cmd.simStart(d) },
    d.kind === 'plc' ? { label: 'Go online', icon: 'online', sc: 'Ctrl+K', action: () => FT.plc.goOnline(d) } : null,
    d.kind === 'plc' ? { label: 'Go offline', icon: 'offline', sc: 'Ctrl+M', action: () => FT.plc.goOffline(d) } : null,
    '-', { label: 'Properties', icon: 'props', action: () => SH.select(devSel(d)) }];
}
function onlineDot(d) { const sim = FT.plc.sims[d.id]; if (!FT.plc.isOnline(d.id)) return null; return sim && sim.error ? 'err' : 'same'; }
function plcNode(d) {
  const bl = d.blocks.filter(b => !b.system).sort((a, b) => ('OB FB FC DB'.indexOf(a.type) - 'OB FB FC DB'.indexOf(b.type)) || a.number - b.number);
  const sysb = d.blocks.filter(b => b.system);
  const blockNode = b => ({
    key: 'blk:' + b.id, label: M.blockLabel(b), icon: b.type.toLowerCase(), devId: d.id, status: FT.plc.blockState(d, b),
    open: () => SH.openBlock(d, b), sel: () => SH.select(blockSel(d, b)), rename: v => { b.name = v; },
    drag: { label: M.blockLabel(b), icon: b.type.toLowerCase(), data: { kind: 'block', devId: d.id, id: b.id } },
    ctx: () => [{ label: 'Open', action: () => SH.openBlock(d, b) }, { label: 'Rename', sc: 'F2', action: () => renameNode('blk:' + b.id) },
      { label: 'Delete', icon: 'del', sc: 'Del', disabled: b.type === 'OB' && b.number === 1 && d.blocks.filter(x => x.obKind === 'ProgramCycle').length === 1 && false, action: () => SH.deleteBlock(d, b) },
      '-', { label: 'Compile', icon: 'compile', action: () => FT.cmd.compile(d) }, { label: 'Properties', icon: 'props', action: () => SH.select(blockSel(d, b)) }]
  });
  const tables = d.tagTables.map(t => ({ key: 'tt:' + t.id, label: `${t.name} [${t.tags.length}]`, icon: 'tags', devId: d.id, open: () => SH.openEditor('tags', d.id, t.id),
    rename: t.name === 'Default tag table' ? null : v => { t.name = v; },
    ctx: () => [{ label: 'Open', action: () => SH.openEditor('tags', d.id, t.id) }, { label: 'Rename', disabled: t.name === 'Default tag table', action: () => renameNode('tt:' + t.id) },
      { label: 'Delete', icon: 'del', disabled: t.name === 'Default tag table', action: () => { if (t.tags.length && !confirm('Delete tag table with ' + t.tags.length + ' tags?')) return; d.tagTables = d.tagTables.filter(x => x !== t); APP.commit('Delete tag table'); } }] }));
  return {
    key: 'dev:' + d.id, label: M.devLabel(d), icon: 'plc', devId: d.id, status: onlineDot(d), sel: () => SH.select(devSel(d)), rename: v => { d.name = v; }, ctx: () => devCtx(d),
    kids: [
      { key: 'devcfg:' + d.id, label: 'Device configuration', icon: 'devcfg', devId: d.id, open: () => SH.openEditor('devcfg', d.id) },
      { key: 'diag:' + d.id, label: 'Online & diagnostics', icon: 'diag', devId: d.id, open: () => SH.openEditor('diag', d.id) },
      { key: 'blocks:' + d.id, label: 'Program blocks', icon: 'folder', devId: d.id, kids: [
        { key: 'addblk:' + d.id, label: 'Add new block', icon: 'add', devId: d.id, open: () => SH.addBlockDialog(d) },
        ...bl.map(blockNode),
        ...(sysb.length ? [{ key: 'sysb:' + d.id, label: 'System blocks', icon: 'folder', kids: [{ key: 'pres:' + d.id, label: 'Program resources', icon: 'folder', kids: sysb.map(blockNode) }] }] : [])],
        ctx: () => [{ label: 'Add new block', icon: 'add', action: () => SH.addBlockDialog(d) }, { label: 'Compile', icon: 'compile', action: () => FT.cmd.compile(d) }] },
      { key: 'tech:' + d.id, label: 'Technology objects', icon: 'folder', kids: [] },
      { key: 'tags:' + d.id, label: 'PLC tags', icon: 'folder', devId: d.id, kids: [
        { key: 'alltags:' + d.id, label: 'Show all tags', icon: 'tags', devId: d.id, open: () => SH.openEditor('tags', d.id, '*') },
        { key: 'addtt:' + d.id, label: 'Add new tag table', icon: 'add', devId: d.id, open: () => { const t = { id: FT.uid(), name: M.uniqueName(d.tagTables.map(x => x.name), 'Tag table_1'), tags: [], consts: [] }; d.tagTables.push(t); APP.commit('Add tag table'); SH.openEditor('tags', d.id, t.id); } },
        ...tables] },
      { key: 'wt:' + d.id, label: 'Watch and force tables', icon: 'folder', devId: d.id, kids: [
        { key: 'addwt:' + d.id, label: 'Add new watch table', icon: 'add', devId: d.id, open: () => { const w = { id: FT.uid(), name: M.uniqueName(d.watchTables.map(x => x.name), 'Watch table_1'), rows: [] }; d.watchTables.push(w); APP.commit('Add watch table'); SH.openEditor('watch', d.id, w.id); } },
        ...d.watchTables.map(w => ({ key: 'wtab:' + w.id, label: w.name, icon: 'watch', devId: d.id, open: () => SH.openEditor('watch', d.id, w.id), rename: v => { w.name = v; },
          ctx: () => [{ label: 'Open', action: () => SH.openEditor('watch', d.id, w.id) }, { label: 'Rename', action: () => renameNode('wtab:' + w.id) }, { label: 'Delete', icon: 'del', action: () => { d.watchTables = d.watchTables.filter(x => x !== w); APP.commit('Delete watch table'); } }] }))] },
    ]
  };
}
function hmiNode(d) {
  return {
    key: 'dev:' + d.id, label: M.devLabel(d), icon: 'hmi', devId: d.id, sel: () => SH.select(devSel(d)), rename: v => { d.name = v; }, ctx: () => devCtx(d),
    kids: [
      { key: 'devcfg:' + d.id, label: 'Device configuration', icon: 'devcfg', devId: d.id, open: () => SH.openEditor('devcfg', d.id) },
      { key: 'rts:' + d.id, label: 'Runtime settings', icon: 'gear', devId: d.id, open: () => SH.openEditor('rtset', d.id) },
      { key: 'screens:' + d.id, label: 'Screens', icon: 'folder', devId: d.id, kids: [
        { key: 'addscr:' + d.id, label: 'Add new screen', icon: 'add', devId: d.id, open: () => FT.hmi.addScreen(d) },
        ...d.screens.map(s => ({ key: 'scr:' + s.id, label: s.name, icon: 'screen', devId: d.id, open: () => SH.openEditor('screen', d.id, s.id), rename: v => { s.name = v; },
          drag: { label: s.name, icon: 'screen', data: { kind: 'screen', devId: d.id, id: s.id } },
          ctx: () => [{ label: 'Open', action: () => SH.openEditor('screen', d.id, s.id) }, { label: 'Rename', action: () => renameNode('scr:' + s.id) },
            { label: 'Delete', icon: 'del', disabled: d.screens.length < 2, action: () => { d.screens = d.screens.filter(x => x !== s); if (d.startScreen === s.id) d.startScreen = d.screens[0].id; APP.commit('Delete screen'); } },
            { label: 'Define as start screen', action: () => { d.startScreen = s.id; APP.commit('Start screen'); } }] }))] },
      { key: 'htags:' + d.id, label: 'HMI tags', icon: 'folder', devId: d.id, kids: [
        { key: 'hall:' + d.id, label: 'Show all tags', icon: 'hmitags', devId: d.id, open: () => SH.openEditor('hmitags', d.id, '*') },
        ...d.tagTables.map(t => ({ key: 'htt:' + t.id, label: `${t.name} [${t.tags.length}]`, icon: 'hmitags', devId: d.id, open: () => SH.openEditor('hmitags', d.id, t.id) }))] },
      { key: 'conn:' + d.id, label: 'Connections', icon: 'conn', devId: d.id, open: () => SH.openEditor('hmiconn', d.id) },
      { key: 'alarms:' + d.id, label: 'HMI alarms', icon: 'alarm', devId: d.id, open: () => SH.openEditor('alarms', d.id) },
    ]
  };
}
let renaming = null;
function renameNode(key) { renaming = key; SH.renderTree(); }
SH.renderTree = function () {
  const el = $('tree'); if (!el) return;
  const st = el.scrollTop;
  el.innerHTML = '';
  const t = h('div', { class: 'tree' });
  const walk = (nodes, depth) => {
    for (const n of nodes) {
      const hasKids = n.kids && n.kids.length;
      const open = SH.expanded.has(n.key);
      const row = h('div', { class: 'tn' + (SH.treeSel === n.key ? ' sel' : ''), style: { paddingLeft: (4 + depth * 14) + 'px' } },
        h('span', { class: 'tw' }, hasKids ? (open ? '◢' : '▷') : ''),
        h('span', { class: 'ti', html: FT.icon(n.icon) }));
      if (renaming === n.key && n.rename) {
        const inp = h('input', { type: 'text', value: n.label.replace(/ \[.*\]$/, '') });
        const done = ok => { if (renaming !== n.key) return; renaming = null; if (ok && inp.value.trim()) { n.rename(inp.value.trim()); APP.commit('Rename'); } SH.renderTree(); };
        inp.onkeydown = e => { e.stopPropagation(); if (e.key === 'Enter') done(true); if (e.key === 'Escape') done(false); };
        inp.onblur = () => done(true);
        row.append(inp); setTimeout(() => { inp.focus(); inp.select(); }, 0);
      } else row.append(h('span', { class: 'tl' }, n.label));
      if (n.status) row.append(h('span', { class: 'ts', html: FT.icon(n.status) }));
      row.querySelector('.tw').onclick = e => { e.stopPropagation(); if (open) SH.expanded.delete(n.key); else SH.expanded.add(n.key); SH.renderTree(); };
      row.onmousedown = e => {
        if (e.button !== 0) return;
        SH.treeSel = n.key; SH.treeDev = n.devId || (n.key.startsWith('dev:') ? n.key.slice(4) : SH.treeDev);
        [...t.querySelectorAll('.tn.sel')].forEach(x => x.classList.remove('sel')); row.classList.add('sel');
        if (n.sel) n.sel();
        if (n.drag) FT.ui.drag(e, Object.assign({ onDrop: (tgt, x, y) => FT.bus.emit('treedrop', n.drag.data, tgt, x, y) }, n.drag));
      };
      row.ondblclick = () => { if (n.open) n.open(); else if (hasKids) { if (open) SH.expanded.delete(n.key); else SH.expanded.add(n.key); SH.renderTree(); } };
      row.oncontextmenu = e => { e.preventDefault(); SH.treeSel = n.key; SH.treeDev = n.devId || SH.treeDev; if (n.sel) n.sel(); if (n.ctx) FT.ui.menu(e.clientX, e.clientY, n.ctx()); };
      row._node = n;
      t.append(row);
      if (hasKids && open) walk(n.kids, depth + 1);
    }
  };
  walk(treeNodes(), 0);
  el.append(t);
  el.scrollTop = st;
  $('tree-panel').classList.toggle('online', FT.plc.online.size > 0);
  renderDetails();
};
function renderDetails() {
  const el = $('details'); if (!el) return;
  el.innerHTML = '';
  const row = document.querySelector('#tree .tn.sel');
  const n = row && row._node;
  if (!n) return;
  const d = M.dev(proj(), n.devId);
  let tags = [];
  if (n.key.startsWith('tt:') && d) { const tt = d.tagTables.find(x => 'tt:' + x.id === n.key); if (tt) tags = tt.tags.map(t => ({ name: t.name, info: t.addr, op: '"' + t.name + '"' })); }
  else if (n.key.startsWith('blk:') && d) { const b = M.block(d, n.key.slice(4)); if (b && b.type === 'DB') tags = M.instanceVars(d, b).map(v => ({ name: v.name, info: v.type, op: `"${b.name}".${v.name}` })); }
  const t = h('table', { class: 'msgs' }, h('tr', null, h('th', null, 'Name'), h('th', null, 'Address / Type')));
  tags.forEach(x => {
    const tr = h('tr', { class: 'link', title: 'Drag onto an operand' }, h('td', null, x.name), h('td', null, x.info));
    tr.onmousedown = e => FT.ui.drag(e, { label: x.op, icon: 'tags', onDrop: (tgt, cx, cy) => FT.bus.emit('treedrop', { kind: 'operand', op: x.op }, tgt, cx, cy) });
    t.append(tr);
  });
  if (!tags.length) el.append(h('div', { class: 'hint', style: { padding: '6px' } }, 'Select a tag table or data block in the project tree to list its tags here. Tags can be dragged onto operands.'));
  else el.append(t);
}

/* ---- property sheets for tree objects ---- */
function projSel() {
  const p = proj();
  return { title: p.name, groups: [{ name: 'General', render: el => el.append(FT.ui.form([
    { label: 'Name', get: () => p.name, set: v => { p.name = v; APP.commit('Rename project'); } },
    { label: 'Path', type: 'ro', get: () => p.path },
    { label: 'Author', get: () => p.author, set: v => { p.author = v; APP.commit('Author'); } },
    { label: 'Comment', type: 'textarea', get: () => p.comment, set: v => { p.comment = v; APP.commit('Comment'); } },
    { label: 'Created', type: 'ro', get: () => new Date(p.created).toLocaleString() },
    { label: 'Last change', type: 'ro', get: () => new Date(p.modified).toLocaleString() }])) }] };
}
function devSel(d) { return FT.ED.devcfg.selection(d); }
SH.devSel = devSel;
function blockSel(d, b) {
  return { title: M.blockLabel(b), groups: [
    { name: 'General', render: el => el.append(FT.ui.form([
      { label: 'Name', get: () => b.name, set: v => { if (M.blockByName(d, v) && M.blockByName(d, v) !== b) return FT.ui.alert('The name is already used.'); b.name = v; APP.commit('Rename block'); } },
      { label: 'Type', type: 'ro', get: () => ({ OB: 'Organization block', FB: 'Function block', FC: 'Function', DB: b.instanceOf ? 'Instance DB' : 'Global DB' })[b.type] },
      { label: 'Number', type: 'number', get: () => b.number, set: v => { if (d.blocks.some(x => x !== b && x.type === b.type && x.number === v)) return FT.ui.alert('This number is already used.'); b.number = v; APP.commit('Block number'); } },
      { label: 'Language', type: 'ro', get: () => b.lang },
      b.type === 'OB' ? { label: 'Event class', type: 'ro', get: () => ({ ProgramCycle: 'Program cycle', Startup: 'Startup', CyclicInterrupt: 'Cyclic interrupt' })[b.obKind] } : null,
      b.obKind === 'CyclicInterrupt' ? { label: 'Cycle time (ms)', type: 'number', get: () => b.cycleTime, set: v => { b.cycleTime = Math.max(1, v); APP.commit('Cycle time'); } } : null,
      { label: 'Title', get: () => b.title, set: v => { b.title = v; APP.commit('Title'); } },
      { label: 'Comment', type: 'textarea', get: () => b.comment, set: v => { b.comment = v; APP.commit('Comment'); } }].filter(Boolean))) }] };
}
SH.blockSel = blockSel;

/* =================== Devices & blocks management =================== */
SH.deleteDevice = async function (d) {
  if (!await FT.ui.confirm(`Do you really want to delete "${d.name}"?`)) return;
  FT.plc.stopSim && FT.plc.sims[d.id] && FT.plc.stopSim(d);
  const p = proj();
  p.devices = p.devices.filter(x => x !== d);
  for (const hm of M.hmis(p)) hm.connections = hm.connections.filter(c => c.plcId !== d.id);
  APP.commit('Delete device');
};
SH.deleteBlock = async function (d, b) {
  if (!await FT.ui.confirm(`Do you really want to delete "${M.blockLabel(b)}"?`)) return;
  d.blocks = d.blocks.filter(x => x !== b);
  APP.commit('Delete block');
};
SH.addDeviceDialog = function (initialKind = 'plc', after) {
  const p = proj();
  let kind = initialKind, selItem = null;
  const nameInp = h('input', { type: 'text', style: { width: '200px' } });
  const ctree = h('div', { class: 'ctree' });
  const info = h('div', { class: 'cinfo' });
  const cats = h('div', { class: 'cats' });
  const connSel = h('select');
  const setKind = k => {
    kind = k; selItem = null;
    nameInp.value = M.uniqueName(M.devNames(p), k === 'plc' ? 'PLC_1' : 'HMI_1');
    [...cats.children].forEach(c => c.classList.toggle('active', c.dataset.k === k));
    renderCat(); renderInfo();
  };
  [['plc', 'Controllers', 'cat_ctrl'], ['hmi', 'HMI', 'hmi']].forEach(([k, l, ic]) => {
    const c = h('div', { class: 'cat', 'data-k': k, onclick: () => setKind(k) }, FT.iconEl(ic, 32), l); cats.append(c);
  });
  cats.append(h('div', { class: 'cat', style: { opacity: .45 } }, FT.iconEl('devcfg', 32), 'PC systems'), h('div', { class: 'cat', style: { opacity: .45 } }, FT.iconEl('gear', 32), 'Drives'));
  const renderCat = () => {
    ctree.innerHTML = '';
    const groups = FT.catalog[kind];
    let lastG = null;
    for (const g of groups) {
      if (g.group !== lastG) { ctree.append(h('div', { class: 'tn' }, h('span', { class: 'tw' }, '◢'), h('span', { class: 'ti', html: FT.icon('folder') }), g.group)); lastG = g.group; }
      ctree.append(h('div', { class: 'tn', style: { paddingLeft: '18px' } }, h('span', { class: 'tw' }, '◢'), h('span', { class: 'ti', html: FT.icon('folder') }), g.sub));
      for (const it of g.items) {
        const r = h('div', { class: 'tn' + (selItem === it ? ' sel' : ''), style: { paddingLeft: '32px' } }, h('span', { class: 'tw' }), h('span', { class: 'ti', html: FT.icon(kind === 'plc' ? 'plc' : 'hmi') }), it.model);
        r.onclick = () => { selItem = it; renderCat(); renderInfo(); };
        r.ondblclick = () => { selItem = it; ok(); dlg.close(); };
        ctree.append(r);
      }
    }
  };
  const renderInfo = () => {
    info.innerHTML = '';
    info.append(h('div', { class: 'frm', style: { gridTemplateColumns: '90px 1fr' } }, h('label', null, 'Device name:'), nameInp));
    if (!selItem) { info.append(h('div', { class: 'pic' }, h('span', { class: 'hint' }, 'Select a device in the catalog'))); return; }
    info.append(h('div', { class: 'pic', html: kind === 'plc' ? FT.ED.devcfg.plcSvg({ model: selItem.model, io: selItem }, 0.75) : FT.ED.devcfg.hmiSvg(selItem, 0.3) }));
    info.append(h('div', { class: 'frm', style: { gridTemplateColumns: '90px 1fr' } },
      h('label', null, 'Device:'), h('b', null, selItem.model),
      h('label', null, 'Article no.:'), h('span', null, selItem.order),
      h('label', null, 'Version:'), h('select', null, h('option', null, selItem.fw)),
      h('label', null, 'Description:'), h('span', { style: { lineHeight: 1.4 } }, selItem.desc)));
    if (kind === 'hmi') {
      connSel.innerHTML = '';
      connSel.append(h('option', { value: '' }, '(no connection)'));
      M.plcs(p).forEach((pl, i) => connSel.append(h('option', { value: pl.id, selected: i === 0 }, pl.name)));
      info.append(h('div', { class: 'frm', style: { gridTemplateColumns: '90px 1fr' } }, h('label', null, 'PLC connection:'), connSel));
    }
  };
  const ok = () => {
    if (!selItem) { FT.ui.alert('Select a device from the catalog.'); return false; }
    const nm = nameInp.value.trim() || undefined;
    if (nm && M.devNames(p).some(n => n.toLowerCase() === nm.toLowerCase())) { FT.ui.alert('A device with this name already exists.'); return false; }
    let d;
    if (kind === 'plc') d = M.newPlc(p, selItem, nm);
    else {
      d = M.newHmi(p, selItem, nm);
      if (connSel.value) FT.hmi.ensureConnection(d, M.dev(p, connSel.value));
    }
    SH.expanded.add('dev:' + d.id); if (kind === 'plc') SH.expanded.add('blocks:' + d.id); else SH.expanded.add('screens:' + d.id);
    APP.commit('Add device');
    APP.status(`Device ${d.name} [${d.model}] added.`);
    if (after) after(d); else SH.openEditor('devcfg', d.id);
  };
  const content = h('div', { class: 'adddev' }, cats, ctree, info);
  const dlg = FT.ui.window({ title: 'Add new device', modal: true, width: 860, content, buttons: [{ label: 'OK', primary: true, action: ok }, { label: 'Cancel' }] });
  setKind(kind);
  const first = FT.catalog[kind][0].items.find(x => /1214C DC/.test(x.model)) || FT.catalog[kind].flatMap(g => g.items).find(x => /KTP700/.test(x.model));
  if (first) { selItem = first; renderCat(); renderInfo(); }
};
SH.addBlockDialog = function (d, after) {
  let type = 'OB';
  const nameInp = h('input', { type: 'text' });
  const langSel = h('select', null, h('option', { value: 'LAD' }, 'LAD'), h('option', { value: 'SCL' }, 'SCL'));
  const numInp = h('input', { type: 'number' });
  const autoNum = h('input', { type: 'checkbox', checked: true });
  const obSel = h('select', null, h('option', { value: 'ProgramCycle' }, 'Program cycle'), h('option', { value: 'Startup' }, 'Startup'), h('option', { value: 'CyclicInterrupt' }, 'Cyclic interrupt'));
  const cycInp = h('input', { type: 'number', value: 100 });
  const dbSel = h('select');
  const extra = h('div');
  const btns = h('div', { class: 'cats' });
  const desc = h('div', { class: 'hint', style: { lineHeight: 1.5, marginTop: '8px' } });
  const DESC = {
    OB: 'Organization blocks (OBs) form the interface between the operating system and the user program. They are called by the operating system, e.g. cyclically (Program cycle) or once at startup.',
    FB: 'Function blocks (FBs) are code blocks that store their values permanently in instance data blocks, so the values remain available after the block has been executed.',
    FC: 'Functions (FCs) are code blocks without memory. Their temporary data is lost after execution. Use global data blocks to store data permanently.',
    DB: 'Data blocks (DBs) store program data. A global DB can be accessed by all blocks; an instance DB belongs to a function block or system instruction.' };
  const set = t => {
    type = t;
    [...btns.children].forEach(c => c.classList.toggle('active', c.dataset.k === t));
    const base = { OB: 'Cyclic interrupt', FB: 'Block_1', FC: 'Block_1', DB: 'Data_block_1' }[t];
    nameInp.value = M.uniqueName(M.blockNames(d), t === 'OB' ? (obSel.value === 'Startup' ? 'Startup' : obSel.value === 'CyclicInterrupt' ? 'Cyclic interrupt' : 'Main_1') : base);
    numInp.value = M.nextNumber(d, t === 'OB' ? 'OB' : t);
    if (t === 'OB') numInp.value = obSel.value === 'Startup' ? (M.nextNumber(d, 'OB') && firstFree(d, 'OB', 100)) : obSel.value === 'CyclicInterrupt' ? firstFree(d, 'OB', 30) : firstFree(d, 'OB', 123);
    else numInp.value = firstFree(d, t, 1);
    extra.innerHTML = '';
    if (t === 'OB') extra.append(h('div', { class: 'frm' }, h('label', null, 'Event class:'), obSel, h('label', null, 'Cycle time (ms):'), cycInp));
    if (t === 'DB') {
      dbSel.innerHTML = ''; dbSel.append(h('option', { value: '' }, 'Global DB'));
      d.blocks.filter(b => b.type === 'FB').forEach(b => dbSel.append(h('option', { value: b.id }, M.blockLabel(b))));
      ['IEC_TIMER', 'IEC_COUNTER'].forEach(x => dbSel.append(h('option', { value: x }, x)));
      extra.append(h('div', { class: 'frm' }, h('label', null, 'Type:'), dbSel));
    }
    langSel.disabled = t === 'DB';
    desc.textContent = DESC[t];
  };
  obSel.onchange = () => set('OB');
  [['OB', 'Organization\nblock', 'ob'], ['FB', 'Function\nblock', 'fb'], ['FC', 'Function', 'fc'], ['DB', 'Data block', 'db']].forEach(([k, l, ic]) => btns.append(h('div', { class: 'cat', 'data-k': k, onclick: () => set(k), style: { whiteSpace: 'pre-line', textAlign: 'center', fontSize: '11px' } }, FT.iconEl(ic, 30), l)));
  const form = h('div', { class: 'cinfo' },
    h('div', { class: 'frm' }, h('label', null, 'Name:'), nameInp, h('label', null, 'Language:'), langSel, h('label', null, 'Number:'), h('div', { style: { display: 'flex', gap: '8px', alignItems: 'center' } }, numInp, h('label', null, autoNum, ' automatic'))),
    extra, desc);
  const content = h('div', { class: 'adddev', style: { height: '360px' } }, btns, form);
  const dlg = FT.ui.window({ title: 'Add new block', modal: true, width: 640, content, buttons: [{ label: 'OK', primary: true, action: () => {
    const nm = nameInp.value.trim();
    if (!nm || !/^[A-Za-z_][\w ]*$/.test(nm)) { FT.ui.alert('Enter a valid block name (letters, digits, underscore).'); return false; }
    if (M.blockByName(d, nm)) { FT.ui.alert(`A block with the name "${nm}" already exists.`); return false; }
    const num = +numInp.value;
    if (d.blocks.some(b => b.type === type && b.number === num)) { FT.ui.alert(`${type}${num} already exists.`); return false; }
    const o = { type, name: nm, lang: langSel.value, number: num };
    if (type === 'OB') { o.obKind = obSel.value; o.cycleTime = +cycInp.value || 100; }
    if (type === 'DB' && dbSel.value) o.instanceOf = dbSel.value;
    const b = M.newBlock(d, o);
    if (type === 'OB' && o.obKind !== 'CyclicInterrupt') b.title = o.obKind === 'Startup' ? 'Startup' : 'Program cycle';
    SH.expanded.add('blocks:' + d.id);
    APP.commit('Add block');
    APP.status(`Block ${M.blockLabel(b)} added.`);
    if (after) after(b); else SH.openBlock(d, b);
  } }, { label: 'Cancel' }] });
  set('FC');
  set('OB');
};
function firstFree(d, type, start) { let n = start; const used = new Set(d.blocks.filter(b => b.type === type).map(b => b.number)); while (used.has(n)) n++; return n; }
SH.accessibleDevices = function () {
  const t = h('table', { class: 'dl-table' }, h('tr', null, ...['Device', 'Device type', 'Interface type', 'Address', 'Mode'].map(x => h('th', null, x))));
  const sims = Object.values(FT.plc.sims);
  sims.forEach(s => t.append(h('tr', null, ...[s.name, s.model, 'PN/IE', s.ip, s.state].map(x => h('td', null, x)))));
  FT.ui.window({ title: 'Accessible devices', modal: true, width: 600, content: h('div', { class: 'dlg-pad' }, h('div', null, 'PG/PC interface: PLCSIM'), t, sims.length ? null : h('div', { class: 'hint' }, 'No accessible devices. Start the PLC simulation first.')), buttons: [{ label: 'Close', primary: true }] });
};

/* =================== Commands =================== */
const CMD = FT.cmd = {};
SH.curDev = function () {
  const p = proj(); if (!p) return null;
  if (SH.active && SH.active.devId) return M.dev(p, SH.active.devId);
  if (SH.treeDev) { const d = M.dev(p, SH.treeDev); if (d) return d; }
  return p.devices[0] || null;
};
SH.curPlc = function () { const d = SH.curDev(); if (d && d.kind === 'plc') return d; if (d && d.kind === 'hmi' && d.connections[0]) return M.dev(proj(), d.connections[0].plcId); return M.plcs(proj())[0] || null; };
CMD.compile = function (d) {
  d = d || SH.curDev();
  if (!d) return FT.ui.alert('Select a device to compile.');
  FT.plc._lastCompileShown = true;
  const r = d.kind === 'plc' ? FT.plc.compileDev(d) : FT.hmi.compile(d);
  SH.showInfo('Compile');
  return r;
};
CMD.simStart = function (d) {
  d = d || SH.curDev();
  if (d && d.kind === 'hmi') return FT.hmi.startRuntime(d);
  return FT.plc.startSim(d);
};
CMD.newProject = () => { SH.showPortal('start', 'create'); };
CMD.openProject = () => { SH.showPortal('start', 'open'); };
CMD.closeProject = async () => {
  if (APP.dirty && !(await FT.ui.confirm('The project has unsaved changes. Close anyway?', 'Close project', 'Close', 'Cancel'))) return false;
  FT.plc.stopSim(); FT.hmi.stopRuntime && FT.hmi.stopRuntime();
  SH.closeAll(); APP.setProject(null); SH.showPortal('start', 'open');
  return true;
};
CMD.saveAs = async () => { const n = await FT.ui.prompt('Project name:', proj().name, 'Save project as'); if (!n) return; proj().name = n; proj().id = FT.uid(); APP.commit('Save as'); APP.save(); SH.renderAll(); };
SH.openProject = function (p) {
  APP.setProject(p);
  SH.expanded = new Set(['proj']);
  p.devices.forEach(d => { SH.expanded.add('dev:' + d.id); if (d.kind === 'plc') SH.expanded.add('blocks:' + d.id); });
  SH.showProjectView();
  APP.status(`Project ${p.name} opened.`);
};

/* =================== Menus & toolbar =================== */
function menus() {
  const d = () => SH.curDev(), pl = () => SH.curPlc();
  return {
    Project: [{ label: 'New...', icon: 'new', action: CMD.newProject }, { label: 'Open...', icon: 'open', action: CMD.openProject },
      { label: 'Close', action: CMD.closeProject }, '-', { label: 'Save', icon: 'save', sc: 'Ctrl+S', action: () => APP.save() }, { label: 'Save as...', action: CMD.saveAs }, '-',
      { label: 'Export project to file (.ftia)...', action: () => APP.exportFile() }, { label: 'Import project from file...', action: () => APP.importFile(p => { SH.closeAll(); SH.openProject(p); APP.dirty = true; }) }, '-',
      { label: 'Exit to portal view', action: () => SH.showPortal() }],
    Edit: [{ label: 'Undo', icon: 'undo', sc: 'Ctrl+Z', action: () => APP.undo() }, { label: 'Redo', icon: 'redo', sc: 'Ctrl+Y', action: () => APP.redo() }, '-',
      { label: 'Copy', icon: 'copy', sc: 'Ctrl+C', action: () => edCmd('copy') }, { label: 'Paste', icon: 'paste', sc: 'Ctrl+V', action: () => edCmd('paste') }, { label: 'Delete', icon: 'del', sc: 'Del', action: () => edCmd('delete') }, '-',
      { label: 'Compile', icon: 'compile', sc: 'Ctrl+B', action: () => CMD.compile() }],
    View: [{ label: 'Portal view', action: () => SH.showPortal() }, { label: 'Toggle project tree', action: () => $('left').classList.toggle('hidden') },
      { label: 'Toggle task cards', action: () => $('right').classList.toggle('hidden') }, { label: 'Toggle inspector window', action: () => $('inspector').classList.toggle('hidden') }],
    Insert: [{ label: 'Network', icon: 'lad-net', sc: 'Ctrl+R', action: () => edCmd('insertNetwork') }, { label: 'Add new device...', icon: 'add', action: () => SH.addDeviceDialog() },
      { label: 'Add new block...', icon: 'add', action: () => { const p = pl(); if (p) SH.addBlockDialog(p); } }],
    Online: [{ label: 'Go online', icon: 'online', sc: 'Ctrl+K', action: () => FT.plc.goOnline(pl()) }, { label: 'Go offline', icon: 'offline', sc: 'Ctrl+M', action: () => FT.plc.goOffline(pl()) }, '-',
      { label: 'Simulation ▸ Start', icon: 'simstart', action: () => CMD.simStart() }, { label: 'Simulation ▸ Stop', icon: 'simstop', action: () => FT.plc.stopSim() }, '-',
      { label: 'Download to device', icon: 'download', sc: 'Ctrl+L', action: () => FT.plc.download(pl()) }, { label: 'Extended download to device...', action: () => FT.plc.download(pl()) }, '-',
      { label: 'Accessible devices...', icon: 'accdev', action: () => SH.accessibleDevices() }, { label: 'Start CPU', icon: 'cpurun', action: () => cpuMode('RUN') }, { label: 'Stop CPU', icon: 'cpustop', action: () => cpuMode('STOP') }],
    Options: [{ label: 'Delete all saved projects from browser storage...', action: async () => { if (await FT.ui.confirm('Delete ALL projects saved in this browser?')) { APP.index().forEach(e => APP.remove(e.id)); APP.status('Browser storage cleared.', 'info'); } } }],
    Tools: [{ label: 'Load example project', action: () => SH.loadExample() }],
    Window: [{ label: 'Close all editors', action: () => SH.closeAll() }],
    Help: [{ label: 'Quick start guide', icon: 'info', action: () => SH.help() }, { label: 'About FakeTIA', action: () => FT.ui.alert('FakeTIA - Training Integrated Automation Portal\n\nA practice simulator inspired by PLC engineering software. It is not affiliated with or endorsed by any PLC vendor and does not run real PLC hardware.', 'About') }],
  };
}
function edCmd(c) { if (SH.active && SH.active.def.cmd) SH.active.def.cmd(SH.active, c); }
async function cpuMode(m) {
  const d = SH.curPlc(); const sim = d && FT.plc.sims[d.id];
  if (!sim || !FT.plc.isOnline(d.id)) return FT.ui.alert('Go online with the CPU first.');
  if (await FT.ui.confirm(`${m === 'RUN' ? 'Start' : 'Stop'} the CPU ${d.name}?`)) sim.setMode(m);
}
function renderMenubar() {
  const mb = $('menubar'); mb.innerHTML = '';
  const ms = menus();
  for (const name in ms) {
    const it = h('div', { class: 'mb-item' }, name);
    it.onmousedown = e => {
      e.stopPropagation();
      const r = it.getBoundingClientRect();
      it.classList.add('open');
      FT.ui.menu(r.left, r.bottom, ms[name], () => it.classList.remove('open'));
    };
    mb.append(it);
  }
}
function renderToolbar() {
  const tb = $('toolbar'); tb.innerHTML = '';
  const B = (icon, title, fn, cls) => { const b = h('div', { class: 'tb-btn' + (cls ? ' ' + cls : ''), title, html: FT.icon(icon) }); b.onclick = fn; tb.append(b); return b; };
  const sep = () => tb.append(h('div', { class: 'tb-sep' }));
  B('new', 'New project', CMD.newProject); B('open', 'Open project', CMD.openProject);
  const sv = h('div', { class: 'tb-btn txt', title: 'Save project (Ctrl+S)', html: FT.icon('save') + '<span>Save project</span>' }); sv.onclick = () => APP.save(); tb.append(sv);
  B('print', 'Print', null, 'disabled'); sep();
  B('cut', 'Cut', () => edCmd('cut')); B('copy', 'Copy (Ctrl+C)', () => edCmd('copy')); B('paste', 'Paste (Ctrl+V)', () => edCmd('paste')); B('del', 'Delete (Del)', () => edCmd('delete'));
  B('undo', 'Undo (Ctrl+Z)', () => APP.undo()); B('redo', 'Redo (Ctrl+Y)', () => APP.redo()); sep();
  B('compile', 'Compile (Ctrl+B)', () => CMD.compile());
  B('download', 'Download to device (Ctrl+L)', () => FT.plc.download(SH.curPlc()));
  B('upload', 'Upload from device', null, 'disabled');
  B('simstart', 'Start simulation', () => CMD.simStart());
  B('simstop', 'Stop simulation', () => FT.plc.stopSim()); sep();
  const on = h('div', { class: 'tb-btn txt', title: 'Go online (Ctrl+K)', html: FT.icon('online') + '<span>Go online</span>' }); on.onclick = () => FT.plc.goOnline(SH.curPlc()); tb.append(on);
  const off = h('div', { class: 'tb-btn txt', title: 'Go offline (Ctrl+M)', html: FT.icon('offline') + '<span>Go offline</span>' }); off.onclick = () => FT.plc.goOffline(SH.curPlc()); tb.append(off);
  B('accdev', 'Accessible devices', () => SH.accessibleDevices());
  B('cpurun', 'Start CPU', () => cpuMode('RUN')); B('cpustop', 'Stop CPU', () => cpuMode('STOP'));
  tb.append(h('div', { class: 'brand' }, h('div', { class: 'b1' }, 'Training Integrated Automation'), h('div', { class: 'b2' }, 'PORTAL')));
}

/* =================== Status bar =================== */
let lastMsg = null;
SH.renderStatusBar = function () {
  const sb = $('statusbar'); if (!sb) return;
  sb.innerHTML = '';
  const pv = h('div', { class: 'sb-btn', html: FT.icon('portal') + '<span>Portal view</span>' }); pv.onclick = () => SH.showPortal(); sb.append(pv);
  sb.append(h('div', { class: 'sb-btn', html: FT.icon('overview') + '<span>Overview</span>', onclick: () => SH.openEditor('netview') }));
  for (const ed of SH.editors) {
    const t = ed.def.title ? ed.def.title(ed) : ed.type;
    const b = h('div', { class: 'sb-btn' + (ed === SH.active ? ' active' : ''), title: t, html: FT.icon(ed.def.icon ? ed.def.icon(ed) : 'page') });
    b.append(h('span', null, t));
    b.onclick = () => SH.activate(ed);
    b.onauxclick = e => { if (e.button === 1) SH.closeEditor(ed); };
    sb.append(b);
  }
  const m = h('div', { class: 'sb-msg' });
  if (lastMsg) m.innerHTML = FT.icon(lastMsg.type === 'ok' ? 'ok' : lastMsg.type) + '<span>' + FT.esc(lastMsg.msg) + '</span>';
  sb.append(m);
};
FT.bus.on('status', (msg, type) => { lastMsg = { msg, type }; SH.renderStatusBar(); if (SH.inspTab === 'Info') SH.renderInspector(); });

/* =================== Task cards =================== */
SH.renderTaskcards = function () {
  const tc = $('taskcard'), tabs = $('taskcard-tabs');
  if (!tc) return;
  const ed = SH.active;
  const list = (ed && ed.def.taskcards) ? ed.def.taskcards(ed) : ['tasks', 'libraries'];
  if (!list.includes(SH.tcActive)) SH.tcActive = list[0];
  tabs.innerHTML = '';
  list.forEach(n => { const def = FT.TC[n]; tabs.append(h('div', { class: 'vtab' + (n === SH.tcActive ? ' active' : ''), onclick: () => { SH.tcActive = n; SH.renderTaskcards(); } }, def.title)); });
  tc.innerHTML = '';
  const def = FT.TC[SH.tcActive];
  tc.append(h('div', { class: 'tc-title' }, def.title));
  const body = h('div', { class: 'tc-body' });
  tc.append(body);
  def.render(body, ed);
};
FT.TC = FT.TC || {};
FT.TC.tasks = { title: 'Tasks', render(el) {
  el.append(h('div', { class: 'pane-head' }, h('span', { class: 'tg' }, '◢'), 'Find and replace'));
  const q = h('input', { type: 'text', placeholder: 'Find tag / text...', style: { width: '100%', padding: '3px' } });
  const res = h('div', { class: 'tc-note' });
  q.onkeydown = e => { if (e.key === 'Enter') { res.innerHTML = ''; SH.find(q.value).forEach(r => res.append(h('div', { class: 'ins', onclick: r.go }, FT.iconEl(r.icon), r.text))); if (!res.children.length) res.textContent = 'No results.'; } };
  el.append(h('div', { style: { padding: '6px' } }, q), res);
} };
FT.TC.libraries = { title: 'Libraries', render(el) { el.append(h('div', { class: 'tc-note' }, 'Libraries are not available in this practice simulator. Use copy and paste of networks to reuse logic.')); } };
SH.find = function (text) {
  const out = []; if (!text) return out;
  const q = text.toLowerCase();
  for (const d of proj().devices) {
    if (d.kind !== 'plc') continue;
    for (const b of d.blocks) {
      if (b.networks) b.networks.forEach((n, i) => { if (FT.lad.elems(n.rung).some(e => Object.values(e.ops).some(v => String(v).toLowerCase().includes(q)))) out.push({ icon: b.type.toLowerCase(), text: `${b.name} - Network ${i + 1}`, go: () => SH.openBlock(d, b, { net: n.id }) }); });
      if (b.scl && b.scl.toLowerCase().includes(q)) out.push({ icon: b.type.toLowerCase(), text: `${b.name} (SCL)`, go: () => SH.openBlock(d, b) });
    }
    for (const t of d.tagTables) for (const g of t.tags) if (g.name.toLowerCase().includes(q)) out.push({ icon: 'tags', text: `${g.name} (${t.name})`, go: () => SH.openEditor('tags', d.id, t.id) });
  }
  return out;
};

/* =================== Layout: splitters =================== */
function initSplitters() {
  document.querySelectorAll('[data-split]').forEach(sp => {
    sp.onmousedown = e => {
      e.preventDefault();
      const k = sp.dataset.split;
      const el = { left: $('left'), right: $('right'), details: $('details-panel'), inspector: $('inspector') }[k];
      const start = k === 'left' || k === 'right' ? el.offsetWidth : el.offsetHeight;
      const sx = e.clientX, sy = e.clientY;
      const mv = ev => {
        if (k === 'left') el.style.width = Math.max(120, start + ev.clientX - sx) + 'px';
        if (k === 'right') el.style.width = Math.max(150, start - (ev.clientX - sx)) + 'px';
        if (k === 'details' || k === 'inspector') el.style.height = Math.max(40, start - (ev.clientY - sy)) + 'px';
      };
      const up = () => { removeEventListener('mousemove', mv); removeEventListener('mouseup', up); };
      addEventListener('mousemove', mv); addEventListener('mouseup', up);
    };
  });
}

/* =================== Portal view =================== */
SH.portal = { cat: 'start', act: 'open' };
SH.showPortal = function (cat, act) {
  if (cat) SH.portal.cat = cat;
  if (act) SH.portal.act = act;
  if (!proj() && SH.portal.cat !== 'start') SH.portal.cat = 'start';
  $('project').classList.add('hidden'); $('portal').classList.remove('hidden');
  renderPortal();
};
SH.showProjectView = function () {
  if (!proj()) return;
  $('portal').classList.add('hidden'); $('project').classList.remove('hidden');
  SH.renderAll();
};
SH.renderAll = function () { renderMenubar(); renderToolbar(); SH.renderTree(); SH.renderStatusBar(); SH.renderTaskcards(); SH.renderInspector(); renderWaEmpty(); document.title = (proj() ? proj().name + ' - ' : '') + 'FakeTIA'; };
function renderPortal() {
  const el = $('portal'); el.innerHTML = '';
  const p = proj();
  const cats = [['start', 'Start', 'start'], ['devices', 'Devices &\nnetworks', 'pv-dev'], ['plc', 'PLC\nprogramming', 'pv-plc'], ['motion', 'Motion &\ntechnology', 'pv-motion'], ['vis', 'Visualization', 'pv-hmi'], ['online', 'Online &\nDiagnostics', 'pv-diag']];
  const catEl = h('div', { class: 'pv-cats' });
  cats.forEach(([k, l, ic]) => catEl.append(h('div', { class: 'pv-cat' + (SH.portal.cat === k ? ' active' : ''), style: { whiteSpace: 'pre-line', opacity: (!p && k !== 'start') ? .45 : 1 }, onclick: () => { if (!p && k !== 'start') return; SH.portal.cat = k; SH.portal.act = null; renderPortal(); } }, h('div', { class: 'ico', html: FT.icon(ic, 26) }), l)));
  const acts = h('div', { class: 'pv-acts' });
  const content = h('div', { class: 'pv-content' });
  const A = (k, label, fn, dis) => { const a = h('div', { class: 'pv-act' + (SH.portal.act === k ? ' active' : '') + (dis ? ' disabled' : '') }, label); a.onclick = () => { SH.portal.act = k; renderPortal(); }; acts.append(a); if (SH.portal.act === k) fn(content); };
  const c = SH.portal.cat;
  if (c === 'start') {
    if (!SH.portal.act) SH.portal.act = p ? 'first' : 'open';
    A('open', 'Open existing project', portalOpen);
    A('create', 'Create new project', portalCreate);
    A('example', 'Open example project', el2 => { el2.append(h('h2', null, 'Example project'), h('p', null, 'Loads a ready-made project: start/stop motor latch, on-delay timer, counter, analog scaling and an HMI with buttons, lamps and an I/O field.'), h('button', { class: 'btn primary', onclick: () => SH.loadExample() }, 'Open example')); });
    A('close', 'Close project', el2 => { el2.append(h('h2', null, 'Close project'), h('button', { class: 'btn', onclick: () => CMD.closeProject() }, 'Close current project')); }, !p);
    acts.append(h('div', { style: { height: '20px' } }));
    A('first', 'First steps', portalFirst, !p);
    A('help', 'Help', el2 => helpContent(el2));
  } else if (c === 'devices') {
    if (!SH.portal.act) SH.portal.act = 'show';
    A('show', 'Show all devices', el2 => { el2.append(h('h2', null, 'Show all devices')); const t = h('table', { class: 'dl-table', style: { background: '#fff' } }, h('tr', null, h('th', null, 'Device'), h('th', null, 'Type'), h('th', null, 'Article no.'), h('th', null, 'Address'))); p.devices.forEach(d => t.append(h('tr', { ondblclick: () => { SH.showProjectView(); SH.openEditor('devcfg', d.id); } }, h('td', null, d.name), h('td', null, d.model), h('td', null, d.order), h('td', null, d.ip)))); el2.append(t, h('p', { class: 'hint' }, 'Double-click a device to open it in the project view.')); });
    A('add', 'Add new device', el2 => { el2.append(h('h2', null, 'Add new device'), h('button', { class: 'btn primary', onclick: () => SH.addDeviceDialog('plc', d => { SH.showProjectView(); SH.openEditor('devcfg', d.id); }) }, 'Add new device...')); });
    A('net', 'Configure networks', el2 => { SH.showProjectView(); SH.openEditor('netview'); });
  } else if (c === 'plc') {
    if (!SH.portal.act) SH.portal.act = 'blocks';
    A('blocks', 'Show all objects', el2 => {
      el2.append(h('h2', null, 'Program blocks'));
      for (const d of M.plcs(p)) {
        el2.append(h('h3', null, M.devLabel(d)));
        const t = h('table', { class: 'dl-table', style: { background: '#fff' } }, h('tr', null, h('th', null, 'Name'), h('th', null, 'Number'), h('th', null, 'Type'), h('th', null, 'Language')));
        d.blocks.forEach(b => t.append(h('tr', { ondblclick: () => { SH.showProjectView(); SH.openBlock(d, b); } }, h('td', null, b.name), h('td', null, b.number), h('td', null, b.type), h('td', null, b.lang))));
        el2.append(t, h('button', { class: 'btn', style: { marginTop: '8px' }, onclick: () => SH.addBlockDialog(d, b => { SH.showProjectView(); SH.openBlock(d, b); }) }, 'Add new block'));
      }
      if (!M.plcs(p).length) el2.append(h('p', null, 'No PLC in project. Add a device first.'));
    });
  } else if (c === 'vis') {
    if (!SH.portal.act) SH.portal.act = 'screens';
    A('screens', 'Configure screens', el2 => {
      el2.append(h('h2', null, 'HMI screens'));
      for (const d of M.hmis(p)) { el2.append(h('h3', null, M.devLabel(d))); d.screens.forEach(s => el2.append(h('div', { class: 'pv-link', style: { color: '#0d4a55' }, onclick: () => { SH.showProjectView(); SH.openEditor('screen', d.id, s.id); } }, FT.iconEl('screen'), s.name))); }
      if (!M.hmis(p).length) el2.append(h('p', null, 'No HMI device in the project.'), h('button', { class: 'btn primary', onclick: () => SH.addDeviceDialog('hmi', d => { SH.showProjectView(); SH.openEditor('screen', d.id, d.screens[0].id); }) }, 'Add HMI device...'));
    });
  } else if (c === 'online') {
    if (!SH.portal.act) SH.portal.act = 'acc';
    A('acc', 'Accessible devices', el2 => { el2.append(h('h2', null, 'Accessible devices'), h('p', null, 'Devices are reachable through the PLC simulation (PLCSIM). Start a simulation from the project view.')); Object.values(FT.plc.sims).forEach(s => el2.append(h('div', null, `${s.name} - ${s.model} - ${s.ip} - ${s.state}`))); });
  } else if (c === 'motion') {
    if (!SH.portal.act) SH.portal.act = 'to';
    A('to', 'Add new technology object', el2 => el2.append(h('h2', null, 'Motion & technology'), h('p', null, 'Technology objects (motion control, PID) are not simulated in FakeTIA.')));
  }
  const bottom = h('div', { class: 'pv-bottom' }, h('div', { class: 'pv-link', style: { visibility: p ? 'visible' : 'hidden' }, onclick: () => SH.showProjectView() }, '▸ Project view'), h('div', { style: { marginLeft: 'auto', color: '#bcd' } }, p ? 'Opened project: ' + p.path + '/' + p.name : ''));
  el.append(h('div', { class: 'pv-top' }, h('div', { class: 'brand' }, h('div', { class: 'b1' }, 'Training Integrated Automation'), h('div', { class: 'b2' }, 'PORTAL'))),
    h('div', { class: 'pv-main' }, catEl, acts, content), bottom);
}
function portalOpen(el) {
  el.append(h('h2', null, 'Open existing project'));
  const idx = APP.index();
  let sel = idx[0] && idx[0].id;
  const t = h('table', { class: 'dl-table', style: { background: '#fff', width: '100%' } }, h('tr', null, h('th', null, 'Project'), h('th', null, 'Path'), h('th', null, 'Last change')));
  const rows = [];
  idx.forEach(e => {
    const tr = h('tr', { class: e.id === sel ? 'sel' : '' }, h('td', null, h('span', { html: FT.icon('project') }), ' ', e.name), h('td', null, e.path), h('td', null, new Date(e.modified).toLocaleString()));
    tr.onclick = () => { sel = e.id; rows.forEach(r => r.classList.remove('sel')); tr.classList.add('sel'); };
    tr.ondblclick = () => open();
    rows.push(tr); t.append(tr);
  });
  const open = async () => {
    if (!sel) return;
    if (proj() && !(await CMD.closeProject())) return;
    const p = APP.load(sel); if (!p) return FT.ui.alert('Project could not be loaded.');
    SH.openProject(p);
  };
  el.append(h('div', { class: 'hint', style: { marginBottom: '6px' } }, 'Recently used (stored in this browser):'), t,
    !idx.length ? h('p', { class: 'hint' }, 'No saved projects yet. Create a new project or open the example project.') : '',
    h('div', { style: { display: 'flex', gap: '8px', marginTop: '12px' } },
      h('button', { class: 'btn', onclick: () => APP.importFile(async p => { if (proj() && !(await CMD.closeProject())) return; SH.openProject(p); APP.dirty = true; }) }, 'Browse... (.ftia file)'),
      h('button', { class: 'btn', onclick: async () => { if (sel && await FT.ui.confirm('Delete the selected project from browser storage?')) { APP.remove(sel); renderPortal(); } } }, 'Remove'),
      h('button', { class: 'btn primary', onclick: open, disabled: !idx.length }, 'Open')));
}
function portalCreate(el) {
  el.append(h('h2', null, 'Create new project'));
  const name = h('input', { type: 'text', value: M.uniqueName(APP.index().map(e => e.name), 'Project1') });
  const path = h('input', { type: 'text', value: '~/Documents/Automation' });
  const author = h('input', { type: 'text', value: 'user' });
  const cmt = h('textarea', { rows: 3 });
  el.append(h('div', { class: 'pv-form' }, h('label', null, 'Project name:'), name, h('label', null, 'Path:'), path, h('label', null, 'Version:'), h('input', { type: 'text', value: 'V1 (FakeTIA)', disabled: true }), h('label', null, 'Author:'), author, h('label', null, 'Comment:'), cmt,
    h('span'), h('div', null, h('button', { class: 'btn primary', onclick: async () => {
      if (proj() && !(await CMD.closeProject())) return;
      const p = M.newProject({ name: name.value.trim() || 'Project1', path: path.value, author: author.value, comment: cmt.value });
      APP.setProject(p); APP.save();
      APP.status(`Project ${p.name} created.`);
      SH.portal.cat = 'start'; SH.portal.act = 'first'; renderPortal();
    } }, 'Create'))));
}
function portalFirst(el) {
  const p = proj();
  el.append(h('h2', null, 'First steps'), h('p', null, `Project: "${p.name}" was opened successfully. Please select the next step:`));
  const steps = h('div', { class: 'fs-steps' });
  const S = (ic, t, d, fn) => steps.append(h('div', { class: 'fs-step', onclick: fn }, FT.iconEl(ic, 28), h('b', null, t), h('span', { class: 'hint' }, d)));
  S('plc', 'Configure a device', 'Add a PLC or HMI', () => SH.addDeviceDialog('plc', d => { SH.showProjectView(); SH.openEditor('devcfg', d.id); }));
  S('ob', 'Write PLC program', 'Open Main [OB1]', () => { const d = M.plcs(p)[0]; if (!d) return SH.addDeviceDialog('plc', d2 => { SH.showProjectView(); SH.openBlock(d2, d2.blocks[0]); }); SH.showProjectView(); SH.openBlock(d, d.blocks.find(b => b.type === 'OB') || d.blocks[0]); });
  S('hmi', 'Configure an HMI screen', 'Design operator screens', () => { const d = M.hmis(p)[0]; if (!d) return SH.addDeviceDialog('hmi', d2 => { SH.showProjectView(); SH.openEditor('screen', d2.id, d2.screens[0].id); }); SH.showProjectView(); SH.openEditor('screen', d.id, d.screens[0].id); });
  S('tags', 'PLC tags', 'Define inputs, outputs, memory', () => { const d = M.plcs(p)[0]; if (!d) return; SH.showProjectView(); SH.openEditor('tags', d.id, d.tagTables[0].id); });
  S('simstart', 'Simulate', 'Run program in PLCSIM', () => { SH.showProjectView(); CMD.simStart(M.plcs(p)[0]); });
  S('project', 'Open the project view', 'Full engineering view', () => SH.showProjectView());
  el.append(steps);
}
function helpContent(el) {
  el.append(h('h2', null, 'Quick start'));
  const steps = [
    'Create a new project (Start > Create new project).',
    'Project view: double-click "Add new device", choose a CPU (e.g. CPU 1214C DC/DC/DC).',
    'Open PLC tags > Default tag table and define tags, e.g. Start %I0.0, Stop %I0.1, Motor %Q0.0 (type Bool).',
    'Open Program blocks > Main [OB1]. Drag instructions from the "Instructions" task card (or use the favorites bar) onto the rung. Click an operand placeholder (<??.?>) to enter a tag.',
    'Select an element and click "Open branch" to create a parallel branch around it (e.g. self-holding contact).',
    'Click "Compile" (Ctrl+B). Errors appear in Inspector > Info > Compile; click a message to jump to it.',
    'Click "Start simulation". PLCSIM opens and the download dialog appears: Load > Load > Finish (Start all).',
    'Click "Go online", then the glasses button ("Monitoring on/off") in the block editor to see power flow. Toggle inputs in the PLCSIM window.',
    'Add an HMI (e.g. KTP700 Basic), open Screens > Root screen, drag buttons, I/O fields and circles from the Toolbox. Set tags and events in the Inspector.',
    'Select the HMI and click "Start simulation" to run the HMI runtime together with the PLC simulation.',
    'Save with Ctrl+S (browser storage) or Project > Export project to file to keep a .ftia file.'];
  el.append(h('ol', { style: { lineHeight: 1.8 } }, steps.map(s => h('li', null, s))));
}
SH.help = () => { const c = h('div', { class: 'dlg-pad', style: { maxHeight: '70vh', overflow: 'auto' } }); helpContent(c); FT.ui.window({ title: 'Quick start guide', content: c, width: 700, buttons: [{ label: 'Close', primary: true }] }); };

/* =================== Example project =================== */
SH.loadExample = async function () {
  if (proj() && !(await CMD.closeProject())) return;
  const p = M.newProject({ name: 'Example_Motor', comment: 'Example project' });
  const d = M.newPlc(p, FT.catalog.find('plc', 'CPU 1214C DC/DC/DC'));
  d.clockMem.on = true;
  const tt = d.tagTables[0];
  const tag = (name, type, addr, comment) => tt.tags.push({ id: FT.uid(), name, type, addr, retain: false, hmiAccess: true, hmiWrite: true, hmiVisible: true, comment: comment || '' });
  tag('Start_PB', 'Bool', '%I0.0', 'Start push button (NO)'); tag('Stop_PB', 'Bool', '%I0.1', 'Stop push button (NO contact in the field)'); tag('Part_Sensor', 'Bool', '%I0.2', 'Part sensor');
  tag('Motor', 'Bool', '%Q0.0', 'Conveyor motor'); tag('Lamp_Running', 'Bool', '%Q0.1', 'Running lamp'); tag('Lamp_Batch_Done', 'Bool', '%Q0.2', 'Batch complete');
  tag('HMI_Start', 'Bool', '%M10.0', 'Start from HMI'); tag('HMI_Stop', 'Bool', '%M10.1', 'Stop from HMI'); tag('HMI_Reset', 'Bool', '%M10.2', 'Reset counter from HMI');
  tag('Clock_1Hz', 'Bool', '%M0.5', 'Clock memory 1 Hz'); tag('Level_Raw', 'Int', '%IW64', 'Tank level analog input'); tag('Level_Percent', 'Real', '%MD20', 'Tank level in %');
  tag('Parts_Count', 'Int', '%MW30', 'Counted parts'); tag('Norm_Level', 'Real', '%MD24', 'Normalized level');
  const ob = d.blocks[0];
  const E = (k, ops, x) => Object.assign(FT.lad.newElem(k), { ops }, x || {});
  const S = items => M.newSeries(items);
  const net = (title, items) => { const n = M.newNetwork(); n.title = title; n.rung.items = items; return n; };
  const tdb = M.newBlock(d, { type: 'DB', name: 'IEC_Timer_0_DB', instanceOf: 'IEC_TIMER', system: true });
  const cdb = M.newBlock(d, { type: 'DB', name: 'IEC_Counter_0_DB', instanceOf: 'IEC_COUNTER', system: true });
  ob.networks = [
    net('Motor start/stop latch (Start from push button or HMI)', [
      { t: 'P', id: FT.uid(), branches: [S([E('NO', { op: '"Start_PB"' })]), S([E('NO', { op: '"HMI_Start"' })]), S([E('NO', { op: '"Motor"' })])] },
      E('NC', { op: '"Stop_PB"' }), E('NC', { op: '"HMI_Stop"' }), E('COIL', { op: '"Motor"' })]),
    net('Start-up delay timer (5 s)', [E('NO', { op: '"Motor"' }), E('TON', { inst: '"IEC_Timer_0_DB"', PT: 'T#5S' })]),
    net('Running lamp: blinks during the first 5 s, then steady', [E('NO', { op: '"Motor"' }),
      { t: 'P', id: FT.uid(), branches: [S([E('NO', { op: '"IEC_Timer_0_DB".Q' })]), S([E('NO', { op: '"Clock_1Hz"' })])] }, E('COIL', { op: '"Lamp_Running"' })]),
    net('Count parts (batch of 10)', [E('NO', { op: '"Part_Sensor"' }), E('CTU', { inst: '"IEC_Counter_0_DB"', R: '"HMI_Reset"', PV: '10', CV: '"Parts_Count"' }), E('COIL', { op: '"Lamp_Batch_Done"' })]),
    net('Analog level scaling 0..27648 -> 0..100 %', [E('NORM_X', { MIN: '0', VALUE: '"Level_Raw"', MAX: '27648', OUT: '"Norm_Level"' }, { dt: 'Int' }),
      E('SCALE_X', { MIN: '0.0', VALUE: '"Norm_Level"', MAX: '100.0', OUT: '"Level_Percent"' }, { dt: 'Real' })]),
  ];
  const hm = M.newHmi(p, FT.catalog.find('hmi', 'KTP700 Basic'));
  FT.hmi.ensureConnection(hm, d);
  FT.hmi.buildExample(hm, d);
  SH.openProject(p);
  APP.dirty = true;
  SH.openBlock(d, ob);
};

/* =================== Global keys & bus wiring =================== */
document.addEventListener('keydown', e => {
  if (!proj() || $('project').classList.contains('hidden')) return;
  if (document.querySelector('.modal-bg')) return;
  const inInput = /INPUT|TEXTAREA|SELECT/.test(e.target.tagName);
  const k = e.key.toLowerCase();
  if (e.ctrlKey && k === 's') { e.preventDefault(); APP.save(); return; }
  if (e.ctrlKey && k === 'b') { e.preventDefault(); CMD.compile(); return; }
  if (e.ctrlKey && k === 'l') { e.preventDefault(); FT.plc.download(SH.curPlc()); return; }
  if (e.ctrlKey && k === 'k') { e.preventDefault(); FT.plc.goOnline(SH.curPlc()); return; }
  if (e.ctrlKey && k === 'm') { e.preventDefault(); FT.plc.goOffline(SH.curPlc()); return; }
  if (inInput) return;
  if (e.ctrlKey && k === 'z') { e.preventDefault(); APP.undo(); return; }
  if (e.ctrlKey && (k === 'y' || (e.shiftKey && k === 'z'))) { e.preventDefault(); APP.redo(); return; }
  if (e.key === 'F2' && SH.treeSel && document.activeElement === document.body) { renameNode(SH.treeSel); return; }
  if (SH.active && SH.active.def.onKey) SH.active.def.onKey(SH.active, e);
});
FT.bus.on('changed', ev => {
  SH.renderTree();
  for (const ed of SH.editors) {
    if (ed.def.exists && !ed.def.exists(ed)) { SH.closeEditor(ed); continue; }
    if (ed === SH.active && (ev.reload || ev.source !== ed)) refreshEd(ed);
    else if (ed === SH.active) { ed.rev = APP.rev; SH.renderEdHead(ed); }
  }
  SH.renderStatusBar();
  if (SH.sel && SH.sel.live) SH.renderInspector();
  document.title = proj().name + (APP.dirty ? '*' : '') + ' - FakeTIA';
});
FT.bus.on('saved', () => { document.title = proj().name + ' - FakeTIA'; });
FT.bus.on('online', () => { SH.renderTree(); SH.editors.forEach(ed => { SH.renderEdHead(ed); ed.def.online && ed.def.online(ed); }); if (SH.inspTab === 'Diagnostics') SH.renderInspector(); });
FT.bus.on('sim', FT.debounce(() => { SH.renderTree(); if (SH.inspTab === 'Diagnostics') SH.renderInspector(); if (SH.tcActive === 'testing') SH.renderTaskcards(); }, 200));
FT.bus.on('compiled', () => { if (SH.inspTab === 'Info') SH.renderInspector(); });
// monitor tick
setInterval(() => { const ed = SH.active; if (ed && ed.def.tick && !document.hidden) { try { ed.def.tick(ed); } catch (err) { console.error(err); } } }, 150);
document.addEventListener('contextmenu', e => { if (!e.target.closest('input,textarea')) e.preventDefault(); });

/* =================== Boot =================== */
function boot() {
  initSplitters();
  SH.showPortal('start', APP.index().length ? 'open' : 'create');
  if (location.hash === '#example') SH.loadExample();
}
if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', boot); else boot();
})();
