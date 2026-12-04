//! The app's language. The screens' words are marked with `@tr(...)` in
//! the .slint files and translated from `translations/<lang>/LC_MESSAGES/
//! opendj.po`, bundled into the build; words made in Rust (status lines,
//! function names) go through [`t`], read from the same file.
//!
//! Brazilian Portuguese unless Settings say English (`language`: "en").

use std::collections::HashMap;
use std::sync::OnceLock;

use crate::settings;

/// The setting holding the language: "pt_BR" or "en".
pub const KEY: &str = "language";
const DEFAULT: &str = "pt_BR";

const PT_BR: &str = include_str!("../translations/pt_BR/LC_MESSAGES/opendj.po");

static TABLE: OnceLock<HashMap<String, String>> = OnceLock::new();

/// The language picked in Settings.
pub fn language() -> String {
    let s = settings::string(KEY);
    if s.is_empty() { DEFAULT.to_string() } else { s }
}

/// Picks the language for the screens and for [`t`]. Call once, before the
/// window opens.
pub fn select() {
    let lang = language();
    let table = if lang == "pt_BR" { parse(PT_BR) } else { HashMap::new() };
    let _ = TABLE.set(table);
    if lang != "en" {
        if let Err(e) = slint::select_bundled_translation(&lang) {
            eprintln!("language {lang}: {e:?}");
        }
    }
}

/// `en` in the language picked, or as it is when it has no translation.
pub fn t(en: &str) -> String {
    TABLE
        .get()
        .and_then(|t| t.get(en))
        .cloned()
        .unwrap_or_else(|| en.to_string())
}

/// [`t`] of a line with `{}` holes, filled in order with `args`.
pub fn tf(en: &str, args: &[&str]) -> String {
    let mut out = t(en);
    for a in args {
        if let Some(i) = out.find("{}") {
            out.replace_range(i..i + 2, a);
        }
    }
    out
}

/// The msgid → msgstr pairs of a .po file (single-line entries, no
/// contexts or plurals).
fn parse(po: &str) -> HashMap<String, String> {
    let mut table = HashMap::new();
    let mut id: Option<String> = None;
    for line in po.lines() {
        if let Some(rest) = line.strip_prefix("msgid ") {
            id = Some(unquote(rest));
        } else if let Some(rest) = line.strip_prefix("msgstr ") {
            if let Some(id) = id.take() {
                let s = unquote(rest);
                if !id.is_empty() && !s.is_empty() {
                    table.insert(id, s);
                }
            }
        }
    }
    table
}

fn unquote(s: &str) -> String {
    let s = s.trim();
    let s = s.strip_prefix('"').and_then(|s| s.strip_suffix('"')).unwrap_or(s);
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('n') => out.push('\n'),
                Some(o) => out.push(o),
                None => {}
            }
        } else {
            out.push(c);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_portuguese_file_reads() {
        let t = parse(PT_BR);
        assert_eq!(t.get("Done").map(String::as_str), Some("Concluir"));
        assert!(t.get("").is_none());
        assert!(t.len() > 100);
    }

    #[test]
    fn holes_fill_in_order() {
        let _ = TABLE.set(parse(PT_BR));
        assert_eq!(tf("{} now does {}.", &["Pad 1", "Cue"]), "Pad 1 agora faz Cue.");
    }
}
