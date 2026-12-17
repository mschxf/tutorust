//! A small Rust tokenizer for syntax highlighting. Pure logic + one egui helper.

use eframe::egui::{text::LayoutJob, Color32, FontId, TextFormat};

pub const KEYWORDS: &[&str] = &[
    "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum", "extern",
    "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub",
    "ref", "return", "self", "Self", "static", "struct", "super", "trait", "true", "type",
    "unsafe", "use", "where", "while",
];

const PRIMITIVES: &[&str] = &[
    "i8", "i16", "i32", "i64", "i128", "isize", "u8", "u16", "u32", "u64", "u128", "usize", "f32",
    "f64", "bool", "char", "str",
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tok {
    Plain,
    Keyword,
    Type,
    Macro,
    Str,
    Num,
    Comment,
    Lifetime,
}

/// Splits `src` into contiguous `(start, end, kind)` byte ranges that cover the whole string.
pub fn tokenize(src: &str) -> Vec<(usize, usize, Tok)> {
    let b = src.as_bytes();
    let n = b.len();
    let mut i = 0;
    let mut out: Vec<(usize, usize, Tok)> = Vec::new();

    while i < n {
        let start = i;
        let c = b[i];
        let kind;

        if c == b'/' && i + 1 < n && b[i + 1] == b'/' {
            while i < n && b[i] != b'\n' {
                i += 1;
            }
            kind = Tok::Comment;
        } else if c == b'/' && i + 1 < n && b[i + 1] == b'*' {
            i += 2;
            while i < n && !(b[i] == b'*' && i + 1 < n && b[i + 1] == b'/') {
                i += 1;
            }
            i = (i + 2).min(n);
            kind = Tok::Comment;
        } else if c == b'"' {
            i += 1;
            while i < n {
                if b[i] == b'\\' {
                    i += 2;
                    continue;
                }
                if b[i] == b'"' {
                    i += 1;
                    break;
                }
                i += 1;
            }
            i = i.min(n);
            kind = Tok::Str;
        } else if c == b'\'' {
            let looks_like_lifetime =
                i + 2 < n && (b[i + 1].is_ascii_alphabetic() || b[i + 1] == b'_') && b[i + 2] != b'\'';
            if looks_like_lifetime {
                i += 1;
                while i < n && (b[i].is_ascii_alphanumeric() || b[i] == b'_') {
                    i += 1;
                }
                kind = Tok::Lifetime;
            } else {
                i += 1;
                let mut budget = 8;
                while i < n && budget > 0 {
                    if b[i] == b'\\' {
                        i += 2;
                        budget -= 2;
                        continue;
                    }
                    if b[i] == b'\'' {
                        i += 1;
                        break;
                    }
                    i += 1;
                    budget -= 1;
                }
                i = i.min(n);
                kind = Tok::Str;
            }
        } else if c.is_ascii_digit() {
            while i < n
                && (b[i].is_ascii_alphanumeric()
                    || b[i] == b'_'
                    || (b[i] == b'.' && i + 1 < n && b[i + 1].is_ascii_digit()))
            {
                i += 1;
            }
            kind = Tok::Num;
        } else if c.is_ascii_alphabetic() || c == b'_' {
            while i < n && (b[i].is_ascii_alphanumeric() || b[i] == b'_') {
                i += 1;
            }
            let word = &src[start..i];
            if i < n && b[i] == b'!' && !(i + 1 < n && b[i + 1] == b'=') {
                i += 1;
                kind = Tok::Macro;
            } else if KEYWORDS.contains(&word) {
                kind = Tok::Keyword;
            } else if PRIMITIVES.contains(&word)
                || word.chars().next().is_some_and(|ch| ch.is_ascii_uppercase())
            {
                kind = Tok::Type;
            } else {
                kind = Tok::Plain;
            }
        } else {
            i += 1;
            kind = Tok::Plain;
        }

        // Never end a token in the middle of a UTF-8 character.
        while i < n && !src.is_char_boundary(i) {
            i += 1;
        }

        if kind == Tok::Plain {
            if let Some(last) = out.last_mut() {
                if last.2 == Tok::Plain && last.1 == start {
                    last.1 = i;
                    continue;
                }
            }
        }
        out.push((start, i, kind));
    }
    out
}

fn color(kind: Tok) -> Color32 {
    match kind {
        Tok::Plain => Color32::from_rgb(212, 212, 212),
        Tok::Keyword => Color32::from_rgb(86, 156, 214),
        Tok::Type => Color32::from_rgb(78, 201, 176),
        Tok::Macro => Color32::from_rgb(220, 220, 170),
        Tok::Str => Color32::from_rgb(206, 145, 120),
        Tok::Num => Color32::from_rgb(181, 206, 168),
        Tok::Comment => Color32::from_rgb(106, 153, 85),
        Tok::Lifetime => Color32::from_rgb(220, 220, 170),
    }
}

pub fn layout_job(src: &str, font_id: &FontId) -> LayoutJob {
    let mut job = LayoutJob::default();
    let tokens = tokenize(src);
    if tokens.is_empty() {
        job.append(
            "",
            0.0,
            TextFormat {
                font_id: font_id.clone(),
                color: color(Tok::Plain),
                ..Default::default()
            },
        );
    }
    for (s, e, k) in tokens {
        job.append(
            &src[s..e],
            0.0,
            TextFormat {
                font_id: font_id.clone(),
                color: color(k),
                ..Default::default()
            },
        );
    }
    job
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(src: &str) -> Vec<(&str, Tok)> {
        tokenize(src).into_iter().map(|(s, e, k)| (&src[s..e], k)).collect()
    }

    #[test]
    fn tokens_cover_input_exactly() {
        let src = "fn main() { let s = \"héllo\\\"\\"; // c\n let x = 1.5; 'a: loop {} /* x */ }";
        let joined: String = tokenize(src).iter().map(|(s, e, _)| &src[*s..*e]).collect();
        assert_eq!(joined, src);
    }

    #[test]
    fn classifies_basic_tokens() {
        let k = kinds("let x: u32 = 42; // hi");
        assert!(k.contains(&("let", Tok::Keyword)));
        assert!(k.contains(&("u32", Tok::Type)));
        assert!(k.contains(&("42", Tok::Num)));
        assert!(k.contains(&("// hi", Tok::Comment)));
    }

    #[test]
    fn macros_strings_lifetimes() {
        let k = kinds("println!(\"a\"); fn f<'a>(x: &'a str) {}");
        assert!(k.contains(&("println!", Tok::Macro)));
        assert!(k.contains(&("\"a\"", Tok::Str)));
        assert!(k.contains(&("'a", Tok::Lifetime)));
    }

    #[test]
    fn handles_unicode_and_unterminated_input() {
        for src in ["\"abc", "/* open", "'", "é\"é", "'\\"] {
            let joined: String = tokenize(src).iter().map(|(s, e, _)| &src[*s..*e]).collect();
            assert_eq!(joined, src);
        }
    }
}
