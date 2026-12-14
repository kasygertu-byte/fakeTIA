//! Project model (serde, compatible with the web version's .ftia files), catalog, helpers,
//! undo/redo history and file persistence.

use serde::{Deserialize, Deserializer, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::types::{self, Addr};

/* ---------------- ids, names, time ---------------- */

static UID: AtomicU64 = AtomicU64::new(0);
/// Short unique id (base36), like the web version's FT.uid().
pub fn uid() -> String {
    let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(0);
    let mut n = t.wrapping_mul(6364136223846793005).wrapping_add(UID.fetch_add(1, Ordering::Relaxed).wrapping_mul(1442695040888963407));
    let mut s = String::new();
    for _ in 0..8 {
        let d = (n % 36) as u32;
        s.push(std::char::from_digit(d, 36).unwrap());
        n /= 36;
    }
    s
}

/// `base` if unused, otherwise base with the trailing number increased (Tag_1 -> Tag_2).
pub fn unique_name<S: AsRef<str>>(names: &[S], base: &str) -> String {
    let set: std::collections::HashSet<String> = names.iter().map(|n| n.as_ref().to_lowercase()).collect();
    if !set.contains(&base.to_lowercase()) { return base.to_string(); }
    let digits = base.chars().rev().take_while(|c| c.is_ascii_digit()).count();
    let (stem, mut n) = if digits > 0 {
        let (s, d) = base.split_at(base.len() - digits);
        (s.to_string(), d.parse::<u64>().unwrap_or(0))
    } else { (format!("{base}_"), 0) };
    loop {
        n += 1;
        let c = format!("{stem}{n}");
        if !set.contains(&c.to_lowercase()) { return c; }
    }
}

pub fn now_iso() -> String {
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0);
    let (y, mo, d, h, mi, s) = civil(secs);
    format!("{y:04}-{mo:02}-{d:02}T{h:02}:{mi:02}:{s:02}Z")
}
/// Unix seconds -> (year, month, day, hour, min, sec) in UTC.
pub fn civil(secs: i64) -> (i64, u32, u32, u32, u32, u32) {
    let days = secs.div_euclid(86400);
    let rem = secs.rem_euclid(86400);
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d, (rem / 3600) as u32, ((rem % 3600) / 60) as u32, (rem % 60) as u32)
}

/* ---------------- lenient deserializers (JS files may hold numbers as strings etc.) ---------------- */

fn de_f64<'de, D: Deserializer<'de>>(d: D) -> Result<f64, D::Error> {
    let v = serde_json::Value::deserialize(d)?;
    Ok(match v { serde_json::Value::Number(n) => n.as_f64().unwrap_or(0.0), serde_json::Value::String(s) => s.trim().parse().unwrap_or(0.0), serde_json::Value::Bool(b) => b as i32 as f64, _ => 0.0 })
}
fn de_str<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    let v = serde_json::Value::deserialize(d)?;
    Ok(match v { serde_json::Value::String(s) => s, serde_json::Value::Null => String::new(), o => o.to_string() })
}
fn de_bool<'de, D: Deserializer<'de>>(d: D) -> Result<bool, D::Error> {
    let v = serde_json::Value::deserialize(d)?;
    Ok(match v { serde_json::Value::Bool(b) => b, serde_json::Value::Number(n) => n.as_f64().unwrap_or(0.0) != 0.0, serde_json::Value::String(s) => s == "true", _ => false })
}
fn de_opt_str<'de, D: Deserializer<'de>>(d: D) -> Result<Option<String>, D::Error> {
    let v = serde_json::Value::deserialize(d)?;
    Ok(match v { serde_json::Value::String(s) => Some(s), serde_json::Value::Null => None, o => Some(o.to_string()) })
}
fn t_true() -> bool { true }

/* ---------------- Catalog ---------------- */

#[derive(Clone, Debug)]
pub struct CatItem {
    pub model: &'static str, pub order: &'static str, pub fw: &'static str,
    pub di: u32, pub dq: u32, pub ai: u32, pub aq: u32,
    pub w: f32, pub h: f32, pub keys: u32, pub desc: &'static str,
}
pub struct CatGroup { pub group: &'static str, pub sub: &'static str, pub items: Vec<CatItem> }

const fn plc(model: &'static str, order: &'static str, fw: &'static str, di: u32, dq: u32, ai: u32, aq: u32, desc: &'static str) -> CatItem {
    CatItem { model, order, fw, di, dq, ai, aq, w: 0.0, h: 0.0, keys: 0, desc }
}
const fn hmi(model: &'static str, order: &'static str, w: f32, h: f32, keys: u32, desc: &'static str) -> CatItem {
    CatItem { model, order, fw: "17.0", di: 0, dq: 0, ai: 0, aq: 0, w, h, keys, desc }
}
pub fn catalog_plc() -> Vec<CatGroup> {
    vec![
        CatGroup { group: "S7-1200", sub: "CPU", items: vec![
            plc("CPU 1211C DC/DC/DC", "6ES7 211-1AE40-0XB0", "V4.4", 6, 4, 2, 0, "Compact CPU, 6 digital inputs, 4 digital outputs, 2 analog inputs, 50 KB work memory."),
            plc("CPU 1212C DC/DC/DC", "6ES7 212-1AE40-0XB0", "V4.4", 8, 6, 2, 0, "Compact CPU, 8 DI / 6 DQ / 2 AI onboard, 75 KB work memory."),
            plc("CPU 1214C DC/DC/DC", "6ES7 214-1AG40-0XB0", "V4.4", 14, 10, 2, 0, "Compact CPU, 14 DI 24V DC, 10 DQ 24V DC, 2 AI 0-10V; 100 KB work memory; PROFINET interface."),
            plc("CPU 1214C AC/DC/Rly", "6ES7 214-1BG40-0XB0", "V4.4", 14, 10, 2, 0, "Compact CPU, 14 DI, 10 relay outputs, 2 AI; 100 KB work memory."),
            plc("CPU 1215C DC/DC/DC", "6ES7 215-1AG40-0XB0", "V4.4", 14, 10, 2, 2, "Compact CPU, 14 DI, 10 DQ, 2 AI, 2 AQ; 125 KB work memory; 2 PROFINET ports."),
        ] },
        CatGroup { group: "S7-1500", sub: "CPU", items: vec![
            plc("CPU 1511-1 PN", "6ES7 511-1AK02-0AB0", "V2.9", 0, 0, 0, 0, "CPU with display; 150 KB program memory, 1 MB data memory. No onboard I/O."),
            plc("CPU 1513-1 PN", "6ES7 513-1AL02-0AB0", "V2.9", 0, 0, 0, 0, "CPU with display; 300 KB program memory, 1.5 MB data memory."),
        ] },
    ]
}
pub fn catalog_hmi() -> Vec<CatGroup> {
    vec![
        CatGroup { group: "Basic Panels", sub: "4\" Display", items: vec![hmi("KTP400 Basic", "6AV2 123-2DB03-0AX0", 480.0, 272.0, 4, "4.3\" TFT touch display, 4 function keys, 480x272 pixels, PROFINET.")] },
        CatGroup { group: "Basic Panels", sub: "7\" Display", items: vec![hmi("KTP700 Basic", "6AV2 123-2GB03-0AX0", 800.0, 480.0, 8, "7\" TFT touch display, 8 function keys, 800x480 pixels, PROFINET.")] },
        CatGroup { group: "Basic Panels", sub: "9\" Display", items: vec![hmi("KTP900 Basic", "6AV2 123-2JB03-0AX0", 800.0, 480.0, 8, "9\" TFT touch display, 8 function keys, 800x480 pixels.")] },
        CatGroup { group: "Basic Panels", sub: "12\" Display", items: vec![hmi("KTP1200 Basic", "6AV2 123-2MB03-0AX0", 1280.0, 800.0, 10, "12\" TFT touch display, 10 function keys, 1280x800 pixels.")] },
        CatGroup { group: "Comfort Panels", sub: "7\" Display", items: vec![hmi("TP700 Comfort", "6AV2 124-0GC01-0AX0", 800.0, 480.0, 0, "7\" widescreen touch display, 800x480 pixels.")] },
    ]
}
pub fn catalog_find(kind: DevType, model: &str) -> Option<CatItem> {
    let groups = match kind { DevType::Plc => catalog_plc(), DevType::Hmi => catalog_hmi() };
    groups.into_iter().flat_map(|g| g.items).find(|i| i.model == model)
}

/* ---------------- Project ---------------- */

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct Project {
    #[serde(default = "fmt_name")] pub format: String,
    #[serde(default)] pub version: u32,
    #[serde(default = "uid")] pub id: String,
    #[serde(default, deserialize_with = "de_str")] pub name: String,
    #[serde(default, deserialize_with = "de_str")] pub path: String,
    #[serde(default, deserialize_with = "de_str")] pub author: String,
    #[serde(default, deserialize_with = "de_str")] pub comment: String,
    #[serde(default, deserialize_with = "de_str")] pub created: String,
    #[serde(default, deserialize_with = "de_str")] pub modified: String,
    #[serde(default)] pub devices: Vec<Device>,
}
fn fmt_name() -> String { "fakeTIA".into() }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DevType { Plc, Hmi }

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Pos { #[serde(deserialize_with = "de_f64")] pub x: f64, #[serde(deserialize_with = "de_f64")] pub y: f64 }

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Device {
    pub id: String,
    pub name: String,
    pub model: String,
    #[serde(default)] pub order: String,
    #[serde(default)] pub fw: String,
    #[serde(default)] pub ip: String,
    #[serde(default)] pub networked: bool,
    #[serde(default, deserialize_with = "de_str")] pub comment: String,
    #[serde(default, skip_serializing_if = "Option::is_none")] pub pos: Option<Pos>,
    #[serde(flatten)] pub kind: DevKind,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(tag = "kind")]
pub enum DevKind {
    #[serde(rename = "plc")] Plc(Plc),
    #[serde(rename = "hmi")] Hmi(Hmi),
}

impl Device {
    pub fn dtype(&self) -> DevType { match self.kind { DevKind::Plc(_) => DevType::Plc, DevKind::Hmi(_) => DevType::Hmi } }
    pub fn plc(&self) -> Option<&Plc> { if let DevKind::Plc(p) = &self.kind { Some(p) } else { None } }
    pub fn plc_mut(&mut self) -> Option<&mut Plc> { if let DevKind::Plc(p) = &mut self.kind { Some(p) } else { None } }
    pub fn hmi(&self) -> Option<&Hmi> { if let DevKind::Hmi(p) = &self.kind { Some(p) } else { None } }
    pub fn hmi_mut(&mut self) -> Option<&mut Hmi> { if let DevKind::Hmi(p) = &mut self.kind { Some(p) } else { None } }
    pub fn label(&self) -> String { format!("{} [{}]", self.name, self.model) }
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct Io {
    #[serde(default)] pub di: u32, #[serde(default)] pub dq: u32, #[serde(default)] pub ai: u32, #[serde(default)] pub aq: u32,
    #[serde(default)] pub di_start: usize, #[serde(default)] pub dq_start: usize,
    #[serde(default = "d64")] pub ai_start: usize, #[serde(default = "d64")] pub aq_start: usize,
}
fn d64() -> usize { 64 }

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct MemCfg { #[serde(default)] pub on: bool, #[serde(default)] pub byte: usize }

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct Plc {
    #[serde(default)] pub io: Io,
    #[serde(default)] pub subnet: String,
    #[serde(default)] pub clock_mem: MemCfg,
    #[serde(default)] pub sys_mem: MemCfg,
    #[serde(default = "d150", deserialize_with = "de_f64")] pub cycle_max: f64,
    #[serde(default)] pub tag_tables: Vec<TagTable>,
    #[serde(default)] pub blocks: Vec<Block>,
    #[serde(default)] pub watch_tables: Vec<WatchTable>,
}
fn d150() -> f64 { 150.0 }

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct TagTable { pub id: String, pub name: String, #[serde(default)] pub tags: Vec<Tag>, #[serde(default)] pub consts: Vec<Const> }

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct Tag {
    pub id: String,
    pub name: String,
    #[serde(rename = "type")] pub ty: String,
    #[serde(default, deserialize_with = "de_str")] pub addr: String,
    #[serde(default, deserialize_with = "de_bool")] pub retain: bool,
    #[serde(default = "t_true", deserialize_with = "de_bool")] pub hmi_access: bool,
    #[serde(default = "t_true", deserialize_with = "de_bool")] pub hmi_write: bool,
    #[serde(default = "t_true", deserialize_with = "de_bool")] pub hmi_visible: bool,
    #[serde(default, deserialize_with = "de_str")] pub comment: String,
}
impl Tag {
    pub fn new(name: &str, ty: &str, addr: &str, comment: &str) -> Tag {
        Tag { id: uid(), name: name.into(), ty: ty.into(), addr: addr.into(), retain: false, hmi_access: true, hmi_write: true, hmi_visible: true, comment: comment.into() }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Const {
    pub id: String, pub name: String, #[serde(rename = "type")] pub ty: String,
    #[serde(default, deserialize_with = "de_str")] pub value: String,
    #[serde(default, deserialize_with = "de_str")] pub comment: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Var {
    #[serde(default = "uid")] pub id: String,
    pub name: String,
    #[serde(rename = "type")] pub ty: String,
    /// Default value (block interface)
    #[serde(default, deserialize_with = "de_str", skip_serializing_if = "String::is_empty")] pub def: String,
    /// Start value (global DB)
    #[serde(default, deserialize_with = "de_str", skip_serializing_if = "String::is_empty")] pub start: String,
    #[serde(default, deserialize_with = "de_bool")] pub retain: bool,
    #[serde(default, deserialize_with = "de_str")] pub comment: String,
    #[serde(default, skip_serializing_if = "is_false")] pub sys: bool,
}
fn is_false(b: &bool) -> bool { !*b }
impl Var {
    pub fn new(name: &str, ty: &str) -> Var { Var { id: uid(), name: name.into(), ty: ty.into(), ..Default::default() } }
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Iface {
    #[serde(rename = "Input", default)] pub input: Vec<Var>,
    #[serde(rename = "Output", default)] pub output: Vec<Var>,
    #[serde(rename = "InOut", default)] pub in_out: Vec<Var>,
    #[serde(rename = "Static", default)] pub stat: Vec<Var>,
    #[serde(rename = "Temp", default)] pub temp: Vec<Var>,
    #[serde(rename = "Constant", default)] pub constant: Vec<Var>,
}
pub const SECTIONS: [&str; 6] = ["Input", "Output", "InOut", "Static", "Temp", "Constant"];
impl Iface {
    pub fn sec(&self, s: &str) -> &Vec<Var> {
        match s { "Input" => &self.input, "Output" => &self.output, "InOut" => &self.in_out, "Static" => &self.stat, "Temp" => &self.temp, _ => &self.constant }
    }
    pub fn sec_mut(&mut self, s: &str) -> &mut Vec<Var> {
        match s { "Input" => &mut self.input, "Output" => &mut self.output, "InOut" => &mut self.in_out, "Static" => &mut self.stat, "Temp" => &mut self.temp, _ => &mut self.constant }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct Block {
    pub id: String,
    #[serde(rename = "type")] pub ty: String,
    #[serde(deserialize_with = "de_f64")] pub number: f64,
    pub name: String,
    #[serde(default)] pub lang: String,
    #[serde(default, deserialize_with = "de_str")] pub title: String,
    #[serde(default, deserialize_with = "de_str")] pub comment: String,
    #[serde(default, deserialize_with = "de_str")] pub created: String,
    // DB
    #[serde(default, skip_serializing_if = "Vec::is_empty")] pub vars: Vec<Var>,
    #[serde(default, deserialize_with = "de_opt_str", skip_serializing_if = "Option::is_none")] pub instance_of: Option<String>,
    #[serde(default, skip_serializing_if = "is_false")] pub system: bool,
    // code blocks
    #[serde(default)] pub iface: Iface,
    #[serde(default, skip_serializing_if = "String::is_empty")] pub ob_kind: String,
    #[serde(default = "d100", deserialize_with = "de_f64")] pub cycle_time: f64,
    #[serde(default, skip_serializing_if = "Vec::is_empty")] pub networks: Vec<Network>,
    #[serde(default, deserialize_with = "de_str")] pub scl: String,
    /// Compiled SCL program (compiled copies only)
    #[serde(skip)] pub ast: Option<std::sync::Arc<crate::scl::Program>>,
}
fn d100() -> f64 { 100.0 }
impl Block {
    pub fn is_db(&self) -> bool { self.ty == "DB" }
    pub fn label(&self) -> String { if self.ty == "DB" { format!("{} [DB{}]", self.name, self.number) } else { format!("{} [{}{}]", self.name, self.ty, self.number) } }
    pub fn iface_sections(&self) -> &'static [&'static str] {
        match self.ty.as_str() { "OB" => &["Input", "Temp", "Constant"], "FC" => &["Input", "Output", "InOut", "Temp", "Constant"], _ => &["Input", "Output", "InOut", "Static", "Temp", "Constant"] }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Network { pub id: String, #[serde(default, deserialize_with = "de_str")] pub title: String, #[serde(default, deserialize_with = "de_str")] pub comment: String, pub rung: Series }
impl Network { pub fn new() -> Network { Network { id: uid(), title: String::new(), comment: String::new(), rung: Series::new(vec![]) } } }

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Series { #[serde(default = "s_tag")] pub t: String, pub id: String, #[serde(default)] pub items: Vec<Node> }
fn s_tag() -> String { "S".into() }
impl Series { pub fn new(items: Vec<Node>) -> Series { Series { t: "S".into(), id: uid(), items } } }

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(tag = "t")]
pub enum Node {
    #[serde(rename = "P")] Par { id: String, branches: Vec<Series> },
    #[serde(rename = "E")] Elem(Elem),
}
impl Node {
    pub fn id(&self) -> &str { match self { Node::Par { id, .. } => id, Node::Elem(e) => &e.id } }
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Elem {
    pub id: String,
    pub k: String,
    #[serde(default)] pub ops: BTreeMap<String, String>,
    #[serde(default, deserialize_with = "de_opt_str", skip_serializing_if = "Option::is_none")] pub dt: Option<String>,
    #[serde(default, deserialize_with = "de_opt_str", skip_serializing_if = "Option::is_none")] pub dt2: Option<String>,
    #[serde(default, deserialize_with = "de_opt_str", skip_serializing_if = "Option::is_none")] pub block: Option<String>,
    /// Compiled operand references (compiled copies only)
    #[serde(skip)] pub c: Option<Box<crate::plc::CElem>>,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct WatchTable { pub id: String, pub name: String, #[serde(default)] pub rows: Vec<WatchRow> }
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct WatchRow {
    pub id: String,
    #[serde(default, deserialize_with = "de_str")] pub op: String,
    #[serde(default, deserialize_with = "de_str")] pub fmt: String,
    #[serde(rename = "mod", default, deserialize_with = "de_str")] pub modv: String,
    #[serde(default, deserialize_with = "de_bool")] pub chk: bool,
    #[serde(default, deserialize_with = "de_str")] pub comment: String,
}

/* ---------------- HMI ---------------- */

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct Hmi {
    #[serde(default, deserialize_with = "de_f64")] pub w: f64,
    #[serde(default, deserialize_with = "de_f64")] pub h: f64,
    #[serde(default, deserialize_with = "de_f64")] pub keys: f64,
    #[serde(default)] pub connections: Vec<Conn>,
    #[serde(default)] pub tag_tables: Vec<HmiTagTable>,
    #[serde(default)] pub screens: Vec<Screen>,
    #[serde(default)] pub alarms: Vec<Alarm>,
    #[serde(default, deserialize_with = "de_opt_str")] pub start_screen: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct Conn { pub id: String, pub name: String, pub plc_id: String, #[serde(default)] pub driver: String }

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct HmiTagTable { pub id: String, pub name: String, #[serde(default)] pub tags: Vec<HmiTag> }

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct HmiTag {
    pub id: String,
    pub name: String,
    #[serde(rename = "type")] pub ty: String,
    #[serde(default, deserialize_with = "de_str")] pub conn: String,
    #[serde(default, deserialize_with = "de_str")] pub plc_tag: String,
    #[serde(default, deserialize_with = "de_str")] pub acq: String,
    #[serde(default, deserialize_with = "de_str")] pub comment: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Screen {
    pub id: String, pub name: String,
    #[serde(default, deserialize_with = "de_f64")] pub number: f64,
    #[serde(default = "bg_def")] pub bg: String,
    #[serde(default)] pub items: Vec<Item>,
}
fn bg_def() -> String { "#d6dde3".into() }

pub type Props = serde_json::Map<String, serde_json::Value>;

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Item {
    pub id: String,
    #[serde(rename = "type")] pub ty: String,
    pub name: String,
    #[serde(deserialize_with = "de_f64")] pub x: f64,
    #[serde(deserialize_with = "de_f64")] pub y: f64,
    #[serde(deserialize_with = "de_f64")] pub w: f64,
    #[serde(deserialize_with = "de_f64")] pub h: f64,
    #[serde(default)] pub p: Props,
    #[serde(default)] pub anim: Anim,
    #[serde(default)] pub ev: Events,
    #[serde(default, skip_serializing_if = "Option::is_none")] pub visible: Option<bool>,
}
impl Item {
    pub fn ps(&self, k: &str) -> String { match self.p.get(k) { Some(serde_json::Value::String(s)) => s.clone(), Some(serde_json::Value::Null) | None => String::new(), Some(o) => o.to_string() } }
    pub fn pf(&self, k: &str) -> f64 { match self.p.get(k) { Some(serde_json::Value::Number(n)) => n.as_f64().unwrap_or(0.0), Some(serde_json::Value::String(s)) => s.trim().parse().unwrap_or(0.0), Some(serde_json::Value::Bool(b)) => *b as i32 as f64, _ => 0.0 } }
    pub fn pb(&self, k: &str) -> bool { match self.p.get(k) { Some(serde_json::Value::Bool(b)) => *b, Some(serde_json::Value::Number(n)) => n.as_f64().unwrap_or(0.0) != 0.0, Some(serde_json::Value::String(s)) => s == "true", _ => false } }
    pub fn set_s(&mut self, k: &str, v: &str) { self.p.insert(k.into(), serde_json::Value::String(v.into())); }
    pub fn set_f(&mut self, k: &str, v: f64) { self.p.insert(k.into(), serde_json::json!(v)); }
    pub fn set_b(&mut self, k: &str, v: bool) { self.p.insert(k.into(), serde_json::Value::Bool(v)); }
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Anim {
    #[serde(default, skip_serializing_if = "Option::is_none")] pub appearance: Option<Appearance>,
    #[serde(default, skip_serializing_if = "Option::is_none")] pub visibility: Option<Visibility>,
}
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Appearance { #[serde(default, deserialize_with = "de_str")] pub tag: String, #[serde(default)] pub rows: Vec<ARow> }
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct ARow {
    #[serde(default, deserialize_with = "de_str")] pub v: String,
    #[serde(default, deserialize_with = "de_str", skip_serializing_if = "String::is_empty")] pub bg: String,
    #[serde(default, deserialize_with = "de_str", skip_serializing_if = "String::is_empty")] pub fg: String,
    #[serde(default, deserialize_with = "de_bool")] pub flash: bool,
}
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Visibility {
    #[serde(default, deserialize_with = "de_str")] pub tag: String,
    #[serde(default, deserialize_with = "de_f64")] pub min: f64,
    #[serde(default = "one", deserialize_with = "de_f64")] pub max: f64,
    #[serde(default, deserialize_with = "de_bool")] pub hide: bool,
}
fn one() -> f64 { 1.0 }
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Events { #[serde(default)] pub click: Vec<FnCall>, #[serde(default)] pub press: Vec<FnCall>, #[serde(default)] pub release: Vec<FnCall> }
impl Events {
    pub fn get(&self, k: &str) -> &Vec<FnCall> { match k { "press" => &self.press, "release" => &self.release, _ => &self.click } }
    pub fn get_mut(&mut self, k: &str) -> &mut Vec<FnCall> { match k { "press" => &mut self.press, "release" => &mut self.release, _ => &mut self.click } }
}
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct FnCall {
    #[serde(rename = "fn")] pub func: String,
    #[serde(default, deserialize_with = "de_str")] pub tag: String,
    #[serde(default, deserialize_with = "de_str")] pub value: String,
    #[serde(default, deserialize_with = "de_str")] pub screen: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Alarm {
    #[serde(deserialize_with = "de_f64")] pub id: f64,
    #[serde(default, deserialize_with = "de_str")] pub name: String,
    #[serde(default, deserialize_with = "de_str")] pub text: String,
    #[serde(default, deserialize_with = "de_str")] pub cls: String,
    #[serde(default, deserialize_with = "de_str")] pub tag: String,
    #[serde(default, deserialize_with = "de_f64")] pub bit: f64,
}

/* ---------------- constructors & queries ---------------- */

impl Project {
    pub fn new(name: &str, path: &str, author: &str, comment: &str) -> Project {
        Project {
            format: "fakeTIA".into(), version: 1, id: uid(),
            name: if name.is_empty() { "Project1".into() } else { name.into() },
            path: if path.is_empty() { "~/Documents/Automation".into() } else { path.into() },
            author: if author.is_empty() { "user".into() } else { author.into() },
            comment: comment.into(), created: now_iso(), modified: now_iso(), devices: vec![],
        }
    }
    pub fn dev(&self, id: &str) -> Option<&Device> { self.devices.iter().find(|d| d.id == id) }
    pub fn dev_mut(&mut self, id: &str) -> Option<&mut Device> { self.devices.iter_mut().find(|d| d.id == id) }
    pub fn plcs(&self) -> impl Iterator<Item = &Device> { self.devices.iter().filter(|d| d.dtype() == DevType::Plc) }
    pub fn hmis(&self) -> impl Iterator<Item = &Device> { self.devices.iter().filter(|d| d.dtype() == DevType::Hmi) }
    pub fn dev_names(&self) -> Vec<String> { self.devices.iter().map(|d| d.name.clone()).collect() }

    pub fn add_plc(&mut self, cat: &CatItem, name: Option<&str>) -> String {
        let name = name.map(|s| s.to_string()).unwrap_or_else(|| unique_name(&self.dev_names(), "PLC_1"));
        let mut p = Plc {
            io: Io { di: cat.di, dq: cat.dq, ai: cat.ai, aq: cat.aq, di_start: 0, dq_start: 0, ai_start: 64, aq_start: 64 },
            subnet: "255.255.255.0".into(), clock_mem: MemCfg { on: false, byte: 0 }, sys_mem: MemCfg { on: false, byte: 1 }, cycle_max: 150.0,
            tag_tables: vec![TagTable { id: uid(), name: "Default tag table".into(), tags: vec![], consts: vec![] }],
            blocks: vec![], watch_tables: vec![],
        };
        let ob = p.new_block("OB", Some("Main"), "LAD", "ProgramCycle", Some(1.0), None, false);
        p.blocks[ob].title = "Main Program Sweep (Cycle)".into();
        let id = uid();
        let n = self.devices.len();
        self.devices.push(Device { id: id.clone(), name, model: cat.model.into(), order: cat.order.into(), fw: cat.fw.into(), ip: format!("192.168.0.{}", 1 + n), networked: false, comment: String::new(), pos: None, kind: DevKind::Plc(p) });
        id
    }
    pub fn add_hmi(&mut self, cat: &CatItem, name: Option<&str>) -> String {
        let name = name.map(|s| s.to_string()).unwrap_or_else(|| unique_name(&self.dev_names(), "HMI_1"));
        let s = Screen { id: uid(), name: "Root screen".into(), number: 1.0, bg: "#d6dde3".into(), items: vec![] };
        let h = Hmi {
            w: cat.w as f64, h: cat.h as f64, keys: cat.keys as f64, connections: vec![],
            tag_tables: vec![HmiTagTable { id: uid(), name: "Default tag table".into(), tags: vec![] }],
            start_screen: Some(s.id.clone()), screens: vec![s], alarms: vec![],
        };
        let id = uid();
        let n = self.devices.len();
        self.devices.push(Device { id: id.clone(), name, model: cat.model.into(), order: cat.order.into(), fw: cat.fw.into(), ip: format!("192.168.0.{}", 1 + n), networked: false, comment: String::new(), pos: None, kind: DevKind::Hmi(h) });
        id
    }
}

impl Plc {
    pub fn next_number(&self, ty: &str) -> f64 {
        let used: Vec<i64> = self.blocks.iter().filter(|b| b.ty == ty).map(|b| b.number as i64).collect();
        let mut n = if ty == "OB" { 123 } else { 1 };
        while used.contains(&n) { n += 1; }
        n as f64
    }
    /// Create a block and return its index.
    #[allow(clippy::too_many_arguments)]
    pub fn new_block(&mut self, ty: &str, name: Option<&str>, lang: &str, ob_kind: &str, number: Option<f64>, instance_of: Option<String>, system: bool) -> usize {
        let names: Vec<String> = self.blocks.iter().map(|b| b.name.clone()).collect();
        let mut b = Block {
            id: uid(), ty: ty.into(), number: number.unwrap_or_else(|| self.next_number(ty)),
            name: name.map(|s| s.to_string()).unwrap_or_else(|| unique_name(&names, "Block_1")),
            lang: if lang.is_empty() { "LAD".into() } else { lang.into() },
            created: now_iso(), cycle_time: 100.0, ..Default::default()
        };
        if ty == "DB" {
            b.lang = "DB".into();
            b.instance_of = instance_of;
            b.system = system;
        } else {
            if ty == "OB" {
                b.ob_kind = if ob_kind.is_empty() { "ProgramCycle".into() } else { ob_kind.into() };
                if b.ob_kind == "ProgramCycle" || b.ob_kind == "Startup" {
                    b.iface.input = vec![
                        Var { comment: "Initial call of this OB".into(), sys: true, ..Var::new("Initial_Call", "Bool") },
                        Var { comment: "=True, if remanent data are available".into(), sys: true, ..Var::new("Remanence", "Bool") },
                    ];
                }
            }
            b.networks = vec![Network::new()];
        }
        self.blocks.push(b);
        self.blocks.len() - 1
    }
    pub fn block(&self, id: &str) -> Option<&Block> { self.blocks.iter().find(|b| b.id == id) }
    pub fn block_mut(&mut self, id: &str) -> Option<&mut Block> { self.blocks.iter_mut().find(|b| b.id == id) }
    pub fn block_by_name(&self, name: &str) -> Option<&Block> { self.blocks.iter().find(|b| b.name.eq_ignore_ascii_case(name)) }
    pub fn all_tags(&self) -> impl Iterator<Item = &Tag> { self.tag_tables.iter().flat_map(|t| t.tags.iter()) }
    pub fn all_consts(&self) -> impl Iterator<Item = &Const> { self.tag_tables.iter().flat_map(|t| t.consts.iter()) }
    pub fn find_tag(&self, name: &str) -> Option<&Tag> { self.all_tags().find(|t| t.name.eq_ignore_ascii_case(name)) }
    pub fn find_tag_by_addr(&self, addr: &str) -> Option<&Tag> { let a = types::addr_norm(addr); self.all_tags().find(|t| types::addr_norm(&t.addr) == a) }
    pub fn table_of_tag(&self, tag_id: &str) -> Option<&TagTable> { self.tag_tables.iter().find(|t| t.tags.iter().any(|g| g.id == tag_id)) }
    /// Variables of a DB (global DB vars, FB interface for instance DBs, system members for IEC DBs).
    pub fn instance_vars(&self, db: &Block) -> Vec<Var> {
        let Some(io) = &db.instance_of else { return db.vars.clone() };
        if let Some(k) = types::sys_kind(io) {
            return types::members(k).iter().map(|(n, t)| Var { id: String::new(), name: n.to_string(), ty: t.to_string(), ..Default::default() }).collect();
        }
        match self.block(io) {
            Some(fb) => fb_vars(fb),
            None => vec![],
        }
    }
    /// Data type name of a DB used as operand (e.g. "IEC_TIMER" or the FB name).
    pub fn db_type_name(&self, db: &Block) -> String {
        match &db.instance_of {
            Some(io) if types::sys_kind(io).is_some() => io.clone(),
            Some(io) => self.block(io).map(|b| b.name.clone()).unwrap_or_default(),
            None => "DB".into(),
        }
    }
    pub fn add_tag(&mut self, t: Tag) { self.tag_tables[0].tags.push(t); }
}
/// Input, Output, InOut and Static variables of an FB (its instance data).
pub fn fb_vars(fb: &Block) -> Vec<Var> {
    let mut v = fb.iface.input.clone();
    v.extend(fb.iface.output.iter().cloned());
    v.extend(fb.iface.in_out.iter().cloned());
    v.extend(fb.iface.stat.iter().cloned());
    v
}

impl Hmi {
    pub fn all_tags(&self) -> impl Iterator<Item = &HmiTag> { self.tag_tables.iter().flat_map(|t| t.tags.iter()) }
    pub fn find_tag(&self, name: &str) -> Option<&HmiTag> { self.all_tags().find(|t| t.name.eq_ignore_ascii_case(name)) }
    pub fn is_basic(model: &str) -> bool { model.contains("Basic") }
}

/// Parse an address string of a tag.
pub fn tag_addr(t: &Tag) -> Option<Addr> { Addr::parse(&t.addr) }

/* ---------------- Undo / redo history ---------------- */

#[derive(Default)]
pub struct History {
    pub undo: Vec<String>,
    pub redo: Vec<String>,
    pub snap: String,
    pub dirty: bool,
    pub rev: u64,
}
impl History {
    pub fn reset(&mut self, p: Option<&Project>) {
        self.undo.clear();
        self.redo.clear();
        self.snap = p.map(|p| serde_json::to_string(p).unwrap_or_default()).unwrap_or_default();
        self.dirty = false;
        self.rev += 1;
    }
    /// Record the current project state as an undo step. Returns true if something changed.
    pub fn commit(&mut self, p: &mut Project) -> bool {
        let s = serde_json::to_string(&*p).unwrap_or_default();
        if s == self.snap { return false; }
        let old = std::mem::replace(&mut self.snap, s);
        self.undo.push(old);
        if self.undo.len() > 80 { self.undo.remove(0); }
        self.redo.clear();
        self.dirty = true;
        self.rev += 1;
        p.modified = now_iso();
        // keep snapshot equal to the stored state (modified excluded from comparison noise)
        self.snap = serde_json::to_string(&*p).unwrap_or_default();
        true
    }
    pub fn undo(&mut self) -> Option<Project> {
        let prev = self.undo.pop()?;
        self.redo.push(std::mem::replace(&mut self.snap, prev));
        self.dirty = true;
        self.rev += 1;
        serde_json::from_str(&self.snap).ok()
    }
    pub fn redo(&mut self) -> Option<Project> {
        let next = self.redo.pop()?;
        self.undo.push(std::mem::replace(&mut self.snap, next));
        self.dirty = true;
        self.rev += 1;
        serde_json::from_str(&self.snap).ok()
    }
}

/* ---------------- Files ---------------- */

pub fn expand_path(p: &str) -> PathBuf {
    if let Some(rest) = p.strip_prefix("~/") {
        if let Some(h) = dirs::home_dir() { return h.join(rest); }
    }
    if p == "~" { if let Some(h) = dirs::home_dir() { return h; } }
    PathBuf::from(p)
}
pub fn safe_file_name(name: &str) -> String {
    let s: String = name.chars().map(|c| if c.is_alphanumeric() || matches!(c, '-' | '_' | '.') { c } else { '_' }).collect();
    if s.is_empty() { "Project".into() } else { s }
}
/// Default file of a project: <path>/<name>.ftia
pub fn project_file(p: &Project) -> PathBuf { expand_path(&p.path).join(format!("{}.ftia", safe_file_name(&p.name))) }

pub fn save_project(p: &Project, file: &std::path::Path) -> Result<(), String> {
    if let Some(dir) = file.parent() { std::fs::create_dir_all(dir).map_err(|e| e.to_string())?; }
    let s = serde_json::to_string_pretty(p).map_err(|e| e.to_string())?;
    std::fs::write(file, s).map_err(|e| e.to_string())
}
pub fn load_project(file: &std::path::Path) -> Result<Project, String> {
    let s = std::fs::read_to_string(file).map_err(|e| e.to_string())?;
    let v: serde_json::Value = serde_json::from_str(&s).map_err(|e| format!("Invalid file: {e}"))?;
    if v.get("format").and_then(|f| f.as_str()) != Some("fakeTIA") { return Err("Not a FakeTIA project file".into()); }
    serde_json::from_value(v).map_err(|e| format!("Invalid project: {e}"))
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Recent { pub name: String, pub file: String, pub modified: String }
fn recent_file() -> Option<PathBuf> { dirs::config_dir().map(|d| d.join("faketia").join("recent.json")) }
pub fn recent_list() -> Vec<Recent> {
    recent_file().and_then(|f| std::fs::read_to_string(f).ok()).and_then(|s| serde_json::from_str::<Vec<Recent>>(&s).ok()).unwrap_or_default()
        .into_iter().filter(|r| std::path::Path::new(&r.file).exists()).collect()
}
pub fn recent_add(name: &str, file: &std::path::Path) {
    let file_s = file.to_string_lossy().to_string();
    let mut l: Vec<Recent> = recent_list().into_iter().filter(|r| r.file != file_s).collect();
    l.insert(0, Recent { name: name.into(), file: file_s, modified: now_iso() });
    l.truncate(20);
    if let Some(f) = recent_file() {
        if let Some(d) = f.parent() { let _ = std::fs::create_dir_all(d); }
        let _ = std::fs::write(f, serde_json::to_string_pretty(&l).unwrap_or_default());
    }
}
pub fn recent_remove(file: &str) {
    let l: Vec<Recent> = recent_list().into_iter().filter(|r| r.file != file).collect();
    if let Some(f) = recent_file() { let _ = std::fs::write(f, serde_json::to_string_pretty(&l).unwrap_or_default()); }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn names() {
        assert_eq!(unique_name(&["Tag_1"], "Tag_1"), "Tag_2");
        assert_eq!(unique_name(&["Button_1", "Button_2"], "Button_1"), "Button_3");
        assert_eq!(unique_name(&["Main"], "Main"), "Main_1");
        assert_eq!(unique_name::<&str>(&[], "X"), "X");
    }
    #[test]
    fn roundtrip() {
        let mut p = Project::new("P", "", "", "");
        let cat = catalog_find(DevType::Plc, "CPU 1214C DC/DC/DC").unwrap();
        p.add_plc(&cat, None);
        let s = serde_json::to_string(&p).unwrap();
        let q: Project = serde_json::from_str(&s).unwrap();
        assert_eq!(q.devices.len(), 1);
        assert_eq!(q.devices[0].plc().unwrap().blocks[0].name, "Main");
        assert!(s.contains("\"kind\":\"plc\""));
    }
    #[test]
    fn civil_date() { assert_eq!(civil(0), (1970, 1, 1, 0, 0, 0)); assert_eq!(civil(1_700_000_000).0, 2023); }
}
