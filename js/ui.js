/* FakeTIA UI helpers: menus, dialogs, floating windows, forms, autocomplete, drag & drop */
(function () {
'use strict';
const FT = window.FT, h = FT.h;
const U = FT.ui = {};

/* ---------- popup menus ---------- */
let openMenu = null;
U.closeMenus = function () { if (openMenu) { openMenu.el.remove(); openMenu.onClose && openMenu.onClose(); openMenu = null; } };
document.addEventListener('mousedown', e => { if (openMenu && !openMenu.el.contains(e.target)) U.closeMenus(); }, true);
window.addEventListener('blur', () => U.closeMenus());
U.menu = function (x, y, items, onClose) {
  U.closeMenus();
  const el = h('div', { class: 'ctx-menu' });
  for (const it of items) {
    if (it === '-') { el.append(h('div', { class: 'ctx-sep' })); continue; }
    if (!it) continue;
    const row = h('div', { class: 'ctx-item' + (it.disabled ? ' disabled' : '') },
      h('span', { class: 'ci', html: it.icon ? FT.icon(it.icon) : '' }), h('span', null, it.label), it.sc ? h('span', { class: 'sc' }, it.sc) : null);
    row.addEventListener('mouseup', ev => { ev.stopPropagation(); U.closeMenus(); it.action && it.action(); });
    el.append(row);
  }
  document.body.append(el);
  const r = el.getBoundingClientRect();
  el.style.left = Math.max(0, Math.min(x, innerWidth - r.width - 4)) + 'px';
  el.style.top = Math.max(0, Math.min(y, innerHeight - r.height - 4)) + 'px';
  openMenu = { el, onClose };
  return el;
};

/* ---------- floating windows ---------- */
let zTop = 600;
U.window = function (o) {
  const win = h('div', { class: 'fwin' });
  const title = h('div', { class: 'fwin-title' }, o.icon ? FT.iconEl(o.icon) : null, h('span', null, o.title || ''));
  const body = h('div', { class: 'fwin-body' });
  const close = h('div', { class: 'x', title: 'Close', html: '&#10005;' });
  if (o.minimize) { const mn = h('div', { class: 'm', title: 'Collapse', html: '&#8212;' }); mn.onclick = () => { body.classList.toggle('hidden'); }; title.append(mn); }
  title.append(close);
  win.append(title, body);
  if (o.content) body.append(o.content);
  let foot = null;
  if (o.buttons) {
    foot = h('div', { class: 'fwin-foot' });
    for (const b of o.buttons) {
      const btn = h('button', { class: 'btn' + (b.primary ? ' primary' : '') }, b.label);
      btn.onclick = () => { if (b.action && b.action(api) === false) return; if (b.close !== false) api.close(); };
      b.el = btn; foot.append(btn);
    }
    win.append(foot);
  }
  let bg = null;
  if (o.modal) { bg = h('div', { class: 'modal-bg' }); document.body.append(bg); }
  document.getElementById('windows').append(win);
  if (o.width) win.style.width = o.width + 'px';
  if (o.height) win.style.height = o.height + 'px';
  const r = win.getBoundingClientRect();
  win.style.left = (o.x != null ? o.x : Math.max(10, (innerWidth - r.width) / 2)) + 'px';
  win.style.top = (o.y != null ? o.y : Math.max(10, (innerHeight - r.height) / 2.4)) + 'px';
  win.style.zIndex = o.modal ? 700 : ++zTop;
  win.addEventListener('mousedown', () => { if (!o.modal) win.style.zIndex = ++zTop; });
  title.addEventListener('mousedown', e => {
    if (e.target.closest('.x,.m')) return;
    const sx = e.clientX - win.offsetLeft, sy = e.clientY - win.offsetTop;
    const mv = ev => { win.style.left = Math.max(-200, ev.clientX - sx) + 'px'; win.style.top = Math.max(0, ev.clientY - sy) + 'px'; };
    const up = () => { removeEventListener('mousemove', mv); removeEventListener('mouseup', up); };
    addEventListener('mousemove', mv); addEventListener('mouseup', up);
  });
  const api = {
    el: win, body, foot, buttons: o.buttons,
    close() { if (api.closed) return; api.closed = true; win.remove(); bg && bg.remove(); o.onClose && o.onClose(); },
    setTitle(t) { title.querySelector('span').textContent = t; }
  };
  close.onclick = () => { if (o.onCancel) o.onCancel(); api.close(); };
  if (o.modal) {
    win.addEventListener('keydown', e => {
      if (e.key === 'Escape') { e.stopPropagation(); if (o.onCancel) o.onCancel(); api.close(); }
      if (e.key === 'Enter' && e.target.tagName !== 'TEXTAREA' && o.buttons) {
        const pb = o.buttons.find(b => b.primary); if (pb && !pb.el.disabled) { e.preventDefault(); pb.el.click(); }
      }
    });
  }
  setTimeout(() => { const f = win.querySelector('[autofocus]') || win.querySelector('input,select,button.primary'); f && f.focus(); if (f && f.select) f.select(); }, 0);
  return api;
};
U.alert = function (msg, title = 'FakeTIA', icon = 'info') {
  return new Promise(res => U.window({ title, modal: true, width: 420, content: h('div', { class: 'dlg-pad dlg-msg' }, FT.iconEl(icon, 28), h('div', null, msg)), buttons: [{ label: 'OK', primary: true, action: () => res() }], onCancel: () => res() }));
};
U.confirm = function (msg, title = 'FakeTIA', yes = 'Yes', no = 'No') {
  return new Promise(res => U.window({ title, modal: true, width: 440, content: h('div', { class: 'dlg-pad dlg-msg' }, FT.iconEl('warn', 28), h('div', null, msg)),
    buttons: [{ label: yes, primary: true, action: () => res(true) }, { label: no, action: () => res(false) }], onCancel: () => res(false) }));
};
U.prompt = function (msg, val = '', title = 'FakeTIA') {
  return new Promise(res => {
    const inp = h('input', { type: 'text', value: val, style: { width: '100%', padding: '3px' }, autofocus: true });
    U.window({ title, modal: true, width: 400, content: h('div', { class: 'dlg-pad' }, h('div', { style: { marginBottom: '6px' } }, msg), inp),
      buttons: [{ label: 'OK', primary: true, action: () => res(inp.value) }, { label: 'Cancel', action: () => res(null) }], onCancel: () => res(null) });
  });
};

/* ---------- forms ---------- */
// fields: {label, type: text|number|select|check|color|textarea|ro|custom, get(), set(v), options:[[v,l]], el}
U.form = function (fields, onChange) {
  const g = h('div', { class: 'frm' });
  for (const f of fields) {
    if (f.type === 'head') { g.append(h('h4', { style: { gridColumn: '1 / 3' } }, f.label)); continue; }
    g.append(h('label', null, f.label));
    let inp;
    const v = f.get ? f.get() : f.value;
    if (f.type === 'ro') inp = h('div', { class: 'ro' }, v == null ? '' : String(v));
    else if (f.type === 'custom') inp = f.el;
    else if (f.type === 'select') {
      inp = h('select', null, f.options.map(o => { const [ov, ol] = Array.isArray(o) ? o : [o, o]; return h('option', { value: ov, selected: String(ov) === String(v) }, ol); }));
      inp.onchange = () => { f.set(inp.value); onChange && onChange(f); };
    } else if (f.type === 'check') {
      inp = h('input', { type: 'checkbox', checked: !!v, style: { justifySelf: 'start' } });
      inp.onchange = () => { f.set(inp.checked); onChange && onChange(f); };
    } else if (f.type === 'color') {
      inp = h('input', { type: 'color', value: v || '#000000' });
      inp.onchange = () => { f.set(inp.value); onChange && onChange(f); };
    } else if (f.type === 'textarea') {
      inp = h('textarea', { value: v == null ? '' : v });
      inp.onchange = () => { f.set(inp.value); onChange && onChange(f); };
    } else {
      inp = h('input', { type: f.type === 'number' ? 'number' : 'text', value: v == null ? '' : v });
      if (f.list) U.autocomplete(inp, f.list);
      inp.onchange = () => { f.set(f.type === 'number' ? Number(inp.value) : inp.value); onChange && onChange(f); };
      inp.onkeydown = e => { if (e.key === 'Enter') inp.blur(); };
    }
    if (f.disabled) inp.disabled = true;
    g.append(inp);
  }
  return g;
};

/* ---------- autocomplete ---------- */
// list(): returns [{v, t(type)}]
U.autocomplete = function (inp, list, onPick) {
  let box = null, items = [], act = -1;
  const close = () => { if (box) { box.remove(); box = null; } };
  const show = () => {
    const q = inp.value.trim().replace(/^"/, '').toLowerCase();
    items = list().filter(it => !q || it.v.toLowerCase().replace(/"/g, '').includes(q)).slice(0, 60);
    close();
    if (!items.length) return;
    box = h('div', { class: 'ac-list' });
    items.forEach((it, i) => {
      const r = h('div', { class: 'ac-item' + (i === act ? ' act' : '') }, h('span', null, it.v), h('span', { class: 't' }, it.t || ''));
      r.onmousedown = e => { e.preventDefault(); pick(it); };
      box.append(r);
    });
    document.body.append(box);
    const rc = inp.getBoundingClientRect();
    box.style.left = rc.left + 'px'; box.style.top = (rc.bottom + 1) + 'px'; box.style.minWidth = Math.max(rc.width, 200) + 'px';
  };
  const pick = it => { inp.value = it.v; close(); if (onPick) onPick(it); else inp.dispatchEvent(new Event('change')); };
  inp.addEventListener('input', () => { act = -1; show(); });
  inp.addEventListener('focus', () => { act = -1; show(); });
  inp.addEventListener('blur', () => setTimeout(close, 120));
  inp.addEventListener('keydown', e => {
    if (!box) return;
    if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
      e.preventDefault(); act = Math.max(0, Math.min(items.length - 1, act + (e.key === 'ArrowDown' ? 1 : -1)));
      [...box.children].forEach((c, i) => c.classList.toggle('act', i === act));
      box.children[act].scrollIntoView({ block: 'nearest' });
    } else if (e.key === 'Enter' && act >= 0) { e.preventDefault(); e.stopPropagation(); pick(items[act]); }
    else if (e.key === 'Escape') close();
  });
  return { close };
};

/* ---------- pointer drag & drop ---------- */
// U.drag(e, {label, data, onOver(target,x,y)->bool, onDrop(target,x,y), onEnd})
U.drag = function (e, o) {
  const sx = e.clientX, sy = e.clientY;
  let ghost = null, last = null;
  const findTarget = ev => { if (ghost) ghost.style.display = 'none'; const t = document.elementFromPoint(ev.clientX, ev.clientY); if (ghost) ghost.style.display = ''; return t; };
  const mv = ev => {
    if (!ghost) {
      if (Math.abs(ev.clientX - sx) + Math.abs(ev.clientY - sy) < 5) return;
      ghost = h('div', { style: { position: 'fixed', zIndex: 2000, pointerEvents: 'none', background: '#fff', border: '1px solid #7fb5e6', padding: '2px 8px', boxShadow: '0 2px 8px rgba(0,0,0,.3)', display: 'flex', gap: '6px', alignItems: 'center' } },
        o.icon ? FT.iconEl(o.icon) : null, o.label || '');
      document.body.append(ghost);
      document.body.style.cursor = 'grabbing';
    }
    ghost.style.left = (ev.clientX + 12) + 'px'; ghost.style.top = (ev.clientY + 10) + 'px';
    const t = findTarget(ev);
    if (o.onOver) o.onOver(t, ev.clientX, ev.clientY);
    last = t;
  };
  const up = ev => {
    removeEventListener('mousemove', mv); removeEventListener('mouseup', up);
    document.body.style.cursor = '';
    if (ghost) { ghost.remove(); const t = findTarget(ev); o.onDrop && o.onDrop(t, ev.clientX, ev.clientY); }
    else if (o.onClick) o.onClick();
    o.onEnd && o.onEnd();
  };
  addEventListener('mousemove', mv); addEventListener('mouseup', up);
};
U.dragging = null;

/* ---------- download helper ---------- */
U.sleep = ms => new Promise(r => setTimeout(r, ms));
})();
