//! PLC: operand resolution, compiler and runtime simulation (PLCSIM).

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;
use std::time::Instant;

use crate::lad::{self, Cls, Ctx};
use crate::model::{self, Block, Device, Plc, Var};
use crate::scl::{self, SclCtx};
use crate::types::{self, Addr, Value};

/* ---------------- Operand references ---------------- */

#[derive(Clone, Debug, PartialEq)]
pub enum Ref {
    Const { v: Value, ty: String },
    Mem { a: Addr, ty: String },
    Db { db: String, path: Vec<String>, ty: String },
    Loc { temp: bool, path: Vec<String>, ty: String },
}
impl Ref {
    pub fn ty(&self) -> &str { match self { Ref::Const { ty, .. } | Ref::Mem { ty, .. } | Ref::Db { ty, .. } | Ref::Loc { ty, .. } => ty } }
}

/// Compiled data of a LAD element: operand refs per pin and the operation data type.
#[derive(Clone, Debug, Default)]
pub struct CElem { pub r: HashMap<String, Ref>, pub dt: String }

#[derive(Clone, Debug, Default)]
pub struct Res {
    pub r: Option<Ref>,
    pub ty: String,
    pub addr: Option<String>,
    pub err: Option<String>,
    /// FB id when the operand is an FB instance
    pub fb: Option<String>,
    /// block id when `allow_blocks` and the operand names a block (FC call)
    pub block: Option<String>,
    pub lit: bool,
}
fn rerr(m: String) -> Res { Res { err: Some(m), ..Default::default() } }

/// Split `"Name".member."x"` / `Name.member` into name and path.
fn split_global(s: &str) -> Option<(String, Vec<String>)> {
    let mut segs = vec![];
    let c: Vec<char> = s.chars().collect();
    let mut i = 0;
    loop {
        if i >= c.len() { return None; }
        if c[i] == '"' {
            let j = (i + 1..c.len()).find(|&j| c[j] == '"')?;
            if j == i + 1 { return None; }
            segs.push(c[i + 1..j].iter().collect::<String>());
            i = j + 1;
        } else {
            if !(c[i].is_ascii_alphabetic() || c[i] == '_') { return None; }
            let mut j = i;
            while j < c.len() && (c[j].is_ascii_alphanumeric() || c[j] == '_') { j += 1; }
            segs.push(c[i..j].iter().collect::<String>());
            i = j;
        }
        if i == c.len() { break; }
        if c[i] != '.' { return None; }
        i += 1;
    }
    let name = segs.remove(0);
    Some((name, segs))
}

fn member_type(plc: &Plc, ty: &str, name: &str) -> Option<(String, String)> {
    if let Some(k) = types::sys_kind(ty) {
        return types::members(k).iter().find(|(n, _)| n.eq_ignore_ascii_case(name)).map(|(n, t)| (t.to_string(), n.to_string()));
    }
    let fb = plc.block_by_name(ty)?;
    if fb.ty != "FB" { return None; }
    for s in ["Input", "Output", "InOut", "Static"] {
        if let Some(v) = fb.iface.sec(s).iter().find(|v| v.name.eq_ignore_ascii_case(name)) { return Some((v.ty.clone(), v.name.clone())); }
    }
    None
}
fn walk_path(plc: &Plc, mut ty: String, path: &[String], label: &str) -> Result<(String, Vec<String>), String> {
    let mut names = vec![];
    let mut label = label.to_string();
    for seg in path {
        let Some((t, n)) = member_type(plc, &ty, seg) else { return Err(format!("\"{seg}\" is not a member of {label} ({ty}).")) };
        names.push(n); ty = t; label = seg.clone();
    }
    Ok((ty, names))
}
fn fb_id(plc: &Plc, ty: &str) -> Option<String> { plc.block_by_name(ty).filter(|b| b.ty == "FB").map(|b| b.id.clone()) }

/// Resolve an operand text in the context of a PLC (and optionally a code block).
pub fn resolve(plc: &Plc, blk: Option<&Block>, text: &str, allow_blocks: bool) -> Res {
    let s = text.trim();
    if s.is_empty() { return rerr("Operand missing.".into()); }
    if let Some(l) = types::parse_literal(s) {
        return Res { ty: l.ty.clone(), r: Some(Ref::Const { v: l.value, ty: l.ty }), lit: true, ..Default::default() };
    }
    if let Some(a) = Addr::parse(s) {
        let ty = plc.find_tag_by_addr(s).map(|t| t.ty.clone()).unwrap_or_else(|| types::default_type(a.size).to_string());
        return Res { r: Some(Ref::Mem { a, ty: ty.clone() }), ty, addr: Some(a.to_string()), ..Default::default() };
    }
    if let Some(local) = s.strip_prefix('#') {
        let Some(b) = blk.filter(|b| !b.is_db()) else { return rerr(format!("Local tag {s} not allowed here.")) };
        let Some((name, path)) = split_global(local) else { return rerr(format!("Invalid operand {s}.")) };
        for sec in model::SECTIONS {
            let Some(v) = b.iface.sec(sec).iter().find(|v| v.name.eq_ignore_ascii_case(&name)) else { continue };
            if sec == "Constant" {
                let val = types::parse_value(&v.ty, if v.def.is_empty() { "0" } else { &v.def }).unwrap_or_else(|_| types::def(&v.ty));
                return Res { r: Some(Ref::Const { v: val, ty: v.ty.clone() }), ty: v.ty.clone(), ..Default::default() };
            }
            return match walk_path(plc, v.ty.clone(), &path, &format!("#{}", v.name)) {
                Err(e) => rerr(e),
                Ok((ty, names)) => {
                    let mut p = vec![v.name.clone()];
                    p.extend(names);
                    Res { fb: fb_id(plc, &ty), r: Some(Ref::Loc { temp: sec == "Temp", path: p, ty: ty.clone() }), ty, ..Default::default() }
                }
            };
        }
        return rerr(format!("Tag {s} is not defined in the block interface."));
    }
    let Some((name, path)) = split_global(s) else { return rerr(format!("Invalid operand {s}.")) };
    if let Some(tag) = plc.find_tag(&name) {
        if !path.is_empty() { return rerr(format!("Tag \"{}\" has no members.", tag.name)); }
        let Some(a) = Addr::parse(&tag.addr) else { return rerr(format!("Tag \"{}\" has an invalid address.", tag.name)) };
        return Res { r: Some(Ref::Mem { a, ty: tag.ty.clone() }), ty: tag.ty.clone(), addr: Some(a.to_string()), ..Default::default() };
    }
    if path.is_empty() {
        if let Some(c) = plc.all_consts().find(|c| c.name.eq_ignore_ascii_case(&name)) {
            let v = types::parse_value(&c.ty, &c.value).unwrap_or_else(|_| types::def(&c.ty));
            return Res { r: Some(Ref::Const { v, ty: c.ty.clone() }), ty: c.ty.clone(), ..Default::default() };
        }
    }
    if let Some(b) = plc.block_by_name(&name) {
        if b.is_db() {
            let vars = plc.instance_vars(b);
            if path.is_empty() {
                let it = plc.db_type_name(b);
                let fb = b.instance_of.as_ref().filter(|io| types::sys_kind(io).is_none()).and_then(|io| plc.block(io)).map(|f| f.id.clone());
                return Res { r: Some(Ref::Db { db: b.name.clone(), path: vec![], ty: it.clone() }), ty: it, addr: Some(format!("%DB{}", b.number)), fb, ..Default::default() };
            }
            let Some(v) = vars.iter().find(|v| v.name.eq_ignore_ascii_case(&path[0])) else { return rerr(format!("\"{}\" is not defined in \"{}\".", path[0], b.name)) };
            return match walk_path(plc, v.ty.clone(), &path[1..], &v.name) {
                Err(e) => rerr(e),
                Ok((ty, names)) => {
                    let mut p = vec![v.name.clone()];
                    p.extend(names);
                    Res { fb: fb_id(plc, &ty), r: Some(Ref::Db { db: b.name.clone(), path: p, ty: ty.clone() }), ty, ..Default::default() }
                }
            };
        }
        if allow_blocks { return Res { block: Some(b.id.clone()), ty: b.ty.clone(), ..Default::default() }; }
    }
    rerr(format!("Tag \"{name}\" is not defined."))
}

/* ---------------- Compiler ---------------- */

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MsgType { Info, Ok, Warn, Err }
#[derive(Clone, Debug, PartialEq)]
pub enum GoKind { Block, Tags, Screen, HmiTags }
#[derive(Clone, Debug)]
pub struct Go { pub kind: GoKind, pub id: String, pub net: Option<String>, pub line: Option<usize> }
#[derive(Clone, Debug)]
pub struct Msg { pub ty: MsgType, pub path: String, pub text: String, pub go: Option<Go> }

#[derive(Clone, Debug)]
pub struct CompileResult {
    pub dev_id: String,
    pub ok: bool,
    pub errors: usize,
    pub warnings: usize,
    pub msgs: Vec<Msg>,
    pub prog: Option<Arc<Plc>>,
    pub time: chrono::DateTime<chrono::Local>,
}

fn compile_elem(plc: &Plc, blk: &Block, e: &model::Elem, errs: &mut Vec<String>) -> CElem {
    let sp = lad::spec(&e.k);
    let mut c = CElem::default();
    let mut types_seen: Vec<String> = vec![];
    let label = if sp.short.is_empty() { sp.name } else { sp.short };
    let mut op = |key: &str, want: &str, req: bool, w: bool, track: bool, errs: &mut Vec<String>, c: &mut CElem| {
        let txt = e.ops.get(key).map(|s| s.as_str()).unwrap_or("");
        if txt.is_empty() {
            if req { errs.push(format!("Operand {}of \"{}\" is not specified.", if key == "op" { String::new() } else { format!("\"{key}\" ") }, label)); }
            return;
        }
        let r = resolve(plc, Some(blk), txt, false);
        if let Some(er) = r.err { errs.push(er); return; }
        let rf = r.r.unwrap();
        if w && matches!(rf, Ref::Const { .. }) { errs.push(format!("Operand {txt} is a constant and cannot be written.")); return; }
        if !want.is_empty() && !types::compatible(want, &r.ty) {
            errs.push(format!("Operand {txt} has data type {}; {} expected.", r.ty, if want == "num" { "a number" } else { want }));
        }
        if track && !matches!(rf, Ref::Const { .. }) && types::is_num(&r.ty) { types_seen.push(r.ty.clone()); }
        c.r.insert(key.to_string(), rf);
    };
    match sp.cls {
        Cls::Contact => {
            if !sp.noop { op("op", "Bool", true, false, false, errs, &mut c); }
            if sp.edge { op("mem", "Bool", true, true, false, errs, &mut c); }
            return c;
        }
        Cls::Coil => { op("op", "Bool", true, true, false, errs, &mut c); return c; }
        Cls::Cmp => {
            op("in1", "", true, false, true, errs, &mut c);
            op("in2", "", true, false, true, errs, &mut c);
            c.dt = e.dt.clone().filter(|d| d != "Auto").or_else(|| types_seen.first().cloned()).unwrap_or_else(|| "Int".into());
            return c;
        }
        Cls::Box => {}
    }
    if e.k == "EMPTY" { errs.push("Empty box: click \"??\" and select an instruction.".into()); return c; }
    if sp.top { op("op", "Bool", true, true, false, errs, &mut c); }
    if let Some(inst) = sp.inst {
        op("inst", "", true, false, false, errs, &mut c);
        if let Some(r) = c.r.get("inst") {
            if types::sys_kind(r.ty()) != types::sys_kind(inst) {
                errs.push(format!("Instance {} must be of type {inst}.", e.ops.get("inst").cloned().unwrap_or_default()));
            }
        }
    }
    if e.k == "CALL" {
        let Some(b) = e.block.as_deref().and_then(|id| plc.block(id)) else { errs.push("The called block does not exist anymore.".into()); return c; };
        if b.ty == "FB" {
            let it = e.ops.get("inst").cloned().unwrap_or_default();
            let r = resolve(plc, Some(blk), &it, false);
            if let Some(er) = r.err { errs.push(format!("Instance data block: {er}")); }
            else if r.fb.as_deref() != Some(&b.id) { errs.push(format!("Instance {it} does not belong to FB \"{}\".", b.name)); }
            else { c.r.insert("inst".into(), r.r.unwrap()); }
        }
    }
    let (ins, outs) = lad::pins(e, Some(plc));
    let want = |t: &str| -> String { if t == "num" { "num".into() } else if t == "any" { String::new() } else { t.into() } };
    for (i, p) in ins.iter().enumerate() {
        if i == 0 && p.rung { continue; }
        op(&p.n, &want(&p.ty), p.req, p.w, true, errs, &mut c);
    }
    for (i, p) in outs.iter().enumerate() {
        if i == 0 && p.rung { continue; }
        op(&p.n, &want(&p.ty), p.req, true, true, errs, &mut c);
    }
    c.dt = e.dt.clone().filter(|d| d != "Auto").or_else(|| types_seen.first().cloned()).unwrap_or_else(|| "Int".into());
    if e.k == "MOVE" { if let Some(o) = c.r.get("OUT1") { c.dt = o.ty().to_string(); } }
    c
}

fn rung_closed(n: &model::Node) -> bool {
    match n {
        model::Node::Par { branches, .. } => branches.iter().all(|b| b.items.last().map(rung_closed).unwrap_or(false)),
        e => lad::is_output(e),
    }
}
fn has_empty_branch(s: &model::Series) -> bool {
    s.items.iter().any(|it| matches!(it, model::Node::Par { branches, .. } if branches.iter().any(|b| b.items.is_empty() || has_empty_branch(b))))
}

/// Compile a PLC. The result holds a compiled copy of the program for download.
pub fn compile(dev: &Device) -> CompileResult {
    let src = dev.plc().expect("compile: not a PLC");
    let mut prog = src.clone();
    let mut msgs = vec![];
    let (mut errors, mut warnings) = (0, 0);
    let mut add = |msgs: &mut Vec<Msg>, ty: MsgType, path: String, text: String, go: Option<Go>| {
        if ty == MsgType::Err { errors += 1; }
        if ty == MsgType::Warn { warnings += 1; }
        msgs.push(Msg { ty, path, text, go });
    };
    add(&mut msgs, MsgType::Info, dev.name.clone(), "Compiling started...".into(), None);
    let mut names = std::collections::HashSet::new();
    for tt in &src.tag_tables {
        let path = format!("{} > PLC tags > {}", dev.name, tt.name);
        let go = || Some(Go { kind: GoKind::Tags, id: tt.id.clone(), net: None, line: None });
        for t in &tt.tags {
            if !names.insert(t.name.to_lowercase()) { add(&mut msgs, MsgType::Err, path.clone(), format!("Tag name \"{}\" is used more than once.", t.name), go()); }
            match Addr::parse(&t.addr) {
                None => add(&mut msgs, MsgType::Err, path.clone(), format!("Tag \"{}\": invalid address \"{}\".", t.name, t.addr), go()),
                Some(a) if types::size_for(&t.ty) != Some(a.size) => add(&mut msgs, MsgType::Err, path.clone(), format!("Tag \"{}\": address {} does not fit data type {}.", t.name, t.addr, t.ty), go()),
                _ => {}
            }
        }
    }
    if !src.blocks.iter().any(|b| b.ty == "OB" && b.ob_kind == "ProgramCycle") {
        add(&mut msgs, MsgType::Warn, dev.name.clone(), "No program cycle OB (e.g. Main [OB1]) found.".into(), None);
    }
    for (bi, b) in src.blocks.iter().enumerate() {
        let path = format!("{} > Program blocks > {}", dev.name, b.label());
        let go = |net: Option<String>, line: Option<usize>| Some(Go { kind: GoKind::Block, id: b.id.clone(), net, line });
        let (mut be, mut bw) = (0, 0);
        if b.is_db() {
            if let Some(io) = &b.instance_of {
                if types::sys_kind(io).is_none() && src.block(io).is_none() { add(&mut msgs, MsgType::Err, path.clone(), "The function block of this instance DB does not exist.".into(), go(None, None)); be += 1; }
            }
            for v in &b.vars {
                if !v.start.is_empty() && types::is_elementary(&v.ty) && types::parse_value(&v.ty, &v.start).is_err() {
                    add(&mut msgs, MsgType::Err, path.clone(), format!("{}: invalid start value \"{}\".", v.name, v.start), go(None, None)); be += 1;
                }
            }
        } else if b.lang == "SCL" {
            let (ast, d) = scl::compile(src, b);
            for (line, m) in d.errors { add(&mut msgs, MsgType::Err, path.clone(), m, go(None, Some(line))); be += 1; }
            for (line, m) in d.warnings { add(&mut msgs, MsgType::Warn, path.clone(), m, go(None, Some(line))); bw += 1; }
            prog.blocks[bi].ast = ast.map(Arc::new);
        } else {
            for (ni, net) in b.networks.iter().enumerate() {
                let mut errs = vec![];
                let mut compiled: HashMap<String, CElem> = HashMap::new();
                for e in lad::elems(&net.rung) { let c = compile_elem(src, b, e, &mut errs); compiled.insert(e.id.clone(), c); }
                if let Some(last) = net.rung.items.last() { if !rung_closed(last) { errs.push("The rung is not closed. End it with a coil or a box.".into()); } }
                for m in errs { add(&mut msgs, MsgType::Err, path.clone(), format!("Network {}: {m}", ni + 1), go(Some(net.id.clone()), None)); be += 1; }
                if has_empty_branch(&net.rung) { add(&mut msgs, MsgType::Warn, path.clone(), format!("Network {}: Empty branch (acts as a bypass wire).", ni + 1), go(Some(net.id.clone()), None)); bw += 1; }
                for e in lad::elems_mut(&mut prog.blocks[bi].networks[ni].rung) {
                    if let Some(c) = compiled.remove(&e.id) { e.c = Some(Box::new(c)); }
                }
            }
        }
        if be == 0 {
            add(&mut msgs, MsgType::Ok, path, format!("Block was successfully compiled.{}", if bw > 0 { format!(" ({bw} warning{})", if bw > 1 { "s" } else { "" }) } else { String::new() }), go(None, None));
        }
    }
    msgs.push(Msg { ty: if errors > 0 { MsgType::Err } else { MsgType::Ok }, path: dev.name.clone(), text: format!("Compiling finished (errors: {errors}; warnings: {warnings})"), go: None });
    CompileResult { dev_id: dev.id.clone(), ok: errors == 0, errors, warnings, msgs, prog: Some(Arc::new(prog)), time: chrono::Local::now() }
}

/// Signature of a block for online/offline comparison.
pub fn sig(b: &Block) -> String { serde_json::to_string(b).unwrap_or_default() }

/* ---------------- Runtime simulation ---------------- */

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode { Stop, Run }

#[derive(Clone, Debug)]
pub struct DiagEntry { pub time: chrono::DateTime<chrono::Local>, pub text: String, pub ty: MsgType }

pub struct Mem {
    pub i: Vec<u8>,
    pub q: Vec<u8>,
    pub m: Vec<u8>,
    pub dbs: BTreeMap<String, Value>,
    pub mon: HashMap<String, Value>,
}
impl Mem {
    fn area(&self, a: char) -> &Vec<u8> { match a { 'I' => &self.i, 'Q' => &self.q, _ => &self.m } }
    fn area_mut(&mut self, a: char) -> &mut Vec<u8> { match a { 'I' => &mut self.i, 'Q' => &mut self.q, _ => &mut self.m } }
}

pub fn rd_bytes(buf: &[u8], a: &Addr, ty: &str) -> Value {
    let get = |k: usize| buf.get(a.byte + k).copied().unwrap_or(0);
    match a.size {
        'X' => Value::Bool((get(0) >> a.bit) & 1 == 1),
        'B' => match ty { "SInt" => Value::Int(get(0) as i8 as i64), "Char" => Value::Str((get(0) as char).to_string()), _ => Value::Int(get(0) as i64) },
        'W' => { let u = u16::from_be_bytes([get(0), get(1)]); if ty == "Int" { Value::Int(u as i16 as i64) } else { Value::Int(u as i64) } }
        _ => {
            let b = [get(0), get(1), get(2), get(3)];
            match ty { "Real" => Value::Real(f32::from_be_bytes(b) as f64), "DInt" | "Time" => Value::Int(i32::from_be_bytes(b) as i64), _ => Value::Int(u32::from_be_bytes(b) as i64) }
        }
    }
}
pub fn wr_bytes(buf: &mut [u8], a: &Addr, ty: &str, v: &Value) {
    let n = a.bytes().max(1);
    if a.byte + n > buf.len() { return; }
    match a.size {
        'X' => { if v.truthy() { buf[a.byte] |= 1 << a.bit } else { buf[a.byte] &= !(1 << a.bit) } }
        'B' => { buf[a.byte] = if ty == "Char" { match v { Value::Str(s) => s.chars().next().map(|c| c as u32 as u8).unwrap_or(32), _ => 32 } } else { types::coerce("Byte", v).as_i64() as u8 }; }
        'W' => { let u = types::coerce("Word", v).as_i64() as u16; buf[a.byte..a.byte + 2].copy_from_slice(&u.to_be_bytes()); }
        _ => {
            let b = if ty == "Real" { (v.as_f64() as f32).to_be_bytes() } else { (types::coerce("DWord", v).as_i64() as u32).to_be_bytes() };
            buf[a.byte..a.byte + 4].copy_from_slice(&b);
        }
    }
}

pub struct Sim {
    pub dev_id: String,
    pub name: String,
    pub model: String,
    pub ip: String,
    pub mem: Mem,
    /// Input image set from PLCSIM (copied to I at every cycle start)
    pub inputs: Vec<u8>,
    pub state: Mode,
    pub error: bool,
    pub prog: Option<Arc<Plc>>,
    pub sigs: HashMap<String, String>,
    pub scan: u64,
    t0: Instant,
    pub cyc_last: f64,
    pub cyc_min: f64,
    pub cyc_max: f64,
    pub diag: Vec<DiagEntry>,
    cyclic_last: HashMap<String, f64>,
    first: bool,
    last_tick: f64,
}

#[derive(Clone, Debug, Default)]
pub struct Frame { pub vars: Value, pub temp: Value, pub fc: bool }

impl Sim {
    pub fn new(dev: &Device) -> Sim {
        let mut s = Sim {
            dev_id: dev.id.clone(), name: dev.name.clone(), model: dev.model.clone(), ip: dev.ip.clone(),
            mem: Mem { i: vec![0; 1024], q: vec![0; 1024], m: vec![0; 8192], dbs: BTreeMap::new(), mon: HashMap::new() },
            inputs: vec![0; 1024], state: Mode::Stop, error: false, prog: None, sigs: HashMap::new(), scan: 0, t0: Instant::now(),
            cyc_last: 0.0, cyc_min: 0.0, cyc_max: 0.0, diag: vec![], cyclic_last: HashMap::new(), first: true, last_tick: 0.0,
        };
        s.log("Power on - CPU changes from operating mode POWER UP to STOP", MsgType::Info);
        s
    }
    pub fn log(&mut self, text: &str, ty: MsgType) {
        self.diag.insert(0, DiagEntry { time: chrono::Local::now(), text: text.into(), ty });
        self.diag.truncate(200);
    }
    pub fn now(&self) -> f64 { self.t0.elapsed().as_secs_f64() * 1000.0 }

    pub fn download(&mut self, comp: &CompileResult, src: &Plc) {
        let Some(prog) = comp.prog.clone() else { return };
        self.sigs = src.blocks.iter().map(|b| (b.id.clone(), sig(b))).collect();
        let n = prog.blocks.len();
        self.prog = Some(prog);
        let old = std::mem::take(&mut self.mem.dbs);
        self.init_data(&old, true);
        self.log(&format!("Download of {n} blocks completed"), MsgType::Info);
    }

    fn init_vars(prog: &Plc, vars: &[Var], prev: Option<&Value>, keep: bool) -> Value {
        let mut o = BTreeMap::new();
        for v in vars {
            let pv = prev.and_then(|p| p.field(&v.name));
            if let Some(k) = types::sys_kind(&v.ty) {
                o.insert(v.name.clone(), match pv { Some(x) if x.is_struct() => x.clone(), _ => types::new_sys(k) });
                continue;
            }
            if let Some(fb) = prog.block_by_name(&v.ty).filter(|b| b.ty == "FB") {
                o.insert(v.name.clone(), Self::init_vars(prog, &model::fb_vars(fb), pv, keep));
                continue;
            }
            if let Some(x) = pv {
                let same = std::mem::discriminant(x) == std::mem::discriminant(&types::def(&v.ty));
                if same && (v.retain || keep) { o.insert(v.name.clone(), x.clone()); continue; }
            }
            let sv = if !v.start.is_empty() { &v.start } else { &v.def };
            let val = if sv.is_empty() { types::def(&v.ty) } else { types::parse_value(&v.ty, sv).unwrap_or_else(|_| types::def(&v.ty)) };
            o.insert(v.name.clone(), val);
        }
        Value::Struct(o)
    }
    fn init_data(&mut self, old: &BTreeMap<String, Value>, keep_all: bool) {
        let Some(prog) = self.prog.clone() else { return };
        let mut dbs = BTreeMap::new();
        for b in prog.blocks.iter().filter(|b| b.is_db()) {
            let vars = prog.instance_vars(b);
            dbs.insert(b.name.clone(), Self::init_vars(&prog, &vars, old.get(&b.name), keep_all));
        }
        self.mem.dbs = dbs;
    }
    pub fn set_mode(&mut self, run: bool, error: bool) {
        if run {
            if self.state == Mode::Run { return; }
            if self.prog.is_none() { self.log("No program loaded - CPU remains in STOP", MsgType::Warn); return; }
            self.error = false;
            // warm restart: reset non-retentive data
            let keep = self.mem.m.clone();
            self.mem.m.iter_mut().for_each(|b| *b = 0);
            let prog = self.prog.clone().unwrap();
            for t in prog.all_tags().filter(|t| t.retain) {
                if let Some(a) = Addr::parse(&t.addr) {
                    if a.area == 'M' { let n = a.bytes().max(1); if a.byte + n <= keep.len() { self.mem.m[a.byte..a.byte + n].copy_from_slice(&keep[a.byte..a.byte + n]); } }
                }
            }
            let old = std::mem::take(&mut self.mem.dbs);
            self.init_data(&old, false);
            self.first = true;
            self.cyclic_last.clear();
            self.cyc_last = 0.0; self.cyc_min = 0.0; self.cyc_max = 0.0;
            self.state = Mode::Run;
            self.log("CPU changes from STOP to RUN mode", MsgType::Info);
        } else {
            if self.state == Mode::Stop && !error { return; }
            self.state = Mode::Stop;
            self.mem.q.iter_mut().for_each(|b| *b = 0);
            if error { self.error = true; self.log("CPU changes to STOP mode due to an error", MsgType::Err); }
            else { self.log("CPU changes from RUN to STOP mode (operating mode switch)", MsgType::Info); }
        }
    }
    pub fn mres(&mut self) {
        self.set_mode(false, false);
        self.mem.m.iter_mut().for_each(|b| *b = 0);
        self.mem.q.iter_mut().for_each(|b| *b = 0);
        self.prog = None; self.sigs.clear(); self.mem.dbs.clear(); self.error = false;
        self.log("Memory reset (MRES) executed", MsgType::Info);
    }

    /// Read an operand from outside (watch tables, HMI, monitoring).
    pub fn read(&self, r: &Ref) -> Value {
        match r {
            Ref::Const { v, .. } => v.clone(),
            Ref::Mem { a, ty } => rd_bytes(self.mem.area(a.area), a, ty),
            Ref::Db { db, path, ty } => {
                let mut o = self.mem.dbs.get(db);
                for p in path { o = o.and_then(|x| x.field(p)); }
                o.cloned().unwrap_or_else(|| types::def(ty))
            }
            Ref::Loc { ty, .. } => types::def(ty),
        }
    }
    /// Write from outside (HMI / watch table). Writes to %I also go into the PLCSIM input image.
    pub fn ext_write(&mut self, r: &Ref, v: &Value) {
        match r {
            Ref::Mem { a, ty } => {
                let v = types::coerce(ty, v);
                if a.area == 'I' { wr_bytes(&mut self.inputs, a, ty, &v); }
                wr_bytes(self.mem.area_mut(a.area), a, ty, &v);
            }
            Ref::Db { db, path, ty } => {
                let v = if types::is_elementary(ty) { types::coerce(ty, v) } else { v.clone() };
                if let Some(o) = nav_mut(self.mem.dbs.get_mut(db), &path[..path.len().saturating_sub(1)]) {
                    if let Some(last) = path.last() { o.set(last, v); }
                }
            }
            _ => {}
        }
    }
    pub fn set_input(&mut self, a: &Addr, ty: &str, v: &Value) {
        let a2 = Addr { area: 'I', ..*a };
        wr_bytes(&mut self.inputs, &a2, ty, &types::coerce(ty, v));
    }
    pub fn get_input(&self, a: &Addr, ty: &str) -> Value { rd_bytes(&self.inputs, &Addr { area: 'I', ..*a }, ty) }

    /// Run the cycles that are due (10 ms cycle). Call from the UI loop.
    pub fn pump(&mut self) {
        let now = self.now();
        let mut n = 0;
        while now - self.last_tick >= 10.0 && n < 5 { self.last_tick += 10.0; self.tick(); n += 1; }
        if now - self.last_tick > 50.0 { self.last_tick = now; }
    }

    pub fn tick(&mut self) {
        let now = self.now();
        if let Some(prog) = self.prog.clone() {
            if prog.clock_mem.on {
                let per = [100.0, 200.0, 400.0, 500.0, 800.0, 1000.0, 1600.0, 2000.0];
                let mut b = 0u8;
                for (i, p) in per.iter().enumerate() { if now % p < p / 2.0 { b |= 1 << i; } }
                if let Some(x) = self.mem.m.get_mut(prog.clock_mem.byte) { *x = b; }
            }
            if prog.sys_mem.on {
                let v = (if self.state == Mode::Run && self.first { 1 } else { 0 }) | 4;
                if let Some(x) = self.mem.m.get_mut(prog.sys_mem.byte) { *x = v; }
            }
        }
        let inputs = self.inputs.clone();
        self.mem.i.copy_from_slice(&inputs);
        if self.state != Mode::Run { return; }
        let Some(prog) = self.prog.clone() else { return };
        let start = Instant::now();
        self.scan += 1;
        let mut obs: Vec<&Block> = prog.blocks.iter().filter(|b| b.ty == "OB").collect();
        obs.sort_by(|a, b| a.number.partial_cmp(&b.number).unwrap());
        let mut abort: Option<String> = None;
        let first = self.first;
        let mut run = |sim: &mut Sim, ob: &Block, abort: &mut Option<String>| {
            if abort.is_some() { return; }
            let mut vars = BTreeMap::new();
            vars.insert("Initial_Call".to_string(), Value::Bool(first));
            vars.insert("Remanence".to_string(), Value::Bool(false));
            let mut temp = Sim::init_vars(&prog, &ob.iface.temp, None, false);
            temp.set("Initial_Call", Value::Bool(first));
            let mut frame = Frame { vars: Value::Struct(vars), temp, fc: false };
            let scan = sim.scan;
            let mut x = Exec { prog: &prog, mem: &mut sim.mem, frame: &mut frame, blk: ob, depth: 0, now, start, cycle_max: prog.cycle_max, abort, scan };
            x.run_block();
        };
        if first { for ob in obs.iter().filter(|o| o.ob_kind == "Startup") { run(self, ob, &mut abort); } }
        for ob in obs.iter().filter(|o| o.ob_kind == "ProgramCycle") { run(self, ob, &mut abort); }
        for ob in obs.iter().filter(|o| o.ob_kind == "CyclicInterrupt") {
            let last = self.cyclic_last.get(&ob.id).copied().unwrap_or(0.0);
            if now - last >= if ob.cycle_time > 0.0 { ob.cycle_time } else { 100.0 } { self.cyclic_last.insert(ob.id.clone(), now); run(self, ob, &mut abort); }
        }
        if prog.sys_mem.on { if let Some(x) = self.mem.m.get_mut(prog.sys_mem.byte) { *x &= !1; } }
        let dt = start.elapsed().as_secs_f64() * 1000.0;
        if let Some(e) = abort {
            self.log(&format!("Runtime error: {e}"), MsgType::Err);
            self.set_mode(false, true);
            return;
        }
        if dt > prog.cycle_max {
            self.log(&format!("Runtime error: Maximum cycle time exceeded ({dt:.1} ms)"), MsgType::Err);
            self.set_mode(false, true);
            return;
        }
        self.first = false;
        self.cyc_last = dt;
        self.cyc_max = self.cyc_max.max(dt);
        self.cyc_min = if self.cyc_min > 0.0 { self.cyc_min.min(dt) } else { dt };
    }
}

fn nav<'a>(mut o: Option<&'a Value>, path: &[String]) -> Option<&'a Value> { for p in path { o = o.and_then(|x| x.field(p)); } o }
fn nav_mut<'a>(mut o: Option<&'a mut Value>, path: &[String]) -> Option<&'a mut Value> { for p in path { o = o.and_then(|x| x.field_mut(p)); } o }

/// Execution context for one block invocation.
struct Exec<'a> {
    prog: &'a Plc,
    mem: &'a mut Mem,
    frame: &'a mut Frame,
    blk: &'a Block,
    depth: u32,
    now: f64,
    start: Instant,
    cycle_max: f64,
    abort: &'a mut Option<String>,
    scan: u64,
}

impl Exec<'_> {
    fn root(&self, r: &Ref) -> Option<&Value> {
        match r {
            Ref::Db { db, .. } => self.mem.dbs.get(db),
            Ref::Loc { temp, .. } => Some(if *temp && !self.frame.fc { &self.frame.temp } else { &self.frame.vars }),
            _ => None,
        }
    }
    fn root_mut(&mut self, r: &Ref) -> Option<&mut Value> {
        match r {
            Ref::Db { db, .. } => self.mem.dbs.get_mut(db),
            Ref::Loc { temp, .. } => Some(if *temp && !self.frame.fc { &mut self.frame.temp } else { &mut self.frame.vars }),
            _ => None,
        }
    }
    fn path(r: &Ref) -> &[String] { match r { Ref::Db { path, .. } | Ref::Loc { path, .. } => path, _ => &[] } }
    fn obj_clone(&self, r: &Ref) -> Option<Value> { nav(self.root(r), Self::path(r)).cloned() }
    fn set_obj(&mut self, r: &Ref, v: Value) {
        let p = Self::path(r).to_vec();
        if p.is_empty() { if let Some(o) = self.root_mut(r) { *o = v; } return; }
        if let Some(o) = nav_mut(self.root_mut(r), &p[..p.len() - 1]) { o.set(&p[p.len() - 1], v); }
    }

    fn run_block(&mut self) {
        let blk = self.blk;
        self.mem.mon.insert(format!("b{}", blk.id), Value::Int(self.scan as i64));
        if blk.lang == "SCL" {
            if let Some(ast) = blk.ast.clone() { scl::exec(&ast, self); }
            return;
        }
        for net in &blk.networks {
            if self.abort.is_some() { return; }
            self.mem.mon.insert(format!("r{}", net.id), Value::Bool(true));
            lad::exec(&net.rung, true, self);
        }
    }

    fn call_block_inner(&mut self, callee: &Block, inst: Option<&Ref>, ins: HashMap<String, Value>, outs: HashMap<String, Ref>) {
        if self.depth > 12 { *self.abort = Some("Block nesting depth exceeded".into()); return; }
        let prog = self.prog;
        let temp = Sim::init_vars(prog, &callee.iface.temp, None, false);
        let (mut vars, fc) = if callee.ty == "FB" {
            (inst.and_then(|r| self.obj_clone(r)).unwrap_or_else(|| Sim::init_vars(prog, &model::fb_vars(callee), None, false)), false)
        } else {
            let mut all: Vec<Var> = callee.iface.input.clone();
            all.extend(callee.iface.output.iter().cloned());
            all.extend(callee.iface.in_out.iter().cloned());
            let mut v = Sim::init_vars(prog, &all, None, false);
            if let (Value::Struct(m), Value::Struct(t)) = (&mut v, temp.clone()) { for (k, x) in t { m.insert(k, x); } }
            (v, true)
        };
        for sec in ["Input", "InOut"] {
            for v in callee.iface.sec(sec) {
                if let Some(x) = ins.get(&v.name.to_ascii_uppercase()) {
                    vars.set(&v.name, if types::is_elementary(&v.ty) { types::coerce(&v.ty, x) } else { x.clone() });
                }
            }
        }
        let mut frame = Frame { vars, temp, fc };
        {
            let mut x = Exec { prog, mem: &mut *self.mem, frame: &mut frame, blk: callee, depth: self.depth + 1, now: self.now, start: self.start, cycle_max: self.cycle_max, abort: &mut *self.abort, scan: self.scan };
            x.run_block();
        }
        for sec in ["Output", "InOut"] {
            for v in callee.iface.sec(sec) {
                if let Some(r) = outs.get(&v.name.to_ascii_uppercase()) {
                    let val = frame.vars.field(&v.name).cloned().unwrap_or_else(|| types::def(&v.ty));
                    self.wr(r, val);
                }
            }
        }
        if callee.ty == "FB" { if let Some(r) = inst { self.set_obj(r, frame.vars); } }
    }
}

impl Ctx for Exec<'_> {
    fn rd(&mut self, r: &Ref) -> Value {
        match r {
            Ref::Const { v, .. } => v.clone(),
            Ref::Mem { a, ty } => rd_bytes(self.mem.area(a.area), a, ty),
            _ => nav(self.root(r), Self::path(r)).cloned().unwrap_or_else(|| types::def(r.ty())),
        }
    }
    fn wr(&mut self, r: &Ref, v: Value) {
        let ty = r.ty().to_string();
        let v = if types::is_elementary(&ty) { types::coerce(&ty, &v) } else { v };
        match r {
            Ref::Const { .. } => {}
            Ref::Mem { a, ty } => { let a = *a; wr_bytes(self.mem.area_mut(a.area), &a, ty, &v); }
            _ => { if !Self::path(r).is_empty() { self.set_obj(r, v); } }
        }
    }
    fn with_obj(&mut self, r: &Ref, f: &mut dyn FnMut(&mut Value)) -> bool {
        let p = Self::path(r).to_vec();
        match nav_mut(self.root_mut(r), &p) { Some(o) => { f(o); true } None => false }
    }
    fn call(&mut self, e: &model::Elem, pin: bool) -> bool {
        if !pin { return false; }
        let Some(c) = e.c.as_deref() else { return false };
        let prog = self.prog;
        let Some(callee) = e.block.as_deref().and_then(|id| prog.block(id)) else { return false };
        let mut ins = HashMap::new();
        let mut outs = HashMap::new();
        for sec in ["Input", "InOut"] { for v in callee.iface.sec(sec) { if let Some(r) = c.r.get(&v.name) { let x = self.rd(r); ins.insert(v.name.to_ascii_uppercase(), x); } } }
        for sec in ["Output", "InOut"] { for v in callee.iface.sec(sec) { if let Some(r) = c.r.get(&v.name) { outs.insert(v.name.to_ascii_uppercase(), r.clone()); } } }
        let inst = if callee.ty == "FB" { c.r.get("inst").cloned() } else { None };
        self.call_block_inner(callee, inst.as_ref(), ins, outs);
        for (k, r) in &c.r { if k != "inst" { let v = self.rd(r); self.mem.mon.insert(format!("v{}.{}", e.id, k), v); } }
        true
    }
    fn now(&self) -> f64 { self.now }
    fn mon(&mut self, key: String, v: Value) { self.mem.mon.insert(key, v); }
    fn monitoring(&self) -> bool { true }
}

impl SclCtx for Exec<'_> {
    fn check(&mut self) -> bool {
        if self.start.elapsed().as_secs_f64() * 1000.0 > self.cycle_max { *self.abort = Some("Maximum cycle time exceeded".into()); return false; }
        true
    }
    fn call_block(&mut self, block: &str, inst: Option<&Ref>, ins: HashMap<String, Value>, outs: HashMap<String, Ref>) {
        let prog = self.prog;
        if let Some(b) = prog.block(block) { self.call_block_inner(b, inst, ins, outs); }
    }
    fn mon_key(&self, nid: usize) -> String { format!("s{}.{}", self.blk.id, nid) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::*;

    fn plc_dev() -> Project {
        let mut p = Project::new("T", "", "", "");
        let cat = catalog_find(DevType::Plc, "CPU 1214C DC/DC/DC").unwrap();
        p.add_plc(&cat, None);
        p
    }
    #[test]
    fn resolve_ops() {
        let mut p = plc_dev();
        let plc = p.devices[0].plc_mut().unwrap();
        plc.add_tag(Tag::new("Start", "Bool", "%I0.0", ""));
        let r = resolve(plc, None, "\"Start\"", false);
        assert_eq!(r.addr.as_deref(), Some("%I0.0"));
        assert!(resolve(plc, None, "\"Nope\"", false).err.is_some());
        assert_eq!(resolve(plc, None, "%MW10", false).ty, "Word");
        assert_eq!(resolve(plc, None, "T#5s", false).ty, "Time");
    }
    #[test]
    fn latch_runs() {
        let mut p = plc_dev();
        {
            let plc = p.devices[0].plc_mut().unwrap();
            plc.add_tag(Tag::new("Start", "Bool", "%I0.0", ""));
            plc.add_tag(Tag::new("Stop", "Bool", "%I0.1", ""));
            plc.add_tag(Tag::new("Motor", "Bool", "%Q0.0", ""));
            let mut e1 = lad::new_elem("NO"); e1.ops.insert("op".into(), "\"Start\"".into());
            let mut e2 = lad::new_elem("NO"); e2.ops.insert("op".into(), "\"Motor\"".into());
            let mut e3 = lad::new_elem("NC"); e3.ops.insert("op".into(), "\"Stop\"".into());
            let mut e4 = lad::new_elem("COIL"); e4.ops.insert("op".into(), "\"Motor\"".into());
            plc.blocks[0].networks[0].rung.items = vec![
                lad::new_par(vec![Series::new(vec![Node::Elem(e1)]), Series::new(vec![Node::Elem(e2)])]),
                Node::Elem(e3), Node::Elem(e4)];
        }
        let c = compile(&p.devices[0]);
        assert!(c.ok, "{:?}", c.msgs.iter().map(|m| &m.text).collect::<Vec<_>>());
        let mut sim = Sim::new(&p.devices[0]);
        sim.download(&c, p.devices[0].plc().unwrap());
        sim.set_mode(true, false);
        let a0 = Addr::parse("%I0.0").unwrap();
        sim.set_input(&a0, "Bool", &Value::Bool(true));
        sim.tick();
        assert_eq!(sim.mem.q[0] & 1, 1);
        sim.set_input(&a0, "Bool", &Value::Bool(false));
        sim.tick();
        assert_eq!(sim.mem.q[0] & 1, 1, "latched");
        sim.set_input(&Addr::parse("%I0.1").unwrap(), "Bool", &Value::Bool(true));
        sim.tick();
        assert_eq!(sim.mem.q[0] & 1, 0, "stopped");
    }
    #[test]
    fn scl_fb_with_timer() {
        let mut p = plc_dev();
        {
            let plc = p.devices[0].plc_mut().unwrap();
            let fbi = plc.new_block("FB", Some("Blinker"), "SCL", "", None, None, false);
            let fb = &mut plc.blocks[fbi];
            fb.iface.input.push(Var::new("Enable", "Bool"));
            fb.iface.output.push(Var::new("Out", "Bool"));
            fb.iface.stat.push(Var::new("T1", "TON_TIME"));
            fb.iface.stat.push(Var::new("Cnt", "Int"));
            fb.iface.temp.push(Var::new("i", "Int"));
            fb.scl = "#T1(IN := #Enable AND NOT #T1.Q, PT := T#20MS);\nIF #T1.Q THEN\n  #Out := NOT #Out;\n  #Cnt := #Cnt + 1;\nEND_IF;\nFOR #i := 1 TO 3 DO\n  ;\nEND_FOR;".into();
            let fbid = fb.id.clone();
            plc.new_block("DB", Some("Blinker_DB"), "", "", None, Some(fbid.clone()), false);
            let mut call = lad::new_elem("CALL");
            call.block = Some(fbid);
            call.ops.insert("inst".into(), "\"Blinker_DB\"".into());
            call.ops.insert("Enable".into(), "TRUE".into());
            call.ops.insert("Out".into(), "%M40.0".into());
            plc.blocks[0].networks[0].rung.items = vec![Node::Elem(call)];
        }
        let c = compile(&p.devices[0]);
        assert!(c.ok, "{:?}", c.msgs.iter().map(|m| &m.text).collect::<Vec<_>>());
        let mut sim = Sim::new(&p.devices[0]);
        sim.download(&c, p.devices[0].plc().unwrap());
        sim.set_mode(true, false);
        let t = Instant::now();
        while t.elapsed().as_millis() < 200 { sim.tick(); std::thread::sleep(std::time::Duration::from_millis(2)); }
        let cnt = sim.mem.dbs["Blinker_DB"].get_i("Cnt");
        assert!(cnt >= 3, "cnt {cnt}");
        assert_eq!(sim.state, Mode::Run);
    }
    #[test]
    fn endless_loop_stops_cpu() {
        let mut p = plc_dev();
        {
            let plc = p.devices[0].plc_mut().unwrap();
            plc.blocks[0].lang = "SCL".into();
            plc.blocks[0].scl = "WHILE TRUE DO\n  %MW0 := %MW0 + 1;\nEND_WHILE;".into();
        }
        let c = compile(&p.devices[0]);
        assert!(c.ok, "{:?}", c.msgs.iter().map(|m| &m.text).collect::<Vec<_>>());
        let mut sim = Sim::new(&p.devices[0]);
        sim.download(&c, p.devices[0].plc().unwrap());
        sim.set_mode(true, false);
        sim.tick();
        assert_eq!(sim.state, Mode::Stop);
        assert!(sim.error);
    }
}
