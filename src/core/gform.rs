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

/// The file of a new screen, from the name the person typed: "Tela de Opções" makes
/// `tela_de_opcoes.gform`. A path or a name with the extension stays as it is.
pub fn file_name(typed: &str) -> String {
    let t = typed.trim();
    if t.to_lowercase().ends_with(".gform") {
        return t.to_string();
    }
    let (dir, name) = t.rsplit_once('/').map_or(("", t), |(d, n)| (d, n));
    let mut out = String::new();
    for c in name.to_lowercase().chars() {
        match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' => out.push('a'),
            'é' | 'ê' | 'è' | 'ë' => out.push('e'),
            'í' | 'î' | 'ì' | 'ï' => out.push('i'),
            'ó' | 'ô' | 'õ' | 'ò' | 'ö' => out.push('o'),
            'ú' | 'û' | 'ù' | 'ü' => out.push('u'),
            'ç' => out.push('c'),
            'ñ' => out.push('n'),
            c if c.is_alphanumeric() || c == '-' => out.push(c),
            _ if !out.is_empty() && !out.ends_with('_') => out.push('_'),
            _ => {}
        }
    }
    let name = out.trim_end_matches('_');
    if name.is_empty() {
        String::new()
    } else if dir.is_empty() {
        format!("{name}.gform")
    } else {
        format!("{dir}/{name}.gform")
    }
}

/// The title of a new screen: what was typed, or the name of its file ("minha_tela.gform" is
/// "Minha tela").
fn title(typed: &str) -> String {
    let name = typed.trim().rsplit('/').next().unwrap_or("");
    let name = match name.to_lowercase().strip_suffix(".gform") {
        Some(n) => name[..n.len()].replace(['_', '-'], " "),
        None => name.to_string(),
    };
    let mut c = name.trim().chars();
    c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default()
}

/// A new screen: the base to draw on, in the Design tab or in Glove Forms. `style`: the `src`
/// of its style file (`../styles/x.css`), linked by a `<style>`.
pub fn blank(typed: &str, style: Option<&str>) -> String {
    let title = title(typed).replace('&', "&amp;").replace('<', "&lt;").replace('"', "&quot;");
    let link = style.map_or(String::new(), |s| format!("  <!-- How it looks: the rules of its style file. -->\n  <style src=\"{}\"/>\n", s.replace('"', "&quot;")));
    format!(
        r#"<!-- A screen of the app. Draw it in Glove Forms or in the Design tab of Glove Code: each
     component is held by its anchors (top, bottom, start, end) to the parent or to another
     component. The code talks to them by their ids. -->
<screen title="{title}" width="460" height="360" min-width="360" min-height="300" padding="0">
{link}  <constraints width="fill" height="fill">
  </constraints>
</screen>
"#
    )
}

/// The style file of a new screen: `screens/x.gform` has `styles/x.css` (beside `screens/`); a
/// screen in another folder, `styles/x.css` in its folder. The path of the file and the `src`
/// the screen writes.
pub fn style_of(screen: &std::path::Path) -> Option<(std::path::PathBuf, String)> {
    let stem = screen.file_stem()?.to_str()?;
    let dir = screen.parent()?;
    if dir.file_name().is_some_and(|n| n == "screens") {
        let base = dir.parent()?;
        return Some((base.join("styles").join(format!("{stem}.css")), format!("../styles/{stem}.css")));
    }
    Some((dir.join("styles").join(format!("{stem}.css")), format!("styles/{stem}.css")))
}

/// The start of a style file: what it is for, and examples to begin with (in a comment: until
/// a rule is written, the screen keeps the look of Glove).
pub fn style_base(screen_file: &str) -> String {
    format!(
        r#"/* The look of {screen_file}. The screen says where its components are; this file says
   how they look. A component no rule touches keeps the look of Glove (and follows its
   theme). The style of the screens: docs/gform.md, section 11c, in glove-ui.

   Selectors: a tag (button), a class (.primary, given by class="primary"), an id (#title),
   with :hover, :active or :disabled. Properties: background, color, font-size, font-weight,
   text-align, border-radius, border, appearance.

   button.primary        {{ background: theme.accent; color: #ffffff; border-radius: 6; }}
   button.primary:hover  {{ background: #3d93ff; }}
   #title                {{ font-size: 20; font-weight: bold; }}
*/
"#
    )
}

/// Does the project have Glove screens (its Cargo.toml asks for glove-ui, or `dir` has one)?
pub fn has_screens(root: Option<&std::path::Path>, dir: &std::path::Path) -> bool {
    let holds = |d: &std::path::Path| std::fs::read_dir(d).is_ok_and(|l| l.flatten().any(|e| e.path().extension().is_some_and(|x| x == "gform")));
    holds(dir) || root.is_some_and(|r| holds(&r.join("screens")) || std::fs::read_to_string(r.join("Cargo.toml")).is_ok_and(|t| t.contains("glove-ui")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_screen_has_the_name_and_the_base() {
        assert_eq!(file_name("Tela de Opções"), "tela_de_opcoes.gform");
        assert_eq!(file_name("option"), "option.gform");
        assert_eq!(file_name("Minha.gform"), "Minha.gform");
        assert_eq!(file_name("admin/Usuários & Grupos"), "admin/usuarios_grupos.gform");
        assert_eq!(file_name(" !! "), "");
        assert_eq!(title("minha_tela.gform"), "Minha tela");
        assert_eq!(title("admin/opções"), "Opções");
        for name in ["Opções", "a \"b\" & <c>"] {
            let f = glove_ui::form::Form::parse(&blank(name, None)).unwrap();
            assert_eq!(f.title(), title(name));
            assert_eq!(f.window().size.map(|s| (s.0 as u32, s.1 as u32)), Some((460, 360)));
        }
    }

    fn labels(text: &str) -> Vec<String> {
        let at = text.find('|').unwrap();
        let t = text.replace('|', "");
        complete(&t, at).into_iter().map(|c| c.label).collect()
    }

    #[test]
    fn a_new_screen_comes_with_its_style() {
        use std::path::Path;
        let (css, src) = style_of(Path::new("/p/screens/opcoes.gform")).unwrap();
        assert_eq!((css.as_path(), src.as_str()), (Path::new("/p/styles/opcoes.css"), "../styles/opcoes.css"));
        let (css, src) = style_of(Path::new("/p/ui/opcoes.gform")).unwrap();
        assert_eq!((css.as_path(), src.as_str()), (Path::new("/p/ui/styles/opcoes.css"), "styles/opcoes.css"));
        // The screen and its style read together; the base of the style has no rule (the look of Glove).
        let d = std::env::temp_dir().join(format!("gcode-style-{}", std::process::id()));
        std::fs::create_dir_all(d.join("screens")).unwrap();
        std::fs::create_dir_all(d.join("styles")).unwrap();
        std::fs::write(d.join("styles/opcoes.css"), style_base("opcoes.gform")).unwrap();
        std::fs::write(d.join("screens/opcoes.gform"), blank("Opções", Some("../styles/opcoes.css"))).unwrap();
        let f = glove_ui::form::Form::load(d.join("screens/opcoes.gform")).unwrap();
        assert_eq!(f.style_files().len(), 1);
        std::fs::remove_dir_all(&d).unwrap();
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
