//! SCL (Structured Control Language): lexer, parser, compiler (operand resolution) and interpreter.

use std::collections::HashMap;

use crate::lad::{self, Ctx};
use crate::model::Plc;
use crate::plc::{self, Ref};
use crate::types::{self, Value};

pub const KW: &[&str] = &["IF", "THEN", "ELSIF", "ELSE", "END_IF", "CASE", "OF", "END_CASE", "FOR", "TO", "BY", "DO", "END_FOR", "WHILE", "END_WHILE",
    "REPEAT", "UNTIL", "END_REPEAT", "EXIT", "CONTINUE", "RETURN", "AND", "OR", "XOR", "NOT", "MOD", "TRUE", "FALSE", "REGION", "END_REGION"];
pub const FUNCS: &[&str] = &["ABS", "SQRT", "SQR", "EXP", "LN", "LOG", "SIN", "COS", "TAN", "ASIN", "ACOS", "ATAN", "TRUNC", "ROUND", "CEIL", "FLOOR",
    "MIN", "MAX", "LIMIT", "SEL", "NORM_X", "SCALE_X", "SHL", "SHR", "ROL", "ROR"];
pub fn method_kind(m: &str) -> Option<&'static str> {
    match m { "TON" | "TOF" | "TP" | "TONR" => Some("timer"), "CTU" | "CTD" | "CTUD" => Some("counter"), _ => None }
}

#[derive(Debug, Clone)]
pub struct SclErr { pub line: usize, pub msg: String }
fn err(line: usize, msg: impl Into<String>) -> SclErr { SclErr { line, msg: msg.into() } }

/* ---------------- Lexer ---------------- */

#[derive(Debug, Clone, PartialEq)]
pub enum T { Gv(String), Str(String), Lv(String), Addr(String), Num(Value, String), Kw(String), Id(String), Op(String), Eof }
#[derive(Debug, Clone)]
pub struct Tok { pub t: T, pub line: usize }
impl Tok {
    fn text(&self) -> String {
        match &self.t { T::Gv(s) | T::Str(s) | T::Lv(s) | T::Addr(s) | T::Kw(s) | T::Id(s) | T::Op(s) => s.clone(), T::Num(v, _) => v.to_string(), T::Eof => "end of text".into() }
    }
}

fn is_ident_start(c: char) -> bool { c.is_ascii_alphabetic() || c == '_' }
fn is_ident(c: char) -> bool { c.is_ascii_alphanumeric() || c == '_' }

pub fn lex(src: &str) -> Result<Vec<Tok>, SclErr> {
    let s: Vec<char> = src.chars().collect();
    let mut toks = vec![];
    let (mut i, mut line) = (0usize, 1usize);
    let starts = |i: usize, p: &str| -> bool { p.chars().enumerate().all(|(k, c)| s.get(i + k) == Some(&c)) };
    let word_end = |mut j: usize| -> usize { while j < s.len() && is_ident(s[j]) { j += 1; } j };
    while i < s.len() {
        let c = s[i];
        if c == '\n' { line += 1; i += 1; continue; }
        if c.is_whitespace() { i += 1; continue; }
        if starts(i, "//") { while i < s.len() && s[i] != '\n' { i += 1; } continue; }
        if starts(i, "(*") || starts(i, "/*") {
            let end = if c == '(' { "*)" } else { "*/" };
            let mut j = i + 2;
            while j < s.len() && !starts(j, end) { if s[j] == '\n' { line += 1; } j += 1; }
            i = (j + 2).min(s.len());
            continue;
        }
        let push = |toks: &mut Vec<Tok>, t: T| toks.push(Tok { t, line });
        if c == '"' {
            let Some(j) = (i + 1..s.len()).find(|&j| s[j] == '"') else { return Err(err(line, "Unterminated quoted name")) };
            push(&mut toks, T::Gv(s[i + 1..j].iter().collect())); i = j + 1; continue;
        }
        if c == '\'' {
            let Some(j) = (i + 1..s.len()).find(|&j| s[j] == '\'') else { return Err(err(line, "Unterminated string")) };
            push(&mut toks, T::Str(s[i + 1..j].iter().collect())); i = j + 1; continue;
        }
        if c == '#' {
            if i + 1 >= s.len() || !is_ident_start(s[i + 1]) { return Err(err(line, "Invalid local name")); }
            let j = word_end(i + 1);
            push(&mut toks, T::Lv(s[i + 1..j].iter().collect())); i = j; continue;
        }
        if c == '%' {
            let mut j = i + 1;
            while j < s.len() && (s[j].is_ascii_alphanumeric() || s[j] == '.') { j += 1; }
            let txt: String = s[i..j].iter().collect();
            if types::Addr::parse(&txt).is_none() { return Err(err(line, "Invalid address")); }
            push(&mut toks, T::Addr(txt)); i = j; continue;
        }
        // time literal T#.. / TIME#..
        if c.eq_ignore_ascii_case(&'t') {
            let pre = if starts(i, "T#") || starts(i, "t#") { 2 } else if s.len() >= i + 5 && s[i..i + 5].iter().collect::<String>().eq_ignore_ascii_case("TIME#") { 5 } else { 0 };
            if pre > 0 {
                let mut j = i + pre;
                if j < s.len() && s[j] == '-' { j += 1; }
                while j < s.len() && (s[j].is_ascii_alphanumeric() || s[j] == '_' || s[j] == '.') { j += 1; }
                let txt: String = s[i..j].iter().collect();
                let Some(v) = types::parse_time(&txt) else { return Err(err(line, format!("Invalid time literal {txt}"))) };
                push(&mut toks, T::Num(Value::Int(v), "Time".into())); i = j; continue;
            }
        }
        // numbers, typed numbers (INT#5, 16#FF)
        if c.is_ascii_digit() || is_ident_start(c) {
            let mut j = i;
            if is_ident_start(c) {
                let w = word_end(i);
                if w < s.len() && s[w] == '#' {
                    let pfx: String = s[i..w].iter().collect::<String>().to_ascii_uppercase();
                    if ["SINT", "INT", "DINT", "USINT", "UINT", "UDINT", "BYTE", "WORD", "DWORD", "REAL", "LREAL"].contains(&pfx.as_str()) { j = w + 1; }
                }
            }
            if j < s.len() && (s[j].is_ascii_digit()) {
                let mut k = j;
                while k < s.len() && s[k].is_ascii_digit() { k += 1; }
                if k < s.len() && s[k] == '#' && ["16", "2", "8"].contains(&s[j..k].iter().collect::<String>().as_str()) {
                    k += 1;
                    while k < s.len() && (s[k].is_ascii_hexdigit() || s[k] == '_') { k += 1; }
                } else {
                    if k + 1 < s.len() && s[k] == '.' && s[k + 1].is_ascii_digit() { k += 1; while k < s.len() && s[k].is_ascii_digit() { k += 1; } }
                    if k < s.len() && (s[k] == 'e' || s[k] == 'E') {
                        let mut q = k + 1;
                        if q < s.len() && (s[q] == '+' || s[q] == '-') { q += 1; }
                        if q < s.len() && s[q].is_ascii_digit() { while q < s.len() && s[q].is_ascii_digit() { q += 1; } k = q; }
                    }
                }
                let txt: String = s[i..k].iter().collect();
                if let Some(l) = types::parse_literal(&txt) { push(&mut toks, T::Num(l.value, l.ty)); i = k; continue; }
            }
        }
        if is_ident_start(c) {
            let j = word_end(i);
            let w: String = s[i..j].iter().collect();
            let u = w.to_ascii_uppercase();
            if KW.contains(&u.as_str()) { push(&mut toks, T::Kw(u)); } else { push(&mut toks, T::Id(w)); }
            i = j; continue;
        }
        let two: String = s[i..(i + 2).min(s.len())].iter().collect();
        if [":=", "=>", "<>", "<=", ">=", "**", ".."].contains(&two.as_str()) { push(&mut toks, T::Op(two)); i += 2; continue; }
        if "+-*/=<>(),;:.[]&".contains(c) { push(&mut toks, T::Op(c.to_string())); i += 1; continue; }
        return Err(err(line, format!("Unexpected character '{c}'")));
    }
    toks.push(Tok { t: T::Eof, line });
    Ok(toks)
}

/* ---------------- AST ---------------- */

#[derive(Debug, Clone)]
pub struct LVal { pub text: String, pub segs: Vec<String>, pub line: usize, pub nid: usize, pub r: Option<Ref>, pub ty: String }

#[derive(Debug, Clone)]
pub enum EK {
    Lit(Value),
    Lv(LVal),
    Neg(Box<Expr>),
    Not(Box<Expr>),
    Bin(String, Box<Expr>, Box<Expr>),
    Fn { name: String, args: Vec<Arg>, conv: Option<String> },
}
#[derive(Debug, Clone)]
pub struct Expr { pub k: EK, pub line: usize, pub ty: String, pub is_int: bool }

#[derive(Debug, Clone)]
pub enum ArgV { In(Expr), Out(LVal) }
#[derive(Debug, Clone)]
pub struct Arg { pub name: Option<String>, pub v: ArgV }

#[derive(Debug, Clone)]
pub enum CallKind { None, Sys { method: String, inst: Ref }, Fc { block: String }, Fb { block: String, inst: Ref } }

#[derive(Debug, Clone)]
pub enum S {
    Assign { lhs: LVal, rhs: Expr },
    If { conds: Vec<(Expr, Vec<Stmt>)>, els: Option<Vec<Stmt>> },
    Case { e: Expr, arms: Vec<(Vec<(i64, i64)>, Vec<Stmt>)>, els: Option<Vec<Stmt>> },
    For { v: LVal, from: Expr, to: Expr, by: Option<Expr>, body: Vec<Stmt> },
    While { c: Expr, body: Vec<Stmt> },
    Repeat { body: Vec<Stmt>, c: Expr },
    Exit, Continue, Return,
    Block(Vec<Stmt>),
    Call { target: LVal, args: Vec<Arg>, kind: CallKind },
}
#[derive(Debug, Clone)]
pub struct Stmt { pub s: S, pub line: usize }

#[derive(Debug, Clone, Default)]
pub struct Program { pub body: Vec<Stmt>, pub count: usize }

/* ---------------- Parser ---------------- */

struct Parser { tk: Vec<Tok>, p: usize, nid: usize }

impl Parser {
    fn peek(&self, o: usize) -> &Tok { &self.tk[(self.p + o).min(self.tk.len() - 1)] }
    fn line(&self) -> usize { self.peek(0).line }
    fn is_op(&self, v: &str) -> bool { matches!(&self.peek(0).t, T::Op(x) if x == v) }
    fn is_kw(&self, v: &str) -> bool { matches!(&self.peek(0).t, T::Kw(x) if x == v) }
    fn is_eof(&self) -> bool { matches!(self.peek(0).t, T::Eof) }
    fn op_at(&self, o: usize, v: &str) -> bool { matches!(&self.peek(o).t, T::Op(x) if x == v) }
    fn next(&mut self) -> Tok { let t = self.peek(0).clone(); self.p += 1; t }
    fn found(&self) -> String { self.peek(0).text() }
    fn expect_op(&mut self, v: &str, what: &str) -> Result<(), SclErr> {
        if !self.is_op(v) { return Err(err(self.line(), format!("{} expected, found \"{}\"", if what.is_empty() { format!("\"{v}\"") } else { what.into() }, self.found()))); }
        self.p += 1; Ok(())
    }
    fn expect_kw(&mut self, v: &str) -> Result<(), SclErr> {
        if !self.is_kw(v) { return Err(err(self.line(), format!("\"{v}\" expected, found \"{}\"", self.found()))); }
        self.p += 1; Ok(())
    }
    fn semi(&mut self) -> Result<(), SclErr> { self.expect_op(";", "\";\"") }
    fn nid(&mut self) -> usize { self.nid += 1; self.nid }

    fn stmts(&mut self, ends: &[&str]) -> Result<Vec<Stmt>, SclErr> {
        let mut out = vec![];
        while !self.is_eof() && !ends.iter().any(|e| self.is_kw(e)) {
            if let Some(s) = self.stmt()? { out.push(s); }
        }
        Ok(out)
    }
    fn stmt(&mut self) -> Result<Option<Stmt>, SclErr> {
        let line = self.line();
        if self.is_op(";") { self.p += 1; return Ok(None); }
        if let T::Kw(k) = self.peek(0).t.clone() {
            let s = match k.as_str() {
                "IF" => {
                    self.p += 1;
                    let mut conds = vec![];
                    let c = self.expr(0)?; self.expect_kw("THEN")?;
                    let body = self.stmts(&["ELSIF", "ELSE", "END_IF"])?; conds.push((c, body));
                    while self.is_kw("ELSIF") { self.p += 1; let c2 = self.expr(0)?; self.expect_kw("THEN")?; let b2 = self.stmts(&["ELSIF", "ELSE", "END_IF"])?; conds.push((c2, b2)); }
                    let mut els = None;
                    if self.is_kw("ELSE") { self.p += 1; els = Some(self.stmts(&["END_IF"])?); }
                    self.expect_kw("END_IF")?; self.semi()?;
                    S::If { conds, els }
                }
                "CASE" => {
                    self.p += 1;
                    let e = self.expr(0)?; self.expect_kw("OF")?;
                    let mut arms = vec![]; let mut els = None;
                    while !self.is_kw("END_CASE") && !self.is_kw("ELSE") && !self.is_eof() {
                        let mut labels = vec![];
                        loop {
                            let lo = self.const_int()?; let mut hi = lo;
                            if self.is_op("..") { self.p += 1; hi = self.const_int()?; }
                            labels.push((lo, hi));
                            if self.is_op(",") { self.p += 1; } else { break; }
                        }
                        self.expect_op(":", "")?;
                        let body = self.case_body()?;
                        arms.push((labels, body));
                    }
                    if self.is_kw("ELSE") { self.p += 1; if self.is_op(":") { self.p += 1; } els = Some(self.stmts(&["END_CASE"])?); }
                    self.expect_kw("END_CASE")?; self.semi()?;
                    S::Case { e, arms, els }
                }
                "FOR" => {
                    self.p += 1;
                    let v = self.lval()?; self.expect_op(":=", "")?;
                    let from = self.expr(0)?; self.expect_kw("TO")?; let to = self.expr(0)?;
                    let mut by = None;
                    if self.is_kw("BY") { self.p += 1; by = Some(self.expr(0)?); }
                    self.expect_kw("DO")?; let body = self.stmts(&["END_FOR"])?; self.expect_kw("END_FOR")?; self.semi()?;
                    S::For { v, from, to, by, body }
                }
                "WHILE" => { self.p += 1; let c = self.expr(0)?; self.expect_kw("DO")?; let body = self.stmts(&["END_WHILE"])?; self.expect_kw("END_WHILE")?; self.semi()?; S::While { c, body } }
                "REPEAT" => { self.p += 1; let body = self.stmts(&["UNTIL"])?; self.expect_kw("UNTIL")?; let c = self.expr(0)?; self.expect_kw("END_REPEAT")?; self.semi()?; S::Repeat { body, c } }
                "EXIT" => { self.p += 1; self.semi()?; S::Exit }
                "CONTINUE" => { self.p += 1; self.semi()?; S::Continue }
                "RETURN" => { self.p += 1; self.semi()?; S::Return }
                "REGION" => {
                    self.p += 1;
                    while !self.is_eof() && self.line() == line { self.p += 1; }
                    let body = self.stmts(&["END_REGION"])?; self.expect_kw("END_REGION")?;
                    if self.is_op(";") { self.p += 1; }
                    S::Block(body)
                }
                _ => return Err(err(line, format!("Unexpected keyword {k}"))),
            };
            return Ok(Some(Stmt { s, line }));
        }
        let lv = self.lval()?;
        if self.is_op("(") {
            let args = self.call_args()?; self.semi()?;
            return Ok(Some(Stmt { s: S::Call { target: lv, args, kind: CallKind::None }, line }));
        }
        self.expect_op(":=", "\":=\"")?;
        let rhs = self.expr(0)?; self.semi()?;
        Ok(Some(Stmt { s: S::Assign { lhs: lv, rhs }, line }))
    }
    fn case_body(&mut self) -> Result<Vec<Stmt>, SclErr> {
        let mut out = vec![];
        while !self.is_eof() && !self.is_kw("END_CASE") && !self.is_kw("ELSE") {
            let lab = |o: usize, p: &Parser| p.op_at(o, ":") || p.op_at(o, "..") || p.op_at(o, ",");
            if matches!(self.peek(0).t, T::Num(..)) && lab(1, self) { break; }
            if self.is_op("-") && matches!(self.peek(1).t, T::Num(..)) && lab(2, self) { break; }
            if let Some(s) = self.stmt()? { out.push(s); }
        }
        Ok(out)
    }
    fn const_int(&mut self) -> Result<i64, SclErr> {
        let mut neg = false;
        if self.is_op("-") { self.p += 1; neg = true; }
        match self.next().t {
            T::Num(v, _) => Ok(if neg { -v.as_i64() } else { v.as_i64() }),
            _ => { self.p -= 1; Err(err(self.line(), format!("Integer constant expected, found \"{}\"", self.found()))) }
        }
    }
    fn lval(&mut self) -> Result<LVal, SclErr> {
        let t = self.peek(0).clone();
        let mut text = match &t.t {
            T::Gv(v) => format!("\"{v}\""),
            T::Lv(v) => format!("#{v}"),
            T::Addr(v) | T::Id(v) => v.clone(),
            _ => return Err(err(t.line, format!("Operand expected, found \"{}\"", t.text()))),
        };
        self.p += 1;
        let mut segs = vec![text.clone()];
        while self.is_op(".") && matches!(self.peek(1).t, T::Id(_) | T::Gv(_) | T::Kw(_)) {
            self.p += 1;
            let s = self.next();
            let seg = match s.t { T::Gv(v) => format!("\"{v}\""), o => Tok { t: o, line: 0 }.text() };
            text.push('.'); text.push_str(&seg); segs.push(seg);
        }
        Ok(LVal { text, segs, line: t.line, nid: self.nid(), r: None, ty: String::new() })
    }
    fn call_args(&mut self) -> Result<Vec<Arg>, SclErr> {
        self.expect_op("(", "")?;
        let mut args = vec![];
        while !self.is_op(")") {
            if matches!(self.peek(0).t, T::Id(_)) && (self.op_at(1, ":=") || self.op_at(1, "=>")) {
                let name = self.next().text();
                let dir_in = self.next().text() == ":=";
                let v = if dir_in { ArgV::In(self.expr(0)?) } else { ArgV::Out(self.lval()?) };
                args.push(Arg { name: Some(name), v });
            } else { args.push(Arg { name: None, v: ArgV::In(self.expr(0)?) }); }
            if self.is_op(",") { self.p += 1; } else { break; }
        }
        self.expect_op(")", "")?;
        Ok(args)
    }
    fn expr(&mut self, lvl: usize) -> Result<Expr, SclErr> {
        const BIN: &[&[&str]] = &[&["OR"], &["XOR"], &["AND", "&"], &["=", "<>"], &["<", ">", "<=", ">="], &["+", "-"], &["*", "/", "MOD"], &["**"]];
        if lvl >= BIN.len() { return self.unary(); }
        let mut a = self.expr(lvl + 1)?;
        loop {
            let t = self.peek(0).clone();
            let v = match &t.t { T::Op(v) | T::Kw(v) => v.clone(), _ => String::new() };
            if !v.is_empty() && BIN[lvl].contains(&v.as_str()) {
                self.p += 1;
                let b = self.expr(lvl + 1)?;
                let op = if v == "&" { "AND".to_string() } else { v };
                a = Expr { k: EK::Bin(op, Box::new(a), Box::new(b)), line: t.line, ty: String::new(), is_int: false };
            } else { return Ok(a); }
        }
    }
    fn unary(&mut self) -> Result<Expr, SclErr> {
        let line = self.line();
        if self.is_op("-") { self.p += 1; let a = self.unary()?; return Ok(Expr { k: EK::Neg(Box::new(a)), line, ty: String::new(), is_int: false }); }
        if self.is_op("+") { self.p += 1; return self.unary(); }
        if self.is_kw("NOT") { self.p += 1; let a = self.unary()?; return Ok(Expr { k: EK::Not(Box::new(a)), line, ty: String::new(), is_int: false }); }
        self.primary()
    }
    fn primary(&mut self) -> Result<Expr, SclErr> {
        let t = self.peek(0).clone();
        let lit = |v: Value, ty: &str| Expr { k: EK::Lit(v), line: t.line, ty: ty.into(), is_int: false };
        match &t.t {
            T::Num(v, ty) => { self.p += 1; return Ok(lit(v.clone(), ty)); }
            T::Str(v) => { self.p += 1; return Ok(lit(Value::Str(v.clone()), "String")); }
            T::Kw(k) if k == "TRUE" || k == "FALSE" => { self.p += 1; return Ok(lit(Value::Bool(k == "TRUE"), "Bool")); }
            T::Op(o) if o == "(" => { self.p += 1; let e = self.expr(0)?; self.expect_op(")", "")?; return Ok(e); }
            T::Id(name) if self.op_at(1, "(") => {
                self.p += 1;
                let args = self.call_args()?;
                return Ok(Expr { k: EK::Fn { name: name.to_ascii_uppercase(), args, conv: None }, line: t.line, ty: String::new(), is_int: false });
            }
            _ => {}
        }
        let lv = self.lval()?;
        Ok(Expr { line: lv.line, k: EK::Lv(lv), ty: String::new(), is_int: false })
    }
}

pub fn parse(src: &str) -> Result<Program, SclErr> {
    let tk = lex(src)?;
    let mut p = Parser { tk, p: 0, nid: 0 };
    let body = p.stmts(&[])?;
    if !p.is_eof() { return Err(err(p.line(), format!("Unexpected \"{}\"", p.found()))); }
    Ok(Program { body, count: p.nid })
}

/* ---------------- Compiler ---------------- */

pub struct Diag { pub errors: Vec<(usize, String)>, pub warnings: Vec<(usize, String)> }

/// Parse and resolve an SCL block. Returns the program (None on syntax error) and the messages.
pub fn compile(plc: &Plc, blk: &crate::model::Block) -> (Option<Program>, Diag) {
    let mut d = Diag { errors: vec![], warnings: vec![] };
    let mut prog = match parse(&blk.scl) {
        Ok(p) => p,
        Err(e) => { d.errors.push((e.line, format!("Line {}: {}", e.line, e.msg))); return (None, d); }
    };
    let mut c = Comp { plc, blk, d: &mut d };
    c.stmts(&mut prog.body);
    (Some(prog), d)
}

struct Comp<'a> { plc: &'a Plc, blk: &'a crate::model::Block, d: &'a mut Diag }
impl Comp<'_> {
    fn e(&mut self, line: usize, m: String) { self.d.errors.push((line, format!("Line {line}: {m}"))); }
    fn lv(&mut self, lv: &mut LVal, write: bool) {
        let r = plc::resolve(self.plc, Some(self.blk), &lv.text, false);
        if let Some(e) = r.err { self.e(lv.line, e); lv.ty = "Int".into(); return; }
        lv.ty = r.ty.clone();
        if write && matches!(r.r, Some(Ref::Const { .. })) { self.e(lv.line, format!("{} is a constant and cannot be written.", lv.text)); }
        lv.r = r.r;
    }
    fn ex(&mut self, e: &mut Expr) -> String {
        let line = e.line;
        let ty: String = match &mut e.k {
            EK::Lit(_) => e.ty.clone(),
            EK::Lv(lv) => { self.lv(lv, false); lv.ty.clone() }
            EK::Neg(a) | EK::Not(a) => self.ex(a),
            EK::Bin(op, a, b) => {
                let (ta, tb) = (self.ex(a), self.ex(b));
                let op = op.as_str();
                let t = if ["=", "<>", "<", ">", "<=", ">="].contains(&op) { "Bool".to_string() }
                    else if ["AND", "OR", "XOR"].contains(&op) { if ta == "Bool" && tb == "Bool" { "Bool".into() } else if types::is_bitstr(&ta) { ta.clone() } else { "Word".into() } }
                    else if types::is_real(&ta) || types::is_real(&tb) || op == "**" { "Real".into() }
                    else if ta == "Time" || tb == "Time" { "Time".into() }
                    else if ta == "DInt" || tb == "DInt" { "DInt".into() }
                    else if types::is_int(&ta) { ta.clone() } else { "Int".into() };
                e.is_int = types::is_int(&t);
                t
            }
            EK::Fn { name, args, conv } => {
                for a in args.iter_mut() { match &mut a.v { ArgV::In(x) => { self.ex(x); } ArgV::Out(l) => self.lv(l, true) } }
                if let Some((from, to)) = name.split_once("_TO_") {
                    let map = |s: &str| -> Option<&'static str> { Some(match s { "BOOL" => "Bool", "BYTE" => "Byte", "WORD" => "Word", "DWORD" => "DWord", "SINT" => "SInt", "INT" => "Int", "DINT" => "DInt", "USINT" => "USInt", "UINT" => "UInt", "UDINT" => "UDInt", "REAL" => "Real", "LREAL" => "LReal", "TIME" => "Time", "STRING" => "String", "CHAR" => "Char", _ => return None }) };
                    if map(from).is_none() || map(to).is_none() { let n = name.clone(); self.e(line, format!("Unknown conversion {n}.")); }
                    let t = map(to).unwrap_or("Int").to_string();
                    *conv = Some(t.clone());
                    t
                } else if !FUNCS.contains(&name.as_str()) {
                    let n = name.clone(); self.e(line, format!("Unknown function {n}.")); "Int".into()
                } else {
                    let t0 = args.iter().find(|a| a.name.as_deref().map(|n| n.eq_ignore_ascii_case("IN") || n.eq_ignore_ascii_case("VALUE")).unwrap_or(false)).or(args.first())
                        .map(|a| match &a.v { ArgV::In(x) => x.ty.clone(), ArgV::Out(l) => l.ty.clone() }).unwrap_or_else(|| "Int".into());
                    let n = name.as_str();
                    if ["SQRT", "SQR", "EXP", "LN", "LOG", "SIN", "COS", "TAN", "ASIN", "ACOS", "ATAN", "NORM_X"].contains(&n) { "Real".into() }
                    else if ["TRUNC", "ROUND", "CEIL", "FLOOR"].contains(&n) { "DInt".into() }
                    else if n == "SCALE_X" { "Int".into() }
                    else if t0.is_empty() { "Int".into() } else { t0 }
                }
            }
        };
        e.ty = ty.clone();
        ty
    }
    fn stmts(&mut self, l: &mut [Stmt]) { for s in l.iter_mut() { self.stmt(s); } }
    fn stmt(&mut self, st: &mut Stmt) {
        let line = st.line;
        match &mut st.s {
            S::Assign { lhs, rhs } => {
                self.lv(lhs, true);
                self.ex(rhs);
                if lhs.ty == "Bool" && !rhs.ty.is_empty() && rhs.ty != "Bool" && !matches!(rhs.k, EK::Lit(_)) {
                    self.d.warnings.push((line, format!("Line {line}: Implicit conversion from {} to Bool.", rhs.ty)));
                }
            }
            S::If { conds, els } => { for (c, b) in conds.iter_mut() { self.ex(c); self.stmts(b); } if let Some(e) = els { self.stmts(e); } }
            S::Case { e, arms, els } => { self.ex(e); for (_, b) in arms.iter_mut() { self.stmts(b); } if let Some(x) = els { self.stmts(x); } }
            S::For { v, from, to, by, body } => { self.lv(v, true); self.ex(from); self.ex(to); if let Some(b) = by { self.ex(b); } self.stmts(body); }
            S::While { c, body } | S::Repeat { body, c } => { self.ex(c); self.stmts(body); }
            S::Block(b) => self.stmts(b),
            S::Call { target, args, kind } => self.call(line, target, args, kind),
            _ => {}
        }
    }
    fn call(&mut self, line: usize, target: &mut LVal, args: &mut [Arg], kind: &mut CallKind) {
        for a in args.iter_mut() { match &mut a.v { ArgV::In(x) => { self.ex(x); } ArgV::Out(l) => self.lv(l, true) } }
        let segs = &target.segs;
        let last = segs.last().cloned().unwrap_or_default().to_ascii_uppercase();
        if segs.len() > 1 && method_kind(&last).is_some() {
            let inst_text = segs[..segs.len() - 1].join(".");
            let r = plc::resolve(self.plc, Some(self.blk), &inst_text, false);
            if let Some(e) = r.err { self.e(line, e); return; }
            let want = method_kind(&last).unwrap();
            let k = types::sys_kind(&r.ty);
            let ok = matches!((k, want), (Some(types::SysKind::Timer), "timer") | (Some(types::SysKind::Counter), "counter"));
            if !ok { self.e(line, format!("{inst_text} is not an instance of type {}.", if want == "timer" { "IEC_TIMER" } else { "IEC_COUNTER" })); return; }
            *kind = CallKind::Sys { method: last, inst: r.r.unwrap() };
            return;
        }
        let r = plc::resolve(self.plc, Some(self.blk), &target.text, true);
        if let Some(e) = r.err { self.e(line, e); return; }
        if types::sys_kind(&r.ty).is_some() {
            let tm = match r.ty.as_str() { "TON_TIME" => "TON", "TOF_TIME" => "TOF", "TP_TIME" => "TP", "TONR_TIME" => "TONR", "CTU_INT" => "CTU", "CTD_INT" => "CTD", "CTUD_INT" => "CTUD", "R_TRIG" => "R_TRIG", "F_TRIG" => "F_TRIG", _ => "" };
            if tm.is_empty() { self.e(line, format!("Specify the instruction, e.g. {}.TON(...).", target.text)); return; }
            *kind = CallKind::Sys { method: tm.into(), inst: r.r.unwrap() };
            return;
        }
        if let Some(bid) = r.block {
            let b = self.plc.block(&bid).unwrap();
            if b.ty != "FC" { self.e(line, format!("{} is a function block; call its instance DB instead.", b.name)); return; }
            *kind = CallKind::Fc { block: bid };
            return;
        }
        if let (Some(fb), Some(rf)) = (r.fb, r.r) { *kind = CallKind::Fb { block: fb, inst: rf }; return; }
        self.e(line, format!("{} cannot be called.", target.text));
    }
}

/* ---------------- Interpreter ---------------- */

pub trait SclCtx: Ctx {
    /// Called regularly inside loops; returns false to abort (cycle time exceeded).
    fn check(&mut self) -> bool;
    fn call_block(&mut self, block: &str, inst: Option<&Ref>, ins: HashMap<String, Value>, outs: HashMap<String, Ref>);
    fn mon_key(&self, nid: usize) -> String;
}

#[derive(PartialEq)]
enum Flow { Next, Break, Cont, Ret, Abort }

pub fn exec(p: &Program, x: &mut dyn SclCtx) -> bool { !matches!(run_list(&p.body, x), Flow::Abort) }

fn run_list(l: &[Stmt], x: &mut dyn SclCtx) -> Flow {
    for s in l { let r = run(s, x); if r != Flow::Next { return r; } }
    Flow::Next
}
fn mon(x: &mut dyn SclCtx, lv: &LVal, v: Value) { if x.monitoring() { let k = x.mon_key(lv.nid); x.mon(k, v); } }
fn rd_lv(x: &mut dyn SclCtx, lv: &LVal) -> Value { match &lv.r { Some(r) => x.rd(r), None => Value::Int(0) } }

fn run(st: &Stmt, x: &mut dyn SclCtx) -> Flow {
    match &st.s {
        S::Assign { lhs, rhs } => {
            let v = ev(rhs, x);
            if let Some(r) = &lhs.r { x.wr(r, v); let nv = x.rd(r); mon(x, lhs, nv); }
            Flow::Next
        }
        S::If { conds, els } => {
            for (c, b) in conds { if ev(c, x).truthy() { return run_list(b, x); } }
            match els { Some(e) => run_list(e, x), None => Flow::Next }
        }
        S::Case { e, arms, els } => {
            let v = ev(e, x).as_f64();
            for (labels, b) in arms { if labels.iter().any(|(lo, hi)| v >= *lo as f64 && v <= *hi as f64) { return run_list(b, x); } }
            match els { Some(b) => run_list(b, x), None => Flow::Next }
        }
        S::For { v, from, to, by, body } => {
            let Some(r) = v.r.clone() else { return Flow::Next };
            let to = ev(to, x).as_f64();
            let by = by.as_ref().map(|b| ev(b, x).as_f64()).unwrap_or(1.0);
            let f = ev(from, x);
            x.wr(&r, f);
            let mut guard = 0u64;
            loop {
                let cur = x.rd(&r).as_f64();
                if !(if by >= 0.0 { cur <= to } else { cur >= to }) { break; }
                guard += 1;
                if guard % 1000 == 0 && !x.check() { return Flow::Abort; }
                match run_list(body, x) { Flow::Break => break, Flow::Ret => return Flow::Ret, Flow::Abort => return Flow::Abort, _ => {} }
                let n = x.rd(&r).as_f64() + by;
                x.wr(&r, Value::Real(n));
                if by == 0.0 && !x.check() { return Flow::Abort; }
            }
            Flow::Next
        }
        S::While { c, body } => {
            let mut guard = 0u64;
            while ev(c, x).truthy() {
                guard += 1;
                if guard % 1000 == 0 && !x.check() { return Flow::Abort; }
                match run_list(body, x) { Flow::Break => break, Flow::Ret => return Flow::Ret, Flow::Abort => return Flow::Abort, _ => {} }
            }
            Flow::Next
        }
        S::Repeat { body, c } => {
            let mut guard = 0u64;
            loop {
                guard += 1;
                if guard % 1000 == 0 && !x.check() { return Flow::Abort; }
                match run_list(body, x) { Flow::Break => break, Flow::Ret => return Flow::Ret, Flow::Abort => return Flow::Abort, _ => {} }
                if ev(c, x).truthy() { break; }
            }
            Flow::Next
        }
        S::Exit => Flow::Break,
        S::Continue => Flow::Cont,
        S::Return => Flow::Ret,
        S::Block(b) => run_list(b, x),
        S::Call { args, kind, .. } => { call_stmt(args, kind, x); Flow::Next }
    }
}

fn call_stmt(args: &[Arg], kind: &CallKind, x: &mut dyn SclCtx) {
    let mut ins: HashMap<String, Value> = HashMap::new();
    let mut outs: Vec<(String, &LVal)> = vec![];
    for a in args {
        match &a.v {
            ArgV::In(e) => { let k = a.name.as_ref().map(|n| n.to_ascii_uppercase()).unwrap_or_else(|| format!("_{}", ins.len())); let v = ev(e, x); ins.insert(k, v); }
            ArgV::Out(l) => outs.push((a.name.clone().unwrap_or_default().to_ascii_uppercase(), l)),
        }
    }
    match kind {
        CallKind::Sys { method, inst } => {
            let now = x.now();
            let m = method.as_str();
            let mut snapshot: Option<Value> = None;
            x.with_obj(inst, &mut |o| {
                match method_kind(m) {
                    Some("timer") => {
                        if let Some(pt) = ins.get("PT") { o.set("PT", Value::Int(pt.as_i64())); }
                        lad::timer_step(m, o, ins.get("IN").map(|v| v.truthy()).unwrap_or(false), now, ins.get("R").map(|v| v.truthy()).unwrap_or(false));
                    }
                    Some("counter") => {
                        if let Some(pv) = ins.get("PV") { o.set("PV", Value::Int(pv.as_i64())); }
                        let g = |k: &str| ins.get(k).map(|v| v.truthy()).unwrap_or(false);
                        lad::counter_step(m, o, lad::CntIn { cu: g("CU"), cd: g("CD"), r: g("R"), ld: g("LD") });
                    }
                    _ => { lad::trig_step(m, o, ins.get("CLK").map(|v| v.truthy()).unwrap_or(false)); }
                }
                snapshot = Some(o.clone());
            });
            if let Some(o) = snapshot {
                for (k, lv) in outs {
                    if let (Some(v), Some(r)) = (o.field(&k), &lv.r) { x.wr(r, v.clone()); mon(x, lv, v.clone()); }
                }
            }
        }
        CallKind::Fc { block } => {
            let om = outs.into_iter().filter_map(|(k, l)| l.r.clone().map(|r| (k, r))).collect();
            x.call_block(block, None, ins, om);
        }
        CallKind::Fb { block, inst } => {
            let om = outs.into_iter().filter_map(|(k, l)| l.r.clone().map(|r| (k, r))).collect();
            x.call_block(block, Some(inst), ins, om);
        }
        CallKind::None => {}
    }
}

fn num_result(v: f64, is_int: bool) -> Value { if is_int { Value::Int(v.trunc() as i64) } else { Value::Real(v) } }

fn ev(e: &Expr, x: &mut dyn SclCtx) -> Value {
    match &e.k {
        EK::Lit(v) => v.clone(),
        EK::Lv(lv) => { let v = rd_lv(x, lv); mon(x, lv, v.clone()); v }
        EK::Neg(a) => match ev(a, x) { Value::Real(f) => Value::Real(-f), o => Value::Int(-o.as_i64()) },
        EK::Not(a) => match ev(a, x) {
            Value::Bool(b) => Value::Bool(!b),
            o => types::coerce(if e.ty.is_empty() || e.ty == "Bool" { "Word" } else { &e.ty }, &Value::Int(!o.as_i64())),
        },
        EK::Bin(op, a, b) => {
            let op = op.as_str();
            let va = ev(a, x);
            let vb = ev(b, x);
            let u = |v: &Value| v.as_i64() as u32;
            match op {
                "AND" if e.ty == "Bool" => Value::Bool(va.truthy() && vb.truthy()),
                "OR" if e.ty == "Bool" => Value::Bool(va.truthy() || vb.truthy()),
                "XOR" if e.ty == "Bool" => Value::Bool(va.truthy() != vb.truthy()),
                "AND" => Value::Int((u(&va) & u(&vb)) as i64),
                "OR" => Value::Int((u(&va) | u(&vb)) as i64),
                "XOR" => Value::Int((u(&va) ^ u(&vb)) as i64),
                "=" => Value::Bool(va.eq_val(&vb)),
                "<>" => Value::Bool(!va.eq_val(&vb)),
                "<" => Value::Bool(va.as_f64() < vb.as_f64()),
                ">" => Value::Bool(va.as_f64() > vb.as_f64()),
                "<=" => Value::Bool(va.as_f64() <= vb.as_f64()),
                ">=" => Value::Bool(va.as_f64() >= vb.as_f64()),
                "+" => num_result(va.as_f64() + vb.as_f64(), e.is_int),
                "-" => num_result(va.as_f64() - vb.as_f64(), e.is_int),
                "*" => num_result(va.as_f64() * vb.as_f64(), e.is_int),
                "/" => { let d = vb.as_f64(); if d == 0.0 { num_result(0.0, e.is_int) } else { num_result(va.as_f64() / d, e.is_int) } }
                "MOD" => { let d = vb.as_f64(); if d == 0.0 { num_result(0.0, e.is_int) } else { num_result(va.as_f64() % d, e.is_int) } }
                "**" => Value::Real(va.as_f64().powf(vb.as_f64())),
                _ => Value::Int(0),
            }
        }
        EK::Fn { name, args, conv } => {
            let vals: Vec<Value> = args.iter().map(|a| match &a.v { ArgV::In(e) => ev(e, x), ArgV::Out(l) => rd_lv(x, l) }).collect();
            let g = |n: &str, i: usize| -> Value {
                args.iter().position(|a| a.name.as_deref().map(|s| s.eq_ignore_ascii_case(n)).unwrap_or(false)).map(|p| vals[p].clone())
                    .or_else(|| vals.get(i).cloned()).unwrap_or(Value::Int(0))
            };
            let f0 = vals.first().map(|v| v.as_f64()).unwrap_or(0.0);
            if let Some(c) = conv {
                let v = vals.first().cloned().unwrap_or(Value::Int(0));
                if types::is_int(c) { if let Value::Real(f) = v { if f.fract() != 0.0 { return types::coerce(c, &Value::Int(f.round() as i64)); } } }
                if c == "String" { return Value::Str(v.to_string()); }
                return types::coerce(c, &v);
            }
            let real = |f: f64| Value::Real(f);
            match name.as_str() {
                "ABS" => match vals.first() { Some(Value::Real(f)) => real(f.abs()), Some(o) => Value::Int(o.as_i64().abs()), None => Value::Int(0) },
                "SQRT" => real(f0.sqrt()), "SQR" => real(f0 * f0), "EXP" => real(f0.exp()), "LN" => real(f0.ln()), "LOG" => real(f0.log10()),
                "SIN" => real(f0.sin()), "COS" => real(f0.cos()), "TAN" => real(f0.tan()), "ASIN" => real(f0.asin()), "ACOS" => real(f0.acos()), "ATAN" => real(f0.atan()),
                "TRUNC" => Value::Int(f0.trunc() as i64), "ROUND" => Value::Int(f0.round() as i64), "CEIL" => Value::Int(f0.ceil() as i64), "FLOOR" => Value::Int(f0.floor() as i64),
                "MIN" | "MAX" => {
                    let mut best = vals.first().cloned().unwrap_or(Value::Int(0));
                    for v in &vals[1.min(vals.len())..] { if (name == "MIN" && v.as_f64() < best.as_f64()) || (name == "MAX" && v.as_f64() > best.as_f64()) { best = v.clone(); } }
                    best
                }
                "LIMIT" => { let (mn, v, mx) = (g("MN", 0), g("IN", 1), g("MX", 2)); if v.as_f64() < mn.as_f64() { mn } else if v.as_f64() > mx.as_f64() { mx } else { v } }
                "SEL" => if g("G", 0).truthy() { g("IN1", 2) } else { g("IN0", 1) },
                "NORM_X" => { let (mn, v, mx) = (g("MIN", 0).as_f64(), g("VALUE", 1).as_f64(), g("MAX", 2).as_f64()); real(if mx == mn { 0.0 } else { (v - mn) / (mx - mn) }) }
                "SCALE_X" => { let (mn, v, mx) = (g("MIN", 0).as_f64(), g("VALUE", 1).as_f64(), g("MAX", 2).as_f64()); real(v * (mx - mn) + mn) }
                "SHL" => { let (v, n) = (g("IN", 0).as_i64() as u32, g("N", 1).as_i64() as u32); Value::Int(if n >= 32 { 0 } else { (v << n) as i64 }) }
                "SHR" => { let (v, n) = (g("IN", 0).as_i64() as u32, g("N", 1).as_i64() as u32); Value::Int(if n >= 32 { 0 } else { (v >> n) as i64 }) }
                "ROL" => { let (v, n) = (g("IN", 0).as_i64() as u32, (g("N", 1).as_i64() as u32) % 32); Value::Int(v.rotate_left(n) as i64) }
                "ROR" => { let (v, n) = (g("IN", 0).as_i64() as u32, (g("N", 1).as_i64() as u32) % 32); Value::Int(v.rotate_right(n) as i64) }
                _ => Value::Int(0),
            }
        }
    }
}

/* ---------------- Syntax highlighting ---------------- */

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Hl { Plain, Kw, Fn, Gv, Lv, Num, Str, Cm }

/// Split one source line into highlighted spans. `in_cm` carries an open (* *) comment across lines.
pub fn highlight_line(ln: &str, in_cm: &mut bool) -> Vec<(String, Hl)> {
    let c: Vec<char> = ln.chars().collect();
    let mut out: Vec<(String, Hl)> = vec![];
    let mut i = 0;
    let push = |out: &mut Vec<(String, Hl)>, s: String, h: Hl| {
        if let Some(last) = out.last_mut() { if last.1 == h { last.0.push_str(&s); return; } }
        out.push((s, h));
    };
    while i < c.len() {
        if *in_cm {
            let mut j = i;
            while j < c.len() && !(c[j] == '*' && c.get(j + 1) == Some(&')')) { j += 1; }
            let k = if j < c.len() { *in_cm = false; j + 2 } else { c.len() };
            push(&mut out, c[i..k].iter().collect(), Hl::Cm);
            i = k; continue;
        }
        if c[i] == '/' && c.get(i + 1) == Some(&'/') { push(&mut out, c[i..].iter().collect(), Hl::Cm); break; }
        if c[i] == '(' && c.get(i + 1) == Some(&'*') { *in_cm = true; continue; }
        if c[i] == '"' || c[i] == '\'' {
            let q = c[i];
            let mut j = i + 1;
            while j < c.len() && c[j] != q { j += 1; }
            let k = (j + 1).min(c.len());
            push(&mut out, c[i..k].iter().collect(), if q == '"' { Hl::Gv } else { Hl::Str });
            i = k; continue;
        }
        if c[i] == '#' {
            let mut j = i + 1;
            while j < c.len() && is_ident(c[j]) { j += 1; }
            push(&mut out, c[i..j].iter().collect(), Hl::Lv); i = j; continue;
        }
        if c[i].is_ascii_digit() || ((c[i] == 'T' || c[i] == 't') && c.get(i + 1) == Some(&'#')) {
            let mut j = i + 1;
            while j < c.len() && (is_ident(c[j]) || c[j] == '.' || c[j] == '#') { j += 1; }
            push(&mut out, c[i..j].iter().collect(), Hl::Num); i = j; continue;
        }
        if is_ident_start(c[i]) {
            let mut j = i;
            while j < c.len() && is_ident(c[j]) { j += 1; }
            let w: String = c[i..j].iter().collect();
            let u = w.to_ascii_uppercase();
            let h = if u == "TIME" && c.get(j) == Some(&'#') {
                let mut k = j + 1;
                while k < c.len() && (is_ident(c[k]) || c[k] == '.') { k += 1; }
                push(&mut out, c[i..k].iter().collect(), Hl::Num); i = k; continue;
            } else if KW.contains(&u.as_str()) { Hl::Kw } else if FUNCS.contains(&u.as_str()) || u.contains("_TO_") || method_kind(&u).is_some() || u == "R_TRIG" || u == "F_TRIG" { Hl::Fn } else { Hl::Plain };
            push(&mut out, w, h); i = j; continue;
        }
        push(&mut out, c[i].to_string(), Hl::Plain);
        i += 1;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parses() {
        let p = parse("#T1(IN := #Enable AND NOT #T1.Q, PT := T#500MS);\nIF #T1.Q THEN\n  #Out := NOT #Out;\n  #Cnt := #Cnt + 1;\nEND_IF;\nFOR #i := 1 TO 3 DO\n  ;\nEND_FOR;\nCASE #x OF 1, 2: #y := 1; 3..5: #y := 2; ELSE #y := 0; END_CASE;").unwrap();
        assert_eq!(p.body.len(), 4);
    }
    #[test]
    fn errors() {
        let e = parse("IF x THEN\n y := 1;\n").unwrap_err();
        assert!(e.msg.contains("END_IF"));
        assert!(lex("a := 'x").is_err());
    }
    #[test]
    fn lex_nums() {
        let t = lex("16#FF INT#5 1.5e3 T#2s x").unwrap();
        assert_eq!(t[0].t, T::Num(Value::Int(255), "Byte".into()));
        assert_eq!(t[1].t, T::Num(Value::Int(5), "Int".into()));
        assert_eq!(t[2].t, T::Num(Value::Real(1500.0), "Real".into()));
        assert_eq!(t[3].t, T::Num(Value::Int(2000), "Time".into()));
        assert_eq!(t[4].t, T::Id("x".into()));
    }
    #[test]
    fn hl() {
        let mut c = false;
        let s = highlight_line("IF #a THEN \"b\" := 1; // c", &mut c);
        assert_eq!(s[0], ("IF".into(), Hl::Kw));
        assert!(s.iter().any(|x| x.1 == Hl::Cm));
    }
}
