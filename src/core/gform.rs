//! The completion of a Glove Forms screen (`.gform`), without a language server: the tags after
//! `<`, the attributes of the tag the cursor is in, and the values inside the quotes (the sides
//! of the anchors with the ids of the screen, the sizes, yes/no…). The names are the English
//! ones of the format (`glove_ui::form`).

use crate::core::lsp::Completion;
use glove_ui::form::{COMMON, CONTAINERS, LAYOUT, TAGS};

const ANCHORS: &[&str] = &["top", "bottom", "start", "end", "left", "right", "baseline"];

fn item(label: &str, insert: &str, detail: &str, kind: u8, snippet: bool) -> Completion {
    Completion { label: label.into(), insert: insert.into(), detail: detail.into(), kind, snippet, sort: format!("!{label}"), filter: label.into(), ..Default::default() }
}

/// What the cursor is in, from the text before it.
#[derive(Debug, PartialEq)]
enum Place {
    /// After `<` (the part of the name typed).
    Tag,
    /// In the tag `tag`, where an attribute name goes.
    Attr { tag: String, have: Vec<String> },
    /// Inside the quotes of `attr` of `tag`, with what is typed before the cursor.
    Value { tag: String, attr: String, typed: String },
}

fn place(before: &str) -> Option<Place> {
    let lt = before.rfind('<')?;
    if before[lt..].contains('>') {
        return None;
    }
    let inside = &before[lt + 1..];
    if inside.starts_with('/') || inside.starts_with('!') || inside.starts_with('?') {
        return None;
    }
    let name_end = inside.find(|c: char| c.is_whitespace()).unwrap_or(inside.len());
    if name_end == inside.len() {
        return Some(Place::Tag);
    }
    let tag = glove_ui::layout::vocab::tag(&inside[..name_end]).to_string();
    let rest = &inside[name_end..];
    // An odd number of quotes: inside a value.
    if rest.matches('"').count() % 2 == 1 {
        let q = rest.rfind('"')?;
        let eq = rest[..q].trim_end().strip_suffix('=')?;
        let attr = eq.trim_end().rsplit(|c: char| c.is_whitespace()).next().unwrap_or("");
        return Some(Place::Value { tag, attr: glove_ui::layout::vocab::attr(attr).into_owned(), typed: rest[q + 1..].to_string() });
    }
    let have = rest.split('"').step_by(2).filter_map(|p| p.trim().strip_suffix('=')).map(|a| glove_ui::layout::vocab::attr(a.trim().rsplit(' ').next().unwrap_or("")).into_owned()).collect();
    Some(Place::Attr { tag, have })
}

/// The ids of the screen (for the anchors).
fn ids(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(k) = rest.find(" id=\"") {
        rest = &rest[k + 5..];
        if let Some(e) = rest.find('"') {
            if !rest[..e].is_empty() && !out.iter().any(|x| x == &rest[..e]) {
                out.push(rest[..e].to_string());
            }
        }
    }
    out
}

/// The items for the cursor at `head` (a byte offset in `text`).
pub fn complete(text: &str, head: usize) -> Vec<Completion> {
    let head = head.min(text.len());
    let Some(p) = place(&text[..head]) else { return Vec::new() };
    let mut out = Vec::new();
    match p {
        Place::Tag => {
            for (t, _) in TAGS {
                let detail = if CONTAINERS.contains(t) { "container" } else { "component" };
                out.push(item(t, t, detail, 10, false));
            }
        }
        Place::Attr { tag, have } => {
            let own: &[&str] = TAGS.iter().find(|(t, _)| *t == tag).map_or(&[], |(_, a)| a);
            let mut seen = Vec::new();
            for a in own.iter().chain(COMMON).chain(LAYOUT) {
                if seen.contains(a) || have.iter().any(|h| h == a) {
                    continue;
                }
                seen.push(*a);
                let detail = if own.contains(a) { tag.as_str() } else if COMMON.contains(a) { "common" } else { "layout" };
                out.push(item(a, &format!("{a}=\"$1\"$0"), detail, 5, true));
            }
        }
        Place::Value { attr, typed, .. } => {
            let words: Vec<&str> = match attr.as_str() {
                "width" | "height" => vec!["wrap", "fill", "match", "50%"],
                "visible" => vec!["yes", "invisible", "gone"],
                "enabled" | "bold" | "default" | "checked" | "resizable" | "wrap" => vec!["yes", "no"],
                "chain-h" | "chain-v" => vec!["spread", "spread-inside", "packed"],
                "gravity" | "align" => vec!["start", "end", "top", "bottom", "center", "center-h", "center-v", "stretch"],
                "orientation" | "direction" => vec!["vertical", "horizontal"],
                "side" => vec!["start", "end", "top", "bottom"],
                "color" => vec!["theme.accent", "theme.text", "theme.text-dim", "theme.separator"],
                _ => Vec::new(),
            };
            for w in words {
                out.push(item(w, w, &attr, 12, false));
            }
            if ANCHORS.contains(&attr.as_str()) || attr == "circle" {
                let vertical = matches!(attr.as_str(), "top" | "bottom" | "baseline");
                let sides: &[&str] = if attr == "baseline" { &["baseline"] } else if vertical { &["top", "bottom"] } else { &["start", "end"] };
                if let Some(who) = typed.strip_suffix('.').or_else(|| typed.rsplit_once('.').map(|(w, _)| w)) {
                    // After the dot: the sides of that target.
                    for s in sides {
                        out.push(item(s, s, who, 12, false));
                    }
                } else {
                    let mut targets = vec!["parent".to_string()];
                    if attr != "circle" {
                        targets.extend(ids(text));
                    } else {
                        targets = ids(text);
                    }
                    for who in targets {
                        if attr == "circle" || attr == "baseline" {
                            out.push(item(&who, &who, "id", 18, false));
                            continue;
                        }
                        for s in sides {
                            let v = format!("{who}.{s}");
                            out.push(item(&v, &v, if who == "parent" { "the container" } else { "a sibling" }, 18, false));
                        }
                    }
                }
            }
            if matches!(attr.as_str(), "ids") {
                for id in ids(text) {
                    out.push(item(&id, &id, "id", 18, false));
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn labels(text: &str) -> Vec<String> {
        let at = text.find('|').unwrap();
        let t = text.replace('|', "");
        complete(&t, at).into_iter().map(|c| c.label).collect()
    }

    #[test]
    fn tags_attributes_and_values() {
        assert!(labels("<screen>\n  <con|").contains(&"constraints".to_string()));
        let a = labels("<screen><button text=\"Ok\" |");
        assert!(a.contains(&"default".to_string()) && a.contains(&"margin-top".to_string()) && !a.contains(&"text".to_string()));
        let v = labels("<screen><title id=\"logo\"/><button top=\"|\"");
        assert!(v.contains(&"parent.top".to_string()) && v.contains(&"logo.bottom".to_string()) && !v.contains(&"logo.start".to_string()));
        assert_eq!(labels("<screen><button top=\"logo.|\""), vec!["top", "bottom"]);
        assert!(labels("<screen><field width=\"|\"").contains(&"match".to_string()));
        assert!(labels("<screen><label text=\"a b |\"").is_empty());
        // The Portuguese aliases are understood.
        assert!(labels("<tela><botao topo=\"|\"").contains(&"parent.top".to_string()));
    }
}
