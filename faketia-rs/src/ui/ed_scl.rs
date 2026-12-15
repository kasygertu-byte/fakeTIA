//! SCL block editor.

use std::collections::BTreeMap;

use egui::{text::LayoutJob, Align2, Color32, FontId, Pos2, Rect, RichText, Stroke, TextFormat, Ui, Vec2};

use crate::app::{Action, Core, Ed};
use crate::plc::GoKind;
use crate::scl::{self, ArgV, Hl, LVal, Stmt, EK, S};
use crate::types;
use crate::ui::dialogs::{self, CallThen};
use crate::ui::theme;

pub fn template(k: &str) -> Option<&'static str> {
    Some(match k {
        "TON" => "%I.TON(IN := _bool_in_, PT := T#5S, Q => _bool_out_, ET => _time_out_);",
        "TOF" => "%I.TOF(IN := _bool_in_, PT := T#5S, Q => _bool_out_, ET => _time_out_);",
        "TP" => "%I.TP(IN := _bool_in_, PT := T#5S, Q => _bool_out_, ET => _time_out_);",
        "TONR" => "%I.TONR(IN := _bool_in_, R := _bool_in_, PT := T#5S, Q => _bool_out_, ET => _time_out_);",
        "CTU" => "%I.CTU(CU := _bool_in_, R := _bool_in_, PV := 10, Q => _bool_out_, CV => _int_out_);",
        "CTD" => "%I.CTD(CD := _bool_in_, LD := _bool_in_, PV := 10, Q => _bool_out_, CV => _int_out_);",
        "CTUD" => "%I.CTUD(CU := _bool_in_, CD := _bool_in_, R := _bool_in_, LD := _bool_in_, PV := 10, QU => _bool_out_, QD => _bool_out_, CV => _int_out_);",
        "R_TRIG" | "F_TRIG" => "%I(CLK := _bool_in_);",
        "NO" => "IF _bool_in_ THEN\n    ;\nEND_IF;",
        "NC" => "IF NOT _bool_in_ THEN\n    ;\nEND_IF;",
        "COIL" => "_bool_out_ := _bool_in_;",
        "SCOIL" => "IF _bool_in_ THEN\n    _bool_out_ := TRUE;\nEND_IF;",
        "RCOIL" => "IF _bool_in_ THEN\n    _bool_out_ := FALSE;\nEND_IF;",
        "CMP_EQ" => "_in1_ = _in2_", "CMP_NE" => "_in1_ <> _in2_", "CMP_GT" => "_in1_ > _in2_", "CMP_LT" => "_in1_ < _in2_", "CMP_GE" => "_in1_ >= _in2_", "CMP_LE" => "_in1_ <= _in2_",
        "MOVE" => "_out_ := _in_;", "ADD" => "_out_ := _in1_ + _in2_;", "SUB" => "_out_ := _in1_ - _in2_;", "MUL" => "_out_ := _in1_ * _in2_;", "DIV" => "_out_ := _in1_ / _in2_;", "MOD" => "_out_ := _in1_ MOD _in2_;",
        "ABS" => "ABS(_in_)", "SQRT" => "SQRT(_in_)", "MIN" => "MIN(IN1 := _in1_, IN2 := _in2_)", "MAX" => "MAX(IN1 := _in1_, IN2 := _in2_)", "LIMIT" => "LIMIT(MN := _min_, IN := _in_, MX := _max_)",
        "NORM_X" => "NORM_X(MIN := 0, VALUE := _in_, MAX := 27648)", "SCALE_X" => "SCALE_X(MIN := 0.0, VALUE := _in_, MAX := 100.0)", "ROUND" => "ROUND(_in_)", "TRUNC" => "TRUNC(_in_)", "CONV" => "INT_TO_REAL(_in_)",
        "SHL" => "SHL(IN := _in_, N := 1)", "SHR" => "SHR(IN := _in_, N := 1)", "INC" => "_inout_ := _inout_ + 1;", "DEC" => "_inout_ := _inout_ - 1;",
        "AND" => "_in1_ AND _in2_", "OR" => "_in1_ OR _in2_", "XOR" => "_in1_ XOR _in2_",
        _ => return None,
    })
}

fn text_id(ed: &Ed) -> egui::Id { egui::Id::unique(("scltext", ed.id)) }

/// Insert text at the remembered cursor position.
pub fn insert_text(ed: &mut Ed, core: &mut Core, txt: &str) {
    let Some(b) = core.proj.as_mut().and_then(|p| p.dev_mut(&ed.dev)).and_then(|d| d.plc_mut()).and_then(|p| p.block_mut(&ed.obj)) else { return };
    let chars: Vec<char> = b.scl.chars().collect();
    let at = ed.tab.min(chars.len());
    let mut s: String = chars[..at].iter().collect();
    s.push_str(txt);
    s.extend(chars[at..].iter());
    b.scl = s;
    ed.tab = at + txt.chars().count();
    core.mark("Insert instruction");
}

pub fn insert_instr(ed: &mut Ed, core: &mut Core, k: &str) {
    let Some(t) = template(k) else { core.status(format!("{k} is not available in SCL."), crate::plc::MsgType::Info); return };
    if t.contains("%I") {
        let Some(plc) = core.proj.as_ref().and_then(|p| p.dev(&ed.dev)).and_then(|d| d.plc()).cloned() else { return };
        core.dialogs.push(dialogs::call_opts(&plc, &ed.dev, &ed.obj, k, None, CallThen::SclText { ed: ed.id, tpl: t.to_string() }));
    } else { insert_text(ed, core, t); }
}

/// Monitored operands per line: line -> [(text, nid)]
fn lvals(body: &[Stmt], out: &mut BTreeMap<usize, Vec<(String, usize)>>) {
    fn lv(l: &LVal, out: &mut BTreeMap<usize, Vec<(String, usize)>>) { let v = out.entry(l.line).or_default(); if !v.iter().any(|x| x.0 == l.text) { v.push((l.text.clone(), l.nid)); } }
    fn ex(e: &scl::Expr, out: &mut BTreeMap<usize, Vec<(String, usize)>>) {
        match &e.k {
            EK::Lv(l) => lv(l, out),
            EK::Neg(a) | EK::Not(a) => ex(a, out),
            EK::Bin(_, a, b) => { ex(a, out); ex(b, out); }
            EK::Fn { args, .. } => for a in args { match &a.v { ArgV::In(x) => ex(x, out), ArgV::Out(l) => lv(l, out) } },
            EK::Lit(_) => {}
        }
    }
    for s in body {
        match &s.s {
            S::Assign { lhs, rhs } => { lv(lhs, out); ex(rhs, out); }
            S::If { conds, els } => { for (c, b) in conds { ex(c, out); lvals(b, out); } if let Some(e) = els { lvals(e, out); } }
            S::Case { e, arms, els } => { ex(e, out); for (_, b) in arms { lvals(b, out); } if let Some(x) = els { lvals(x, out); } }
            S::For { v, from, to, by, body } => { lv(v, out); ex(from, out); ex(to, out); if let Some(b) = by { ex(b, out); } lvals(body, out); }
            S::While { c, body } | S::Repeat { body, c } => { ex(c, out); lvals(body, out); }
            S::Block(b) => lvals(b, out),
            S::Call { args, .. } => for a in args { match &a.v { ArgV::In(x) => ex(x, out), ArgV::Out(l) => lv(l, out) } },
            _ => {}
        }
    }
}

pub fn show(ed: &mut Ed, core: &mut Core, ui: &mut Ui) {
    // toolbar
    egui::Frame::new().fill(Color32::from_rgb(0xf4, 0xf6, 0xf8)).inner_margin(egui::Margin::symmetric(6, 2)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            if theme::icon_btn(ui, "compile", "Compile (Ctrl+B)", false).clicked() { core.act(Action::Compile(Some(ed.dev.clone()))); }
            if theme::icon_btn(ui, "glasses", "Monitoring on/off", ed.mon).clicked() {
                if !ed.mon && !core.is_online(&ed.dev) { core.act(Action::GoOnline(Some(ed.dev.clone()))); }
                ed.mon = !ed.mon;
            }
            theme::sep(ui);
            theme::hint(ui, "Double-click instructions in the task card to insert templates. Replace the _placeholders_ with operands.");
        });
    });
    let online = core.is_online(&ed.dev);
    let _ = online; // monitoring shows data only while online (the flag survives going online)
    let blk_src = core.proj.as_ref().and_then(|p| p.dev(&ed.dev)).and_then(|d| d.plc()).and_then(|p| p.block(&ed.obj)).cloned();
    let Some(blk_src) = blk_src else { return };
    let same = core.block_state(&ed.dev, &blk_src) == Some(true);
    // monitoring values per line
    let mut mon_lines: BTreeMap<usize, String> = BTreeMap::new();
    if ed.mon {
        if !same {
            egui::Frame::new().fill(Color32::from_rgb(0xff, 0xf3, 0xd6)).inner_margin(6).show(ui, |ui| { ui.set_width(ui.available_width()); ui.label(RichText::new("The online and offline versions of the block are different. Compile and download the block to monitor it.").color(Color32::from_rgb(0x8a, 0x5a, 0x00))); });
        } else if let Some(sim) = core.sims.get(&ed.dev) {
            if let Some(ast) = sim.prog.as_ref().and_then(|p| p.block(&ed.obj)).and_then(|b| b.ast.clone()) {
                let mut lv = BTreeMap::new();
                lvals(&ast.body, &mut lv);
                for (line, items) in lv {
                    let parts: Vec<String> = items.iter().filter_map(|(t, nid)| sim.mem.mon.get(&format!("s{}.{}", ed.obj, nid)).map(|v| format!("{t}={}", types::mon_text(v, if matches!(v, crate::types::Value::Int(_)) && t.contains("ET") { "Time" } else { "" })))).collect();
                    if !parts.is_empty() { mon_lines.insert(line, parts.join("   ")); }
                }
            }
        }
    }
    // error line from the last compile
    let err_line = core.compiles.get(&ed.dev).and_then(|c| c.msgs.iter().find(|m| m.ty == crate::plc::MsgType::Err && m.go.as_ref().map(|g| g.kind == GoKind::Block && g.id == ed.obj).unwrap_or(false)).and_then(|m| m.go.as_ref().and_then(|g| g.line)));
    egui::ScrollArea::both().id_salt(("sclscroll", ed.id)).auto_shrink([false, false]).show(ui, |ui| {
        super::ed_lad::iface_editor_pub(ed, core, ui);
        let Some(b) = core.proj.as_mut().and_then(|p| p.dev_mut(&ed.dev)).and_then(|d| d.plc_mut()).and_then(|p| p.block_mut(&ed.obj)) else { return };
        let font = FontId::monospace(13.0);
        let row_h = ui.fonts_mut(|f| f.row_height(&font));
        let n_lines = b.scl.lines().count().max(1) + if b.scl.ends_with('\n') { 1 } else { 0 };
        let gutter = 44.0;
        let mon_w = if ed.mon { 360.0 } else { 0.0 };
        let mut layouter = |ui: &Ui, text: &dyn egui::TextBuffer, _wrap: f32| {
            let mut job = LayoutJob::default();
            let mut in_cm = false;
            let s = text.as_str();
            for (i, line) in s.split('\n').enumerate() {
                for (t, h) in scl::highlight_line(line, &mut in_cm) {
                    let c = match h { Hl::Kw => Color32::from_rgb(0x1a, 0x3d, 0xc0), Hl::Fn => Color32::from_rgb(0x8a, 0x2b, 0xb0), Hl::Gv => Color32::from_rgb(0x00, 0x70, 0x60), Hl::Lv => Color32::from_rgb(0x00, 0x70, 0x60), Hl::Num => Color32::from_rgb(0xa0, 0x40, 0x10), Hl::Str => Color32::from_rgb(0xa0, 0x40, 0x10), Hl::Cm => Color32::from_rgb(0x3a, 0x8a, 0x3a), Hl::Plain => Color32::from_rgb(0x1d, 0x2a, 0x33) };
                    job.append(&t, 0.0, TextFormat { font_id: FontId::monospace(13.0), color: c, ..Default::default() });
                }
                if i + 1 < s.split('\n').count() { job.append("\n", 0.0, TextFormat { font_id: FontId::monospace(13.0), ..Default::default() }); }
            }
            job.wrap.max_width = f32::INFINITY;
            ui.fonts_mut(|f| f.layout_job(job))
        };
        let top = ui.cursor().top();
        let left = ui.cursor().left();
        let width = (ui.available_width() - gutter - mon_w).max(400.0);
        let height = (n_lines as f32 + 6.0) * row_h;
        // gutter
        let gr = Rect::from_min_size(Pos2::new(left, top), Vec2::new(gutter, height.max(ui.available_height())));
        ui.painter().rect_filled(gr, 0, Color32::from_rgb(0xee, 0xf1, 0xf4));
        if let Some(l) = err_line { ui.painter().rect_filled(Rect::from_min_size(Pos2::new(left, top + 2.0 + (l as f32 - 1.0) * row_h), Vec2::new(gutter + width, row_h)), 0, Color32::from_rgb(0xff, 0xe0, 0xe0)); }
        for i in 0..n_lines.max(20) {
            ui.painter().text(Pos2::new(left + gutter - 8.0, top + 2.0 + (i as f32 + 0.5) * row_h), Align2::RIGHT_CENTER, format!("{}", i + 1), font.clone(), Color32::from_rgb(0x8a, 0x96, 0xa2));
        }
        let er = Rect::from_min_size(Pos2::new(left + gutter + 4.0, top), Vec2::new(width, height.max(20.0 * row_h)));
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(er));
        let out = egui::TextEdit::multiline(&mut b.scl).id(text_id(ed)).code_editor().frame(egui::Frame::NONE).margin(egui::Margin::symmetric(0, 2)).desired_width(width).desired_rows(n_lines.max(20)).layouter(&mut layouter).show(&mut child);
        if out.response.changed() { core.mark("SCL"); }
        if let Some(c) = out.cursor_range { ed.tab = c.primary.index.into(); }
        ui.allocate_rect(Rect::from_min_size(Pos2::new(left, top), Vec2::new(gutter + width + mon_w, out.response.rect.height().max(height))), egui::Sense::hover());
        // jump to line (from compile messages)
        if let Some(l) = ed.scl_line.take() {
            let y = top + (l as f32 - 1.0) * row_h;
            ui.scroll_to_rect(Rect::from_min_size(Pos2::new(left, y), Vec2::new(10.0, row_h)), Some(egui::Align::Center));
            ui.painter().rect_stroke(Rect::from_min_size(Pos2::new(left, y + 2.0), Vec2::new(gutter + width, row_h)), 0, Stroke::new(1.5, Color32::from_rgb(0xf5, 0xa6, 0x23)), egui::StrokeKind::Inside);
        }
        // monitoring column
        if ed.mon {
            let mx = left + gutter + width + 8.0;
            ui.painter().rect_filled(Rect::from_min_size(Pos2::new(mx - 4.0, top), Vec2::new(mon_w, out.response.rect.height())), 0, Color32::from_rgb(0xf3, 0xfa, 0xf3));
            for (line, txt) in &mon_lines {
                ui.painter().text(Pos2::new(mx, top + 2.0 + (*line as f32 - 0.5) * row_h), Align2::LEFT_CENTER, txt, FontId::monospace(11.5), Color32::from_rgb(0x10, 0x70, 0x10));
            }
        }
    });
}
