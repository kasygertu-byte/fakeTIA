/* FakeTIA SCL (Structured Control Language): lexer, parser, compiler and interpreter */
(function () {
'use strict';
const FT = window.FT, T = FT.types;
const S = FT.scl = {};

const KW = new Set(['IF', 'THEN', 'ELSIF', 'ELSE', 'END_IF', 'CASE', 'OF', 'END_CASE', 'FOR', 'TO', 'BY', 'DO', 'END_FOR', 'WHILE', 'END_WHILE',
  'REPEAT', 'UNTIL', 'END_REPEAT', 'EXIT', 'CONTINUE', 'RETURN', 'AND', 'OR', 'XOR', 'NOT', 'MOD', 'TRUE', 'FALSE', 'REGION', 'END_REGION']);
S.KW = KW;
const FUNCS = new Set(['ABS', 'SQRT', 'SQR', 'EXP', 'LN', 'LOG', 'SIN', 'COS', 'TAN', 'ASIN', 'ACOS', 'ATAN', 'TRUNC', 'ROUND', 'CEIL', 'FLOOR',
  'MIN', 'MAX', 'LIMIT', 'SEL', 'NORM_X', 'SCALE_X', 'SHL', 'SHR', 'ROL', 'ROR']);
S.FUNCS = FUNCS;
const METHODS = { TON: 'timer', TOF: 'timer', TP: 'timer', TONR: 'timer', CTU: 'counter', CTD: 'counter', CTUD: 'counter' };

/* ---------- Lexer ---------- */
S.lex = function (src) {
  const toks = []; let i = 0, line = 1;
  const push = (t, v, extra) => toks.push(Object.assign({ t, v, line }, extra || {}));
  while (i < src.length) {
    const c = src[i];
    if (c === '\n') { line++; i++; continue; }
    if (/\s/.test(c)) { i++; continue; }
    if (src.startsWith('//', i)) { while (i < src.length && src[i] !== '\n') i++; continue; }
    if (src.startsWith('(*', i) || src.startsWith('/*', i)) {
      const end = src[i] === '(' ? '*)' : '*/'; const j = src.indexOf(end, i + 2); const k = j < 0 ? src.length : j + 2;
      for (let q = i; q < k; q++) if (src[q] === '\n') line++;
      i = k; continue;
    }
    let m;
    const rest = src.slice(i, i + 200);
    if (c === '"') { const j = src.indexOf('"', i + 1); if (j < 0) throw err(line, 'Unterminated quoted name'); push('gv', src.slice(i + 1, j)); i = j + 1; continue; }
    if (c === "'") { const j = src.indexOf("'", i + 1); if (j < 0) throw err(line, 'Unterminated string'); push('str', src.slice(i + 1, j)); i = j + 1; continue; }
    if (c === '#') { m = /^#([A-Za-z_]\w*)/.exec(rest); if (!m) throw err(line, 'Invalid local name'); push('lv', m[1]); i += m[0].length; continue; }
    if (c === '%') { m = /^%[IQM](?:[BWD]\d+|X?\d+\.[0-7])/i.exec(rest); if (!m) throw err(line, 'Invalid address'); push('addr', m[0]); i += m[0].length; continue; }
    if ((m = /^(?:T|TIME)#-?[0-9a-z_.]+/i.exec(rest))) { const v = T.parseTime(m[0]); if (v == null) throw err(line, 'Invalid time literal ' + m[0]); push('num', v, { ty: 'Time' }); i += m[0].length; continue; }
    if ((/^\d/.test(rest) || /^[A-Za-z]+#/.test(rest)) && (m = /^(?:(?:SINT|INT|DINT|USINT|UINT|UDINT|BYTE|WORD|DWORD|REAL|LREAL)#)?(?:(?:16|2|8)#[0-9a-f_]+|\d+(?:\.\d+)?(?:e[+-]?\d+)?)/i.exec(rest))) {
      const lit = T.parseLiteral(m[0]);
      if (lit) { push('num', lit.value, { ty: lit.type }); i += m[0].length; continue; }
    }
    if ((m = /^[A-Za-z_]\w*/.exec(rest))) { const u = m[0].toUpperCase(); if (KW.has(u)) push('kw', u); else push('id', m[0]); i += m[0].length; continue; }
    if ((m = /^(:=|=>|<>|<=|>=|\*\*|\.\.)/.exec(rest))) { push('op', m[0]); i += 2; continue; }
    if ('+-*/=<>(),;:.[]&'.includes(c)) { push('op', c); i++; continue; }
    throw err(line, `Unexpected character '${c}'`);
  }
  push('eof', null);
  return toks;
};
function err(line, msg) { const e = new Error(msg); e.line = line; return e; }

/* ---------- Parser ---------- */
S.parse = function (src) {
  const tk = S.lex(src); let p = 0, nid = 0;
  const peek = (o = 0) => tk[p + o];
  const is = (t, v) => { const x = tk[p]; return x.t === t && (v === undefined || x.v === v); };
  const isKw = v => is('kw', v);
  const next = () => tk[p++];
  const expect = (t, v, what) => { if (!is(t, v)) throw err(peek().line, `${what || ('"' + v + '"')} expected, found "${peek().v == null ? 'end of text' : peek().v}"`); return next(); };
  const node = (n, line, o) => Object.assign({ n, line, nid: ++nid }, o);

  function stmts(...ends) {
    const out = [];
    while (!is('eof') && !(peek().t === 'kw' && ends.includes(peek().v))) {
      const s = stmt(); if (s) out.push(s);
    }
    return out;
  }
  function stmt() {
    const t = peek();
    if (is('op', ';')) { next(); return null; }
    if (t.t === 'kw') {
      switch (t.v) {
        case 'IF': {
          next(); const conds = []; let els = null;
          const c = expr(); expect('kw', 'THEN'); conds.push({ c, body: stmts('ELSIF', 'ELSE', 'END_IF') });
          while (isKw('ELSIF')) { next(); const c2 = expr(); expect('kw', 'THEN'); conds.push({ c: c2, body: stmts('ELSIF', 'ELSE', 'END_IF') }); }
          if (isKw('ELSE')) { next(); els = stmts('END_IF'); }
          expect('kw', 'END_IF'); semi();
          return node('if', t.line, { conds, els });
        }
        case 'CASE': {
          next(); const e = expr(); expect('kw', 'OF'); const arms = []; let els = null;
          while (!isKw('END_CASE') && !isKw('ELSE') && !is('eof')) {
            const labels = [];
            do { const lo = constInt(); let hi = lo; if (is('op', '..')) { next(); hi = constInt(); } labels.push([lo, hi]); } while (is('op', ',') && next());
            expect('op', ':');
            arms.push({ labels, body: caseBody() });
          }
          if (isKw('ELSE')) { next(); if (is('op', ':')) next(); els = stmts('END_CASE'); }
          expect('kw', 'END_CASE'); semi();
          return node('case', t.line, { e, arms, els });
        }
        case 'FOR': {
          next(); const v = lval(); expect('op', ':='); const from = expr(); expect('kw', 'TO'); const to = expr(); let by = null;
          if (isKw('BY')) { next(); by = expr(); }
          expect('kw', 'DO'); const body = stmts('END_FOR'); expect('kw', 'END_FOR'); semi();
          return node('for', t.line, { v, from, to, by, body });
        }
        case 'WHILE': { next(); const c = expr(); expect('kw', 'DO'); const body = stmts('END_WHILE'); expect('kw', 'END_WHILE'); semi(); return node('while', t.line, { c, body }); }
        case 'REPEAT': { next(); const body = stmts('UNTIL'); expect('kw', 'UNTIL'); const c = expr(); expect('kw', 'END_REPEAT'); semi(); return node('repeat', t.line, { c, body }); }
        case 'EXIT': next(); semi(); return node('exit', t.line);
        case 'CONTINUE': next(); semi(); return node('continue', t.line);
        case 'RETURN': next(); semi(); return node('return', t.line);
        case 'REGION': { next(); while (!is('eof') && peek().line === t.line) next(); const body = stmts('END_REGION'); expect('kw', 'END_REGION'); if (is('op', ';')) next(); return node('block', t.line, { body }); }
      }
      throw err(t.line, `Unexpected keyword ${t.v}`);
    }
    // assignment or call
    const lv = lval();
    if (is('op', '(')) {
      const args = callArgs(); semi();
      return node('call', t.line, { target: lv, args });
    }
    expect('op', ':=', '":="');
    const rhs = expr(); semi();
    return node('assign', t.line, { lhs: lv, rhs });
  }
  function caseBody() {
    const out = [];
    // statements until next label "<int>:" / "<int>.." / "<int>," or ELSE/END_CASE
    while (!is('eof') && !isKw('END_CASE') && !isKw('ELSE')) {
      if (is('num') && (peek(1).v === ':' || peek(1).v === '..' || peek(1).v === ',')) break;
      if (is('op', '-') && peek(1).t === 'num' && (peek(2).v === ':' || peek(2).v === '..' || peek(2).v === ',')) break;
      const s = stmt(); if (s) out.push(s);
    }
    return out;
  }
  function constInt() { let neg = false; if (is('op', '-')) { next(); neg = true; } const t = expect('num', undefined, 'Integer constant'); return neg ? -t.v : t.v; }
  function semi() { expect('op', ';', '";"'); }
  function lval() {
    const t = peek(); let text, segs = [];
    if (t.t === 'gv') { next(); text = '"' + t.v + '"'; }
    else if (t.t === 'lv') { next(); text = '#' + t.v; }
    else if (t.t === 'addr') { next(); text = t.v; }
    else if (t.t === 'id') { next(); text = t.v; }
    else throw err(t.line, `Operand expected, found "${t.v == null ? 'end of text' : t.v}"`);
    segs.push(text);
    while (is('op', '.') && (peek(1).t === 'id' || peek(1).t === 'gv' || peek(1).t === 'kw')) {
      next(); const s = next(); const seg = s.t === 'gv' ? '"' + s.v + '"' : s.v; segs.push(seg); text += '.' + seg;
    }
    return node('lv', t.line, { text, segs });
  }
  function callArgs() {
    expect('op', '('); const args = [];
    while (!is('op', ')')) {
      if (peek().t === 'id' && (peek(1).v === ':=' || peek(1).v === '=>')) {
        const name = next().v; const dir = next().v === ':=' ? 'in' : 'out';
        args.push({ name, dir, e: dir === 'in' ? expr() : lval() });
      } else args.push({ name: null, dir: 'in', e: expr() });
      if (is('op', ',')) next(); else break;
    }
    expect('op', ')');
    return args;
  }
  const BIN = [['OR'], ['XOR'], ['AND', '&'], ['=', '<>'], ['<', '>', '<=', '>='], ['+', '-'], ['*', '/', 'MOD'], ['**']];
  function expr(lvl = 0) {
    if (lvl >= BIN.length) return unary();
    let a = expr(lvl + 1);
    for (;;) {
      const t = peek();
      if ((t.t === 'op' || t.t === 'kw') && BIN[lvl].includes(t.v)) { next(); const b = expr(lvl + 1); a = node('bin', t.line, { op: t.v === '&' ? 'AND' : t.v, a, b }); }
      else return a;
    }
  }
  function unary() {
    const t = peek();
    if (is('op', '-')) { next(); return node('un', t.line, { op: '-', a: unary() }); }
    if (is('op', '+')) { next(); return unary(); }
    if (isKw('NOT')) { next(); return node('un', t.line, { op: 'NOT', a: unary() }); }
    return primary();
  }
  function primary() {
    const t = peek();
    if (t.t === 'num') { next(); return node('lit', t.line, { v: t.v, type: t.ty }); }
    if (t.t === 'str') { next(); return node('lit', t.line, { v: t.v, type: 'String' }); }
    if (isKw('TRUE') || isKw('FALSE')) { next(); return node('lit', t.line, { v: t.v === 'TRUE', type: 'Bool' }); }
    if (is('op', '(')) { next(); const e = expr(); expect('op', ')'); return e; }
    if (t.t === 'id' && peek(1).v === '(') {
      next(); const args = callArgs();
      return node('fn', t.line, { name: t.v.toUpperCase(), args });
    }
    return lval();
  }
  const body = stmts();
  if (!is('eof')) throw err(peek().line, `Unexpected "${peek().v}"`);
  return { body, count: nid };
};

/* ---------- Compiler (resolve operands) ---------- */
S.compile = function (blk, C) {
  let ast;
  try { ast = S.parse(blk.scl || ''); }
  catch (e) { C.err(`Line ${e.line || '?'}: ${e.message}`, { line: e.line }); return null; }
  const P = FT.plc;
  const lvRes = (lv, write) => {
    const r = P.resolve(C.dev, blk, lv.text);
    if (r.err) { C.err(`Line ${lv.line}: ${r.err}`, { line: lv.line }); lv.type = 'Int'; return; }
    lv.ref = r.ref; lv.type = r.type;
    if (write && r.ref.k === 'c') C.err(`Line ${lv.line}: ${lv.text} is a constant and cannot be written.`, { line: lv.line });
  };
  const ex = (e) => {
    switch (e.n) {
      case 'lit': return e.type;
      case 'lv': lvRes(e, false); return e.type;
      case 'un': { const t = ex(e.a); e.type = e.op === 'NOT' ? t : t; return e.type; }
      case 'bin': {
        const a = ex(e.a), b = ex(e.b);
        if (['=', '<>', '<', '>', '<=', '>='].includes(e.op)) e.type = 'Bool';
        else if (['AND', 'OR', 'XOR'].includes(e.op)) e.type = a === 'Bool' && b === 'Bool' ? 'Bool' : (T.isBitStr(a) ? a : 'Word');
        else e.type = (T.isReal(a) || T.isReal(b) || e.op === '**') ? 'Real' : (a === 'Time' || b === 'Time') ? 'Time' : (a === 'DInt' || b === 'DInt') ? 'DInt' : (T.isInt(a) ? a : 'Int');
        e.isInt = T.isInt(e.type);
        return e.type;
      }
      case 'fn': {
        e.args.forEach(a => ex(a.e));
        const m = /^([A-Z]+)_TO_([A-Z]+)$/.exec(e.name);
        if (m) {
          const map = { BOOL: 'Bool', BYTE: 'Byte', WORD: 'Word', DWORD: 'DWord', SINT: 'SInt', INT: 'Int', DINT: 'DInt', USINT: 'USInt', UINT: 'UInt', UDINT: 'UDInt', REAL: 'Real', LREAL: 'LReal', TIME: 'Time', STRING: 'String', CHAR: 'Char' };
          if (!map[m[1]] || !map[m[2]]) C.err(`Line ${e.line}: Unknown conversion ${e.name}.`, { line: e.line });
          e.conv = map[m[2]]; e.type = e.conv; return e.type;
        }
        if (!FUNCS.has(e.name)) { C.err(`Line ${e.line}: Unknown function ${e.name}.`, { line: e.line }); return 'Int'; }
        const t0 = e.args.length ? (e.args.find(a => a.name && /^(IN|VALUE)$/i.test(a.name)) || e.args[0]).e.type : 'Int';
        e.type = ['SQRT', 'SQR', 'EXP', 'LN', 'LOG', 'SIN', 'COS', 'TAN', 'ASIN', 'ACOS', 'ATAN', 'NORM_X'].includes(e.name) ? 'Real' : ['TRUNC', 'ROUND', 'CEIL', 'FLOOR'].includes(e.name) ? 'DInt' : (t0 || 'Int');
        if (e.name === 'SCALE_X') e.type = 'Int';
        return e.type;
      }
    }
    return 'Int';
  };
  const st = list => list.forEach(s => {
    switch (s.n) {
      case 'assign': lvRes(s.lhs, true); ex(s.rhs);
        if (s.lhs.type === 'Bool' && s.rhs.type && s.rhs.type !== 'Bool' && s.rhs.n !== 'lit') C.warn(`Line ${s.line}: Implicit conversion from ${s.rhs.type} to Bool.`, { line: s.line });
        break;
      case 'if': s.conds.forEach(c => { ex(c.c); st(c.body); }); if (s.els) st(s.els); break;
      case 'case': ex(s.e); s.arms.forEach(a => st(a.body)); if (s.els) st(s.els); break;
      case 'for': lvRes(s.v, true); ex(s.from); ex(s.to); if (s.by) ex(s.by); st(s.body); break;
      case 'while': case 'repeat': ex(s.c); st(s.body); break;
      case 'block': st(s.body); break;
      case 'call': compileCall(s); break;
    }
  });
  function compileCall(s) {
    const segs = s.target.segs;
    const last = segs[segs.length - 1];
    s.args.forEach(a => { if (a.dir === 'in') ex(a.e); else lvRes(a.e, true); });
    // timer/counter method on instance: "DB".TON(...)
    if (segs.length > 1 && METHODS[last.toUpperCase()]) {
      const instText = segs.slice(0, -1).join('.');
      const r = P.resolve(C.dev, blk, instText);
      if (r.err) { C.err(`Line ${s.line}: ${r.err}`, { line: s.line }); return; }
      const k = T.sysKind(r.type);
      if (k !== METHODS[last.toUpperCase()]) { C.err(`Line ${s.line}: ${instText} is not an instance of type ${METHODS[last.toUpperCase()] === 'timer' ? 'IEC_TIMER' : 'IEC_COUNTER'}.`, { line: s.line }); return; }
      s.kind = 'sys'; s.method = last.toUpperCase(); s.inst = r.ref; return;
    }
    const r = P.resolve(C.dev, blk, s.target.text, { allowBlocks: true });
    if (r.err) { C.err(`Line ${s.line}: ${r.err}`, { line: s.line }); return; }
    const k = T.sysKind(r.type);
    if (k) {
      const tm = { TON_TIME: 'TON', TOF_TIME: 'TOF', TP_TIME: 'TP', TONR_TIME: 'TONR', CTU_INT: 'CTU', CTD_INT: 'CTD', CTUD_INT: 'CTUD', R_TRIG: 'R_TRIG', F_TRIG: 'F_TRIG' }[r.type];
      if (!tm) { C.err(`Line ${s.line}: Specify the instruction, e.g. ${s.target.text}.TON(...).`, { line: s.line }); return; }
      s.kind = 'sys'; s.method = tm; s.inst = r.ref; return;
    }
    if (r.block) { // FC call
      if (r.block.type !== 'FC') { C.err(`Line ${s.line}: ${r.block.name} is a function block; call its instance DB instead.`, { line: s.line }); return; }
      s.kind = 'fc'; s.block = r.block.id; return;
    }
    // FB instance (global DB or multi-instance local)
    const fb = r.fb;
    if (fb) { s.kind = 'fb'; s.block = fb.id; s.inst = r.ref; return; }
    C.err(`Line ${s.line}: ${s.target.text} cannot be called.`, { line: s.line });
  }
  st(ast.body);
  return ast;
};

/* ---------- Interpreter ---------- */
const BRK = { b: 1 }, CNT = { c: 1 }, RET = { r: 1 };
S.exec = function (ast, X) {
  try { runList(ast.body, X); } catch (e) { if (e !== RET) throw e; }
};
function runList(list, X) {
  for (const s of list) {
    const r = run(s, X);
    if (r) return r;
  }
  return null;
}
function run(s, X) {
  switch (s.n) {
    case 'assign': { const v = ev(s.rhs, X); X.wr(s.lhs.ref, v); mon(X, s.lhs, X.rd(s.lhs.ref)); return null; }
    case 'if': {
      for (const c of s.conds) if (ev(c.c, X)) return runList(c.body, X);
      return s.els ? runList(s.els, X) : null;
    }
    case 'case': {
      const v = ev(s.e, X);
      for (const a of s.arms) if (a.labels.some(([lo, hi]) => v >= lo && v <= hi)) return runList(a.body, X);
      return s.els ? runList(s.els, X) : null;
    }
    case 'for': {
      const to = ev(s.to, X), by = s.by ? ev(s.by, X) : 1;
      X.wr(s.v.ref, ev(s.from, X));
      let guard = 0;
      while (by >= 0 ? X.rd(s.v.ref) <= to : X.rd(s.v.ref) >= to) {
        if (++guard % 1000 === 0) X.check();
        const r = runList(s.body, X);
        if (r === BRK) break;
        if (r === RET) return r;
        X.wr(s.v.ref, X.rd(s.v.ref) + by);
      }
      return null;
    }
    case 'while': {
      let guard = 0;
      while (ev(s.c, X)) { if (++guard % 1000 === 0) X.check(); const r = runList(s.body, X); if (r === BRK) break; if (r === RET) return r; }
      return null;
    }
    case 'repeat': {
      let guard = 0;
      do { if (++guard % 1000 === 0) X.check(); const r = runList(s.body, X); if (r === BRK) break; if (r === RET) return r; } while (!ev(s.c, X));
      return null;
    }
    case 'exit': return BRK;
    case 'continue': return CNT;
    case 'return': return RET;
    case 'block': return runList(s.body, X);
    case 'call': callStmt(s, X); return null;
  }
  return null;
}
function argMap(s, X) {
  const ins = {}, outs = {};
  for (const a of s.args) { if (a.dir === 'in') ins[a.name ? a.name.toUpperCase() : '_' + Object.keys(ins).length] = ev(a.e, X); else outs[a.name.toUpperCase()] = a.e; }
  return { ins, outs };
}
function callStmt(s, X) {
  const { ins, outs } = argMap(s, X);
  if (s.kind === 'sys') {
    const o = X.obj(s.inst); if (!o) return;
    const m = s.method;
    if (METHODS[m] === 'timer') {
      if ('PT' in ins) o.PT = ins.PT;
      FT.lad.timer(m, o, !!ins.IN, X.now, !!ins.R);
    } else if (METHODS[m] === 'counter') {
      if ('PV' in ins) o.PV = ins.PV;
      FT.lad.counter(m, o, { CU: ins.CU, CD: ins.CD, R: ins.R, LD: ins.LD });
    } else if (m === 'R_TRIG' || m === 'F_TRIG') {
      const clk = !!ins.CLK; o.Q = m === 'R_TRIG' ? clk && !o._m : !clk && !!o._m; o._m = clk; o.CLK = clk;
    }
    for (const k in outs) { if (k in o) { X.wr(outs[k].ref, o[k]); mon(X, outs[k], o[k]); } }
    return;
  }
  X.callBlock(s.block, s.inst ? X.obj(s.inst) : null, ins, outs);
}
function mon(X, lv, v) { if (X.mon) X.mon['s' + X.blkId + '.' + lv.nid] = v; }
function ev(e, X) {
  switch (e.n) {
    case 'lit': return e.v;
    case 'lv': { const v = X.rd(e.ref); mon(X, e, v); return v; }
    case 'un': { const a = ev(e.a, X); if (e.op === '-') return -a; return typeof a === 'boolean' ? !a : T.coerce(e.type || 'Word', ~a); }
    case 'bin': {
      const op = e.op;
      if (op === 'AND' && e.type === 'Bool') { const a = ev(e.a, X); const b = ev(e.b, X); return !!(a && b); }
      if (op === 'OR' && e.type === 'Bool') { const a = ev(e.a, X); const b = ev(e.b, X); return !!(a || b); }
      const a = ev(e.a, X), b = ev(e.b, X);
      switch (op) {
        case 'XOR': return e.type === 'Bool' ? !!a !== !!b : (a ^ b) >>> 0;
        case 'AND': return (a & b) >>> 0;
        case 'OR': return (a | b) >>> 0;
        case '=': return a === b; case '<>': return a !== b;
        case '<': return a < b; case '>': return a > b; case '<=': return a <= b; case '>=': return a >= b;
        case '+': return a + b; case '-': return a - b; case '*': return a * b;
        case '/': if (b === 0) return 0; return e.isInt ? Math.trunc(a / b) : a / b;
        case 'MOD': return b === 0 ? 0 : a % b;
        case '**': return Math.pow(a, b);
      }
      return 0;
    }
    case 'fn': {
      const vals = e.args.map(a => ev(a.e, X));
      const named = {}; e.args.forEach((a, i) => { if (a.name) named[a.name.toUpperCase()] = vals[i]; });
      const g = (n, i) => n in named ? named[n] : vals[i];
      if (e.conv) {
        const v = vals[0];
        if (T.isInt(e.conv) && typeof v === 'number' && !Number.isInteger(v)) return T.coerce(e.conv, Math.round(v));
        if (e.conv === 'String') return String(v);
        return T.coerce(e.conv, v);
      }
      switch (e.name) {
        case 'ABS': return Math.abs(vals[0]); case 'SQRT': return Math.sqrt(vals[0]); case 'SQR': return vals[0] * vals[0];
        case 'EXP': return Math.exp(vals[0]); case 'LN': return Math.log(vals[0]); case 'LOG': return Math.log10(vals[0]);
        case 'SIN': return Math.sin(vals[0]); case 'COS': return Math.cos(vals[0]); case 'TAN': return Math.tan(vals[0]);
        case 'ASIN': return Math.asin(vals[0]); case 'ACOS': return Math.acos(vals[0]); case 'ATAN': return Math.atan(vals[0]);
        case 'TRUNC': return Math.trunc(vals[0]); case 'ROUND': return Math.round(vals[0]); case 'CEIL': return Math.ceil(vals[0]); case 'FLOOR': return Math.floor(vals[0]);
        case 'MIN': return Math.min(...vals); case 'MAX': return Math.max(...vals);
        case 'LIMIT': { const mn = g('MN', 0), v = g('IN', 1), mx = g('MX', 2); return Math.min(mx, Math.max(mn, v)); }
        case 'SEL': return g('G', 0) ? g('IN1', 2) : g('IN0', 1);
        case 'NORM_X': { const mn = g('MIN', 0), v = g('VALUE', 1), mx = g('MAX', 2); return mx === mn ? 0 : (v - mn) / (mx - mn); }
        case 'SCALE_X': { const mn = g('MIN', 0), v = g('VALUE', 1), mx = g('MAX', 2); return v * (mx - mn) + mn; }
        case 'SHL': return (g('IN', 0) << g('N', 1)) >>> 0; case 'SHR': return g('IN', 0) >>> g('N', 1);
        case 'ROL': { const v = g('IN', 0) >>> 0, n = g('N', 1) % 32; return ((v << n) | (v >>> (32 - n))) >>> 0; }
        case 'ROR': { const v = g('IN', 0) >>> 0, n = g('N', 1) % 32; return ((v >>> n) | (v << (32 - n))) >>> 0; }
      }
      return 0;
    }
  }
  return 0;
}

/* ---------- Syntax highlighting ---------- */
S.highlight = function (src, errLine) {
  const out = [];
  const lines = src.split('\n');
  let inCm = false;
  lines.forEach((ln, idx) => {
    let html = '', i = 0;
    while (i < ln.length) {
      if (inCm) { const j = ln.indexOf('*)', i); const k = j < 0 ? ln.length : j + 2; html += `<span class="k-cm">${FT.esc(ln.slice(i, k))}</span>`; if (j >= 0) inCm = false; i = k; continue; }
      const rest = ln.slice(i); let m;
      if (rest.startsWith('//')) { html += `<span class="k-cm">${FT.esc(rest)}</span>`; break; }
      if (rest.startsWith('(*')) { inCm = true; continue; }
      if ((m = /^"[^"]*"?/.exec(rest))) { html += `<span class="k-gv">${FT.esc(m[0])}</span>`; i += m[0].length; continue; }
      if ((m = /^'[^']*'?/.exec(rest))) { html += `<span class="k-str">${FT.esc(m[0])}</span>`; i += m[0].length; continue; }
      if ((m = /^#\w+/.exec(rest))) { html += `<span class="k-lv">${FT.esc(m[0])}</span>`; i += m[0].length; continue; }
      if ((m = /^(?:T|TIME)#[\w.]+/i.exec(rest)) || (m = /^\d[\w.#]*/.exec(rest))) { html += `<span class="k-num">${FT.esc(m[0])}</span>`; i += m[0].length; continue; }
      if ((m = /^[A-Za-z_]\w*/.exec(rest))) {
        const u = m[0].toUpperCase();
        const cls = KW.has(u) ? 'k-kw' : (FUNCS.has(u) || /_TO_/.test(u) || METHODS[u]) ? 'k-fn' : '';
        html += cls ? `<span class="${cls}">${FT.esc(m[0])}</span>` : FT.esc(m[0]); i += m[0].length; continue;
      }
      html += FT.esc(ln[i]); i++;
    }
    out.push(idx + 1 === errLine ? `<span class="k-err">${html || ' '}</span>` : html);
  });
  return out.join('\n') + '\n';
};
})();
