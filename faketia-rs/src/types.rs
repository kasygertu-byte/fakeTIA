//! Data types, runtime values, literal/time parsing and %I/%Q/%M addresses.

use std::collections::BTreeMap;
use std::fmt;

pub const ELEMENTARY: &[&str] = &[
    "Bool", "Byte", "Word", "DWord", "SInt", "Int", "DInt", "USInt", "UInt", "UDInt", "Real", "LReal", "Time", "Char", "String",
];
pub const SYSTEM: &[&str] = &[
    "IEC_TIMER", "TON_TIME", "TOF_TIME", "TP_TIME", "TONR_TIME", "IEC_COUNTER", "CTU_INT", "CTD_INT", "CTUD_INT", "R_TRIG", "F_TRIG",
];

/// Runtime value. Integers of all widths and Time (ms) are stored as `Int`.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Bool(bool),
    Int(i64),
    Real(f64),
    Str(String),
    Struct(BTreeMap<String, Value>),
}

impl Default for Value {
    fn default() -> Self { Value::Int(0) }
}

impl Value {
    pub fn truthy(&self) -> bool {
        match self {
            Value::Bool(b) => *b,
            Value::Int(i) => *i != 0,
            Value::Real(r) => *r != 0.0,
            Value::Str(s) => !s.is_empty(),
            Value::Struct(_) => true,
        }
    }
    pub fn as_f64(&self) -> f64 {
        match self {
            Value::Bool(b) => if *b { 1.0 } else { 0.0 },
            Value::Int(i) => *i as f64,
            Value::Real(r) => *r,
            Value::Str(s) => s.trim().parse().unwrap_or(0.0),
            Value::Struct(_) => 0.0,
        }
    }
    pub fn as_i64(&self) -> i64 {
        match self {
            Value::Int(i) => *i,
            v => { let f = v.as_f64(); if f.is_finite() { f.trunc() as i64 } else { 0 } }
        }
    }
    pub fn is_struct(&self) -> bool { matches!(self, Value::Struct(_)) }
    pub fn field(&self, k: &str) -> Option<&Value> { if let Value::Struct(m) = self { m.get(k) } else { None } }
    pub fn field_mut(&mut self, k: &str) -> Option<&mut Value> { if let Value::Struct(m) = self { m.get_mut(k) } else { None } }
    pub fn set(&mut self, k: &str, v: Value) { if let Value::Struct(m) = self { m.insert(k.to_string(), v); } }
    pub fn get_b(&self, k: &str) -> bool { self.field(k).map(|v| v.truthy()).unwrap_or(false) }
    pub fn get_f(&self, k: &str) -> f64 { self.field(k).map(|v| v.as_f64()).unwrap_or(0.0) }
    pub fn get_i(&self, k: &str) -> i64 { self.field(k).map(|v| v.as_i64()).unwrap_or(0) }
    /// Equality like JS `===` for numbers/bools/strings (numbers compared by value).
    pub fn eq_val(&self, o: &Value) -> bool {
        match (self, o) {
            (Value::Bool(a), Value::Bool(b)) => a == b,
            (Value::Str(a), Value::Str(b)) => a == b,
            (Value::Bool(_), _) | (_, Value::Bool(_)) => false,
            (Value::Str(_), _) | (_, Value::Str(_)) => false,
            (a, b) => a.as_f64() == b.as_f64(),
        }
    }
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Value::Bool(b) => write!(f, "{}", if *b { "TRUE" } else { "FALSE" }),
            Value::Int(i) => write!(f, "{i}"),
            Value::Real(r) => write!(f, "{}", fmt_real(*r)),
            Value::Str(s) => write!(f, "{s}"),
            Value::Struct(_) => write!(f, "..."),
        }
    }
}

fn int_info(t: &str) -> Option<(u32, bool)> {
    Some(match t {
        "SInt" => (8, true), "Int" => (16, true), "DInt" => (32, true),
        "USInt" => (8, false), "UInt" => (16, false), "UDInt" => (32, false),
        "Byte" => (8, false), "Word" => (16, false), "DWord" => (32, false), "Time" => (32, true),
        _ => return None,
    })
}
pub fn is_int(t: &str) -> bool { int_info(t).is_some() }
pub fn is_real(t: &str) -> bool { t == "Real" || t == "LReal" }
pub fn is_num(t: &str) -> bool { is_int(t) || is_real(t) }
pub fn is_bitstr(t: &str) -> bool { matches!(t, "Byte" | "Word" | "DWord") }
pub fn is_elementary(t: &str) -> bool { ELEMENTARY.contains(&t) }
/// Value range of an integer data type.
pub fn int_limits(t: &str) -> Option<(i64, i64)> {
    let (bits, signed) = int_info(t)?;
    if t == "Time" { return None; }
    Some(if signed { (-(1i64 << (bits - 1)), (1i64 << (bits - 1)) - 1) } else { (0, (1i64 << bits) - 1) })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SysKind { Timer, Counter, Trig }
pub fn sys_kind(t: &str) -> Option<SysKind> {
    match t {
        "IEC_TIMER" | "TON_TIME" | "TOF_TIME" | "TP_TIME" | "TONR_TIME" => Some(SysKind::Timer),
        "IEC_COUNTER" | "CTU_INT" | "CTD_INT" | "CTUD_INT" => Some(SysKind::Counter),
        "R_TRIG" | "F_TRIG" => Some(SysKind::Trig),
        _ => None,
    }
}
pub fn members(k: SysKind) -> &'static [(&'static str, &'static str)] {
    match k {
        SysKind::Timer => &[("IN", "Bool"), ("PT", "Time"), ("Q", "Bool"), ("ET", "Time")],
        SysKind::Counter => &[("CU", "Bool"), ("CD", "Bool"), ("R", "Bool"), ("LD", "Bool"), ("QU", "Bool"), ("QD", "Bool"), ("Q", "Bool"), ("PV", "Int"), ("CV", "Int")],
        SysKind::Trig => &[("CLK", "Bool"), ("Q", "Bool")],
    }
}
pub fn new_sys(k: SysKind) -> Value {
    let mut m = BTreeMap::new();
    for (n, t) in members(k) { m.insert(n.to_string(), def(t)); }
    Value::Struct(m)
}

fn wrap(n: i64, bits: u32, signed: bool) -> i64 {
    let m: i128 = 1i128 << bits;
    let mut r = ((n as i128 % m) + m) % m;
    if signed && r >= m / 2 { r -= m; }
    r as i64
}

/// Convert a value to the given elementary data type (wrapping integers like the PLC).
pub fn coerce(t: &str, v: &Value) -> Value {
    if t == "Bool" {
        return Value::Bool(match v {
            Value::Str(s) => { let s = s.trim().to_ascii_lowercase(); s == "true" || s == "1" }
            v => v.truthy(),
        });
    }
    if let Some((bits, signed)) = int_info(t) {
        let f = v.as_f64();
        let n = if f.is_finite() { match v { Value::Int(i) => *i, _ => f.trunc() as i64 } } else { 0 };
        return Value::Int(wrap(n, bits, signed));
    }
    match t {
        "Real" => { let f = v.as_f64(); Value::Real(if f.is_finite() { f as f32 as f64 } else { 0.0 }) }
        "LReal" => { let f = v.as_f64(); Value::Real(if f.is_finite() { f } else { 0.0 }) }
        "Char" => { let s = match v { Value::Str(s) => s.clone(), o => o.to_string() }; Value::Str(s.chars().next().unwrap_or(' ').to_string()) }
        "String" => { let s = match v { Value::Str(s) => s.clone(), o => o.to_string() }; Value::Str(s.chars().take(254).collect()) }
        _ => v.clone(),
    }
}
pub fn coerce_f(t: &str, f: f64) -> Value { coerce(t, &Value::Real(f)) }

/// Default (initial) value of a data type.
pub fn def(t: &str) -> Value {
    match t {
        "Bool" => Value::Bool(false),
        "String" => Value::Str(String::new()),
        "Char" => Value::Str(" ".into()),
        "Real" | "LReal" => Value::Real(0.0),
        _ => match sys_kind(t) { Some(k) => new_sys(k), None => Value::Int(0) },
    }
}

pub fn fmt_time(ms: i64) -> String {
    let neg = ms < 0;
    let mut ms = ms.abs();
    let d = ms / 86_400_000; ms %= 86_400_000;
    let h = ms / 3_600_000; ms %= 3_600_000;
    let m = ms / 60_000; ms %= 60_000;
    let s = ms / 1000; ms %= 1000;
    let mut parts = vec![];
    if d > 0 { parts.push(format!("{d}D")); }
    if h > 0 { parts.push(format!("{h}H")); }
    if m > 0 { parts.push(format!("{m}M")); }
    if s > 0 { parts.push(format!("{s}S")); }
    if ms > 0 { parts.push(format!("{ms}MS")); }
    format!("T#{}{}", if neg { "-" } else { "" }, if parts.is_empty() { "0MS".to_string() } else { parts.join("_") })
}

/// Parse `T#1h_2m_3s_400ms` / `TIME#5s`. Returns milliseconds.
pub fn parse_time(txt: &str) -> Option<i64> {
    let s = txt.trim();
    let up = s.to_ascii_uppercase();
    let rest = if let Some(r) = up.strip_prefix("TIME#") { r } else if let Some(r) = up.strip_prefix("T#") { r } else { return None };
    let (neg, body) = match rest.strip_prefix('-') { Some(b) => (true, b), None => (false, rest) };
    let body: String = body.chars().filter(|c| *c != '_').collect();
    if body.is_empty() { return None; }
    let b = body.as_bytes();
    let mut i = 0;
    let mut total = 0.0f64;
    while i < b.len() {
        let st = i;
        while i < b.len() && (b[i].is_ascii_digit() || b[i] == b'.') { i += 1; }
        if st == i { return None; }
        let num: f64 = body[st..i].parse().ok()?;
        let unit_ms = if body[i..].starts_with("MS") { i += 2; 1.0 }
            else if body[i..].starts_with('D') { i += 1; 86_400_000.0 }
            else if body[i..].starts_with('H') { i += 1; 3_600_000.0 }
            else if body[i..].starts_with('M') { i += 1; 60_000.0 }
            else if body[i..].starts_with('S') { i += 1; 1000.0 }
            else { return None };
        total += num * unit_ms;
    }
    let t = total.round() as i64;
    Some(if neg { -t } else { t })
}

pub fn fmt_real(v: f64) -> String {
    if !v.is_finite() { return format!("{v}"); }
    if v == 0.0 { return "0.0".into(); }
    let a = v.abs();
    if !(1e-5..1e7).contains(&a) {
        let s = format!("{:.6e}", v);
        // trim zeros in mantissa
        if let Some((m, e)) = s.split_once('e') {
            let m = m.trim_end_matches('0').trim_end_matches('.');
            let e = e.parse::<i32>().unwrap_or(0);
            return format!("{m}e{}{}", if e >= 0 { "+" } else { "-" }, e.abs());
        }
        return s;
    }
    // 7 significant digits
    let digits = 7 - 1 - a.log10().floor() as i32;
    let s = format!("{:.*}", digits.max(0) as usize, v);
    let s = if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_string() } else { s };
    if s.contains('.') || s.contains('e') { s } else { format!("{s}.0") }
}

/// Display a value of a given type (monitoring, watch tables).
pub fn format(t: &str, v: &Value, dec: bool) -> String {
    match t {
        "Bool" => if v.truthy() { "TRUE".into() } else { "FALSE".into() },
        "Time" => fmt_time(v.as_i64()),
        "Real" | "LReal" => fmt_real(v.as_f64()),
        "String" | "Char" => format!("'{}'", v),
        _ if is_bitstr(t) && !dec => {
            let bits = int_info(t).unwrap().0 as usize;
            format!("16#{:0w$X}", v.as_i64() as u64 & ((1u64 << bits) - 1), w = bits / 4)
        }
        _ => match v { Value::Struct(_) => "...".into(), _ => v.to_string() },
    }
}

/// Short monitoring text (as shown next to LAD pins).
pub fn mon_text(v: &Value, t: &str) -> String {
    match v {
        Value::Bool(b) => if *b { "TRUE".into() } else { "FALSE".into() },
        _ if t == "Time" => fmt_time(v.as_i64()),
        Value::Real(r) if r.fract() != 0.0 => fmt_real(*r),
        Value::Real(r) => format!("{}", *r as i64),
        Value::Struct(_) => String::new(),
        _ => v.to_string(),
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Literal { pub ty: String, pub value: Value }

/// Parse a literal constant (numbers, typed numbers, hex/bin, TRUE/FALSE, time, strings).
pub fn parse_literal(txt: &str) -> Option<Literal> {
    let s = txt.trim();
    if s.eq_ignore_ascii_case("true") { return Some(Literal { ty: "Bool".into(), value: Value::Bool(true) }); }
    if s.eq_ignore_ascii_case("false") { return Some(Literal { ty: "Bool".into(), value: Value::Bool(false) }); }
    if let Some(t) = parse_time(s) { return Some(Literal { ty: "Time".into(), value: Value::Int(t) }); }
    if s.len() >= 2 && s.starts_with('\'') && s.ends_with('\'') {
        let inner = &s[1..s.len() - 1];
        return Some(Literal { ty: if inner.chars().count() == 1 { "Char".into() } else { "String".into() }, value: Value::Str(inner.into()) });
    }
    // typed prefix
    let up = s.to_ascii_uppercase();
    let mut ty: Option<&str> = None;
    let mut rest = s;
    for (p, t) in [("SINT#", "SInt"), ("INT#", "Int"), ("DINT#", "DInt"), ("USINT#", "USInt"), ("UINT#", "UInt"), ("UDINT#", "UDInt"),
                   ("BYTE#", "Byte"), ("WORD#", "Word"), ("DWORD#", "DWord"), ("REAL#", "Real"), ("LREAL#", "LReal")] {
        if up.starts_with(p) { ty = Some(t); rest = &s[p.len()..]; break; }
    }
    let (neg, rest) = if let Some(r) = rest.strip_prefix('-') { (true, r) } else if let Some(r) = rest.strip_prefix('+') { (false, r) } else { (false, rest) };
    if rest.is_empty() { return None; }
    let mut is_based = false;
    let mut is_float = false;
    let v: f64;
    if let Some((base, digits)) = rest.split_once('#') {
        let radix = match base { "16" => 16, "2" => 2, "8" => 8, _ => return None };
        let d: String = digits.chars().filter(|c| *c != '_').collect();
        if d.is_empty() { return None; }
        v = u64::from_str_radix(&d, radix).ok()? as f64;
        is_based = true;
    } else {
        let ok = rest.chars().all(|c| c.is_ascii_digit() || matches!(c, '.' | 'e' | 'E' | '+' | '-'))
            && (rest.as_bytes()[0].is_ascii_digit() || (rest.starts_with('.') && rest.len() > 1));
        if !ok { return None; }
        // forbid things like 1.2.3 or e without digits
        let lower = rest.to_ascii_lowercase();
        if let Some((m, e)) = lower.split_once('e') {
            if e.is_empty() || m.is_empty() { return None; }
            let e2 = e.trim_start_matches(['+', '-']);
            if e2.is_empty() || !e2.chars().all(|c| c.is_ascii_digit()) { return None; }
            if m.matches('.').count() > 1 || m.contains(['+', '-']) { return None; }
            is_float = true;
        } else {
            if lower.matches('.').count() > 1 || lower.contains(['+', '-']) { return None; }
            if lower.contains('.') { is_float = true; }
        }
        v = rest.parse::<f64>().ok()?;
    }
    let v = if neg { -v } else { v };
    let ty = match ty {
        Some(t) => t.to_string(),
        None => {
            if is_based { if v > 65535.0 { "DWord" } else if v > 255.0 { "Word" } else { "Byte" } }
            else if is_float { "Real" }
            else if !(-32768.0..=32767.0).contains(&v) { "DInt" } else { "Int" }
        }.to_string(),
    };
    let value = if is_real(&ty) || (is_float && !is_int(&ty)) { Value::Real(v) } else if is_float { Value::Real(v) } else { Value::Int(v as i64) };
    Some(Literal { ty, value })
}

/// Parse a user-entered value for a data type (start values, modify values).
pub fn parse_value(t: &str, txt: &str) -> Result<Value, String> {
    let s = txt.trim();
    match t {
        "Bool" => {
            if s.eq_ignore_ascii_case("true") || s == "1" { return Ok(Value::Bool(true)); }
            if s.eq_ignore_ascii_case("false") || s == "0" { return Ok(Value::Bool(false)); }
            Err("Invalid Bool value".into())
        }
        "Time" => {
            if let Some(v) = parse_time(s) { return Ok(Value::Int(v)); }
            s.parse::<i64>().map(Value::Int).map_err(|_| "Invalid Time value (e.g. T#5s)".into())
        }
        "String" | "Char" => {
            let inner = if s.len() >= 2 && s.starts_with('\'') && s.ends_with('\'') { &s[1..s.len() - 1] } else { s };
            Ok(coerce(t, &Value::Str(inner.into())))
        }
        _ => {
            let lit = parse_literal(s).ok_or("Invalid numeric value")?;
            if !(is_num(&lit.ty) || lit.ty == "Bool") { return Err("Invalid numeric value".into()); }
            Ok(coerce(t, &lit.value))
        }
    }
}

/// Data type compatibility for operands. `want` may be "num" or "any".
pub fn compatible(want: &str, have: &str) -> bool {
    if want.is_empty() || have.is_empty() || want == have { return true; }
    if want == "num" { return is_num(have); }
    if want == "any" { return true; }
    if want == "Bool" || have == "Bool" { return false; }
    if want == "Time" { return have == "DInt" || have == "Time"; }
    is_num(want) && is_num(have)
}

/* ---------------- Addresses ---------------- */

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Addr { pub area: char, pub size: char, pub byte: usize, pub bit: u8 }

impl Addr {
    pub fn parse(s: &str) -> Option<Addr> {
        let s = s.trim();
        let s = s.strip_prefix('%').unwrap_or(s);
        let mut ch = s.chars();
        let area = ch.next()?.to_ascii_uppercase();
        if !matches!(area, 'I' | 'Q' | 'M') { return None; }
        let rest: &str = &s[1..];
        let first = rest.chars().next()?.to_ascii_uppercase();
        if matches!(first, 'B' | 'W' | 'D') {
            let n = &rest[1..];
            if n.is_empty() || !n.chars().all(|c| c.is_ascii_digit()) { return None; }
            return Some(Addr { area, size: first, byte: n.parse().ok()?, bit: 0 });
        }
        let rest = if first == 'X' { &rest[1..] } else { rest };
        let (b, bit) = rest.split_once('.')?;
        if b.is_empty() || !b.chars().all(|c| c.is_ascii_digit()) || bit.len() != 1 { return None; }
        let bit: u8 = bit.parse().ok()?;
        if bit > 7 { return None; }
        Some(Addr { area, size: 'X', byte: b.parse().ok()?, bit })
    }
    pub fn bytes(&self) -> usize { size_bytes(self.size) }
}
impl fmt::Display for Addr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.size == 'X' { write!(f, "%{}{}.{}", self.area, self.byte, self.bit) } else { write!(f, "%{}{}{}", self.area, self.size, self.byte) }
    }
}
pub fn size_bytes(sz: char) -> usize { match sz { 'B' => 1, 'W' => 2, 'D' => 4, _ => 0 } }
pub fn addr_norm(s: &str) -> String { Addr::parse(s).map(|a| a.to_string()).unwrap_or_else(|| s.to_string()) }
pub fn size_for(t: &str) -> Option<char> {
    match t {
        "Bool" => Some('X'),
        "Byte" | "SInt" | "USInt" | "Char" => Some('B'),
        "Word" | "Int" | "UInt" => Some('W'),
        "DWord" | "DInt" | "UDInt" | "Real" | "Time" => Some('D'),
        _ => None,
    }
}
pub fn default_type(sz: char) -> &'static str { match sz { 'X' => "Bool", 'B' => "Byte", 'W' => "Word", _ => "DWord" } }
/// Re-type an address (e.g. %M0.0 -> %MW0 when switching Bool -> Int).
pub fn addr_retype(s: &str, t: &str) -> String {
    match (Addr::parse(s), size_for(t)) {
        (Some(a), Some(sz)) => Addr { area: a.area, size: sz, byte: a.byte, bit: 0 }.to_string(),
        _ => s.to_string(),
    }
}
/// The next free address after `s` for a tag of type `t`.
pub fn addr_next(s: &str, t: &str) -> String {
    let Some(a) = Addr::parse(s) else { return String::new() };
    let sz = size_for(t).unwrap_or(a.size);
    if a.size == 'X' && sz == 'X' {
        let (mut byte, mut bit) = (a.byte, a.bit + 1);
        if bit > 7 { bit = 0; byte += 1; }
        return Addr { area: a.area, size: 'X', byte, bit }.to_string();
    }
    Addr { area: a.area, size: sz, byte: a.byte + a.bytes().max(1), bit: 0 }.to_string()
}
pub fn addr_overlaps(a: &Addr, b: &Addr) -> bool {
    if a.area != b.area { return false; }
    if a.size == 'X' && b.size == 'X' { return a.byte == b.byte && a.bit == b.bit; }
    let (la, lb) = (a.bytes().max(1), b.bytes().max(1));
    a.byte < b.byte + lb && b.byte < a.byte + la
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn time() {
        assert_eq!(parse_time("T#5S"), Some(5000));
        assert_eq!(parse_time("t#1m_30s"), Some(90000));
        assert_eq!(parse_time("TIME#500ms"), Some(500));
        assert_eq!(parse_time("T#1.5s"), Some(1500));
        assert_eq!(parse_time("T#5x"), None);
        assert_eq!(fmt_time(2500), "T#2S_500MS");
        assert_eq!(fmt_time(0), "T#0MS");
    }
    #[test]
    fn literals() {
        assert_eq!(parse_literal("42").unwrap().ty, "Int");
        assert_eq!(parse_literal("40000").unwrap().ty, "DInt");
        assert_eq!(parse_literal("-3.5").unwrap().value, Value::Real(-3.5));
        assert_eq!(parse_literal("16#FF").unwrap().ty, "Byte");
        assert_eq!(parse_literal("16#FF").unwrap().value, Value::Int(255));
        assert_eq!(parse_literal("INT#7").unwrap().ty, "Int");
        assert_eq!(parse_literal("TRUE").unwrap().value, Value::Bool(true));
        assert!(parse_literal("abc").is_none());
        assert!(parse_literal("1.2.3").is_none());
        assert_eq!(parse_literal("1e3").unwrap().value, Value::Real(1000.0));
    }
    #[test]
    fn coerce_wrap() {
        assert_eq!(coerce("Int", &Value::Int(99999)), Value::Int(-31073));
        assert_eq!(coerce("Byte", &Value::Int(-1)), Value::Int(255));
        assert_eq!(coerce("Int", &Value::Real(3.9)), Value::Int(3));
    }
    #[test]
    fn addrs() {
        let a = Addr::parse("%I0.1").unwrap();
        assert_eq!((a.area, a.size, a.byte, a.bit), ('I', 'X', 0, 1));
        assert_eq!(Addr::parse("mw30").unwrap().to_string(), "%MW30");
        assert!(Addr::parse("%I0.8").is_none());
        assert_eq!(addr_next("%I0.7", "Bool"), "%I1.0");
        assert_eq!(addr_next("%MW30", "Int"), "%MW32");
    }
    #[test]
    fn reals() {
        assert_eq!(fmt_real(65.10417), "65.10417");
        assert_eq!(fmt_real(1.0), "1.0");
        assert_eq!(fmt_real(0.25), "0.25");
    }
}
