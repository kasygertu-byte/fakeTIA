//! HMI: object types, tag binding, connections, compile, runtime state (values, alarms,
//! system functions) and the example screen.

use std::collections::{BTreeMap, HashMap, VecDeque};
use std::time::Instant;

use serde_json::json;

use crate::model::{self, uid, unique_name, Alarm, Conn, Device, FnCall, HmiTag, Item, Project, Screen};
use crate::plc::{self, CompileResult, GoKind, Go, Msg, MsgType, Ref, Sim};
use crate::types::{self, Value};

pub struct TypeDef {
    pub key: &'static str,
    pub name: &'static str,
    pub cat: &'static str,
    pub w: f64,
    pub h: f64,
    /// Only available on Comfort panels (not on Basic Panels)
    pub comfort: bool,
    pub props: serde_json::Value,
}

pub fn types() -> Vec<TypeDef> {
    let t = |key, name, cat, w, h, comfort, props| TypeDef { key, name, cat, w, h, comfort, props };
    vec![
        t("line", "Line", "Basic objects", 120.0, 4.0, false, json!({"color": "#000000", "width": 2})),
        t("ellipse", "Ellipse", "Basic objects", 100.0, 60.0, false, json!({"fill": "#9fc6e7", "border": "#000000", "bw": 1})),
        t("circle", "Circle", "Basic objects", 50.0, 50.0, false, json!({"fill": "#9fc6e7", "border": "#000000", "bw": 1})),
        t("rect", "Rectangle", "Basic objects", 120.0, 70.0, false, json!({"fill": "#9fc6e7", "border": "#000000", "bw": 1, "radius": 0})),
        t("text", "Text field", "Basic objects", 120.0, 26.0, false, json!({"text": "Text", "size": 16, "color": "#000000", "fill": "transparent", "bold": false, "align": "left"})),
        t("graphic", "Graphic view", "Basic objects", 80.0, 80.0, false, json!({"shape": "motor", "color": "#9aa4ad"})),
        t("iofield", "I/O field", "Elements", 110.0, 30.0, false, json!({"tag": "", "mode": "io", "fmt": "dec", "dec": 0, "unit": "", "size": 16, "fill": "#ffffff", "color": "#000000", "align": "right"})),
        t("button", "Button", "Elements", 110.0, 44.0, false, json!({"text": "Text", "size": 15, "fill": "#dfe5ea", "color": "#000000"})),
        t("symio", "Symbolic I/O field", "Elements", 130.0, 30.0, false, json!({"tag": "", "list": "0=Off\n1=On", "mode": "out", "size": 15, "fill": "#ffffff", "color": "#000000"})),
        t("switch", "Switch", "Elements", 100.0, 36.0, false, json!({"tag": "", "on": "ON", "off": "OFF"})),
        t("bar", "Bar", "Elements", 44.0, 150.0, false, json!({"tag": "", "min": 0, "max": 100, "color": "#2fae2f", "fill": "#e7ebef", "dir": "up"})),
        t("gauge", "Gauge", "Elements", 160.0, 160.0, true, json!({"tag": "", "min": 0, "max": 100, "unit": "", "title": ""})),
        t("slider", "Slider", "Elements", 200.0, 40.0, true, json!({"tag": "", "min": 0, "max": 100})),
        t("datetime", "Date/time field", "Elements", 170.0, 30.0, false, json!({"size": 14, "fill": "#ffffff", "color": "#000000"})),
        t("alarmview", "Alarm view", "Controls", 520.0, 200.0, false, json!({})),
        t("trendview", "Trend view", "Controls", 400.0, 220.0, false, json!({"tags": "", "min": 0, "max": 100, "span": 60})),
    ]
}
pub fn type_def(key: &str) -> TypeDef { types().into_iter().find(|t| t.key == key).unwrap_or_else(|| types().remove(0)) }
pub const GRAPHICS: &[&str] = &["motor", "pump", "valve", "tank", "fan", "lamp", "conveyor", "pipe", "sensor"];
pub const TAG_ITEMS: &[&str] = &["iofield", "symio", "switch", "bar", "gauge", "slider"];

pub const FUNCS: &[&str] = &["SetBit", "ResetBit", "InvertBit", "SetBitWhileKeyPressed", "SetValue", "IncreaseValue", "DecreaseValue", "ActivateScreen", "StopRuntime"];
pub fn func_has_tag(f: &str) -> bool { !matches!(f, "ActivateScreen" | "StopRuntime") }
pub fn func_has_value(f: &str) -> bool { matches!(f, "SetValue" | "IncreaseValue" | "DecreaseValue") }
pub fn func_has_screen(f: &str) -> bool { f == "ActivateScreen" }

pub fn is_basic(dev: &Device) -> bool { model::Hmi::is_basic(&dev.model) }

pub fn new_item(dev: &Device, ty: &str, x: f64, y: f64) -> Item {
    let d = type_def(ty);
    let names: Vec<String> = dev.hmi().map(|h| h.screens.iter().flat_map(|s| s.items.iter().map(|i| i.name.clone())).collect()).unwrap_or_default();
    Item {
        id: uid(), ty: ty.into(), name: unique_name(&names, &format!("{}_1", d.name)),
        x: x.round(), y: y.round(), w: d.w, h: d.h,
        p: d.props.as_object().cloned().unwrap_or_default(), ..Default::default()
    }
}

pub fn add_screen(dev: &mut Device) -> String {
    let h = dev.hmi_mut().unwrap();
    let names: Vec<String> = h.screens.iter().map(|s| s.name.clone()).collect();
    let n = h.screens.iter().map(|s| s.number as i64).max().unwrap_or(0) + 1;
    let s = Screen { id: uid(), name: unique_name(&names, "Screen_1"), number: n as f64, bg: "#d6dde3".into(), items: vec![] };
    let id = s.id.clone();
    h.screens.push(s);
    id
}

/// Make sure the HMI has a connection to `plc_id`; returns the connection name.
pub fn ensure_connection(p: &mut Project, hmi_id: &str, plc_id: &str) -> Option<String> {
    let plc_model = p.dev(plc_id)?.model.clone();
    let hd = p.dev_mut(hmi_id)?;
    hd.networked = true;
    let h = hd.hmi_mut()?;
    let name = if let Some(c) = h.connections.iter().find(|c| c.plc_id == plc_id) { c.name.clone() } else {
        let names: Vec<String> = h.connections.iter().map(|c| c.name.clone()).collect();
        let name = unique_name(&names, "HMI_Connection_1");
        let driver = if plc_model.contains(" 15") { "SIMATIC S7 1500" } else { "SIMATIC S7 1200" };
        h.connections.push(Conn { id: uid(), name: name.clone(), plc_id: plc_id.into(), driver: driver.into() });
        name
    };
    if let Some(pd) = p.dev_mut(plc_id) { pd.networked = true; }
    Some(name)
}

/// PLC behind an HMI tag's connection.
pub fn plc_of<'a>(p: &'a Project, hmi: &Device, tag: &HmiTag) -> Option<&'a Device> {
    let h = hmi.hmi()?;
    let c = h.connections.iter().find(|c| c.name == tag.conn)?;
    p.dev(&c.plc_id)
}

pub struct PickItem { pub v: String, pub t: String }
/// Entries for HMI tag pickers: HMI tags, then PLC tags and DB members not yet used.
pub fn tag_pick_list(p: &Project, hmi: &Device) -> Vec<PickItem> {
    let Some(h) = hmi.hmi() else { return vec![] };
    let mut out: Vec<PickItem> = h.all_tags().map(|t| PickItem { v: t.name.clone(), t: format!("{}  {}", t.ty, if t.conn.is_empty() { "<Internal>".to_string() } else { format!("({})", t.plc_tag) }) }).collect();
    for c in &h.connections {
        let Some(pd) = p.dev(&c.plc_id) else { continue };
        let Some(pl) = pd.plc() else { continue };
        for g in pl.all_tags() {
            let op = format!("\"{}\"", g.name);
            if g.hmi_access && !h.all_tags().any(|t| t.plc_tag == op) { out.push(PickItem { v: format!("{}.{}", pd.name, op), t: format!("{} {} - PLC tag", g.ty, g.addr) }); }
        }
        for b in pl.blocks.iter().filter(|b| b.is_db() && b.instance_of.is_none()) {
            for v in &b.vars { if types::is_elementary(&v.ty) { out.push(PickItem { v: format!("{}.\"{}\".{}", pd.name, b.name, v.name), t: format!("{} - DB", v.ty) }); } }
        }
    }
    out
}

/// Resolve user input to an HMI tag name. A PLC tag reference creates a connected HMI tag.
/// Ok(None) for empty input, Ok(Some(name)) on success, Err(message) if it cannot be bound.
pub fn bind_tag(p: &mut Project, hmi_id: &str, text: &str) -> Result<Option<String>, String> {
    let text = text.trim();
    if text.is_empty() { return Ok(None); }
    let hd = p.dev(hmi_id).ok_or("HMI not found")?;
    let h = hd.hmi().ok_or("not an HMI")?;
    if let Some(t) = h.find_tag(text) { return Ok(Some(t.name.clone())); }
    // "PLC_1."Tag"" or plain PLC tag
    let mut plc_id: Option<String> = None;
    let mut op = String::new();
    if let Some((dn, rest)) = text.split_once('.') {
        if rest.starts_with('"') { if let Some(pd) = p.plcs().find(|d| d.name == dn) { plc_id = Some(pd.id.clone()); op = rest.to_string(); } }
    }
    if plc_id.is_none() {
        if let Some(c) = h.connections.first() {
            if let Some(pd) = p.dev(&c.plc_id) {
                op = if text.starts_with('"') { text.to_string() } else { format!("\"{text}\"") };
                if plc::resolve(pd.plc().unwrap(), None, &op, false).err.is_none() { plc_id = Some(pd.id.clone()); }
            }
        }
    }
    let Some(plc_id) = plc_id else {
        return Err(format!("\"{text}\" is neither an HMI tag nor a PLC tag. Create it in the HMI tags table, or connect the HMI to a PLC."));
    };
    let r = plc::resolve(p.dev(&plc_id).unwrap().plc().unwrap(), None, &op, false);
    if let Some(e) = r.err { return Err(e); }
    let conn = ensure_connection(p, hmi_id, &plc_id).ok_or("connection failed")?;
    let h = p.dev_mut(hmi_id).unwrap().hmi_mut().unwrap();
    let names: Vec<String> = h.all_tags().map(|t| t.name.clone()).collect();
    let name = unique_name(&names, &op.replace('"', "").replace('.', "_"));
    h.tag_tables[0].tags.push(HmiTag { id: uid(), name: name.clone(), ty: r.ty, conn, plc_tag: op, acq: "100 ms".into(), comment: String::new() });
    Ok(Some(name))
}

/// Trigger address of a discrete alarm as PLC address (bit 0 of a word = low byte = %M(n+1).0).
pub fn trigger_addr(p: &Project, hmi: &Device, a: &Alarm) -> String {
    let Some(h) = hmi.hmi() else { return String::new() };
    let Some(g) = h.find_tag(&a.tag) else { return String::new() };
    let Some(pd) = plc_of(p, hmi, g) else { return String::new() };
    let r = plc::resolve(pd.plc().unwrap(), None, &g.plc_tag, false);
    match r.r {
        Some(Ref::Mem { a: m, .. }) if r.err.is_none() => {
            if m.size == 'X' { return format!("%{}{}.{}", m.area, m.byte, m.bit); }
            let bit = a.bit as usize;
            format!("%{}{}.{}", m.area, m.byte + m.bytes() - 1 - bit / 8, bit % 8)
        }
        _ if r.err.is_none() => "<symbolic access>".into(),
        _ => String::new(),
    }
}

/// Rename references to an HMI tag in screens and alarms.
pub fn rename_tag_refs(dev: &mut Device, from: &str, to: &str) {
    let Some(h) = dev.hmi_mut() else { return };
    for s in h.screens.iter_mut() {
        for it in s.items.iter_mut() {
            if it.ps("tag") == from { it.set_s("tag", to); }
            if it.p.contains_key("tags") {
                let v: Vec<String> = it.ps("tags").split(',').map(|x| { let x = x.trim(); if x == from { to.to_string() } else { x.to_string() } }).collect();
                it.set_s("tags", &v.join(", "));
            }
            if let Some(a) = &mut it.anim.appearance { if a.tag == from { a.tag = to.into(); } }
            if let Some(v) = &mut it.anim.visibility { if v.tag == from { v.tag = to.into(); } }
            for k in ["click", "press", "release"] { for f in it.ev.get_mut(k).iter_mut() { if f.tag == from { f.tag = to.into(); } } }
        }
    }
    for a in h.alarms.iter_mut() { if a.tag == from { a.tag = to.into(); } }
}

/* ---------------- compile ---------------- */

pub fn compile(p: &Project, dev: &Device) -> CompileResult {
    let h = dev.hmi().unwrap();
    let mut msgs: Vec<Msg> = vec![];
    fn add(msgs: &mut Vec<Msg>, ty: MsgType, path: String, text: String, go: Option<Go>) { msgs.push(Msg { ty, path, text, go }); }
    add(&mut msgs, MsgType::Info, dev.name.clone(), "Compiling started...".into(), None);
    let go_tags = || Some(Go { kind: GoKind::HmiTags, id: "*".into(), net: None, line: None });
    for g in h.all_tags() {
        if g.conn.is_empty() { continue; }
        let Some(pd) = plc_of(p, dev, g) else {
            add(&mut msgs, MsgType::Err, format!("{} > HMI tags", dev.name), format!("Tag \"{}\": connection \"{}\" does not exist.", g.name, g.conn), go_tags());
            continue;
        };
        if let Some(e) = plc::resolve(pd.plc().unwrap(), None, &g.plc_tag, false).err {
            add(&mut msgs, MsgType::Err, format!("{} > HMI tags", dev.name), format!("Tag \"{}\": PLC tag {} - {e}", g.name, if g.plc_tag.is_empty() { "(empty)" } else { &g.plc_tag }), go_tags());
        }
    }
    let basic = is_basic(dev);
    for scr in &h.screens {
        let path = format!("{} > Screens > {}", dev.name, scr.name);
        let go = || Some(Go { kind: GoKind::Screen, id: scr.id.clone(), net: None, line: None });
        for it in &scr.items {
            let td = type_def(&it.ty);
            if td.comfort && basic {
                add(&mut msgs, MsgType::Err, path.clone(), format!("{}: the object type \"{}\" is not supported by {}. Use a Comfort panel or replace it (e.g. Bar + I/O field).", it.name, td.name, dev.model), go());
            }
            let missing = |tag: &str, what: &str| -> Option<String> {
                if !tag.is_empty() && h.find_tag(tag).is_none() { Some(format!("{}: {what} tag \"{tag}\" does not exist.", it.name)) } else { None }
            };
            if TAG_ITEMS.contains(&it.ty.as_str()) {
                let t = it.ps("tag");
                if t.is_empty() { add(&mut msgs, MsgType::Warn, path.clone(), format!("{}: no process tag configured.", it.name), go()); }
                else if let Some(m) = missing(&t, "process") { add(&mut msgs, MsgType::Err, path.clone(), m, go()); }
            }
            if let Some(a) = &it.anim.appearance { if let Some(m) = missing(&a.tag, "animation") { add(&mut msgs, MsgType::Err, path.clone(), m, go()); } }
            if let Some(v) = &it.anim.visibility { if let Some(m) = missing(&v.tag, "visibility") { add(&mut msgs, MsgType::Err, path.clone(), m, go()); } }
            for k in ["click", "press", "release"] {
                for f in it.ev.get(k) {
                    if func_has_tag(&f.func) {
                        if f.tag.is_empty() { add(&mut msgs, MsgType::Err, path.clone(), format!("{}: {} has no tag.", it.name, f.func), go()); }
                        else if let Some(m) = missing(&f.tag, &f.func) { add(&mut msgs, MsgType::Err, path.clone(), m, go()); }
                    }
                    if func_has_screen(&f.func) && !h.screens.iter().any(|s| s.id == f.screen) {
                        add(&mut msgs, MsgType::Err, path.clone(), format!("{}: ActivateScreen has no valid screen.", it.name), go());
                    }
                }
            }
        }
    }
    let errors = msgs.iter().filter(|m| m.ty == MsgType::Err).count();
    let warnings = msgs.iter().filter(|m| m.ty == MsgType::Warn).count();
    msgs.push(Msg { ty: if errors > 0 { MsgType::Err } else { MsgType::Ok }, path: dev.name.clone(), text: format!("Compiling finished (errors: {errors}; warnings: {warnings})"), go: None });
    CompileResult { dev_id: dev.id.clone(), ok: errors == 0, errors, warnings, msgs, prog: None, time: chrono::Local::now() }
}

/* ---------------- runtime ---------------- */

#[derive(Clone, Debug)]
pub struct AlarmState { pub a: Alarm, pub st: &'static str, pub t: chrono::DateTime<chrono::Local> }

pub struct Runtime {
    /// Snapshot of the HMI device taken when the runtime was started
    pub dev: Device,
    pub internal: HashMap<String, Value>,
    pub alarms: BTreeMap<i64, AlarmState>,
    pub screen_id: String,
    pub msg: Option<(String, Instant)>,
    pub trends: HashMap<String, HashMap<String, VecDeque<(f64, f64)>>>,
    pub t0: Instant,
    pub stop: bool,
    /// item id being edited (I/O field input) and its text
    pub edit: Option<(String, String)>,
    /// item id currently pressed
    pub pressed: Option<String>,
    /// a quick tap (press and release in one frame) is released at this time
    pub release_at: Option<Instant>,
    refs: HashMap<String, Option<(String, Ref)>>,
}

impl Runtime {
    pub fn new(dev: &Device) -> Runtime {
        let h = dev.hmi().unwrap();
        let screen = h.start_screen.clone().filter(|s| h.screens.iter().any(|x| &x.id == s)).or_else(|| h.screens.first().map(|s| s.id.clone())).unwrap_or_default();
        Runtime { dev: dev.clone(), internal: HashMap::new(), alarms: BTreeMap::new(), screen_id: screen, msg: None, trends: HashMap::new(), t0: Instant::now(), stop: false, edit: None, pressed: None, release_at: None, refs: HashMap::new() }
    }
    fn hmi(&self) -> &model::Hmi { self.dev.hmi().unwrap() }
    pub fn tag_def(&self, name: &str) -> Option<&HmiTag> { self.hmi().all_tags().find(|t| t.name == name) }
    pub fn tag_type(&self, name: &str) -> String { self.tag_def(name).map(|t| t.ty.clone()).unwrap_or_default() }
    pub fn flash(&mut self, m: impl Into<String>) { self.msg = Some((m.into(), Instant::now())); }
    pub fn screen(&self) -> Option<&Screen> { self.hmi().screens.iter().find(|s| s.id == self.screen_id).or(self.hmi().screens.first()) }

    /// PLC device id and compiled reference of a connected tag (resolved against the downloaded program).
    fn plc_ref(&mut self, name: &str, p: &Project, sims: &HashMap<String, Sim>) -> Option<(String, Ref)> {
        let g = self.tag_def(name)?.clone();
        let c = self.hmi().connections.iter().find(|c| c.name == g.conn)?.clone();
        let sim = sims.get(&c.plc_id)?;
        let key = format!("{}|{}|{}", c.plc_id, g.plc_tag, sim.prog.as_ref().map(|p| std::sync::Arc::as_ptr(p) as usize).unwrap_or(0));
        if let Some(r) = self.refs.get(&key) { return r.clone(); }
        let r = match &sim.prog {
            Some(prog) => plc::resolve(prog, None, &g.plc_tag, false),
            None => plc::resolve(p.dev(&c.plc_id)?.plc()?, None, &g.plc_tag, false),
        };
        let v = if r.err.is_none() { r.r.map(|x| (c.plc_id.clone(), x)) } else { None };
        self.refs.insert(key, v.clone());
        v
    }
    /// Current value of an HMI tag; None = no connection ("#####").
    pub fn val(&mut self, name: &str, p: &Project, sims: &HashMap<String, Sim>) -> Option<Value> {
        let g = self.tag_def(name)?.clone();
        if g.conn.is_empty() { return Some(self.internal.entry(g.name.clone()).or_insert_with(|| types::def(&g.ty)).clone()); }
        let (pid, r) = self.plc_ref(name, p, sims)?;
        let v = sims.get(&pid)?.read(&r);
        if v.is_struct() { None } else { Some(v) }
    }
    pub fn write(&mut self, name: &str, v: Value, p: &Project, sims: &mut HashMap<String, Sim>) {
        let Some(g) = self.tag_def(name).cloned() else { return };
        if g.conn.is_empty() { self.internal.insert(g.name.clone(), types::coerce(&g.ty, &v)); return; }
        match self.plc_ref(name, p, sims) {
            Some((pid, r)) => { if let Some(s) = sims.get_mut(&pid) { s.ext_write(&r, &v); } }
            None => self.flash("No connection to the PLC."),
        }
    }

    /// Execute a list of system functions (an event). `phase`: "press", "release" or "click".
    pub fn run_fns(&mut self, list: &[FnCall], phase: &str, p: &Project, sims: &mut HashMap<String, Sim>) {
        for f in list {
            let cur = if f.tag.is_empty() { None } else { self.val(&f.tag, p, sims) };
            let curf = cur.as_ref().map(|v| v.as_f64()).unwrap_or(0.0);
            let num = |s: &str, d: f64| -> f64 { if s.trim().is_empty() { d } else { types::parse_literal(s).map(|l| l.value.as_f64()).unwrap_or(d) } };
            match f.func.as_str() {
                "SetBit" => self.write(&f.tag, Value::Bool(true), p, sims),
                "ResetBit" => self.write(&f.tag, Value::Bool(false), p, sims),
                "InvertBit" => self.write(&f.tag, Value::Bool(!cur.map(|v| v.truthy()).unwrap_or(false)), p, sims),
                "SetBitWhileKeyPressed" => self.write(&f.tag, Value::Bool(phase != "release"), p, sims),
                "SetValue" => {
                    let v = types::parse_literal(&f.value).map(|l| l.value).unwrap_or_else(|| Value::Str(f.value.clone()));
                    self.write(&f.tag, v, p, sims)
                }
                "IncreaseValue" => self.write(&f.tag, Value::Real(curf + num(&f.value, 1.0)), p, sims),
                "DecreaseValue" => self.write(&f.tag, Value::Real(curf - num(&f.value, 1.0)), p, sims),
                "ActivateScreen" => { if !f.screen.is_empty() { self.screen_id = f.screen.clone(); self.edit = None; } return; }
                "StopRuntime" => { self.stop = true; return; }
                _ => {}
            }
        }
    }

    /// Evaluate discrete alarms and sample trends. Call about every 100 ms.
    pub fn update(&mut self, p: &Project, sims: &HashMap<String, Sim>) {
        let alarms = self.hmi().alarms.clone();
        for a in alarms {
            if a.tag.is_empty() { continue; }
            let Some(v) = self.val(&a.tag, p, sims) else { continue };
            let on = match v { Value::Bool(b) => b, o => (o.as_i64() >> (a.bit as i64)) & 1 == 1 };
            let id = a.id as i64;
            let cur = self.alarms.get(&id).map(|x| x.st);
            if on && (cur.is_none() || cur == Some("IO")) {
                self.alarms.insert(id, AlarmState { a, st: "I", t: chrono::Local::now() });
            } else if !on {
                if let Some(c) = cur {
                    if c == "IA" || a.cls != "Errors" { self.alarms.remove(&id); } else if c == "I" { self.alarms.get_mut(&id).unwrap().st = "IO"; }
                }
            }
        }
        // trends
        let now = self.t0.elapsed().as_secs_f64();
        let mut items: Vec<(String, Vec<String>, f64)> = vec![];
        if let Some(s) = self.screen() { for it in s.items.iter().filter(|i| i.ty == "trendview") { items.push((it.id.clone(), it.ps("tags").split(',').map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect(), it.pf("span").max(1.0))); } }
        for (id, tags, span) in items {
            for tg in tags {
                let Some(v) = self.val(&tg, p, sims) else { continue };
                let d = self.trends.entry(id.clone()).or_default().entry(tg).or_default();
                d.push_back((now, v.as_f64()));
                while d.front().map(|f| now - f.0 > span + 2.0).unwrap_or(false) { d.pop_front(); }
            }
        }
    }
    pub fn alarm_list(&self) -> Vec<AlarmState> { let mut l: Vec<AlarmState> = self.alarms.values().cloned().collect(); l.sort_by(|a, b| b.t.cmp(&a.t)); l }
    pub fn ack_all(&mut self) {
        let ids: Vec<i64> = self.alarms.keys().copied().collect();
        for id in ids {
            let st = self.alarms[&id].st;
            if st == "I" { self.alarms.get_mut(&id).unwrap().st = "IA"; } else if st == "IO" { self.alarms.remove(&id); }
        }
    }
}

/// Result of the appearance/visibility animations of an item.
#[derive(Default, Clone)]
pub struct AnimState { pub visible: bool, pub bg: Option<String>, pub fg: Option<String>, pub flash: bool }
pub fn anim_state(it: &Item, val: &mut dyn FnMut(&str) -> Option<Value>) -> AnimState {
    let mut out = AnimState { visible: true, ..Default::default() };
    if let Some(ap) = &it.anim.appearance {
        if !ap.tag.is_empty() {
            if let Some(v) = val(&ap.tag) {
                let nv = v.as_f64();
                for r in &ap.rows {
                    let s = r.v.trim();
                    let (lo, hi) = match s.split_once('-').filter(|(a, _)| !a.trim().is_empty()) {
                        Some((a, b)) => (a.trim().parse::<f64>().ok(), b.trim().parse::<f64>().ok()),
                        None => (s.parse::<f64>().ok(), s.parse::<f64>().ok()),
                    };
                    let (Some(lo), Some(hi)) = (lo, hi) else { continue };
                    if nv >= lo && nv <= hi {
                        if !r.bg.is_empty() { out.bg = Some(r.bg.clone()); }
                        if !r.fg.is_empty() { out.fg = Some(r.fg.clone()); }
                        out.flash = r.flash;
                        break;
                    }
                }
            }
        }
    }
    if let Some(vi) = &it.anim.visibility {
        if !vi.tag.is_empty() {
            if let Some(v) = val(&vi.tag) {
                let nv = v.as_f64();
                let inr = nv >= vi.min && nv <= vi.max;
                out.visible = if vi.hide { !inr } else { inr };
            }
        }
    }
    out
}

/// Parse a symbolic I/O text list ("0=Off\n1=On").
pub fn parse_list(s: &str) -> Vec<(i64, String)> {
    s.lines().filter_map(|l| { let (a, b) = l.split_once('=')?; Some((a.trim().parse().ok()?, b.trim().to_string())) }).collect()
}

/// Format a value for an I/O field.
pub fn fmt_io(v: Option<&Value>, it: &Item, ty: &str) -> String {
    let Some(v) = v else { return "#####".into() };
    let fmt = it.ps("fmt");
    match fmt.as_str() {
        "string" => return v.to_string(),
        "hex" => return format!("{:X}", v.as_i64() as u32),
        "bin" => return format!("{:b}", v.as_i64() as u32),
        _ => {}
    }
    if ty == "Time" { return types::fmt_time(v.as_i64()); }
    if let Value::Str(s) = v { return s.clone(); }
    let dec = (it.pf("dec").max(0.0) as usize).min(6);
    let unit = it.ps("unit");
    format!("{:.*}{}", dec, v.as_f64(), if unit.is_empty() { String::new() } else { format!(" {unit}") })
}
pub fn fmt_short(v: f64) -> String { let r = (v * 10.0).round() / 10.0; if r.fract() == 0.0 { format!("{}", r as i64) } else { format!("{r}") } }

/// Parse I/O field input for a tag type; Err with a message for invalid / out-of-range input.
pub fn parse_input(txt: &str, it: &Item, ty: &str) -> Result<Value, String> {
    let t = txt.trim();
    if ty == "String" { return Ok(Value::Str(txt.to_string())); }
    let n: f64 = match it.ps("fmt").as_str() {
        "hex" => i64::from_str_radix(t, 16).map_err(|_| "invalid hexadecimal number".to_string())? as f64,
        "bin" => i64::from_str_radix(t, 2).map_err(|_| "invalid binary number".to_string())? as f64,
        _ => { let v = types::parse_value(if ty.is_empty() { "Real" } else { ty }, t)?; if ty == "Bool" { return Ok(v); } if types::is_real(ty) || ty.is_empty() { return Ok(v); } types::parse_literal(t).map(|l| l.value.as_f64()).unwrap_or(v.as_f64()) }
    };
    if let Some((lo, hi)) = types::int_limits(ty) {
        if n < lo as f64 || n > hi as f64 { return Err(format!("value {t} is outside the limits of {ty} ({lo} .. {hi})")); }
    }
    Ok(types::coerce(ty, &Value::Real(n)))
}

/* ---------------- example ---------------- */

pub fn build_example(p: &mut Project, hmi_id: &str, plc_id: &str) {
    let conn = ensure_connection(p, hmi_id, plc_id).unwrap();
    let dev_snapshot = p.dev(hmi_id).unwrap().clone();
    let hd = p.dev_mut(hmi_id).unwrap();
    let h = hd.hmi_mut().unwrap();
    let tag = |h: &mut model::Hmi, name: &str, ty: &str| h.tag_tables[0].tags.push(HmiTag { id: uid(), name: name.into(), ty: ty.into(), conn: conn.clone(), plc_tag: format!("\"{name}\""), acq: "100 ms".into(), comment: String::new() });
    for n in ["HMI_Start", "HMI_Stop", "HMI_Reset", "Motor", "Lamp_Running", "Lamp_Batch_Done", "Start_PB"] { tag(h, n, "Bool"); }
    tag(h, "Parts_Count", "Int");
    tag(h, "Level_Percent", "Real");
    let s2 = Screen { id: uid(), name: "Alarms".into(), number: 2.0, bg: "#d6dde3".into(), items: vec![] };
    let s2id = s2.id.clone();
    let s1id = h.screens[0].id.clone();
    let mut dev = dev_snapshot;
    let mut items: Vec<Item> = vec![];
    let mut add = |dev: &mut Device, items: &mut Vec<Item>, ty: &str, x: f64, y: f64, w: f64, hh: f64, props: serde_json::Value| -> usize {
        let mut it = new_item(dev, ty, x, y);
        it.w = w; it.h = hh;
        if let Some(o) = props.as_object() { for (k, v) in o { it.p.insert(k.clone(), v.clone()); } }
        dev.hmi_mut().unwrap().screens[0].items.push(it.clone());
        items.push(it);
        items.len() - 1
    };
    let ev = |press: &str| model::Events { press: vec![FnCall { func: "SetBitWhileKeyPressed".into(), tag: press.into(), ..Default::default() }], ..Default::default() };
    add(&mut dev, &mut items, "rect", 0.0, 0.0, 800.0, 50.0, json!({"fill": "#2d4a5c", "bw": 0}));
    add(&mut dev, &mut items, "text", 16.0, 10.0, 500.0, 30.0, json!({"text": "Conveyor control", "size": 22, "color": "#ffffff", "bold": true}));
    add(&mut dev, &mut items, "datetime", 600.0, 12.0, 180.0, 26.0, json!({"size": 13}));
    let i = add(&mut dev, &mut items, "button", 40.0, 90.0, 140.0, 56.0, json!({"text": "START", "fill": "#7bd07b", "size": 18})); items[i].ev = ev("HMI_Start");
    let i = add(&mut dev, &mut items, "button", 40.0, 160.0, 140.0, 56.0, json!({"text": "STOP", "fill": "#f08080", "size": 18})); items[i].ev = ev("HMI_Stop");
    let i = add(&mut dev, &mut items, "graphic", 230.0, 80.0, 120.0, 110.0, json!({"shape": "motor", "color": "#9aa4ad"}));
    items[i].anim.appearance = Some(model::Appearance { tag: "Motor".into(), rows: vec![model::ARow { v: "0".into(), bg: "#9aa4ad".into(), ..Default::default() }, model::ARow { v: "1".into(), bg: "#22c022".into(), ..Default::default() }] });
    add(&mut dev, &mut items, "graphic", 360.0, 120.0, 260.0, 60.0, json!({"shape": "conveyor", "color": "#7d8a96"}));
    add(&mut dev, &mut items, "text", 230.0, 195.0, 200.0, 22.0, json!({"text": "Conveyor motor", "size": 14}));
    let i = add(&mut dev, &mut items, "circle", 660.0, 90.0, 50.0, 50.0, json!({"fill": "#5b646b", "border": "#222222", "bw": 2}));
    items[i].anim.appearance = Some(model::Appearance { tag: "Lamp_Running".into(), rows: vec![model::ARow { v: "0".into(), bg: "#5b646b".into(), ..Default::default() }, model::ARow { v: "1".into(), bg: "#33ff33".into(), ..Default::default() }] });
    add(&mut dev, &mut items, "text", 625.0, 145.0, 130.0, 22.0, json!({"text": "Running", "size": 14, "align": "center"}));
    add(&mut dev, &mut items, "text", 40.0, 260.0, 170.0, 30.0, json!({"text": "Parts counted:", "size": 16}));
    add(&mut dev, &mut items, "iofield", 210.0, 260.0, 100.0, 30.0, json!({"tag": "Parts_Count", "mode": "out", "size": 16}));
    let i = add(&mut dev, &mut items, "button", 330.0, 255.0, 130.0, 40.0, json!({"text": "Reset counter", "size": 14})); items[i].ev = ev("HMI_Reset");
    let i = add(&mut dev, &mut items, "circle", 480.0, 258.0, 34.0, 34.0, json!({"fill": "#5b646b", "border": "#222222", "bw": 2}));
    items[i].anim.appearance = Some(model::Appearance { tag: "Lamp_Batch_Done".into(), rows: vec![model::ARow { v: "0".into(), bg: "#5b646b".into(), ..Default::default() }, model::ARow { v: "1".into(), bg: "#ffcc00".into(), flash: true, ..Default::default() }] });
    add(&mut dev, &mut items, "text", 520.0, 262.0, 150.0, 26.0, json!({"text": "Batch done", "size": 14}));
    add(&mut dev, &mut items, "text", 40.0, 320.0, 170.0, 26.0, json!({"text": "Tank level:", "size": 16}));
    add(&mut dev, &mut items, "iofield", 210.0, 318.0, 100.0, 30.0, json!({"tag": "Level_Percent", "mode": "out", "dec": 1, "unit": "%", "size": 16}));
    add(&mut dev, &mut items, "graphic", 660.0, 220.0, 110.0, 230.0, json!({"shape": "tank", "color": "#cfd9e2"}));
    add(&mut dev, &mut items, "bar", 695.0, 250.0, 40.0, 170.0, json!({"tag": "Level_Percent", "min": 0, "max": 100, "color": "#2c74c9"}));
    let i = add(&mut dev, &mut items, "button", 40.0, 420.0, 140.0, 44.0, json!({"text": "Alarms \u{25B8}", "size": 15}));
    items[i].ev = model::Events { click: vec![FnCall { func: "ActivateScreen".into(), screen: s2id.clone(), ..Default::default() }], ..Default::default() };
    h.screens[0].items = items;
    // alarm screen
    let mut s2 = s2;
    let mut av = new_item(&dev, "alarmview", 20.0, 60.0); av.w = 760.0; av.h = 330.0;
    let mut t2 = new_item(&dev, "text", 20.0, 15.0); t2.set_s("text", "Alarms"); t2.set_f("size", 22.0); t2.set_b("bold", true); t2.w = 300.0; t2.h = 34.0;
    let mut back = new_item(&dev, "button", 20.0, 410.0); back.set_s("text", "\u{25C2} Back");
    back.ev.click = vec![FnCall { func: "ActivateScreen".into(), screen: s1id, ..Default::default() }];
    s2.items = vec![av, t2, back];
    h.screens.push(s2);
    h.alarms.push(Alarm { id: 1.0, name: "Batch_done".into(), text: "Batch of 10 parts completed - reset the counter".into(), cls: "Warnings".into(), tag: "Lamp_Batch_Done".into(), bit: 0.0 });
    h.alarms.push(Alarm { id: 2.0, name: "Start_pressed".into(), text: "Start push button pressed (field)".into(), cls: "Errors".into(), tag: "Start_PB".into(), bit: 0.0 });
}

/// The complete example project (conveyor with PLC program and HMI).
pub fn example_project() -> Project {
    use crate::lad::{new_elem, new_par};
    use crate::model::{catalog_find, DevType, Node, Series, Tag};
    let mut p = Project::new("Example_Motor", "", "", "Example project");
    let plc_id = p.add_plc(&catalog_find(DevType::Plc, "CPU 1214C DC/DC/DC").unwrap(), None);
    {
        let d = p.dev_mut(&plc_id).unwrap().plc_mut().unwrap();
        d.clock_mem.on = true;
        for (n, t, a, c) in [
            ("Start_PB", "Bool", "%I0.0", "Start push button (NO)"), ("Stop_PB", "Bool", "%I0.1", "Stop push button (NO contact in the field)"), ("Part_Sensor", "Bool", "%I0.2", "Part sensor"),
            ("Motor", "Bool", "%Q0.0", "Conveyor motor"), ("Lamp_Running", "Bool", "%Q0.1", "Running lamp"), ("Lamp_Batch_Done", "Bool", "%Q0.2", "Batch complete"),
            ("HMI_Start", "Bool", "%M10.0", "Start from HMI"), ("HMI_Stop", "Bool", "%M10.1", "Stop from HMI"), ("HMI_Reset", "Bool", "%M10.2", "Reset counter from HMI"),
            ("Clock_1Hz", "Bool", "%M0.5", "Clock memory 1 Hz"), ("Level_Raw", "Int", "%IW64", "Tank level analog input"), ("Level_Percent", "Real", "%MD20", "Tank level in %"),
            ("Parts_Count", "Int", "%MW30", "Counted parts"), ("Norm_Level", "Real", "%MD24", "Normalized level"),
        ] { d.add_tag(Tag::new(n, t, a, c)); }
        d.new_block("DB", Some("IEC_Timer_0_DB"), "", "", None, Some("IEC_TIMER".into()), true);
        d.new_block("DB", Some("IEC_Counter_0_DB"), "", "", None, Some("IEC_COUNTER".into()), true);
        let e = |k: &str, ops: &[(&str, &str)]| { let mut x = new_elem(k); for (a, b) in ops { x.ops.insert(a.to_string(), b.to_string()); } Node::Elem(x) };
        let s = |items: Vec<Node>| Series::new(items);
        let net = |title: &str, items: Vec<Node>| { let mut n = model::Network::new(); n.title = title.into(); n.rung.items = items; n };
        let mut nx = e("NORM_X", &[("MIN", "0"), ("VALUE", "\"Level_Raw\""), ("MAX", "27648"), ("OUT", "\"Norm_Level\"")]);
        if let Node::Elem(x) = &mut nx { x.dt = Some("Int".into()); }
        let mut sx = e("SCALE_X", &[("MIN", "0.0"), ("VALUE", "\"Norm_Level\""), ("MAX", "100.0"), ("OUT", "\"Level_Percent\"")]);
        if let Node::Elem(x) = &mut sx { x.dt = Some("Real".into()); }
        d.blocks[0].networks = vec![
            net("Motor start/stop latch (Start from push button or HMI)", vec![
                new_par(vec![s(vec![e("NO", &[("op", "\"Start_PB\"")])]), s(vec![e("NO", &[("op", "\"HMI_Start\"")])]), s(vec![e("NO", &[("op", "\"Motor\"")])])]),
                e("NC", &[("op", "\"Stop_PB\"")]), e("NC", &[("op", "\"HMI_Stop\"")]), e("COIL", &[("op", "\"Motor\"")])]),
            net("Start-up delay timer (5 s)", vec![e("NO", &[("op", "\"Motor\"")]), e("TON", &[("inst", "\"IEC_Timer_0_DB\""), ("PT", "T#5S")])]),
            net("Running lamp: blinks during the first 5 s, then steady", vec![e("NO", &[("op", "\"Motor\"")]),
                new_par(vec![s(vec![e("NO", &[("op", "\"IEC_Timer_0_DB\".Q")])]), s(vec![e("NO", &[("op", "\"Clock_1Hz\"")])])]), e("COIL", &[("op", "\"Lamp_Running\"")])]),
            net("Count parts (batch of 10)", vec![e("NO", &[("op", "\"Part_Sensor\"")]), e("CTU", &[("inst", "\"IEC_Counter_0_DB\""), ("R", "\"HMI_Reset\""), ("PV", "10"), ("CV", "\"Parts_Count\"")]), e("COIL", &[("op", "\"Lamp_Batch_Done\"")])]),
            net("Analog level scaling 0..27648 -> 0..100 %", vec![nx, sx]),
        ];
    }
    let hmi_id = p.add_hmi(&catalog_find(DevType::Hmi, "KTP700 Basic").unwrap(), None);
    build_example(&mut p, &hmi_id, &plc_id);
    p
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plc::{compile as plc_compile, Mode};
    use crate::types::Addr;

    #[test]
    fn example_compiles_and_runs() {
        let p = example_project();
        let plc = p.plcs().next().unwrap().clone();
        let hmi = p.hmis().next().unwrap().clone();
        let c = plc_compile(&plc);
        assert!(c.ok, "{:?}", c.msgs.iter().map(|m| &m.text).collect::<Vec<_>>());
        let hc = compile(&p, &hmi);
        assert!(hc.ok, "{:?}", hc.msgs.iter().map(|m| &m.text).collect::<Vec<_>>());
        let mut sims = HashMap::new();
        let mut sim = Sim::new(&plc);
        sim.download(&c, plc.plc().unwrap());
        sim.set_mode(true, false);
        sims.insert(plc.id.clone(), sim);
        let mut rt = Runtime::new(&hmi);
        // HMI START button (SetBitWhileKeyPressed on press)
        let start_btn = rt.screen().unwrap().items.iter().find(|i| i.ps("text") == "START").unwrap().clone();
        rt.run_fns(&start_btn.ev.press, "press", &p, &mut sims);
        sims.get_mut(&plc.id).unwrap().tick();
        rt.run_fns(&start_btn.ev.press, "release", &p, &mut sims);
        sims.get_mut(&plc.id).unwrap().tick();
        assert_eq!(rt.val("Motor", &p, &sims), Some(Value::Bool(true)));
        // analog scaling
        sims.get_mut(&plc.id).unwrap().set_input(&Addr::parse("%IW64").unwrap(), "Int", &Value::Int(13824));
        sims.get_mut(&plc.id).unwrap().tick();
        let lvl = rt.val("Level_Percent", &p, &sims).unwrap().as_f64();
        assert!((lvl - 50.0).abs() < 0.01, "{lvl}");
        // alarm: Start_PB in -> out -> ack
        sims.get_mut(&plc.id).unwrap().set_input(&Addr::parse("%I0.0").unwrap(), "Bool", &Value::Bool(true));
        sims.get_mut(&plc.id).unwrap().tick();
        rt.update(&p, &sims);
        assert_eq!(rt.alarm_list()[0].st, "I");
        sims.get_mut(&plc.id).unwrap().set_input(&Addr::parse("%I0.0").unwrap(), "Bool", &Value::Bool(false));
        sims.get_mut(&plc.id).unwrap().tick();
        rt.update(&p, &sims);
        assert_eq!(rt.alarm_list()[0].st, "IO");
        rt.ack_all();
        assert!(rt.alarm_list().is_empty());
        assert_eq!(sims[&plc.id].state, Mode::Run);
    }
    #[test]
    fn input_limits() {
        let it = Item { p: serde_json::json!({"fmt": "dec"}).as_object().cloned().unwrap(), ..Default::default() };
        assert!(parse_input("99999", &it, "Int").is_err());
        assert_eq!(parse_input("17", &it, "Int").unwrap(), Value::Int(17));
        assert!(parse_input("abc", &it, "Int").is_err());
    }
    #[test]
    fn trigger_address() {
        let p = example_project();
        let hmi = p.hmis().next().unwrap();
        let a = Alarm { tag: "Parts_Count".into(), bit: 9.0, ..Default::default() };
        assert_eq!(trigger_addr(&p, hmi, &a), "%M30.1");
        let a0 = Alarm { tag: "Parts_Count".into(), bit: 0.0, ..Default::default() };
        assert_eq!(trigger_addr(&p, hmi, &a0), "%M31.0");
    }
}

#[cfg(test)]
mod web_compat {
    /// A project saved by the web version loads, compiles and runs.
    #[test]
    fn loads_web_version_file() {
        let p = crate::model::load_project(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/web_example.ftia"))).expect("load");
        let plc = p.plcs().next().unwrap();
        let c = crate::plc::compile(plc);
        assert!(c.ok, "{:?}", c.msgs.iter().map(|m| &m.text).collect::<Vec<_>>());
        let hmi = p.hmis().next().unwrap();
        let hc = super::compile(&p, hmi);
        assert!(hc.ok, "{:?}", hc.msgs.iter().map(|m| &m.text).collect::<Vec<_>>());
        assert!(hmi.hmi().unwrap().screens[0].items.len() > 10);
    }
}
