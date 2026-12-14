//! Ladder (LAD): instruction specs, rung tree helpers, IEC timers/counters and execution.

use std::collections::HashMap;
use std::sync::OnceLock;

use crate::model::{uid, Elem, Node, Plc, Series};
use crate::plc::Ref;
use crate::types::{self, Value};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cls { Contact, Coil, Cmp, Box }

#[derive(Clone, Debug)]
pub struct Pin { pub n: String, pub ty: String, pub rung: bool, pub req: bool, pub w: bool }
fn b(n: &str, ty: &str, req: bool, w: bool) -> Pin { Pin { n: n.into(), ty: ty.into(), rung: false, req, w } }
fn rung(n: &str) -> Pin { Pin { n: n.into(), ty: "Bool".into(), rung: true, req: false, w: false } }

#[derive(Clone, Debug)]
pub struct Spec {
    pub k: &'static str,
    pub cls: Cls,
    pub name: &'static str,
    pub short: &'static str,
    pub desc: &'static str,
    pub noop: bool,
    pub edge: bool,
    pub top: bool,
    pub inst: Option<&'static str>,
    pub sub: Option<&'static str>,
    pub dt: Option<&'static str>,
    pub sym: &'static str,
    pub en: bool,
    pub inputs: Vec<Pin>,
    pub outputs: Vec<Pin>,
}
impl Spec {
    fn new(k: &'static str, cls: Cls, name: &'static str) -> Spec {
        Spec { k, cls, name, short: "", desc: "", noop: false, edge: false, top: false, inst: None, sub: None, dt: None, sym: "", en: false, inputs: vec![], outputs: vec![] }
    }
}

fn math2(k: &'static str, desc: &'static str, dt: &'static str) -> Spec {
    Spec { desc, en: true, dt: Some(dt), inputs: vec![rung("EN"), b("IN1", "num", true, false), b("IN2", "num", true, false)], outputs: vec![rung("ENO"), b("OUT", "num", true, true)], ..Spec::new(k, Cls::Box, k) }
}
fn math1(k: &'static str, desc: &'static str, dt: &'static str) -> Spec {
    Spec { desc, en: true, dt: Some(dt), inputs: vec![rung("EN"), b("IN", "num", true, false)], outputs: vec![rung("ENO"), b("OUT", "num", true, true)], ..Spec::new(k, Cls::Box, k) }
}
fn conv(k: &'static str, desc: &'static str, ty: &'static str) -> Spec {
    Spec { desc, en: true, inputs: vec![rung("EN"), b("IN", ty, true, false)], outputs: vec![rung("ENO"), b("OUT", ty, true, true)], ..Spec::new(k, Cls::Box, k) }
}
fn timer(k: &'static str, desc: &'static str, with_r: bool) -> Spec {
    let mut ins = vec![rung("IN")];
    if with_r { ins.push(b("R", "Bool", false, false)); }
    ins.push(b("PT", "Time", true, false));
    Spec { desc, inst: Some("IEC_TIMER"), sub: Some("Time"), inputs: ins, outputs: vec![rung("Q"), b("ET", "Time", false, true)], ..Spec::new(k, Cls::Box, k) }
}
fn cmp(k: &'static str, sym: &'static str, name: &'static str, desc: &'static str) -> Spec { Spec { sym, desc, ..Spec::new(k, Cls::Cmp, name) } }
fn range(k: &'static str, desc: &'static str) -> Spec {
    Spec { desc, dt: Some("Int"), inputs: vec![rung(""), b("MIN", "num", true, false), b("VAL", "num", true, false), b("MAX", "num", true, false)], outputs: vec![rung("")], ..Spec::new(k, Cls::Box, k) }
}

fn build_specs() -> Vec<Spec> {
    vec![
        Spec { short: "-| |-", ..Spec::new("NO", Cls::Contact, "Normally open contact") },
        Spec { short: "-|/|-", ..Spec::new("NC", Cls::Contact, "Normally closed contact") },
        Spec { short: "-|NOT|-", noop: true, ..Spec::new("NOT", Cls::Contact, "Invert RLO") },
        Spec { short: "-|P|-", edge: true, ..Spec::new("P", Cls::Contact, "Scan operand for positive signal edge") },
        Spec { short: "-|N|-", edge: true, ..Spec::new("N", Cls::Contact, "Scan operand for negative signal edge") },
        Spec { short: "-( )-", ..Spec::new("COIL", Cls::Coil, "Assignment") },
        Spec { short: "-(/)-", ..Spec::new("NCOIL", Cls::Coil, "Negate assignment") },
        Spec { short: "-(S)-", ..Spec::new("SCOIL", Cls::Coil, "Set output") },
        Spec { short: "-(R)-", ..Spec::new("RCOIL", Cls::Coil, "Reset output") },
        Spec { desc: "Set/reset flip-flop", top: true, inputs: vec![rung("S"), b("R1", "Bool", false, false)], outputs: vec![rung("Q")], ..Spec::new("SR", Cls::Box, "SR") },
        Spec { desc: "Reset/set flip-flop", top: true, inputs: vec![rung("R"), b("S1", "Bool", false, false)], outputs: vec![rung("Q")], ..Spec::new("RS", Cls::Box, "RS") },
        Spec { desc: "Detect positive signal edge", inst: Some("R_TRIG"), inputs: vec![rung("CLK")], outputs: vec![rung("Q")], ..Spec::new("R_TRIG", Cls::Box, "R_TRIG") },
        Spec { desc: "Detect negative signal edge", inst: Some("F_TRIG"), inputs: vec![rung("CLK")], outputs: vec![rung("Q")], ..Spec::new("F_TRIG", Cls::Box, "F_TRIG") },
        timer("TP", "Generate pulse", false),
        timer("TON", "Generate on-delay", false),
        timer("TOF", "Generate off-delay", false),
        timer("TONR", "Time accumulator", true),
        Spec { desc: "Count up", inst: Some("IEC_COUNTER"), sub: Some("Int"), inputs: vec![rung("CU"), b("R", "Bool", false, false), b("PV", "Int", true, false)], outputs: vec![rung("Q"), b("CV", "Int", false, true)], ..Spec::new("CTU", Cls::Box, "CTU") },
        Spec { desc: "Count down", inst: Some("IEC_COUNTER"), sub: Some("Int"), inputs: vec![rung("CD"), b("LD", "Bool", false, false), b("PV", "Int", true, false)], outputs: vec![rung("Q"), b("CV", "Int", false, true)], ..Spec::new("CTD", Cls::Box, "CTD") },
        Spec { desc: "Count up and down", inst: Some("IEC_COUNTER"), sub: Some("Int"),
            inputs: vec![rung("CU"), b("CD", "Bool", false, false), b("R", "Bool", false, false), b("LD", "Bool", false, false), b("PV", "Int", true, false)],
            outputs: vec![rung("QU"), b("QD", "Bool", false, true), b("CV", "Int", false, true)], ..Spec::new("CTUD", Cls::Box, "CTUD") },
        cmp("CMP_EQ", "==", "CMP ==", "Equal"),
        cmp("CMP_NE", "<>", "CMP <>", "Not equal"),
        cmp("CMP_GE", ">=", "CMP >=", "Greater or equal"),
        cmp("CMP_LE", "<=", "CMP <=", "Less or equal"),
        cmp("CMP_GT", ">", "CMP >", "Greater than"),
        cmp("CMP_LT", "<", "CMP <", "Less than"),
        range("IN_RANGE", "Value within range"),
        range("OUT_RANGE", "Value outside range"),
        Spec { desc: "Move value", en: true, inputs: vec![rung("EN"), b("IN", "any", true, false)], outputs: vec![rung("ENO"), b("OUT1", "any", true, true)], ..Spec::new("MOVE", Cls::Box, "MOVE") },
        math2("ADD", "Add", "Int"), math2("SUB", "Subtract", "Int"), math2("MUL", "Multiply", "Int"), math2("DIV", "Divide", "Int"),
        math2("MOD", "Return remainder of division", "Int"), math2("MIN", "Get minimum", "Int"), math2("MAX", "Get maximum", "Int"),
        math1("NEG", "Create twos complement", "Int"), math1("ABS", "Form absolute value", "Int"), math1("SQRT", "Form square root", "Real"),
        Spec { desc: "Increment", en: true, dt: Some("Int"), inputs: vec![rung("EN"), b("IN/OUT", "num", true, true)], outputs: vec![rung("ENO")], ..Spec::new("INC", Cls::Box, "INC") },
        Spec { desc: "Decrement", en: true, dt: Some("Int"), inputs: vec![rung("EN"), b("IN/OUT", "num", true, true)], outputs: vec![rung("ENO")], ..Spec::new("DEC", Cls::Box, "DEC") },
        Spec { desc: "Set limit value", en: true, dt: Some("Int"), inputs: vec![rung("EN"), b("MN", "num", true, false), b("IN", "num", true, false), b("MX", "num", true, false)], outputs: vec![rung("ENO"), b("OUT", "num", true, true)], ..Spec::new("LIMIT", Cls::Box, "LIMIT") },
        conv("CONV", "Convert value", "any"),
        conv("ROUND", "Round numerical value", "num"),
        conv("TRUNC", "Truncate numerical value", "num"),
        Spec { desc: "Normalize", en: true, dt: Some("Int"), inputs: vec![rung("EN"), b("MIN", "num", true, false), b("VALUE", "num", true, false), b("MAX", "num", true, false)], outputs: vec![rung("ENO"), b("OUT", "num", true, true)], ..Spec::new("NORM_X", Cls::Box, "NORM_X") },
        Spec { desc: "Scale", en: true, dt: Some("Int"), inputs: vec![rung("EN"), b("MIN", "num", true, false), b("VALUE", "num", true, false), b("MAX", "num", true, false)], outputs: vec![rung("ENO"), b("OUT", "num", true, true)], ..Spec::new("SCALE_X", Cls::Box, "SCALE_X") },
        math2("AND", "AND logic operation", "Word"), math2("OR", "OR logic operation", "Word"), math2("XOR", "EXCLUSIVE OR logic operation", "Word"),
        math1("INV", "Create ones complement", "Word"),
        Spec { desc: "Shift left", en: true, dt: Some("Word"), inputs: vec![rung("EN"), b("IN", "num", true, false), b("N", "num", true, false)], outputs: vec![rung("ENO"), b("OUT", "num", true, true)], ..Spec::new("SHL", Cls::Box, "SHL") },
        Spec { desc: "Shift right", en: true, dt: Some("Word"), inputs: vec![rung("EN"), b("IN", "num", true, false), b("N", "num", true, false)], outputs: vec![rung("ENO"), b("OUT", "num", true, true)], ..Spec::new("SHR", Cls::Box, "SHR") },
        Spec { desc: "Empty box", en: true, inputs: vec![rung("EN")], outputs: vec![rung("ENO")], ..Spec::new("EMPTY", Cls::Box, "??") },
        Spec { desc: "Block call", en: true, ..Spec::new("CALL", Cls::Box, "CALL") },
    ]
}

static SPECS: OnceLock<HashMap<&'static str, Spec>> = OnceLock::new();
pub fn spec(k: &str) -> &'static Spec {
    let m = SPECS.get_or_init(|| build_specs().into_iter().map(|s| (s.k, s)).collect());
    m.get(k).unwrap_or_else(|| m.get("EMPTY").unwrap())
}
pub fn has_spec(k: &str) -> bool { SPECS.get_or_init(|| build_specs().into_iter().map(|s| (s.k, s)).collect()).contains_key(k) }

pub const CATEGORIES: &[(&str, &[&str])] = &[
    ("General", &["EMPTY"]),
    ("Bit logic operations", &["NO", "NC", "NOT", "COIL", "NCOIL", "SCOIL", "RCOIL", "SR", "RS", "P", "N", "R_TRIG", "F_TRIG"]),
    ("Timer operations", &["TP", "TON", "TOF", "TONR"]),
    ("Counter operations", &["CTU", "CTD", "CTUD"]),
    ("Comparator operations", &["CMP_EQ", "CMP_NE", "CMP_GE", "CMP_LE", "CMP_GT", "CMP_LT", "IN_RANGE", "OUT_RANGE"]),
    ("Math functions", &["ADD", "SUB", "MUL", "DIV", "MOD", "NEG", "INC", "DEC", "ABS", "MIN", "MAX", "LIMIT", "SQRT"]),
    ("Move operations", &["MOVE"]),
    ("Conversion operations", &["CONV", "ROUND", "TRUNC", "SCALE_X", "NORM_X"]),
    ("Word logic operations", &["AND", "OR", "XOR", "INV"]),
    ("Shift and rotate", &["SHR", "SHL"]),
];

pub fn new_elem(k: &str) -> Elem {
    let sp = spec(k);
    let mut e = Elem { id: uid(), k: k.into(), ..Default::default() };
    if let Some(dt) = sp.dt { e.dt = Some(dt.into()); }
    if k == "CONV" { e.dt = Some("Int".into()); e.dt2 = Some("Real".into()); }
    e
}

/// Input/output pins of a box. CALL boxes take them from the called block's interface.
pub fn pins(e: &Elem, plc: Option<&Plc>) -> (Vec<Pin>, Vec<Pin>) {
    if e.k != "CALL" { let sp = spec(&e.k); return (sp.inputs.clone(), sp.outputs.clone()); }
    let mut ins = vec![rung("EN")];
    let mut outs = vec![rung("ENO")];
    if let Some(blk) = plc.and_then(|p| e.block.as_deref().and_then(|id| p.block(id))) {
        let fc = blk.ty == "FC";
        for v in &blk.iface.input { ins.push(b(&v.name, &v.ty, fc, false)); }
        for v in &blk.iface.in_out { ins.push(b(&v.name, &v.ty, true, true)); }
        for v in &blk.iface.output { outs.push(b(&v.name, &v.ty, fc, true)); }
    }
    (ins, outs)
}

pub fn is_output(n: &Node) -> bool {
    match n {
        Node::Par { branches, .. } => branches.iter().all(|b| b.items.last().map(is_output).unwrap_or(false)),
        Node::Elem(e) => matches!(spec(&e.k).cls, Cls::Coil | Cls::Box),
    }
}

/* ---------------- tree helpers ---------------- */

/// Location of a node: (series id, index in that series).
pub fn find_loc(root: &Series, id: &str) -> Option<(String, usize)> {
    for (i, it) in root.items.iter().enumerate() {
        if it.id() == id { return Some((root.id.clone(), i)); }
        if let Node::Par { branches, .. } = it { for b in branches { if let Some(r) = find_loc(b, id) { return Some(r); } } }
    }
    None
}
pub fn series<'a>(root: &'a Series, sid: &str) -> Option<&'a Series> {
    if root.id == sid { return Some(root); }
    for it in &root.items { if let Node::Par { branches, .. } = it { for b in branches { if let Some(s) = series(b, sid) { return Some(s); } } } }
    None
}
pub fn series_mut<'a>(root: &'a mut Series, sid: &str) -> Option<&'a mut Series> {
    if root.id == sid { return Some(root); }
    for it in root.items.iter_mut() { if let Node::Par { branches, .. } = it { for b in branches.iter_mut() { if let Some(s) = series_mut(b, sid) { return Some(s); } } } }
    None
}
pub fn node<'a>(root: &'a Series, id: &str) -> Option<&'a Node> {
    let (sid, i) = find_loc(root, id)?;
    series(root, &sid).and_then(|s| s.items.get(i))
}
pub fn node_mut<'a>(root: &'a mut Series, id: &str) -> Option<&'a mut Node> {
    let (sid, i) = find_loc(root, id)?;
    series_mut(root, &sid).and_then(|s| s.items.get_mut(i))
}
pub fn elem<'a>(root: &'a Series, id: &str) -> Option<&'a Elem> { if let Some(Node::Elem(e)) = node(root, id) { Some(e) } else { None } }
pub fn elem_mut<'a>(root: &'a mut Series, id: &str) -> Option<&'a mut Elem> { if let Some(Node::Elem(e)) = node_mut(root, id) { Some(e) } else { None } }
/// The parallel node that contains branch `sid`: (series containing the par, index, branch index).
pub fn parent_par(root: &Series, sid: &str) -> Option<(String, usize, usize)> {
    for (i, it) in root.items.iter().enumerate() {
        if let Node::Par { branches, .. } = it {
            for (bi, b) in branches.iter().enumerate() {
                if b.id == sid { return Some((root.id.clone(), i, bi)); }
                if let Some(r) = parent_par(b, sid) { return Some(r); }
            }
        }
    }
    None
}
pub fn elems(root: &Series) -> Vec<&Elem> {
    let mut out = vec![];
    fn go<'a>(s: &'a Series, out: &mut Vec<&'a Elem>) {
        for it in &s.items { match it { Node::Elem(e) => out.push(e), Node::Par { branches, .. } => for b in branches { go(b, out) } } }
    }
    go(root, &mut out);
    out
}
pub fn elems_mut(root: &mut Series) -> Vec<&mut Elem> {
    let mut out = vec![];
    fn go<'a>(s: &'a mut Series, out: &mut Vec<&'a mut Elem>) {
        for it in s.items.iter_mut() { match it { Node::Elem(e) => out.push(e), Node::Par { branches, .. } => for b in branches.iter_mut() { go(b, out) } } }
    }
    go(root, &mut out);
    out
}
/// Remove empty branches and collapse single-branch parallels.
pub fn normalize(root: &mut Series) {
    let mut i = 0;
    while i < root.items.len() {
        if let Node::Par { branches, .. } = &mut root.items[i] {
            for b in branches.iter_mut() { normalize(b); }
            branches.retain(|b| !b.items.is_empty());
            if branches.is_empty() { root.items.remove(i); continue; }
            if branches.len() == 1 {
                let items = std::mem::take(&mut branches[0].items);
                root.items.splice(i..=i, items);
                continue;
            }
        }
        i += 1;
    }
}
pub fn remove(root: &mut Series, id: &str) -> Option<Node> {
    let (sid, i) = find_loc(root, id)?;
    let n = series_mut(root, &sid)?.items.remove(i);
    normalize(root);
    Some(n)
}
pub fn re_id_series(s: &mut Series) { s.id = uid(); for it in s.items.iter_mut() { re_id_node(it); } }
pub fn re_id_node(n: &mut Node) {
    match n {
        Node::Elem(e) => e.id = uid(),
        Node::Par { id, branches } => { *id = uid(); for b in branches.iter_mut() { re_id_series(b); } }
    }
}
pub fn new_par(branches: Vec<Series>) -> Node { Node::Par { id: uid(), branches } }

/* ---------------- execution ---------------- */

/// Execution context provided by the PLC simulator.
pub trait Ctx {
    fn rd(&mut self, r: &Ref) -> Value;
    fn wr(&mut self, r: &Ref, v: Value);
    /// Run `f` on the instance object (timer/counter/FB data) referenced by `r`.
    fn with_obj(&mut self, r: &Ref, f: &mut dyn FnMut(&mut Value)) -> bool;
    fn call(&mut self, e: &Elem, pin: bool) -> bool;
    fn now(&self) -> f64;
    fn mon(&mut self, key: String, v: Value);
    fn monitoring(&self) -> bool;
}

fn gb(t: &Value, k: &str) -> bool { t.get_b(k) }
fn gf(t: &Value, k: &str) -> f64 { t.get_f(k) }

/// IEC timer step. Hidden state: _r running, _s start time, _p previous IN.
pub fn timer_step(k: &str, t: &mut Value, inp: bool, now: f64, r: bool) -> bool {
    if !t.is_struct() { return false; }
    let pt = gf(t, "PT");
    let mut et = gf(t, "ET");
    let mut running = gb(t, "_r");
    let mut start = gf(t, "_s");
    let prev = gb(t, "_p");
    let mut q;
    match k {
        "TON" => {
            if inp { if !running { running = true; start = now; } et = (now - start).min(pt); q = et >= pt; }
            else { running = false; et = 0.0; q = false; }
        }
        "TOF" => {
            if inp { q = true; et = 0.0; running = false; }
            else {
                if prev { running = true; start = now; }
                if running { et = (now - start).min(pt); if et >= pt { running = false; q = false; } else { q = true; } } else { q = false; }
            }
        }
        "TP" => {
            if inp && !prev && !running { running = true; start = now; }
            if running { et = (now - start).min(pt); if et >= pt { running = false; q = false; } else { q = true; } }
            else { q = false; if !inp { et = 0.0; } }
        }
        _ => { // TONR
            if r { et = 0.0; running = false; }
            else if inp { if !running { running = true; start = now - et; } et = (now - start).min(pt); }
            else { running = false; }
            q = !r && et >= pt;
        }
    }
    t.set("ET", Value::Int(et.max(0.0) as i64));
    t.set("Q", Value::Bool(q));
    t.set("IN", Value::Bool(inp));
    t.set("_r", Value::Bool(running));
    t.set("_s", Value::Real(start));
    t.set("_p", Value::Bool(inp));
    q
}

#[derive(Default, Clone, Copy)]
pub struct CntIn { pub cu: bool, pub cd: bool, pub r: bool, pub ld: bool }
/// IEC counter step. Hidden state: _pu/_pd previous CU/CD.
pub fn counter_step(k: &str, c: &mut Value, a: CntIn) {
    if !c.is_struct() { return; }
    let pv = c.get_i("PV");
    let mut cv = c.get_i("CV");
    let (pu, pd) = (c.get_b("_pu"), c.get_b("_pd"));
    match k {
        "CTU" => {
            if a.r { cv = 0; } else if a.cu && !pu && cv < 32767 { cv += 1; }
            c.set("Q", Value::Bool(cv >= pv));
        }
        "CTD" => {
            if a.ld { cv = pv; } else if a.cd && !pd && cv > -32768 { cv -= 1; }
            c.set("Q", Value::Bool(cv <= 0));
        }
        _ => {
            if a.r { cv = 0; } else if a.ld { cv = pv; } else {
                if a.cu && !pu && cv < 32767 { cv += 1; }
                if a.cd && !pd && cv > -32768 { cv -= 1; }
            }
            c.set("QU", Value::Bool(cv >= pv));
            c.set("QD", Value::Bool(cv <= 0));
            c.set("Q", Value::Bool(cv >= pv));
        }
    }
    c.set("CV", Value::Int(cv));
    c.set("_pu", Value::Bool(a.cu));
    c.set("_pd", Value::Bool(a.cd));
    c.set("CU", Value::Bool(a.cu));
    c.set("CD", Value::Bool(a.cd));
    c.set("R", Value::Bool(a.r));
    c.set("LD", Value::Bool(a.ld));
}
/// Edge detection (R_TRIG/F_TRIG). Hidden state: _m.
pub fn trig_step(k: &str, t: &mut Value, clk: bool) -> bool {
    let m = t.get_b("_m");
    let q = if k == "R_TRIG" { clk && !m } else { !clk && m };
    t.set("_m", Value::Bool(clk));
    t.set("CLK", Value::Bool(clk));
    t.set("Q", Value::Bool(q));
    q
}

/// Arithmetic of math/word-logic boxes. Returns (result, ok/ENO).
pub fn arith(k: &str, a: f64, b: f64, dt: &str) -> (Value, bool) {
    let is_i = types::is_int(dt);
    let u = |x: f64| x as i64 as u32;
    let r: f64 = match k {
        "ADD" => a + b,
        "SUB" => a - b,
        "MUL" => a * b,
        "DIV" => { if b == 0.0 { return (types::coerce_f(dt, 0.0), false); } if is_i { (a / b).trunc() } else { a / b } }
        "MOD" => { if b == 0.0 { return (types::coerce_f(dt, 0.0), false); } a % b }
        "MIN" => a.min(b),
        "MAX" => a.max(b),
        "AND" => (u(a) & u(b)) as f64,
        "OR" => (u(a) | u(b)) as f64,
        "XOR" => (u(a) ^ u(b)) as f64,
        "SHL" => { let n = b as u32; if n >= 32 { 0.0 } else { (u(a) << n) as f64 } }
        "SHR" => { let n = b as u32; if n >= 32 { 0.0 } else { (u(a) >> n) as f64 } }
        _ => 0.0,
    };
    if is_i {
        let c = types::coerce_f(dt, r);
        let ok = c.as_f64() == r.trunc() || types::is_bitstr(dt);
        (c, ok)
    } else if dt == "Real" { (Value::Real(r as f32 as f64), true) } else { (Value::Real(r), true) }
}

/// Execute a series with the incoming power flow `pin`; returns the outgoing power flow.
pub fn exec(s: &Series, mut pin: bool, x: &mut dyn Ctx) -> bool {
    for it in &s.items {
        match it {
            Node::Par { id, branches } => {
                let mut o = false;
                for b in branches { o = exec(b, pin, x) || o; }
                if x.monitoring() { x.mon(format!("o{id}"), Value::Bool(o)); }
                pin = o;
            }
            Node::Elem(e) => {
                pin = exec_elem(e, pin, x);
                if x.monitoring() { x.mon(format!("o{}", e.id), Value::Bool(pin)); }
            }
        }
    }
    if x.monitoring() { x.mon(format!("o{}", s.id), Value::Bool(pin)); }
    pin
}

fn exec_elem(e: &Elem, pin: bool, x: &mut dyn Ctx) -> bool {
    let Some(c) = e.c.as_deref() else { return false };
    let r = &c.r;
    let mon = x.monitoring();
    macro_rules! rd { ($k:expr) => { match r.get($k) { Some(rf) => x.rd(rf), None => Value::Int(0) } }; }
    macro_rules! mv { ($n:expr, $v:expr) => { if mon { x.mon(format!("v{}.{}", e.id, $n), $v); } }; }
    macro_rules! cst { ($v:expr) => { if mon { x.mon(format!("c{}", e.id), Value::Bool($v)); } }; }
    let k = e.k.as_str();
    match k {
        "NO" => { let v = rd!("op").truthy(); cst!(v); return pin && v; }
        "NC" => { let v = !rd!("op").truthy(); cst!(v); return pin && v; }
        "NOT" => return !pin,
        "P" | "N" => {
            let v = rd!("op").truthy();
            let m = rd!("mem").truthy();
            if let Some(rm) = r.get("mem") { x.wr(rm, Value::Bool(v)); }
            let ed = if k == "P" { v && !m } else { !v && m };
            cst!(ed);
            return pin && ed;
        }
        "COIL" => { if let Some(o) = r.get("op") { x.wr(o, Value::Bool(pin)); } cst!(pin); return pin; }
        "NCOIL" => { if let Some(o) = r.get("op") { x.wr(o, Value::Bool(!pin)); } cst!(pin); return pin; }
        "SCOIL" => { if pin { if let Some(o) = r.get("op") { x.wr(o, Value::Bool(true)); } } cst!(pin); return pin; }
        "RCOIL" => { if pin { if let Some(o) = r.get("op") { x.wr(o, Value::Bool(false)); } } cst!(pin); return pin; }
        "SR" | "RS" => {
            let mut q = rd!("op").truthy();
            if k == "SR" { if pin { q = true; } if rd!("R1").truthy() { q = false; } }
            else { if pin { q = false; } if rd!("S1").truthy() { q = true; } }
            if let Some(o) = r.get("op") { x.wr(o, Value::Bool(q)); }
            return q;
        }
        "R_TRIG" | "F_TRIG" => {
            let Some(inst) = r.get("inst") else { return false };
            let mut q = false;
            if !x.with_obj(inst, &mut |t| { q = trig_step(k, t, pin); }) { return false; }
            return q;
        }
        "TP" | "TON" | "TOF" | "TONR" => {
            let Some(inst) = r.get("inst") else { return false };
            let pt = r.get("PT").map(|p| x.rd(p));
            let rr = if k == "TONR" { rd!("R").truthy() } else { false };
            let now = x.now();
            let (mut q, mut et, mut ptv) = (false, 0i64, 0i64);
            let ok = x.with_obj(inst, &mut |t| {
                if let Some(p) = &pt { t.set("PT", Value::Int(p.as_i64())); }
                q = timer_step(k, t, pin, now, rr);
                et = t.get_i("ET");
                ptv = t.get_i("PT");
            });
            if !ok { return false; }
            if let Some(o) = r.get("ET") { x.wr(o, Value::Int(et)); }
            mv!("PT", Value::Int(ptv));
            mv!("ET", Value::Int(et));
            if k == "TONR" { mv!("R", Value::Bool(rr)); }
            return q;
        }
        "CTU" | "CTD" | "CTUD" => {
            let Some(inst) = r.get("inst") else { return false };
            let pv = r.get("PV").map(|p| x.rd(p));
            let mut a = CntIn { r: rd!("R").truthy(), ld: rd!("LD").truthy(), ..Default::default() };
            if k == "CTD" { a.cd = pin; } else { a.cu = pin; }
            if k == "CTUD" { a.cd = rd!("CD").truthy(); }
            let (mut q, mut cv, mut qd, mut pvv) = (false, 0i64, false, 0i64);
            let ok = x.with_obj(inst, &mut |c| {
                if let Some(p) = &pv { c.set("PV", Value::Int(p.as_i64())); }
                counter_step(k, c, a);
                q = if k == "CTUD" { c.get_b("QU") } else { c.get_b("Q") };
                cv = c.get_i("CV");
                qd = c.get_b("QD");
                pvv = c.get_i("PV");
            });
            if !ok { return false; }
            if let Some(o) = r.get("CV") { x.wr(o, Value::Int(cv)); }
            if let Some(o) = r.get("QD") { x.wr(o, Value::Bool(qd)); }
            mv!("PV", Value::Int(pvv)); mv!("CV", Value::Int(cv)); mv!("R", Value::Bool(a.r)); mv!("LD", Value::Bool(a.ld));
            mv!("CD", Value::Bool(a.cd)); mv!("QD", Value::Bool(qd));
            return q;
        }
        _ => {}
    }
    let sp = spec(k);
    if sp.cls == Cls::Cmp {
        let (a, b) = (rd!("in1"), rd!("in2"));
        mv!("in1", a.clone()); mv!("in2", b.clone());
        let (fa, fb) = (a.as_f64(), b.as_f64());
        let v = match sp.sym { "==" => a.eq_val(&b), "<>" => !a.eq_val(&b), ">=" => fa >= fb, "<=" => fa <= fb, ">" => fa > fb, _ => fa < fb };
        cst!(v);
        return pin && v;
    }
    if k == "IN_RANGE" || k == "OUT_RANGE" {
        let (mn, v, mx) = (rd!("MIN"), rd!("VAL"), rd!("MAX"));
        mv!("MIN", mn.clone()); mv!("VAL", v.clone()); mv!("MAX", mx.clone());
        let inr = v.as_f64() >= mn.as_f64() && v.as_f64() <= mx.as_f64();
        return pin && if k == "IN_RANGE" { inr } else { !inr };
    }
    if k == "CALL" { return x.call(e, pin); }
    if k == "EMPTY" { return pin; }
    if !pin { return false; }
    let dt = c.dt.as_str();
    let mut eno = true;
    let mut out = |x: &mut dyn Ctx, n: &str, v: Value| {
        if let Some(o) = r.get(n) { x.wr(o, v); let rv = x.rd(o); if mon { x.mon(format!("v{}.{}", e.id, n), rv); } }
    };
    match k {
        "MOVE" => { let v = rd!("IN"); mv!("IN", v.clone()); out(x, "OUT1", v); }
        "ADD" | "SUB" | "MUL" | "DIV" | "MOD" | "MIN" | "MAX" | "AND" | "OR" | "XOR" | "SHL" | "SHR" => {
            let two = r.contains_key("IN1") || spec(k).inputs.iter().any(|p| p.n == "IN1");
            let (a, b) = if two { (rd!("IN1"), rd!("IN2")) } else { (rd!("IN"), rd!("N")) };
            if two { mv!("IN1", a.clone()); mv!("IN2", b.clone()); } else { mv!("IN", a.clone()); mv!("N", b.clone()); }
            let (res, ok) = arith(k, a.as_f64(), b.as_f64(), dt);
            eno = ok;
            out(x, "OUT", res);
        }
        "NEG" => { let a = rd!("IN"); mv!("IN", a.clone()); out(x, "OUT", match a { Value::Real(f) => Value::Real(-f), o => Value::Int(-o.as_i64()) }); }
        "ABS" => { let a = rd!("IN"); mv!("IN", a.clone()); out(x, "OUT", match a { Value::Real(f) => Value::Real(f.abs()), o => Value::Int(o.as_i64().abs()) }); }
        "SQRT" => { let a = rd!("IN").as_f64(); mv!("IN", Value::Real(a)); if a < 0.0 { eno = false; } out(x, "OUT", Value::Real(a.max(0.0).sqrt())); }
        "INV" => { let a = rd!("IN"); mv!("IN", a.clone()); out(x, "OUT", types::coerce(dt, &Value::Int(!a.as_i64()))); }
        "INC" | "DEC" => {
            let a = rd!("IN/OUT").as_i64();
            let res = types::coerce(dt, &Value::Int(a + if k == "INC" { 1 } else { -1 }));
            if let Some(o) = r.get("IN/OUT") { x.wr(o, res.clone()); }
            mv!("IN/OUT", res);
        }
        "LIMIT" => {
            let (mn, v, mx) = (rd!("MN"), rd!("IN"), rd!("MX"));
            mv!("MN", mn.clone()); mv!("IN", v.clone()); mv!("MX", mx.clone());
            let res = v.as_f64().max(mn.as_f64()).min(mx.as_f64());
            out(x, "OUT", Value::Real(res));
        }
        "CONV" | "ROUND" => {
            let v = rd!("IN"); mv!("IN", v.clone());
            let out_int = r.get("OUT").map(|o| types::is_int(o.ty())).unwrap_or(false);
            let res = match &v { Value::Real(f) if out_int => Value::Real(f.round()), o => o.clone() };
            out(x, "OUT", res);
        }
        "TRUNC" => { let v = rd!("IN"); mv!("IN", v.clone()); out(x, "OUT", Value::Real(v.as_f64().trunc())); }
        "NORM_X" => {
            let (mn, v, mx) = (rd!("MIN").as_f64(), rd!("VALUE").as_f64(), rd!("MAX").as_f64());
            mv!("MIN", Value::Real(mn)); mv!("VALUE", Value::Real(v)); mv!("MAX", Value::Real(mx));
            if mx == mn { eno = false; out(x, "OUT", Value::Real(0.0)); } else { out(x, "OUT", Value::Real((v - mn) / (mx - mn))); }
        }
        "SCALE_X" => {
            let (mn, v, mx) = (rd!("MIN").as_f64(), rd!("VALUE").as_f64(), rd!("MAX").as_f64());
            mv!("MIN", Value::Real(mn)); mv!("VALUE", Value::Real(v)); mv!("MAX", Value::Real(mx));
            let mut res = v * (mx - mn) + mn;
            if r.get("OUT").map(|o| types::is_int(o.ty())).unwrap_or(false) { res = res.round(); }
            out(x, "OUT", Value::Real(res));
        }
        _ => {}
    }
    eno
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ton() {
        let mut t = types::new_sys(types::SysKind::Timer);
        t.set("PT", Value::Int(1000));
        assert!(!timer_step("TON", &mut t, true, 0.0, false));
        assert!(!timer_step("TON", &mut t, true, 500.0, false));
        assert!(timer_step("TON", &mut t, true, 1000.0, false));
        assert_eq!(t.get_i("ET"), 1000);
        assert!(!timer_step("TON", &mut t, false, 1100.0, false));
    }
    #[test]
    fn ctu() {
        let mut c = types::new_sys(types::SysKind::Counter);
        c.set("PV", Value::Int(2));
        for v in [true, false, true] { counter_step("CTU", &mut c, CntIn { cu: v, ..Default::default() }); }
        assert_eq!(c.get_i("CV"), 2);
        assert!(c.get_b("Q"));
    }
    #[test]
    fn normalize_collapses() {
        let mut s = Series::new(vec![new_par(vec![Series::new(vec![Node::Elem(new_elem("NO"))]), Series::new(vec![])])]);
        normalize(&mut s);
        assert!(matches!(s.items[0], Node::Elem(_)));
    }
}
