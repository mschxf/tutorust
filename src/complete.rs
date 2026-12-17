//! Autocomplete engine. Pure logic (no egui types) so it is easy to unit-test.
//!
//! Sources of suggestions:
//!  * a built-in table of keywords, snippets, std types, macros, methods and egui/reqwest helpers
//!  * identifiers found in the text you are editing ("locals")
//!
//! `$0` inside an insert string marks where the caret should end up.

use crate::highlight::KEYWORDS;
use std::collections::HashSet;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Local,
    Method,
    Function,
    Snippet,
    Keyword,
    Type,
    Macro,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    pub label: String,
    pub insert: String,
    pub kind: Kind,
    pub detail: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Query {
    /// Byte range that gets replaced when a suggestion is accepted.
    pub start: usize,
    pub end: usize,
    pub prefix: String,
    /// The word follows a `.` (method / field position).
    pub after_dot: bool,
    /// The word follows `Owner::` (path position).
    pub path: Option<String>,
}

use Kind::*;

/// (label, insert text, kind, detail). Labels containing `::` are only offered after `Owner::`.
const TABLE: &[(&str, &str, Kind, &str)] = &[
    // ---- snippets ----
    ("fn", "fn $0() {\n    \n}", Snippet, "function"),
    ("pub fn", "pub fn $0() {\n    \n}", Snippet, "public function"),
    ("struct", "struct $0 {\n    \n}", Snippet, "struct"),
    ("enum", "enum $0 {\n    \n}", Snippet, "enum"),
    ("impl", "impl $0 {\n    \n}", Snippet, "impl block"),
    ("trait", "trait $0 {\n    \n}", Snippet, "trait"),
    ("match", "match $0 {\n    _ => {}\n}", Snippet, "match expression"),
    ("if", "if $0 {\n    \n}", Snippet, "if"),
    ("iflet", "if let Some($0) = x {\n    \n}", Snippet, "if let Some"),
    ("for", "for item in $0 {\n    \n}", Snippet, "for loop"),
    ("while", "while $0 {\n    \n}", Snippet, "while loop"),
    ("loop", "loop {\n    $0\n}", Snippet, "infinite loop"),
    ("test", "#[test]\nfn $0() {\n    \n}", Snippet, "unit test"),
    ("derive", "#[derive($0)]", Snippet, "derive attribute"),
    ("closure", "|$0| ", Snippet, "closure"),
    // ---- keywords ----
    ("let", "let $0", Keyword, "binding"),
    ("let mut", "let mut $0", Keyword, "mutable binding"),
    ("mut", "mut ", Keyword, ""),
    ("use", "use $0;", Keyword, "import"),
    ("return", "return $0;", Keyword, ""),
    ("break", "break;", Keyword, ""),
    ("continue", "continue;", Keyword, ""),
    ("const", "const $0", Keyword, ""),
    ("static", "static $0", Keyword, ""),
    ("pub", "pub ", Keyword, ""),
    ("mod", "mod $0", Keyword, ""),
    ("move", "move ", Keyword, ""),
    ("where", "where", Keyword, ""),
    ("self", "self", Keyword, ""),
    ("Self", "Self", Keyword, ""),
    ("crate", "crate", Keyword, ""),
    ("super", "super", Keyword, ""),
    ("dyn", "dyn ", Keyword, ""),
    ("as", "as ", Keyword, "cast"),
    ("in", "in ", Keyword, ""),
    ("true", "true", Keyword, ""),
    ("false", "false", Keyword, ""),
    // ---- types and variants ----
    ("String", "String", Type, "std"),
    ("Vec", "Vec<$0>", Type, "std"),
    ("Option", "Option<$0>", Type, "std"),
    ("Result", "Result<$0>", Type, "std"),
    ("Box", "Box<$0>", Type, "std"),
    ("HashMap", "HashMap<$0>", Type, "std::collections"),
    ("HashSet", "HashSet<$0>", Type, "std::collections"),
    ("Receiver", "Receiver<$0>", Type, "std::sync::mpsc"),
    ("Sender", "Sender<$0>", Type, "std::sync::mpsc"),
    ("Duration", "Duration", Type, "std::time"),
    ("Instant", "Instant", Type, "std::time"),
    ("Default", "Default", Type, "trait"),
    ("Debug", "Debug", Type, "trait"),
    ("Clone", "Clone", Type, "trait"),
    ("Copy", "Copy", Type, "trait"),
    ("PartialEq", "PartialEq", Type, "trait"),
    ("PartialOrd", "PartialOrd", Type, "trait"),
    ("Display", "Display", Type, "std::fmt"),
    ("Serialize", "Serialize", Type, "serde"),
    ("Deserialize", "Deserialize", Type, "serde"),
    ("i32", "i32", Type, ""),
    ("u8", "u8", Type, ""),
    ("u32", "u32", Type, ""),
    ("u64", "u64", Type, ""),
    ("usize", "usize", Type, ""),
    ("f64", "f64", Type, ""),
    ("bool", "bool", Type, ""),
    ("char", "char", Type, ""),
    ("Some", "Some($0)", Function, "Option"),
    ("None", "None", Function, "Option"),
    ("Ok", "Ok($0)", Function, "Result"),
    ("Err", "Err($0)", Function, "Result"),
    // ---- macros ----
    ("println!", "println!(\"$0\");", Macro, "print line"),
    ("print!", "print!(\"$0\");", Macro, ""),
    ("eprintln!", "eprintln!(\"$0\");", Macro, ""),
    ("format!", "format!(\"$0\")", Macro, "build a String"),
    ("vec!", "vec![$0]", Macro, "build a Vec"),
    ("assert!", "assert!($0);", Macro, ""),
    ("assert_eq!", "assert_eq!($0, );", Macro, ""),
    ("todo!", "todo!()", Macro, "placeholder"),
    ("unimplemented!", "unimplemented!()", Macro, ""),
    ("panic!", "panic!(\"$0\");", Macro, ""),
    ("dbg!", "dbg!($0)", Macro, "debug print"),
    ("matches!", "matches!($0, )", Macro, ""),
    ("write!", "write!(f, \"$0\")", Macro, "for Display impls"),
    // ---- path items (offered after `Owner::`) ----
    ("String::new", "String::new()", Function, "empty string"),
    ("String::from", "String::from(\"$0\")", Function, "from &str"),
    ("Vec::new", "Vec::new()", Function, "empty vec"),
    ("Vec::with_capacity", "Vec::with_capacity($0)", Function, ""),
    ("HashMap::new", "HashMap::new()", Function, "empty map"),
    ("HashSet::new", "HashSet::new()", Function, ""),
    ("Box::new", "Box::new($0)", Function, ""),
    ("mpsc::channel", "mpsc::channel()", Function, "(Sender, Receiver)"),
    ("thread::spawn", "thread::spawn(move || {\n    $0\n})", Function, "background thread"),
    ("thread::sleep", "thread::sleep(Duration::from_millis($0))", Function, ""),
    ("Duration::from_millis", "Duration::from_millis($0)", Function, ""),
    ("Instant::now", "Instant::now()", Function, ""),
    ("fs::read_to_string", "fs::read_to_string($0)", Function, "std::fs"),
    ("fs::write", "fs::write($0, )", Function, "std::fs"),
    ("f64::consts", "f64::consts::PI", Function, "std"),
    ("Color32::RED", "Color32::RED", Function, "egui colour"),
    ("egui::Color32", "egui::Color32::RED", Function, "egui colour"),
    ("egui::Button", "egui::Button::new(\"$0\")", Function, "egui"),
    ("blocking::Client", "blocking::Client::builder()", Function, "reqwest"),
    ("Client::builder", "Client::builder()", Function, "reqwest"),
    ("serde_json::to_string", "serde_json::to_string($0)", Function, ""),
    ("serde_json::from_str", "serde_json::from_str($0)", Function, ""),
    ("reqwest::blocking", "reqwest::blocking::Client::builder()", Function, "reqwest"),
    ("Default::default", "Default::default()", Function, ""),
    ("TcpListener::bind", "TcpListener::bind(\"127.0.0.1:0\")", Function, ""),
    // ---- methods (offered after `.`) ----
    ("iter", "iter()", Method, "iterate by reference"),
    ("map", "map(|x| $0)", Method, "Iterator / Option"),
    ("filter", "filter(|x| $0)", Method, "Iterator"),
    ("collect", "collect::<Vec<_>>()", Method, "Iterator"),
    ("sum", "sum::<i32>()", Method, "Iterator"),
    ("count", "count()", Method, "Iterator"),
    ("enumerate", "enumerate()", Method, "Iterator"),
    ("rev", "rev()", Method, "Iterator"),
    ("zip", "zip($0)", Method, "Iterator"),
    ("any", "any(|x| $0)", Method, "Iterator"),
    ("all", "all(|x| $0)", Method, "Iterator"),
    ("find", "find(|x| $0)", Method, "Iterator / str"),
    ("fold", "fold($0, |acc, x| acc)", Method, "Iterator"),
    ("take", "take($0)", Method, "Iterator"),
    ("skip", "skip($0)", Method, "Iterator"),
    ("cloned", "cloned()", Method, "Iterator"),
    ("copied", "copied()", Method, "Iterator"),
    ("next", "next()", Method, "Iterator"),
    ("iter_mut", "iter_mut()", Method, "iterate mutably"),
    ("into_iter", "into_iter()", Method, "consume into iterator"),
    ("unwrap", "unwrap()", Method, "Option / Result"),
    ("expect", "expect(\"$0\")", Method, "Option / Result"),
    ("unwrap_or", "unwrap_or($0)", Method, "Option / Result"),
    ("unwrap_or_default", "unwrap_or_default()", Method, "Option / Result"),
    ("unwrap_or_else", "unwrap_or_else(|| $0)", Method, "Option / Result"),
    ("ok_or", "ok_or($0)", Method, "Option -> Result"),
    ("ok_or_else", "ok_or_else(|| $0)", Method, "Option -> Result"),
    ("map_err", "map_err(|e| $0)", Method, "Result"),
    ("and_then", "and_then(|x| $0)", Method, "Option / Result"),
    ("is_some", "is_some()", Method, "Option"),
    ("is_none", "is_none()", Method, "Option"),
    ("is_ok", "is_ok()", Method, "Result"),
    ("is_err", "is_err()", Method, "Result"),
    ("ok", "ok()", Method, "Result -> Option"),
    ("err", "err()", Method, "Result -> Option"),
    ("as_ref", "as_ref()", Method, ""),
    ("as_deref", "as_deref()", Method, "Option<String> -> Option<&str>"),
    ("as_str", "as_str()", Method, "String -> &str"),
    ("to_string", "to_string()", Method, ""),
    ("to_owned", "to_owned()", Method, ""),
    ("to_lowercase", "to_lowercase()", Method, "str"),
    ("to_uppercase", "to_uppercase()", Method, "str"),
    ("trim", "trim()", Method, "str"),
    ("split", "split($0)", Method, "str"),
    ("split_whitespace", "split_whitespace()", Method, "str"),
    ("lines", "lines()", Method, "str"),
    ("chars", "chars()", Method, "str"),
    ("parse", "parse::<$0>()", Method, "str -> number"),
    ("starts_with", "starts_with($0)", Method, "str"),
    ("ends_with", "ends_with($0)", Method, "str"),
    ("push", "push($0)", Method, "Vec / String"),
    ("push_str", "push_str($0)", Method, "String"),
    ("pop", "pop()", Method, "Vec"),
    ("len", "len()", Method, ""),
    ("is_empty", "is_empty()", Method, ""),
    ("contains", "contains($0)", Method, ""),
    ("insert", "insert($0, )", Method, "collections"),
    ("remove", "remove($0)", Method, "collections"),
    ("get", "get($0)", Method, "collections"),
    ("get_mut", "get_mut($0)", Method, "collections"),
    ("entry", "entry($0)", Method, "HashMap"),
    ("or_insert", "or_insert($0)", Method, "HashMap entry"),
    ("keys", "keys()", Method, "HashMap"),
    ("values", "values()", Method, "HashMap"),
    ("clear", "clear()", Method, ""),
    ("clone", "clone()", Method, ""),
    ("sort", "sort()", Method, "Vec"),
    ("join", "join($0)", Method, ""),
    ("first", "first()", Method, "slice"),
    ("last", "last()", Method, "slice"),
    ("retain", "retain(|x| $0)", Method, "Vec"),
    ("extend", "extend($0)", Method, ""),
    ("abs", "abs()", Method, "number"),
    ("powi", "powi($0)", Method, "f64"),
    ("sqrt", "sqrt()", Method, "f64"),
    ("checked_add", "checked_add($0)", Method, "integers"),
    // egui
    ("heading", "heading(\"$0\")", Method, "egui Ui"),
    ("label", "label(\"$0\")", Method, "egui Ui"),
    ("button", "button(\"$0\")", Method, "egui Ui -> Response"),
    ("small_button", "small_button(\"$0\")", Method, "egui Ui"),
    ("checkbox", "checkbox(&mut $0, \"\")", Method, "egui Ui"),
    ("horizontal", "horizontal(|ui| {\n    $0\n})", Method, "egui Ui"),
    ("vertical", "vertical(|ui| {\n    $0\n})", Method, "egui Ui"),
    ("text_edit_singleline", "text_edit_singleline($0)", Method, "egui Ui (&mut String)"),
    ("separator", "separator()", Method, "egui Ui"),
    ("colored_label", "colored_label(egui::Color32::RED, $0)", Method, "egui Ui"),
    ("add_space", "add_space($0)", Method, "egui Ui"),
    ("spinner", "spinner()", Method, "egui Ui"),
    ("clicked", "clicked()", Method, "egui Response"),
    ("changed", "changed()", Method, "egui Response"),
    // reqwest / networking / threads
    ("user_agent", "user_agent(\"$0\")", Method, "reqwest builder"),
    ("build", "build()", Method, "reqwest builder"),
    ("send", "send()", Method, "reqwest RequestBuilder"),
    ("error_for_status", "error_for_status()", Method, "reqwest Response"),
    ("json", "json::<$0>()", Method, "reqwest Response"),
    ("try_recv", "try_recv()", Method, "mpsc Receiver"),
    ("recv", "recv()", Method, "mpsc Receiver"),
    ("recv_timeout", "recv_timeout(Duration::from_secs($0))", Method, "mpsc Receiver"),
    ("send", "send($0)", Method, "mpsc Sender"),
];

pub fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// True when the end of `line` is inside a `//` comment or an unfinished string literal.
fn in_comment_or_string(line: &str) -> bool {
    let mut in_str = false;
    let mut escaped = false;
    let mut prev = '\0';
    for ch in line.chars() {
        if in_str {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                in_str = false;
            }
        } else if ch == '"' {
            in_str = true;
        } else if ch == '/' && prev == '/' {
            return true;
        }
        prev = ch;
    }
    in_str
}

/// Looks at the text before the caret and works out what the user is typing.
pub fn query_at(text: &str, cursor: usize, force: bool) -> Option<Query> {
    if cursor > text.len() || !text.is_char_boundary(cursor) {
        return None;
    }
    // Don't complete in the middle of a word.
    if text[cursor..].chars().next().is_some_and(is_word) {
        return None;
    }
    let before = &text[..cursor];
    let line_start = before.rfind('\n').map(|i| i + 1).unwrap_or(0);
    if in_comment_or_string(&before[line_start..]) {
        return None;
    }

    let mut start = cursor;
    for (i, ch) in before.char_indices().rev() {
        if is_word(ch) {
            start = i;
        } else {
            break;
        }
    }
    let prefix = &text[start..cursor];
    if prefix.chars().next().is_some_and(|c| c.is_ascii_digit()) {
        return None;
    }

    let pre = &text[..start];
    let after_dot = pre.ends_with('.') && !pre.ends_with("..");
    let path = if pre.ends_with("::") {
        let owner_part = &pre[..pre.len() - 2];
        let mut os = owner_part.len();
        for (i, ch) in owner_part.char_indices().rev() {
            if is_word(ch) {
                os = i;
            } else {
                break;
            }
        }
        let owner = &owner_part[os..];
        if owner.is_empty() {
            None
        } else {
            Some(owner.to_string())
        }
    } else {
        None
    };

    if prefix.is_empty() && !after_dot && path.is_none() && !force {
        return None;
    }

    Some(Query {
        start,
        end: cursor,
        prefix: prefix.to_string(),
        after_dot,
        path,
    })
}

fn is_subsequence(needle: &str, haystack: &str) -> bool {
    let mut it = haystack.chars();
    needle.chars().all(|n| it.any(|h| h == n))
}

fn score(label: &str, prefix: &str) -> Option<u32> {
    if prefix.is_empty() {
        return Some(0);
    }
    let l = label.to_lowercase();
    let p = prefix.to_lowercase();
    if l.starts_with(&p) {
        return Some((l.len() - p.len()) as u32);
    }
    if p.chars().count() < 2 {
        return None;
    }
    if l.contains(&p) {
        return Some(100 + l.len() as u32);
    }
    if is_subsequence(&p, &l) {
        return Some(200 + l.len() as u32);
    }
    None
}

fn local_idents(text: &str, skip_start: usize) -> Vec<String> {
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    let mut start: Option<usize> = None;
    for (i, ch) in text.char_indices().chain(std::iter::once((text.len(), ' '))) {
        if is_word(ch) {
            if start.is_none() {
                start = Some(i);
            }
        } else if let Some(s) = start.take() {
            let w = &text[s..i];
            let starts_with_digit = w.chars().next().is_some_and(|c| c.is_ascii_digit());
            if s != skip_start
                && w.len() >= 3
                && !starts_with_digit
                && !KEYWORDS.contains(&w)
                && !TABLE.iter().any(|t| t.0 == w)
                && seen.insert(w.to_string())
            {
                out.push(w.to_string());
            }
        }
    }
    out
}

fn kind_rank(kind: Kind, after_dot: bool) -> u8 {
    if after_dot {
        return match kind {
            Method => 0,
            Local => 1,
            _ => 9,
        };
    }
    match kind {
        Local => 0,
        Snippet => 1,
        Function => 2,
        Keyword => 3,
        Type => 4,
        Macro => 5,
        Method => 9,
    }
}

/// Ranked suggestions (at most 8) for the query.
pub fn suggest(text: &str, q: &Query) -> Vec<Item> {
    let prefix = q.prefix.as_str();
    let mut scored: Vec<(u32, u8, Item)> = Vec::new();
    let mut seen: HashSet<(String, String)> = HashSet::new();

    for (label, insert, kind, detail) in TABLE {
        let (name, ins): (String, String) = if let Some(owner) = &q.path {
            let head = format!("{owner}::");
            match label.strip_prefix(head.as_str()) {
                Some(rest) => (
                    rest.to_string(),
                    insert.strip_prefix(head.as_str()).unwrap_or(insert).to_string(),
                ),
                None => continue,
            }
        } else {
            if label.contains("::") {
                continue;
            }
            if q.after_dot != (*kind == Method) {
                continue;
            }
            (label.to_string(), insert.to_string())
        };
        if name == prefix && ins == name {
            continue; // nothing left to complete
        }
        if let Some(s) = score(&name, prefix) {
            if seen.insert((name.clone(), ins.clone())) {
                scored.push((
                    s,
                    kind_rank(*kind, q.after_dot),
                    Item { label: name, insert: ins, kind: *kind, detail: detail.to_string() },
                ));
            }
        }
    }

    if q.path.is_none() {
        for w in local_idents(text, q.start) {
            if w == prefix {
                continue;
            }
            if let Some(s) = score(&w, prefix) {
                scored.push((
                    s,
                    kind_rank(Local, q.after_dot),
                    Item { label: w.clone(), insert: w, kind: Local, detail: "in this file".into() },
                ));
            }
        }
    }

    // Stable sort: ties keep table order (most common items are listed first).
    scored.sort_by_key(|(s, r, _)| (*s, *r));
    scored.into_iter().map(|(_, _, it)| it).take(8).collect()
}

/// Inserts the suggestion into `text`; returns the new caret position (byte index).
pub fn apply(text: &mut String, q: &Query, item: &Item) -> usize {
    let line_start = text[..q.start].rfind('\n').map(|i| i + 1).unwrap_or(0);
    let indent: String = text[line_start..]
        .chars()
        .take_while(|c| *c == ' ' || *c == '\t')
        .collect();
    let ins = item.insert.replace('\n', &format!("\n{indent}"));
    let (before_marker, after_marker) = match ins.find("$0") {
        Some(p) => (ins[..p].to_string(), ins[p + 2..].to_string()),
        None => (ins.clone(), String::new()),
    };
    let full = format!("{before_marker}{after_marker}");
    text.replace_range(q.start..q.end, &full);
    q.start + before_marker.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn query_finds_prefix() {
        let t = "let x = Str";
        let q = query_at(t, t.len(), false).unwrap();
        assert_eq!(q.prefix, "Str");
        assert_eq!(q.start, 8);
        assert!(!q.after_dot);
    }

    #[test]
    fn query_after_dot_and_path() {
        let q = query_at("v.", 2, false).unwrap();
        assert!(q.after_dot);
        assert_eq!(q.prefix, "");
        let q = query_at("Vec::", 5, false).unwrap();
        assert_eq!(q.path.as_deref(), Some("Vec"));
    }

    #[test]
    fn no_popup_in_comments_strings_or_mid_word() {
        assert!(query_at("// pri", 6, false).is_none());
        assert!(query_at("let s = \"pri", 12, false).is_none());
        assert!(query_at("abcdef", 3, false).is_none());
        assert!(query_at("   ", 3, false).is_none());
        assert!(query_at("   ", 3, true).is_some()); // Ctrl+Space
    }

    #[test]
    fn suggests_macros_and_types() {
        let t = "pri";
        let q = query_at(t, 3, false).unwrap();
        assert!(suggest(t, &q).iter().any(|i| i.label == "println!"));
        let t = "Hash";
        let q = query_at(t, 4, false).unwrap();
        assert!(suggest(t, &q).iter().any(|i| i.label == "HashMap"));
    }

    #[test]
    fn methods_only_after_dot() {
        let t = "v.it";
        let q = query_at(t, 4, false).unwrap();
        let items = suggest(t, &q);
        assert!(items.iter().any(|i| i.label == "iter"));
        assert!(items.iter().all(|i| matches!(i.kind, Kind::Method | Kind::Local)));
        let t = "it";
        let q = query_at(t, 2, false).unwrap();
        assert!(suggest(t, &q).iter().all(|i| i.kind != Kind::Method));
    }

    #[test]
    fn path_completion() {
        let t = "Vec::";
        let q = query_at(t, 5, false).unwrap();
        let items = suggest(t, &q);
        assert!(items.iter().any(|i| i.label == "new" && i.insert == "new()"));
    }

    #[test]
    fn locals_are_suggested() {
        let t = "let counter = 1;\nlet y = coun";
        let q = query_at(t, t.len(), false).unwrap();
        assert!(suggest(t, &q).iter().any(|i| i.label == "counter" && i.kind == Kind::Local));
    }

    #[test]
    fn apply_places_caret_at_marker_and_keeps_indent() {
        let mut t = String::from("fn");
        let q = query_at(&t, 2, false).unwrap();
        let item = suggest(&t, &q).into_iter().find(|i| i.label == "fn").unwrap();
        let caret = apply(&mut t, &q, &item);
        assert!(t.starts_with("fn () {"));
        assert_eq!(caret, 3);

        let mut t = String::from("    if");
        let q = query_at(&t, 6, false).unwrap();
        let item = suggest(&t, &q).into_iter().find(|i| i.label == "if").unwrap();
        apply(&mut t, &q, &item);
        assert!(t.ends_with("\n    }"), "closing brace should keep the indent: {t:?}");
    }

    #[test]
    fn exact_plain_match_is_hidden() {
        let t = "true";
        let q = query_at(t, 4, false).unwrap();
        assert!(!suggest(t, &q).iter().any(|i| i.label == "true"));
    }
}
