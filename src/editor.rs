//! The code editor: line numbers, syntax highlighting, autocomplete popup,
//! auto-indent and Tab handling. Wraps egui's `TextEdit`.

use crate::{complete, highlight};
use eframe::egui::{
    self,
    text::{CCursor, CCursorRange, LayoutJob},
    Color32, Key, Modifiers, RichText, TextFormat,
};

const EDITOR_BG: Color32 = Color32::from_rgb(30, 30, 30);

#[derive(Default)]
pub struct EditorState {
    selected: usize,
    last_prefix: String,
    /// (text length, caret) at the moment the user pressed Esc. The popup stays hidden until either changes.
    dismissed_at: Option<(usize, usize)>,
    /// Ctrl+Space: show suggestions even with an empty prefix.
    force: bool,
}

struct Live {
    caret: Option<usize>,
    query: Option<complete::Query>,
    items: Vec<complete::Item>,
}

fn char_to_byte(s: &str, char_idx: usize) -> usize {
    s.char_indices().nth(char_idx).map(|(b, _)| b).unwrap_or(s.len())
}

fn caret_byte(ctx: &egui::Context, id: egui::Id, code: &str) -> Option<usize> {
    let state = egui::TextEdit::load_state(ctx, id)?;
    let range = state.cursor.char_range()?;
    if range.primary.index != range.secondary.index {
        return None; // there is a selection: don't interfere
    }
    Some(char_to_byte(code, range.primary.index))
}

fn set_caret(ctx: &egui::Context, id: egui::Id, code: &str, byte: usize) {
    let byte = byte.min(code.len());
    let char_idx = code[..byte].chars().count();
    if let Some(mut state) = egui::TextEdit::load_state(ctx, id) {
        state
            .cursor
            .set_char_range(Some(CCursorRange::one(CCursor::new(char_idx))));
        state.store(ctx, id);
    }
}

fn line_col(code: &str, byte: usize) -> (usize, usize) {
    let before = &code[..byte.min(code.len())];
    let line = before.matches('\n').count();
    let col = before.rsplit('\n').next().map(|l| l.chars().count()).unwrap_or(0);
    (line, col)
}

fn live(
    st: &mut EditorState,
    ctx: &egui::Context,
    id: egui::Id,
    code: &str,
    focused: bool,
) -> Live {
    let mut out = Live { caret: None, query: None, items: Vec::new() };
    if !focused {
        return out;
    }
    out.caret = caret_byte(ctx, id, code);
    if let Some(c) = out.caret {
        if st.dismissed_at != Some((code.len(), c)) {
            st.dismissed_at = None;
        }
        if st.dismissed_at.is_none() {
            out.query = complete::query_at(code, c, st.force);
            if let Some(q) = &out.query {
                out.items = complete::suggest(code, q);
                if q.prefix != st.last_prefix {
                    st.selected = 0;
                    st.last_prefix = q.prefix.clone();
                }
            }
        }
    }
    if out.items.is_empty() {
        st.force = false;
    }
    st.selected = st.selected.min(out.items.len().saturating_sub(1));
    out
}

fn kind_tag(kind: complete::Kind) -> &'static str {
    use complete::Kind::*;
    match kind {
        Local => "var ",
        Method => "fn. ",
        Function => "fn  ",
        Snippet => "snip",
        Keyword => "kw  ",
        Type => "type",
        Macro => "mac ",
    }
}

/// Shows the editor. Returns true if the text was changed.
pub fn show(
    ui: &mut egui::Ui,
    st: &mut EditorState,
    code: &mut String,
    error_lines: &[usize],
) -> bool {
    let ctx = ui.ctx().clone();
    let id = egui::Id::new("rustcourse_code_editor");
    let mut changed = false;

    let font_id = egui::TextStyle::Monospace.resolve(ui.style());
    let row_h = ui.text_style_height(&egui::TextStyle::Monospace);
    let char_w = ui
        .painter()
        .layout_no_wrap("M".to_owned(), font_id.clone(), Color32::WHITE)
        .size()
        .x;

    // ---------- keyboard handling (must happen BEFORE the TextEdit sees the keys) ----------
    let focused = ctx.memory(|m| m.has_focus(id));
    let pre = live(st, &ctx, id, code, focused);

    if focused {
        if ui.input_mut(|i| {
            i.consume_key(Modifiers::CTRL, Key::Space) || i.consume_key(Modifiers::COMMAND, Key::Space)
        }) {
            st.force = true;
            st.dismissed_at = None;
        }

        if !pre.items.is_empty() {
            let n = pre.items.len();
            if ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::ArrowDown)) {
                st.selected = (st.selected + 1) % n;
            }
            if ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::ArrowUp)) {
                st.selected = (st.selected + n - 1) % n;
            }
            if ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
                if let Some(c) = pre.caret {
                    st.dismissed_at = Some((code.len(), c));
                }
            }
        }

        if let Some(c) = pre.caret {
            // Tab: accept the highlighted suggestion, otherwise indent by 4 spaces.
            if ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Tab)) {
                let popup_open = !pre.items.is_empty() && st.dismissed_at.is_none();
                if let (true, Some(q)) = (popup_open, pre.query.as_ref()) {
                    let item = pre.items[st.selected.min(pre.items.len() - 1)].clone();
                    let new_caret = complete::apply(code, q, &item);
                    set_caret(&ctx, id, code, new_caret);
                } else {
                    code.insert_str(c, "    ");
                    set_caret(&ctx, id, code, c + 4);
                }
                changed = true;
            } else if ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter)) {
                // Enter: keep the current indentation, add a level after `{`,
                // and put the closing brace on its own line if one follows.
                let line_start = code[..c].rfind('\n').map(|i| i + 1).unwrap_or(0);
                let line = &code[line_start..c];
                let base: String = line.chars().take_while(|ch| *ch == ' ').collect();
                let opens = line.trim_end().ends_with('{');
                let closes_next = code[c..].trim_start_matches(' ').starts_with('}');
                if opens && closes_next {
                    let ins = format!("\n{base}    \n{base}");
                    let new_caret = c + 1 + base.len() + 4;
                    code.insert_str(c, &ins);
                    set_caret(&ctx, id, code, new_caret);
                } else {
                    let indent = if opens { format!("{base}    ") } else { base };
                    let ins = format!("\n{indent}");
                    code.insert_str(c, &ins);
                    set_caret(&ctx, id, code, c + ins.len());
                }
                changed = true;
            }
        }
    }

    // ---------- gutter + editor ----------
    let line_count = code.split('\n').count();
    let mut gutter = LayoutJob::default();
    for n in 1..=line_count {
        let color = if error_lines.contains(&n) {
            Color32::from_rgb(240, 90, 90)
        } else {
            Color32::from_gray(110)
        };
        let fmt = TextFormat { font_id: font_id.clone(), color, ..Default::default() };
        gutter.append(&format!("{n:>3}"), 0.0, fmt.clone());
        if n < line_count {
            gutter.append("\n", 0.0, fmt);
        }
    }

    let mut layouter = |ui: &egui::Ui, text: &dyn egui::TextBuffer, _wrap_width: f32| {
        ui.painter().layout_job(highlight::layout_job(text.as_str(), &font_id))
    };

    let avail_w = ui.available_width();
    let mut editor_rect = egui::Rect::NOTHING;

    egui::Frame::new().fill(EDITOR_BG).show(ui, |ui| {
        egui::ScrollArea::both()
            .id_salt("editor_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.horizontal_top(|ui| {
                    ui.add(egui::Label::new(gutter).selectable(false));
                    let out = egui::TextEdit::multiline(code)
                        .id(id)
                        .font(egui::TextStyle::Monospace)
                        .desired_width((avail_w - 60.0).max(200.0))
                        .desired_rows(30)
                        .margin(egui::Margin::ZERO)
                        .frame(egui::Frame::NONE)
                        .lock_focus(true)
                        .layouter(&mut layouter)
                        .show(ui);
                    if out.response.changed() {
                        changed = true;
                    }
                    editor_rect = out.response.rect;
                });
            });
    });

    // ---------- popup (computed AFTER the edit so it reacts to the key just typed) ----------
    let focused_now = ctx.memory(|m| m.has_focus(id));
    let post = live(st, &ctx, id, code, focused_now);
    if let (Some(caret), false) = (post.caret, post.items.is_empty()) {
        let (line, col) = line_col(code, caret);
        let pos = editor_rect.min
            + egui::vec2(col as f32 * char_w, (line as f32 + 1.0) * row_h + 2.0);
        egui::Area::new(egui::Id::new("completion_popup"))
            .order(egui::Order::Foreground)
            .fixed_pos(pos)
            .show(&ctx, |ui| {
                egui::Frame::popup(ui.style()).show(ui, |ui| {
                    ui.set_min_width(280.0);
                    for (i, it) in post.items.iter().enumerate() {
                        ui.horizontal(|ui| {
                            let mut text =
                                RichText::new(format!("{} {}", kind_tag(it.kind), it.label)).monospace();
                            if i == st.selected {
                                text = text
                                    .color(Color32::WHITE)
                                    .background_color(Color32::from_rgb(4, 57, 94));
                            }
                            ui.label(text);
                            ui.weak(it.detail.as_str());
                        });
                    }
                    ui.weak("Tab accept | Up/Down choose | Esc close");
                });
            });
    }

    changed
}
