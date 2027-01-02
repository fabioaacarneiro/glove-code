//! The previews (code-06): the Markdown beside its text (Ctrl+Shift+V), following each change,
//! the SVG drawn, and the pictures (PNG, JPEG, WebP, GIF) opened in a tab of their own. All
//! drawn on the GPU (the text by the fonts, the pictures as sprites). And the screens of Glove
//! Forms (`.gform`): the Split mode, the XML beside the screen as the app will show it.

use glove_ui::paint::draw::{rgba, rrect, solid};
use glove_ui::paint::{Color, Pixmap};
use glove_ui::{Rect, Ui};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Markdown,
    Svg,
    Picture,
    /// A screen of Glove Forms (`.gform`), live beside its XML.
    Form,
}

use crate::core::highlight::Kind as HKind;

/// The language of the fence of a code block: its id (```rust), a short name (```js, ```py,
/// ```sh) or an extension.
fn code_language(name: &str) -> Option<&'static crate::core::lang::Language> {
    if name.is_empty() {
        return None;
    }
    let alias = match name {
        "js" | "jsx" | "node" => "javascript",
        "ts" | "tsx" => "typescript",
        "py" | "python3" => "python",
        "sh" | "bash" | "zsh" | "shell" | "console" => "shellscript",
        "rs" => "rust",
        "kt" => "kotlin",
        "yml" => "yaml",
        "c++" | "cxx" => "cpp",
        "cs" | "c#" => "csharp",
        "golang" => "go",
        "rb" => "ruby",
        other => other,
    };
    crate::core::lang::by_id(alias)
        .or_else(|| crate::core::lang::by_id(name))
        .or_else(|| Some(crate::core::lang::detect(Path::new(&format!("x.{name}")), "")).filter(|l| l.family != crate::core::lang::Family::Plain))
}

/// The language of a code block whose fence says none (``` alone), from the code itself:
/// only when it is clear (a tree of folders or a text stays without colors).
fn guess_language(code: &str) -> Option<&'static crate::core::lang::Language> {
    let t = code.trim();
    if t.is_empty() {
        return None;
    }
    let lines: Vec<&str> = t.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
    let has = |words: &[&str]| words.iter().any(|w| t.contains(w));
    let starts = |words: &[&str]| lines.iter().any(|l| words.iter().any(|w| l.starts_with(w)));
    let id = if t.starts_with("<?xml") || (t.starts_with('<') && t.ends_with('>') && t.contains("</")) {
        if has(&["<html", "<div", "<body", "<!DOCTYPE html"]) { "html" } else { "xml" }
    } else if (t.starts_with('{') && t.ends_with('}') || t.starts_with('[') && t.ends_with(']')) && t.contains("\":") {
        "json"
    } else if has(&["public class ", "public interface ", "public record ", "public enum ", "@SpringBootApplication", "@RestController", "@Override", "@Entity", "@Autowired", "System.out.", "public static void main", "import java.", "import jakarta.", "import org.springframework"]) || starts(&["private final ", "@Bean", "@Service", "@Repository", "@Component", "@GetMapping", "@PostMapping"]) {
        "java"
    } else if starts(&["fun "]) && has(&["val ", "println(", "): "]) {
        "kotlin"
    } else if (starts(&["fn ", "pub fn ", "use std", "impl ", "#[derive"]) || has(&["let mut "])) && has(&["fn ", "::", "let "]) {
        "rust"
    } else if starts(&["package main", "func "]) && has(&["func "]) {
        "go"
    } else if starts(&["def ", "from ", "class "]) && lines.iter().any(|l| l.ends_with(':')) || starts(&["import "]) && !t.contains(';') && has(&["print(", "def "]) {
        "python"
    } else if starts(&["const ", "let ", "function ", "export ", "import "]) && has(&["=>", "function", "require(", "console.", " from '", " from \""]) {
        if has(&[": string", ": number", "interface ", ": boolean"]) { "typescript" } else { "javascript" }
    } else if lines.iter().all(|l| l.starts_with('#') || l.split_whitespace().next().is_some_and(|w| ["$", "sudo", "cd", "mvn", "./mvnw", "gradle", "./gradlew", "npm", "npx", "git", "curl", "docker", "java", "apt", "cargo", "export", "mkdir", "ls"].contains(&w))) {
        "shellscript"
    } else if starts(&["SELECT ", "INSERT ", "UPDATE ", "DELETE ", "CREATE TABLE", "ALTER TABLE", "select ", "insert into", "create table"]) {
        "sql"
    } else if lines.len() >= 2 && lines.iter().all(|l| l.starts_with('#') || l.starts_with("- ") || l.split_once(": ").is_some_and(|(k, _)| !k.contains(' ')) || l.ends_with(':') && !l.contains(' ')) {
        "yaml"
    } else if lines.iter().all(|l| l.starts_with('#') || l.split_once('=').is_some_and(|(k, _)| !k.is_empty() && !k.contains(' ') && k.contains('.'))) {
        "ini"
    } else {
        return None;
    };
    crate::core::lang::by_id(id)
}

/// A line cut in its colored parts (the spans are in chars, in order).
/// A code line in rows of `cols` chars at most: (indent in chars, parts). The rows after the
/// first start at the line's own indent (and break at a space when there is one).
fn wrap_parts(parts: Vec<(String, Option<HKind>)>, cols: usize) -> Vec<(usize, Vec<(String, Option<HKind>)>)> {
    let chars: Vec<(char, Option<HKind>)> = parts.iter().flat_map(|(t, k)| t.chars().map(move |c| (c, *k))).collect();
    if chars.len() <= cols {
        return vec![(0, parts)];
    }
    let lead = chars.iter().take_while(|c| c.0 == ' ').count().min(cols / 2);
    let mut out = Vec::new();
    let mut at = 0;
    let mut indent = 0;
    while at < chars.len() {
        let room = cols - indent;
        let mut end = (at + room).min(chars.len());
        if end < chars.len() {
            if let Some(sp) = (at + 1..end).rev().find(|&i| chars[i].0 == ' ') {
                end = sp + 1;
            }
        }
        let mut row: Vec<(String, Option<HKind>)> = Vec::new();
        for &(c, k) in &chars[at..end] {
            match row.last_mut() {
                Some((t, lk)) if *lk == k => t.push(c),
                _ => row.push((c.to_string(), k)),
            }
        }
        out.push((indent, row));
        at = end;
        // The continuation: the indent of the line, without the spaces it broke at.
        while at < chars.len() && chars[at].0 == ' ' {
            at += 1;
        }
        indent = lead;
    }
    out
}

fn colored_parts(line: &str, spans: &[(usize, usize, HKind)]) -> Vec<(String, Option<HKind>)> {
    let chars: Vec<char> = line.chars().collect();
    let mut out = Vec::new();
    let mut at = 0;
    for &(a, b, k) in spans {
        let (a, b) = (a.min(chars.len()), b.min(chars.len()));
        if a < at || a >= b {
            continue;
        }
        if a > at {
            out.push((chars[at..a].iter().collect(), None));
        }
        out.push((chars[a..b].iter().collect(), Some(k)));
        at = b;
    }
    if at < chars.len() {
        out.push((chars[at..].iter().collect(), None));
    }
    out
}

/// The pictures that open as a picture (not as text).
pub fn is_picture(path: &Path) -> bool {
    path.extension().and_then(|e| e.to_str()).is_some_and(|e| matches!(e.to_ascii_lowercase().as_str(), "png" | "jpg" | "jpeg" | "webp" | "gif" | "bmp" | "ico"))
}

pub fn kind_of(path: &Path) -> Option<Kind> {
    match path.extension().and_then(|e| e.to_str()).map(|e| e.to_ascii_lowercase()).as_deref() {
        Some("md" | "markdown" | "mdown" | "mdx") => Some(Kind::Markdown),
        Some("svg") => Some(Kind::Svg),
        Some("gform") => Some(Kind::Form),
        _ if is_picture(path) => Some(Kind::Picture),
        _ => None,
    }
}

#[derive(Clone, Copy, Default, PartialEq)]
struct Look {
    bold: bool,
    code: bool,
    italic: bool,
}

#[derive(Clone)]
struct Span {
    text: String,
    look: Look,
    link: Option<String>,
}

enum Block {
    Heading(u8, Vec<Span>),
    Para(Vec<Span>),
    /// Depth, the mark (• or 1.) and the text.
    Item(usize, String, Vec<Span>),
    Quote(Vec<Span>),
    /// The language of the fence (```java) and the text.
    Code(String, String),
    Rule,
    Image(String, String),
    Table(Vec<Vec<String>>),
}

fn parse(text: &str) -> Vec<Block> {
    use pulldown_cmark::{Event, HeadingLevel, Options, Parser, Tag, TagEnd};
    let mut out = Vec::new();
    let mut spans: Vec<Span> = Vec::new();
    let mut look = Look::default();
    let mut link: Option<String> = None;
    let mut lists: Vec<Option<u64>> = Vec::new();
    let mut item_mark: Option<String> = None;
    let mut quote = 0usize;
    let mut code: Option<String> = None;
    let mut code_lang = String::new();
    let mut heading: Option<u8> = None;
    let mut table: Option<Vec<Vec<String>>> = None;
    let mut cell = String::new();
    let mut image: Option<(String, String)> = None;
    let flush = |spans: &mut Vec<Span>, out: &mut Vec<Block>, heading: Option<u8>, item: &mut Option<String>, depth: usize, quote: usize| {
        if spans.iter().all(|s| s.text.trim().is_empty()) {
            spans.clear();
            return;
        }
        let s = std::mem::take(spans);
        out.push(match (heading, item.take()) {
            (Some(h), _) => Block::Heading(h, s),
            (None, Some(m)) => Block::Item(depth, m, s),
            _ if quote > 0 => Block::Quote(s),
            _ => Block::Para(s),
        });
    };
    let opts = Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TASKLISTS;
    for ev in Parser::new_ext(text, opts) {
        match ev {
            Event::Start(Tag::Heading { level, .. }) => {
                heading = Some(match level {
                    HeadingLevel::H1 => 1,
                    HeadingLevel::H2 => 2,
                    HeadingLevel::H3 => 3,
                    _ => 4,
                })
            }
            Event::End(TagEnd::Heading(_)) => {
                flush(&mut spans, &mut out, heading, &mut item_mark, lists.len(), quote);
                heading = None;
            }
            Event::End(TagEnd::Paragraph) => flush(&mut spans, &mut out, None, &mut item_mark, lists.len(), quote),
            Event::Start(Tag::BlockQuote(_)) => quote += 1,
            Event::End(TagEnd::BlockQuote(_)) => {
                flush(&mut spans, &mut out, None, &mut item_mark, lists.len(), quote);
                quote = quote.saturating_sub(1);
            }
            Event::Start(Tag::List(first)) => {
                flush(&mut spans, &mut out, None, &mut item_mark, lists.len(), quote);
                lists.push(first);
            }
            Event::End(TagEnd::List(_)) => {
                flush(&mut spans, &mut out, None, &mut item_mark, lists.len(), quote);
                lists.pop();
            }
            Event::Start(Tag::Item) => {
                flush(&mut spans, &mut out, None, &mut item_mark, lists.len(), quote);
                item_mark = Some(match lists.last_mut() {
                    Some(Some(n)) => {
                        *n += 1;
                        format!("{}.", *n - 1)
                    }
                    _ => "•".into(),
                });
            }
            Event::End(TagEnd::Item) => flush(&mut spans, &mut out, None, &mut item_mark, lists.len(), quote),
            Event::TaskListMarker(done) => spans.push(Span { text: if done { "☑ ".into() } else { "☐ ".into() }, look, link: None }),
            Event::Start(Tag::CodeBlock(kind)) => {
                code_lang = match kind {
                    pulldown_cmark::CodeBlockKind::Fenced(info) => info.split(|c: char| c.is_whitespace() || c == ',' || c == '{').next().unwrap_or("").to_lowercase(),
                    pulldown_cmark::CodeBlockKind::Indented => String::new(),
                };
                code = Some(String::new());
            }
            Event::End(TagEnd::CodeBlock) => {
                if let Some(c) = code.take() {
                    out.push(Block::Code(std::mem::take(&mut code_lang), c.trim_end_matches('\n').to_string()));
                }
            }
            Event::Start(Tag::Strong) => look.bold = true,
            Event::End(TagEnd::Strong) => look.bold = false,
            Event::Start(Tag::Emphasis) => look.italic = true,
            Event::End(TagEnd::Emphasis) => look.italic = false,
            Event::Start(Tag::Link { dest_url, .. }) => link = Some(dest_url.to_string()),
            Event::End(TagEnd::Link) => link = None,
            Event::Start(Tag::Image { dest_url, .. }) => image = Some((dest_url.to_string(), String::new())),
            Event::End(TagEnd::Image) => {
                if let Some((u, alt)) = image.take() {
                    flush(&mut spans, &mut out, None, &mut item_mark, lists.len(), quote);
                    out.push(Block::Image(u, alt));
                }
            }
            Event::Start(Tag::Table(_)) => table = Some(Vec::new()),
            Event::End(TagEnd::Table) => {
                if let Some(t) = table.take() {
                    out.push(Block::Table(t));
                }
            }
            Event::Start(Tag::TableHead) | Event::Start(Tag::TableRow) => {
                if let Some(t) = table.as_mut() {
                    t.push(Vec::new());
                }
            }
            Event::End(TagEnd::TableCell) => {
                if let Some(row) = table.as_mut().and_then(|t| t.last_mut()) {
                    row.push(std::mem::take(&mut cell).trim().to_string());
                }
            }
            Event::Rule => out.push(Block::Rule),
            Event::Text(t) | Event::Html(t) | Event::InlineHtml(t) => {
                if let Some(c) = code.as_mut() {
                    c.push_str(&t);
                } else if let Some(img) = image.as_mut() {
                    img.1.push_str(&t);
                } else if table.is_some() {
                    cell.push_str(&t);
                } else {
                    spans.push(Span { text: t.to_string(), look, link: link.clone() });
                }
            }
            Event::Code(t) => {
                if table.is_some() {
                    cell.push_str(&t);
                } else {
                    spans.push(Span { text: t.to_string(), look: Look { code: true, ..look }, link: link.clone() });
                }
            }
            Event::SoftBreak => spans.push(Span { text: " ".into(), look, link: None }),
            Event::HardBreak => spans.push(Span { text: "\n".into(), look, link: None }),
            _ => {}
        }
    }
    flush(&mut spans, &mut out, None, &mut item_mark, lists.len(), quote);
    out
}

/// A word placed: x, y (relative to the top of the document), the text and how.
struct Placed {
    x: f32,
    y: f32,
    text: String,
    px: f32,
    look: Look,
    link: Option<String>,
    dim: bool,
}

enum Item {
    Text(Placed),
    /// A line of a code block (x, y, size), in its parts and their colors (one background
    /// for the whole block, under it).
    Code(f32, f32, f32, Vec<(String, Option<HKind>)>),
    /// A background (code block, quote bar, rule): rect relative to the top, its color kind.
    Rect(Rect, u8),
    Image(Rect, String),
}

pub struct Preview {
    pub kind: Kind,
    version: Option<u64>,
    blocks: Vec<Block>,
    lay: Option<(u32, f32, Vec<Item>)>,
    pub scroll: f32,
    pics: HashMap<(PathBuf, u32), Option<(Rc<Pixmap>, Rc<Vec<u8>>, u64)>>,
    pub base: PathBuf,
    svg_text: Option<String>,
    /// The screen of a `.gform`: the last one read without errors (it stays while the XML is
    /// being typed and has an error), and the error of the text as it is.
    form: Option<glove_ui::form::Form>,
    form_error: Option<glove_ui::form::FormError>,
    /// Only the preview, in the place of the text (the Markdown read as it shows).
    pub only: bool,
    /// The Markdown is longer than its view: the scroll bar shows.
    bar: bool,
    /// The text of the layout in reading order, for the selection and the copy.
    runs: Vec<Run>,
    /// The code blocks (relative to the top) and their text, for their copy button.
    boxes: Vec<(Rect, String)>,
    /// The selection: from where the mouse went down to where it is (run, char).
    sel: Option<((usize, usize), (usize, usize))>,
    dragging: bool,
    /// The last click was in the preview: Ctrl+C and Ctrl+A are for it.
    focused: bool,
    /// The code block just copied, for its "Copiado".
    copied: Option<(usize, std::time::Instant)>,
    /// The zoom of the text (1 = 100%), and when it last changed (its percentage shows a moment).
    zoom: f32,
    zoomed: Option<std::time::Instant>,
    /// The text as it shows (the runs joined), where each run starts in it, and a number
    /// that changes with it: what the find bar searches when the preview is alone.
    find_text: String,
    starts: Vec<usize>,
    find_ver: u64,
    /// The match the find bar went to, and all of them (char ranges of `find_text`).
    find_cur: Option<(usize, usize)>,
    pub marks: Vec<(usize, usize)>,
    view_h: f32,
    /// Inside another view (an answer of the agent): no background, no margin, no scroll and
    /// no zoom of its own (the view around it scrolls), the text at `base_px`, and an Inserir
    /// beside the copy of each code block.
    pub embedded: bool,
    pub base_px: f32,
    /// The zoom keeps a place of the text where it was on the screen: (its char in
    /// `find_text`, its distance from the top of the view), set again after the layout.
    anchor: Option<(usize, f32)>,
}

/// A piece of text of the layout (a word, a line of code), relative to the top.
struct Run {
    x: f32,
    y: f32,
    h: f32,
    /// The size it is drawn at, and in which font.
    px: f32,
    mono: bool,
    bold: bool,
    text: String,
    block: usize,
    /// 0 text, 1 a line of code, 2 a list item, 3 a cell of a table.
    kind: u8,
}

/// The find bar over the preview alone: it searches the text as it shows.
impl super::findbar::Target for Preview {
    fn version(&self) -> u64 {
        self.find_ver
    }
    fn text(&self) -> String {
        self.find_text.clone()
    }
    fn sel(&self) -> (usize, usize) {
        // The match it went to, or the top of what is in view.
        self.find_cur.unwrap_or_else(|| {
            let i = self.runs.iter().position(|r| r.y + r.h > self.scroll).unwrap_or(0);
            let s = self.starts.get(i).copied().unwrap_or(0);
            (s, s)
        })
    }
    fn select(&mut self, a: usize, b: usize) {
        self.find_cur = Some((a, b));
        // The view goes to it when it is out (a third from the top).
        let i = self.starts.partition_point(|&s| s <= a).saturating_sub(1);
        if let Some(run) = self.runs.get(i) {
            if run.y < self.scroll + 8.0 || run.y + run.h > self.scroll + self.view_h - 40.0 {
                self.scroll = (run.y - self.view_h / 3.0).max(0.0);
            }
        }
    }
}

/// Where a click on a link of the preview goes.
pub enum Click {
    Url(String),
    File(PathBuf),
    /// The error of a `.gform` clicked: its line and column (from 1).
    Line(u32, u32),
    /// "Abrir no Glove Forms": the designer for this file.
    Designer,
    /// Inserir of a code block of an embedded preview: its code, at the cursor of the editor.
    Insert(String),
}

impl Preview {
    /// The zoom of a Markdown, from 50% to 300% (the place in the text kept).
    pub fn zoom_to(&mut self, z: f32) {
        if self.kind != Kind::Markdown {
            return;
        }
        let z = (z * 100.0).round().clamp(50.0, 300.0) / 100.0;
        if z != self.zoom {
            // The line at the top of the view stays there (the mouse picks another one).
            if self.anchor.is_none() {
                self.anchor = self.anchor_at(self.scroll);
            }
            self.zoom = z;
        }
        self.zoomed = Some(std::time::Instant::now());
    }

    /// Where the reading is, for the session: the place of the text at the top of the view
    /// (with its distance from the top) and the zoom.
    pub fn place(&self) -> (Option<(usize, f32)>, f32) {
        (self.anchor.or_else(|| self.anchor_at(self.scroll)), self.zoom)
    }

    /// Back to the place of the session (it applies on the next layout, at any width).
    pub fn set_place(&mut self, at: Option<(usize, f32)>, zoom: f32) {
        if self.kind == Kind::Markdown && zoom > 0.0 {
            self.zoom = (zoom * 100.0).round().clamp(50.0, 300.0) / 100.0;
        }
        if at.is_some() {
            self.anchor = at;
        }
    }

    /// The place of the text at a height of the document (from the top of the view).
    fn anchor_at(&self, y: f32) -> Option<(usize, f32)> {
        self.anchor_at_xy(f32::INFINITY, y)
    }

    /// The word under (x, y) of the content (the last one of the line at the left of x, so
    /// it is the word under the mouse and not the end of its line, which the new size may send
    /// to the next line), and its top on the view.
    fn anchor_at_xy(&self, x: f32, y: f32) -> Option<(usize, f32)> {
        let on_line = |r: &Run| r.y <= y && y < r.y + r.h.max(1.0);
        let i = self
            .runs
            .iter()
            .rposition(|r| on_line(r) && r.x <= x)
            .or_else(|| self.runs.iter().position(on_line))
            .or_else(|| self.runs.iter().rposition(|r| r.y <= y))
            .or((!self.runs.is_empty()).then_some(0))?;
        Some((*self.starts.get(i)?, self.runs[i].y - self.scroll))
    }

    pub fn is_markdown(&self) -> bool {
        self.kind == Kind::Markdown
    }

    pub fn zoom(&self) -> f32 {
        self.zoom
    }

    /// The last click was in it (the zoom keys are for it then).
    pub fn has_focus(&self) -> bool {
        self.focused
    }

    pub fn new(kind: Kind, path: &Path) -> Self {
        Preview { kind, version: None, blocks: Vec::new(), lay: None, scroll: 0.0, pics: HashMap::new(), base: path.parent().map(Path::to_path_buf).unwrap_or_default(), svg_text: None, form: None, form_error: None, only: false, bar: false, runs: Vec::new(), boxes: Vec::new(), sel: None, dragging: false, focused: false, copied: None, zoom: 1.0, zoomed: None, find_text: String::new(), starts: Vec::new(), find_ver: 0, find_cur: None, marks: Vec::new(), view_h: 400.0, embedded: false, base_px: 14.0, anchor: None }
    }

    /// A Markdown shown inside another view (an answer of the agent), with its text.
    pub fn embedded(text: &str, px: f32) -> Self {
        let mut p = Preview::new(Kind::Markdown, Path::new(""));
        p.embedded = true;
        p.base_px = px;
        p.blocks = parse(text);
        p.version = Some(0);
        p
    }

    /// The text of an embedded one changed (the answer grows as it comes).
    pub fn set_text(&mut self, text: &str) {
        self.blocks = parse(text);
        self.lay = None;
    }

    /// The height of an embedded one at a width (laid out for it).
    pub fn height(&mut self, fonts: &glove_ui::paint::Fonts, mono: &glove_ui::paint::Fonts, w: f32) -> f32 {
        let px = self.base_px;
        self.layout(fonts, mono, w, px);
        self.lay.as_ref().map(|l| l.1).unwrap_or(0.0)
    }

    /// The text changed (the Markdown is read again).
    pub fn update(&mut self, version: u64, text: impl FnOnce() -> String) {
        if self.version == Some(version) || self.kind == Kind::Picture {
            return;
        }
        self.version = Some(version);
        let t = text();
        if self.kind == Kind::Markdown {
            self.blocks = parse(&t);
        }
        if self.kind == Kind::Form {
            match glove_ui::form::Form::parse(&t) {
                Ok(f) => {
                    self.form = Some(f);
                    self.form_error = None;
                }
                Err(e) => self.form_error = Some(e),
            }
            return;
        }
        self.lay = None;
        if self.kind == Kind::Svg {
            self.pics.clear();
            self.svg_text = Some(t);
        }
    }

    fn layout(&mut self, fonts: &glove_ui::paint::Fonts, mono: &glove_ui::paint::Fonts, w: f32, base_px: f32) {
        let wq = w.round() as u32;
        let wq = wq ^ ((base_px * 100.0).round() as u32) << 20;
        if self.lay.as_ref().is_some_and(|l| l.0 == wq) {
            return;
        }
        let pad = if self.embedded { 0.0 } else { 18.0 };
        let mut items = Vec::new();
        let mut y = pad;
        let maxw = (w - 2.0 * pad).max(80.0);
        let lh = |px: f32| (px * 1.5).round();
        let place = |items: &mut Vec<Item>, spans: &[Span], x0: f32, y: &mut f32, px: f32, bold: bool, dim: bool| {
            let mut x = x0;
            let line_h = lh(px);
            for s in spans {
                let look = Look { bold: s.look.bold || bold, ..s.look };
                for (k, part) in s.text.split('\n').enumerate() {
                    if k > 0 {
                        x = x0;
                        *y += line_h;
                    }
                    // Words with their space after, so a line breaks between them.
                    let mut rest = part;
                    while !rest.is_empty() {
                        let cut = rest.find(' ').map(|i| i + 1).unwrap_or(rest.len());
                        let word = &rest[..cut];
                        rest = &rest[cut..];
                        let f = if look.code { mono } else { fonts };
                        let ww = f.measure(word, if look.code { px * 0.92 } else { px }, look.bold);
                        if x + ww > x0 + maxw - (x0 - pad) && x > x0 {
                            x = x0;
                            *y += line_h;
                            if word.trim().is_empty() {
                                continue;
                            }
                        }
                        items.push(Item::Text(Placed { x, y: *y, text: word.to_string(), px, look, link: s.link.clone(), dim }));
                        x += ww;
                    }
                }
            }
            *y += line_h;
        };
        let mut owner: Vec<(usize, u8)> = Vec::new();
        let mut boxes: Vec<(Rect, String)> = Vec::new();
        for (bi, b) in self.blocks.iter().enumerate() {
            let kind = match b {
                Block::Code(..) => 1,
                Block::Item(..) => 2,
                Block::Table(..) => 3,
                _ => 0,
            };
            match b {
                Block::Heading(h, s) => {
                    let px = base_px * [0.0, 1.9, 1.5, 1.25, 1.1][*h as usize];
                    y += px * 0.4;
                    place(&mut items, s, pad, &mut y, px, true, false);
                    if *h <= 2 {
                        items.push(Item::Rect(Rect::new(pad, y - 4.0, maxw, 1.0), 2));
                        y += 6.0;
                    }
                }
                Block::Para(s) => {
                    place(&mut items, s, pad, &mut y, base_px, false, false);
                    y += base_px * 0.5;
                }
                Block::Item(depth, mark, s) => {
                    let x0 = pad + 22.0 * *depth as f32;
                    items.push(Item::Text(Placed { x: x0 - 14.0, y, text: mark.clone(), px: base_px, look: Look::default(), link: None, dim: false }));
                    place(&mut items, s, x0 + 4.0, &mut y, base_px, false, false);
                    y += 2.0;
                }
                Block::Quote(s) => {
                    let top = y;
                    place(&mut items, s, pad + 14.0, &mut y, base_px, false, true);
                    items.push(Item::Rect(Rect::new(pad, top, 3.0, y - top), 1));
                    y += base_px * 0.5;
                }
                Block::Code(lang, c) => {
                    let px = base_px * 0.9;
                    let top = y;
                    let text = c.replace('\t', "    ");
                    // The colors of the editor for the language of the fence.
                    let spans = code_language(lang).or_else(|| if lang.is_empty() { guess_language(&text) } else { None }).map(|l| crate::core::colorizer::line_spans(&text, l)).unwrap_or_default();
                    // A line longer than the box breaks inside it (it does not run under the
                    // scroll bar), the rest under its own indent.
                    let cw = mono.measure("n", px * 0.92, false).max(1.0);
                    let cols = (((maxw - 20.0) / cw).floor() as usize).max(8);
                    let mut rows = Vec::new();
                    for (i, l) in text.lines().enumerate() {
                        rows.extend(wrap_parts(colored_parts(l, spans.get(i).map(Vec::as_slice).unwrap_or(&[])), cols));
                    }
                    let bx = Rect::new(pad, top, maxw, rows.len() as f32 * lh(px) + 16.0);
                    items.push(Item::Rect(bx, 0));
                    boxes.push((bx, c.clone()));
                    y += 8.0;
                    for (indent, parts) in rows {
                        items.push(Item::Code(pad + 10.0 + indent as f32 * cw, y, px, parts));
                        y += lh(px);
                    }
                    y += 8.0 + base_px * 0.5;
                }
                Block::Rule => {
                    items.push(Item::Rect(Rect::new(pad, y + 6.0, maxw, 1.0), 2));
                    y += 16.0;
                }
                Block::Image(u, alt) => {
                    if u.starts_with("http://") || u.starts_with("https://") || u.starts_with("data:") {
                        items.push(Item::Text(Placed { x: pad, y, text: format!("🖼 {}", if alt.is_empty() { u } else { alt }), px: base_px, look: Look::default(), link: Some(u.clone()), dim: true }));
                        y += lh(base_px);
                    } else {
                        let h = (maxw * 0.5).min(320.0);
                        items.push(Item::Image(Rect::new(pad, y, maxw, h), u.clone()));
                        y += h + 8.0;
                    }
                }
                Block::Table(rows) => {
                    let cols = rows.iter().map(Vec::len).max().unwrap_or(0).max(1);
                    let cw = maxw / cols as f32;
                    for (k, row) in rows.iter().enumerate() {
                        for (j, c) in row.iter().enumerate() {
                            let t = fonts.ellipsize(c, base_px, k == 0, cw - 10.0);
                            items.push(Item::Text(Placed { x: pad + j as f32 * cw + 6.0, y, text: t, px: base_px, look: Look { bold: k == 0, ..Look::default() }, link: None, dim: false }));
                        }
                        y += lh(base_px);
                        items.push(Item::Rect(Rect::new(pad, y - 2.0, maxw, 1.0), 2));
                    }
                    y += base_px * 0.5;
                }
            }
            owner.resize(items.len(), (bi, kind));
        }
        // The text in reading order (the selection walks it).
        let mut runs = Vec::new();
        for (it, &(block, kind)) in items.iter().zip(&owner) {
            match it {
                Item::Text(p) => {
                    let tpx = if p.look.code { p.px * 0.92 } else { p.px };
                    runs.push(Run { x: p.x, y: p.y, h: lh(p.px), px: tpx, mono: p.look.code, bold: p.look.bold, text: p.text.clone(), block, kind });
                }
                Item::Code(x, y, px, parts) => {
                    runs.push(Run { x: *x, y: *y, h: lh(*px), px: px * 0.92, mono: true, bold: false, text: parts.iter().map(|p| p.0.as_str()).collect(), block, kind });
                }
                _ => {}
            }
        }
        // The text for the find bar: the runs in order, a line or a paragraph apart.
        let mut text = String::new();
        let mut starts = Vec::with_capacity(runs.len());
        let mut last: Option<&Run> = None;
        // In chars (the find places are).
        let mut n = 0;
        for run in &runs {
            let before = text.len();
            if let Some(p) = last {
                if p.block != run.block {
                    text.push('\n');
                } else if p.y != run.y && (run.kind == 1 || run.kind == 3) {
                    text.push('\n');
                } else if run.kind == 3 && p.y == run.y {
                    text.push('\t');
                } else if p.y != run.y && !text.ends_with(' ') {
                    text.push(' ');
                }
            }
            n += text.len() - before;
            starts.push(n);
            n += run.text.chars().count();
            text.push_str(&run.text);
            last = Some(run);
        }
        if text != self.find_text {
            self.find_text = text;
            self.find_ver += 1;
            self.find_cur = None;
        }
        self.starts = starts;
        self.runs = runs;
        self.boxes = boxes;
        self.sel = None;
        self.lay = Some((wq, y + pad, items));
    }

    /// The place of the text under a point (relative to the top): the run and the char.
    fn pos_at(&self, fonts: &glove_ui::paint::Fonts, mono: &glove_ui::paint::Fonts, x: f32, y: f32) -> Option<(usize, usize)> {
        if self.runs.is_empty() {
            return None;
        }
        // The line: the one under the point, or the nearest.
        let dist = |r: &Run| if y < r.y { r.y - y } else if y >= r.y + r.h { y - r.y - r.h } else { 0.0 };
        let best = self.runs.iter().map(dist).fold(f32::MAX, f32::min);
        let line: Vec<usize> = (0..self.runs.len()).filter(|&i| dist(&self.runs[i]) == best).collect();
        let ly = self.runs[line[0]].y;
        let line: Vec<usize> = line.into_iter().filter(|&i| self.runs[i].y == ly).collect();
        let mut i = *line.last()?;
        for &k in &line {
            let w = (if self.runs[k].mono { mono } else { fonts }).measure(&self.runs[k].text, self.runs[k].px, self.runs[k].bold);
            if x < self.runs[k].x + w {
                i = k;
                break;
            }
        }
        let run = &self.runs[i];
        if x <= run.x {
            return Some((i, 0));
        }
        let f = if run.mono { mono } else { fonts };
        let mut prev = 0.0;
        for (n, (b, ch)) in run.text.char_indices().enumerate() {
            let w = f.measure(&run.text[..b + ch.len_utf8()], run.px, run.bold);
            if x < run.x + (prev + w) / 2.0 {
                return Some((i, n));
            }
            prev = w;
        }
        Some((i, run.text.chars().count()))
    }

    /// The word around a place (letters, digits and `_`; another char alone).
    fn word_at(&self, (i, n): (usize, usize)) -> ((usize, usize), (usize, usize)) {
        let chars: Vec<char> = self.runs[i].text.chars().collect();
        let is_w = |c: char| c.is_alphanumeric() || c == '_';
        let n = n.min(chars.len());
        // On the space after a word, the word before it.
        let at = if n < chars.len() && is_w(chars[n]) { n } else if n > 0 && is_w(chars[n - 1]) { n - 1 } else { return ((i, n), (i, (n + 1).min(chars.len()))) };
        let mut a = at;
        while a > 0 && is_w(chars[a - 1]) {
            a -= 1;
        }
        let mut b = at;
        while b < chars.len() && is_w(chars[b]) {
            b += 1;
        }
        ((i, a), (i, b))
    }

    /// The whole line of a run (the runs at its height, in its block).
    fn line_at(&self, i: usize) -> ((usize, usize), (usize, usize)) {
        let same = |k: usize| self.runs[k].y == self.runs[i].y && self.runs[k].block == self.runs[i].block;
        let mut a = i;
        while a > 0 && same(a - 1) {
            a -= 1;
        }
        let mut b = i;
        while b + 1 < self.runs.len() && same(b + 1) {
            b += 1;
        }
        ((a, 0), (b, self.runs[b].text.chars().count()))
    }

    /// The selection in order (start, end), when it has something.
    fn ordered(&self) -> Option<((usize, usize), (usize, usize))> {
        let (a, b) = self.sel?;
        let (lo, hi) = if a <= b { (a, b) } else { (b, a) };
        (lo != hi).then_some((lo, hi))
    }

    /// The selected text, with its lines and paragraphs.
    pub fn selected_text(&self) -> Option<String> {
        let (lo, hi) = self.ordered()?;
        let mut out = String::new();
        let mut last: Option<&Run> = None;
        for i in lo.0..=hi.0.min(self.runs.len().saturating_sub(1)) {
            let run = &self.runs[i];
            let chars: Vec<char> = run.text.chars().collect();
            let a = if i == lo.0 { lo.1.min(chars.len()) } else { 0 };
            let b = if i == hi.0 { hi.1.min(chars.len()) } else { chars.len() };
            if let Some(p) = last {
                if p.block != run.block {
                    out.push_str(if p.kind == 2 && run.kind == 2 || p.kind == 3 && run.kind == 3 { "\n" } else { "\n\n" });
                } else if p.y != run.y {
                    if run.kind == 1 || run.kind == 3 {
                        out.push('\n');
                    } else if !out.ends_with(' ') {
                        out.push(' ');
                    }
                } else if run.kind == 3 {
                    out.push('\t');
                }
            }
            out.extend(&chars[a..b]);
            last = Some(run);
        }
        let t = out.trim_end().to_string();
        (!t.is_empty()).then_some(t)
    }

    fn pic(&mut self, path: &Path, px: u32, svg: Option<&str>) -> Option<(Rc<Pixmap>, Rc<Vec<u8>>, u64)> {
        let key = (path.to_path_buf(), px);
        if let Some(p) = self.pics.get(&key) {
            return p.clone();
        }
        let img = match svg {
            Some(text) => rasterize_svg(text.as_bytes(), px),
            None if path.extension().is_some_and(|e| e == "svg") => std::fs::read(path).ok().and_then(|d| rasterize_svg(&d, px)),
            None => glove_ui::paint::image::decode(path).ok(),
        };
        let v = img.map(|img| {
            use std::hash::{Hash, Hasher};
            let mut h = std::collections::hash_map::DefaultHasher::new();
            ("gcode-preview", path, px, self.version, svg.map(str::len)).hash(&mut h);
            let data = Rc::new(img.data().to_vec());
            (Rc::new(img), data, h.finish())
        });
        self.pics.insert(key, v.clone());
        v
    }

    /// The screen of a `.gform` as the app shows it: a window of the theme of the system with its
    /// title, the screen inside (live: the fields take typing, the buttons press), and above it
    /// the error of the XML, a click away from its line.
    fn form_ui(&mut self, ui: &mut Ui, r: Rect, dark: bool) -> Option<Click> {
        let mut click = None;
        // The designer of the screen (the gforms of Glove Forms), on the top right.
        let label = glove_config::tr!("Abrir no Glove Forms");
        let bw = ui.fonts.measure(label, 12.0, false) + 44.0;
        let mut open = false;
        ui.area(Rect::new(r.x + r.w - 16.0 - bw, r.y + 10.0, bw, 24.0), |ui| open = ui.small_button(label));
        if open {
            click = Some(Click::Designer);
        }
        let mut top = r.y + 44.0;
        if let Some(e) = &self.form_error {
            let msg = glove_config::tr!("Linha {}, coluna {}: {}", e.line, e.col, e.msg).to_string();
            let br = Rect::new(r.x + 16.0, top, r.w - 32.0, 30.0);
            let hit = ui.hit(br);
            let bg = if dark { rgba(90, 36, 36, 255) } else { rgba(253, 228, 228, 255) };
            let fg = if dark { rgba(255, 190, 190, 255) } else { rgba(170, 30, 30, 255) };
            ui.c.fill(rrect(br.x, br.y, br.w, br.h, 6.0), &solid(bg));
            let m = ui.fonts.ellipsize(&msg, 12.0, false, br.w - 20.0);
            ui.fonts.draw(ui.c, &m, br.x + 10.0, br.y + 19.0, 12.0, false, fg);
            if hit.clicked {
                click = Some(Click::Line(e.line, e.col));
            }
            top += 40.0;
        }
        let Some(form) = &mut self.form else {
            return click;
        };
        // The window: the body of the theme, a thin title bar with the title of the screen.
        let t = ui.theme.clone();
        let wr = Rect::new(r.x + 16.0, top, r.w - 32.0, (r.y + r.h - 16.0 - top).max(60.0));
        let bar = 26.0;
        ui.c.fill(rrect(wr.x, wr.y, wr.w, wr.h, 8.0), &solid(t.body_a));
        ui.c.stroke(rrect(wr.x + 0.5, wr.y + 0.5, wr.w - 1.0, wr.h - 1.0, 8.0), &solid(t.separator), 1.0);
        ui.c.fill_rect(wr.x + 1.0, wr.y + bar, wr.w - 2.0, 1.0, &solid(t.separator));
        for (i, c) in [t.close, t.minimize, t.zoom].iter().enumerate() {
            ui.c.fill(glove_ui::paint::draw::circle(wr.x + 16.0 + i as f32 * 18.0, wr.y + bar / 2.0, 5.5), &solid(*c));
        }
        let title = ui.fonts.ellipsize(form.title(), 12.5, true, wr.w - 140.0);
        let tw = ui.fonts.measure(&title, 12.5, true);
        ui.fonts.draw(ui.c, &title, wr.x + (wr.w - tw) / 2.0, wr.y + 17.0, 12.5, true, t.title_text);
        let body = Rect::new(wr.x + 1.0, wr.y + bar + 1.0, wr.w - 2.0, wr.h - bar - 2.0);
        ui.area(body, |ui| form.show(ui));
        click
    }

    /// Draws the preview in `r`; a link clicked is given back.
    /// `syntax`: the colors of the color theme of the editor (the code blocks follow them).
    pub fn ui(&mut self, ui: &mut Ui, r: Rect, path: &Path, mono: &glove_ui::paint::Fonts, dark: bool, bg: Color, syntax: Option<&HashMap<HKind, [u8; 4]>>) -> Option<Click> {
        let fg = if dark { rgba(220, 222, 226, 255) } else { rgba(30, 32, 36, 255) };
        let dimc = if dark { rgba(150, 154, 160, 255) } else { rgba(100, 104, 110, 255) };
        let linkc = if dark { rgba(110, 175, 255, 255) } else { rgba(0, 102, 214, 255) };
        let codebg = if dark { rgba(255, 255, 255, 16) } else { rgba(0, 0, 0, 12) };
        let line = if dark { rgba(255, 255, 255, 30) } else { rgba(0, 0, 0, 30) };
        if !self.embedded {
            ui.c.fill(rrect(r.x, r.y, r.w, r.h, 0.0), &solid(bg));
        }
        let old = ui.c.clip();
        let sc = ui.c.scale;
        let mut clip = [(r.x * sc).round() as i32, (r.y * sc).round() as i32, ((r.x + r.w) * sc).round() as i32, ((r.y + r.h) * sc).round() as i32];
        if let Some(o) = old {
            clip = [clip[0].max(o[0]), clip[1].max(o[1]), clip[2].min(o[2]), clip[3].min(o[3])];
        }
        ui.c.set_clip(Some(clip));
        if self.kind == Kind::Form {
            let c = self.form_ui(ui, r, dark);
            ui.c.set_clip(old);
            return c;
        }
        let mut click = None;
        let mut insert: Option<String> = None;
        match self.kind {
            Kind::Form => {}
            Kind::Picture | Kind::Svg => {
                // As big as fits (no bigger than twice its size), in the middle.
                let k = ui.c.scale;
                let px = ((r.w.min(r.h) - 40.0).max(16.0) * k) as u32;
                let svg = self.svg_text.clone();
                let pic = if self.kind == Kind::Svg { self.pic(path, px, svg.as_deref()) } else { self.pic(path, 0, None) };
                match pic {
                    Some((img, data, id)) => {
                        let (iw, ih) = (img.width() as f32 / k, img.height() as f32 / k);
                        let f = if self.kind == Kind::Svg { 1.0 } else { ((r.w - 40.0) / iw).min((r.h - 60.0) / ih).min(2.0).max(0.01) };
                        let (dw, dh) = (iw * f, ih * f);
                        let (x, y) = (r.x + (r.w - dw) / 2.0, r.y + (r.h - 20.0 - dh) / 2.0);
                        ui.c.draw_sprite(id, img.as_ref().as_ref(), &data, (x * k).round() / k, (y * k).round() / k, f);
                        if self.kind == Kind::Picture {
                            let info = format!("{} × {} px", img.width(), img.height());
                            let tw = ui.fonts.measure(&info, 11.5, false);
                            ui.fonts.draw(ui.c, &info, r.x + (r.w - tw) / 2.0, r.y + r.h - 14.0, 11.5, false, dimc);
                        }
                    }
                    None => {
                        let msg = glove_config::tr!("Não deu para desenhar esta imagem.");
                        let tw = ui.fonts.measure(msg, 13.0, false);
                        ui.fonts.draw(ui.c, msg, r.x + (r.w - tw) / 2.0, r.y + r.h / 2.0, 13.0, false, dimc);
                    }
                }
            }
            Kind::Markdown => {
                // Ctrl with the wheel, or the pinch on the touchpad, zooms the text.
                let zoom_before = self.zoom;
                if self.embedded {
                } else if let Some((pts, steps)) = ui.take_ctrl_scroll_in(r) {
                    if steps != 0.0 {
                        // A wheel: 10% a step (up = bigger).
                        let n = if steps.abs() < 1.0 { steps.signum() } else { steps.round().clamp(-5.0, 5.0) };
                        self.zoom_to(self.zoom - 0.1 * n);
                    } else {
                        // Two fingers: smooth.
                        self.zoom_to(self.zoom * (1.0 - pts * 0.004).clamp(0.7, 1.4));
                    }
                    ui.redraw = true;
                }
                let pinch = if self.embedded { 1.0 } else { ui.pinch_in(r) };
                if pinch != 1.0 {
                    self.zoom_to(self.zoom * pinch);
                    ui.redraw = true;
                }
                // The place under the mouse stays under it while the zoom changes.
                if self.zoom != zoom_before {
                    let (px, py) = ui.pointer();
                    self.anchor = self.anchor_at_xy(px - r.x, py - r.y + self.scroll);
                }
                let px = if self.embedded { self.base_px } else { (14.0 * self.zoom).round() };
                self.view_h = r.h;
                // Longer than the view: the scroll bar at the right, the text beside it (the
                // layout of the last frame says which; only a change lays it out again).
                let width = |bar: bool| if bar { r.w - glove_ui::SCROLLBAR_W } else { r.w };
                self.layout(ui.fonts, mono, width(self.bar), px);
                let mut total = self.lay.as_ref().map(|l| l.1).unwrap_or(0.0);
                if (total > r.h) != self.bar && !self.embedded {
                    self.bar = !self.bar;
                    self.layout(ui.fonts, mono, width(self.bar), px);
                    total = self.lay.as_ref().map(|l| l.1).unwrap_or(0.0);
                }
                if let Some((off, dy)) = self.anchor.take() {
                    let i = self.starts.partition_point(|&st| st <= off).saturating_sub(1);
                    if let Some(run) = self.runs.get(i) {
                        self.scroll = (run.y - dy).clamp(0.0, (total - r.h).max(0.0));
                    }
                }
                let bar = self.bar;
                let wheel = if self.embedded { 0.0 } else { ui.scroll_in(r) };
                self.scroll = (self.scroll + wheel).clamp(0.0, (total - r.h).max(0.0));
                if bar {
                    let sb = Rect::new(r.x + r.w - glove_ui::SCROLLBAR_W, r.y, glove_ui::SCROLLBAR_W, r.h);
                    let before = self.scroll;
                    ui.vscrollbar_in(sb, &mut self.scroll, total, r.h, 40.0);
                    self.scroll = self.scroll.clamp(0.0, (total - r.h).max(0.0));
                    if self.scroll != before {
                        ui.redraw = true;
                    }
                }
                let top = r.y - self.scroll;
                let hover = ui.hit(r);
                let (mx, my) = ui.pointer();
                let text_w = if bar { r.w - glove_ui::SCROLLBAR_W } else { r.w };
                // The copy buttons of the code blocks (on the top right of each).
                let btns: Vec<(usize, Rect)> = self
                    .boxes
                    .iter()
                    .enumerate()
                    .map(|(i, (b, _))| (i, Rect::new(r.x + b.x + b.w - 30.0, top + b.y + 6.0, 24.0, 22.0)))
                    .filter(|(_, b)| b.y + b.h > r.y && b.y < r.y + r.h)
                    .collect();
                let on_btn = btns.iter().any(|(_, b)| b.contains((mx, my)));
                // The selection: the mouse down in the text starts it, the drag moves its end.
                if ui.mouse_pressed() {
                    let inside = mx >= r.x && mx < r.x + text_w && my >= r.y && my < r.y + r.h;
                    if inside && !on_btn {
                        self.focused = true;
                        ui.drop_focus();
                        let p = self.pos_at(ui.fonts, mono, mx - r.x, my - top);
                        self.sel = p.map(|p| (p, p));
                        self.dragging = true;
                        // Two clicks take the word, three the line.
                        if let Some(p) = p {
                            match ui.click_count() {
                                2 => {
                                    self.sel = Some(self.word_at(p));
                                    self.dragging = false;
                                }
                                n if n >= 3 => {
                                    self.sel = Some(self.line_at(p.0));
                                    self.dragging = false;
                                }
                                _ => {}
                            }
                        }
                        ui.redraw = true;
                    } else if !inside {
                        // A click out of it lets the selection go.
                        self.focused = false;
                        if self.sel.is_some() {
                            self.sel = None;
                            ui.redraw = true;
                        }
                    }
                }
                if self.dragging {
                    if ui.mouse_down() {
                        // Past the top or the bottom: the text runs under the mouse.
                        if (my < r.y || my > r.y + r.h) && !self.embedded {
                            let d = if my < r.y { my - r.y } else { my - r.y - r.h };
                            self.scroll = (self.scroll + d * 0.3).clamp(0.0, (total - r.h).max(0.0));
                            ui.redraw = true;
                        }
                        let top = r.y - self.scroll;
                        if let (Some((a, _)), Some(p)) = (self.sel, self.pos_at(ui.fonts, mono, mx - r.x, my - top)) {
                            if self.sel != Some((a, p)) {
                                self.sel = Some((a, p));
                                ui.redraw = true;
                            }
                        }
                    } else {
                        self.dragging = false;
                    }
                }
                if self.focused {
                    for k in ui.keys().to_vec() {
                        match k.combo.as_str() {
                            "Ctrl+C" | "Ctrl+Insert" => {
                                if let Some(t) = self.selected_text() {
                                    ui.copy(&t);
                                }
                            }
                            "Ctrl+A" if !self.runs.is_empty() => {
                                let n = self.runs.len() - 1;
                                self.sel = Some(((0, 0), (n, self.runs[n].text.chars().count())));
                                ui.redraw = true;
                            }
                            "Escape" => self.sel = None,
                            _ => {}
                        }
                    }
                }
                let top = r.y - self.scroll;
                let selecting = self.ordered().is_some();
                // The places the find bar found, the one it went to stronger.
                if !self.marks.is_empty() {
                    let all = if dark { rgba(100, 80, 20, 255) } else { rgba(255, 226, 140, 255) };
                    let cur = if dark { rgba(196, 110, 20, 255) } else { rgba(255, 166, 50, 255) };
                    for (i, run) in self.runs.iter().enumerate() {
                        let y = top + run.y;
                        if y > r.y + r.h || y + run.h < r.y {
                            continue;
                        }
                        let (s0, s1) = (self.starts[i], self.starts[i] + run.text.chars().count());
                        let k = self.marks.partition_point(|m| m.1 <= s0);
                        for m in &self.marks[k..] {
                            if m.0 >= s1 {
                                break;
                            }
                            let f = if run.mono { mono } else { ui.fonts };
                            let (a, b) = (m.0.max(s0) - s0, m.1.min(s1) - s0);
                            let cut = |n: usize| run.text.char_indices().nth(n).map(|(b, _)| b).unwrap_or(run.text.len());
                            let (pa, pb) = (&run.text[..cut(a)], &run.text[..cut(b)]);
                            let xa = f.measure(pa, run.px, run.bold);
                            let xb = f.measure(pb.trim_end(), run.px, run.bold).max(xa + 2.0);
                            let rr = Rect::new(r.x + run.x + xa, y + 1.0, xb - xa, run.h - 2.0);
                            let c = if self.find_cur == Some(*m) { cur } else { all };
                            ui.c.fill(rrect(rr.x - 1.0, rr.y, rr.w + 2.0, rr.h, 3.0), &solid(c));
                        }
                    }
                }
                let mut imgs = Vec::new();
                if let Some((_, _, items)) = &self.lay {
                    for it in items {
                        match it {
                            Item::Rect(b, kind) => {
                                let rr = Rect::new(r.x + b.x, top + b.y, b.w, b.h);
                                if rr.y > r.y + r.h || rr.y + rr.h < r.y {
                                    continue;
                                }
                                let c = match kind {
                                    0 => codebg,
                                    1 => dimc,
                                    _ => line,
                                };
                                ui.c.fill(rrect(rr.x, rr.y, rr.w, rr.h, if *kind == 0 { 4.0 } else { 0.0 }), &solid(c));
                            }
                            Item::Text(p) => {
                                let y = top + p.y;
                                if y > r.y + r.h || y + p.px * 2.0 < r.y {
                                    continue;
                                }
                                let f = if p.look.code { mono } else { ui.fonts };
                                let tpx = if p.look.code { p.px * 0.92 } else { p.px };
                                let c = if p.link.is_some() { linkc } else if p.dim || p.look.italic { dimc } else { fg };
                                let x = r.x + p.x;
                                if p.look.code && p.text.trim().len() == p.text.len() || p.look.code && !p.text.trim().is_empty() {
                                    let tw = f.measure(p.text.trim_end(), tpx, false);
                                    ui.c.fill(rrect(x - 1.0, y + 2.0, tw + 2.0, p.px * 1.35, 3.0), &solid(codebg));
                                }
                                f.draw(ui.c, &p.text, x, y + p.px * 1.1, tpx, p.look.bold, c);
                                if let Some(l) = &p.link {
                                    let tw = f.measure(&p.text, tpx, p.look.bold);
                                    let inside = mx >= x && mx <= x + tw && my >= y && my <= y + p.px * 1.5;
                                    if inside {
                                        ui.c.fill(rrect(x, y + p.px * 1.3, tw, 1.0, 0.0), &solid(linkc));
                                        if hover.clicked && !selecting {
                                            click = Some(l.clone());
                                        }
                                    }
                                }
                            }
                            Item::Code(x, y, px, parts) => {
                                let y = top + y;
                                if y > r.y + r.h || y + px * 2.0 < r.y {
                                    continue;
                                }
                                let tpx = px * 0.92;
                                let mut cx = r.x + x;
                                for (t, k) in parts {
                                    let c = match k {
                                        Some(k) => {
                                            let c = syntax.and_then(|m| m.get(k).copied()).unwrap_or_else(|| crate::core::highlight::color(*k, dark));
                                            rgba(c[0], c[1], c[2], c[3])
                                        }
                                        None => fg,
                                    };
                                    mono.draw(ui.c, t, cx, y + px * 1.1, tpx, false, c);
                                    cx += mono.measure(t, tpx, false);
                                }
                            }
                            Item::Image(b, u) => imgs.push((Rect::new(r.x + b.x, top + b.y, b.w, b.h), u.clone())),
                        }
                    }
                }
                // The selection over the text.
                if let Some((lo, hi)) = self.ordered() {
                    let selc = if dark { rgba(110, 175, 255, 70) } else { rgba(0, 102, 214, 55) };
                    for i in lo.0..=hi.0.min(self.runs.len().saturating_sub(1)) {
                        let run = &self.runs[i];
                        let y = top + run.y;
                        if y > r.y + r.h || y + run.h < r.y {
                            continue;
                        }
                        let f = if run.mono { mono } else { ui.fonts };
                        let cut = |n: usize| run.text.char_indices().nth(n).map(|(b, _)| b).unwrap_or(run.text.len());
                        let a = if i == lo.0 { f.measure(&run.text[..cut(lo.1)], run.px, run.bold) } else { 0.0 };
                        let b = if i == hi.0 { f.measure(&run.text[..cut(hi.1)], run.px, run.bold) } else { f.measure(&run.text, run.px, run.bold) };
                        if b > a {
                            ui.c.fill(rrect(r.x + run.x + a, y, b - a, run.h, 0.0), &solid(selc));
                        }
                    }
                }
                // Embedded (an answer of the agent): Inserir at the left of the copy, the code at
                // the cursor of the editor.
                if self.embedded {
                    for (i, b) in &btns {
                        let bx = self.boxes[*i].0;
                        let over = mx >= r.x + bx.x && mx < r.x + bx.x + bx.w && my >= top + bx.y && my < top + bx.y + bx.h;
                        if !over {
                            continue;
                        }
                        let label = glove_config::tr!("Inserir");
                        let lw = ui.fonts.measure(label, 11.0, false) + 14.0;
                        let br = Rect::new(b.x - lw - 4.0, b.y, lw, b.h);
                        let h = ui.hit(br);
                        ui.c.fill(rrect(br.x, br.y, br.w, br.h, 5.0), &solid(if h.hover { if dark { rgba(255, 255, 255, 40) } else { rgba(0, 0, 0, 22) } } else { bg }));
                        ui.fonts.draw(ui.c, label, br.x + 7.0, br.y + 15.0, 11.0, false, if h.hover { fg } else { dimc });
                        if h.clicked {
                            insert = Some(self.boxes[*i].1.clone());
                        }
                    }
                }
                // The copy button of a code block: shown with the mouse over the block.
                for (i, b) in btns {
                    let bx = self.boxes[i].0;
                    let over = mx >= r.x + bx.x && mx < r.x + bx.x + bx.w && my >= top + bx.y && my < top + bx.y + bx.h;
                    let done = self.copied.is_some_and(|(k, t)| k == i && t.elapsed().as_secs_f32() < 1.5);
                    if !over && !done {
                        continue;
                    }
                    let h = ui.hit(b);
                    ui.c.fill(rrect(b.x, b.y, b.w, b.h, 5.0), &solid(if h.hover { if dark { rgba(255, 255, 255, 40) } else { rgba(0, 0, 0, 22) } } else { bg }));
                    let col = if h.hover { fg } else { dimc };
                    if done {
                        // A check mark, and the word beside it.
                        let (cx, cy) = (b.x + 7.0, b.y + 11.0);
                        for k in 0..4 {
                            ui.c.fill_rect(cx + k as f32, cy + k as f32 * 0.9, 1.6, 1.6, &solid(col));
                        }
                        for k in 0..7 {
                            ui.c.fill_rect(cx + 3.5 + k as f32, cy + 2.7 - k as f32 * 1.0, 1.6, 1.6, &solid(col));
                        }
                        let w = glove_config::tr!("Copiado");
                        let tw = ui.fonts.measure(w, 11.5, false);
                        ui.fonts.draw(ui.c, w, b.x - tw - 6.0, b.y + 15.0, 11.5, false, dimc);
                        ui.redraw = true;
                    } else {
                        // Two sheets, one over the other.
                        let t = 1.2;
                        let sq = |c: &mut glove_ui::paint::draw::Canvas, x: f32, y: f32, w: f32| {
                            c.fill_rect(x, y, w, t, &solid(col));
                            c.fill_rect(x, y + w - t, w, t, &solid(col));
                            c.fill_rect(x, y, t, w, &solid(col));
                            c.fill_rect(x + w - t, y, t, w, &solid(col));
                        };
                        ui.c.fill_rect(b.x + 9.0, b.y + 8.0, 9.0, 9.0, &solid(if h.hover { if dark { rgba(255, 255, 255, 40) } else { rgba(0, 0, 0, 22) } } else { bg }));
                        sq(ui.c, b.x + 6.0, b.y + 5.0, 9.0);
                        ui.c.fill_rect(b.x + 9.0, b.y + 8.0, 9.0, 9.0, &solid(if h.hover { if dark { rgba(60, 62, 66, 255) } else { rgba(226, 227, 229, 255) } } else { bg }));
                        sq(ui.c, b.x + 9.0, b.y + 8.0, 9.0);
                        ui.tooltip(b, &glove_config::tr!("Copiar o código"));
                    }
                    if h.clicked {
                        ui.copy(&self.boxes[i].1);
                        self.copied = Some((i, std::time::Instant::now()));
                        ui.redraw = true;
                    }
                }
                // The zoom: − 100% + at the bottom right, with the mouse over the text, or
                // while it is not 100% (the percentage back to 100% with a click).
                let recent = self.zoomed.is_some_and(|t| t.elapsed().as_secs_f32() < 1.5);
                if !self.embedded && (hover.hover || recent || self.zoom != 1.0) {
                    let label = format!("{}%", (self.zoom * 100.0).round() as i32);
                    let lw = ui.fonts.measure("300%", 11.5, false) + 10.0;
                    let (bw, h) = (22.0, 22.0);
                    let w = bw * 2.0 + lw;
                    let x = r.x + text_w - w - 12.0;
                    let y = r.y + r.h - h - 10.0;
                    let pill = if dark { rgba(52, 54, 58, 235) } else { rgba(255, 255, 255, 240) };
                    let edge = if dark { rgba(255, 255, 255, 30) } else { rgba(0, 0, 0, 30) };
                    ui.c.fill(rrect(x - 1.0, y - 1.0, w + 2.0, h + 2.0, 7.0), &solid(edge));
                    ui.c.fill(rrect(x, y, w, h, 6.0), &solid(pill));
                    let minus = Rect::new(x, y, bw, h);
                    let mid = Rect::new(x + bw, y, lw, h);
                    let plus = Rect::new(x + bw + lw, y, bw, h);
                    let hover_bg = if dark { rgba(255, 255, 255, 30) } else { rgba(0, 0, 0, 18) };
                    for (k, rr) in [minus, mid, plus].into_iter().enumerate() {
                        let hh = ui.hit(rr);
                        if hh.hover {
                            ui.c.fill(rrect(rr.x + 1.0, rr.y + 1.0, rr.w - 2.0, rr.h - 2.0, 5.0), &solid(hover_bg));
                        }
                        let col = if hh.hover { fg } else { dimc };
                        let (cx, cy) = (rr.x + rr.w / 2.0, rr.y + rr.h / 2.0);
                        match k {
                            0 => ui.c.fill_rect(cx - 4.5, cy - 0.6, 9.0, 1.3, &solid(col)),
                            2 => {
                                ui.c.fill_rect(cx - 4.5, cy - 0.6, 9.0, 1.3, &solid(col));
                                ui.c.fill_rect(cx - 0.65, cy - 4.5, 1.3, 9.0, &solid(col));
                            }
                            _ => {
                                let tw = ui.fonts.measure(&label, 11.5, false);
                                ui.fonts.draw(ui.c, &label, cx - tw / 2.0, cy + 4.0, 11.5, false, col);
                            }
                        }
                        let tip = match k {
                            0 => glove_config::tr!("Diminuir (Ctrl+−, Ctrl+roda)"),
                            2 => glove_config::tr!("Aumentar (Ctrl+=, Ctrl+roda)"),
                            _ => glove_config::tr!("Voltar a 100% (Ctrl+0)"),
                        };
                        ui.tooltip(rr, &tip);
                        if hh.clicked {
                            self.zoom_to(match k {
                                0 => self.zoom - 0.1,
                                2 => self.zoom + 0.1,
                                _ => 1.0,
                            });
                            ui.redraw = true;
                        }
                    }
                    if recent {
                        ui.redraw = true;
                    }
                }
                for (b, u) in imgs {
                    if b.y > r.y + r.h || b.y + b.h < r.y {
                        continue;
                    }
                    let p = self.base.join(u.split(['#', '?']).next().unwrap_or(&u));
                    let k = ui.c.scale;
                    match self.pic(&p, 0, None) {
                        Some((img, data, id)) => {
                            let (iw, ih) = (img.width() as f32 / k, img.height() as f32 / k);
                            let f = (b.w / iw).min(b.h / ih).min(1.0);
                            ui.c.draw_sprite(id, img.as_ref().as_ref(), &data, (b.x * k).round() / k, (b.y * k).round() / k, f);
                        }
                        None => ui.fonts.draw(ui.c, &format!("🖼 {u}"), b.x, b.y + 16.0, 13.0, false, dimc),
                    }
                }
            }
        }
        ui.c.set_clip(old);
        if let Some(code) = insert {
            return Some(Click::Insert(code));
        }
        let base = self.base.clone();
        click.map(|l| {
            if l.contains("://") || l.starts_with("mailto:") {
                Click::Url(l)
            } else {
                Click::File(base.join(l.split('#').next().unwrap_or(&l)))
            }
        })
    }
}

fn rasterize_svg(data: &[u8], px: u32) -> Option<Pixmap> {
    // The SVG drawn by the icons of the system (resvg), square, then trimmed of nothing.
    let dir = std::env::temp_dir().join(format!("glove-code-svg-{}.svg", std::process::id()));
    std::fs::write(&dir, data).ok()?;
    let img = glove_ui::paint::sysicons::rasterize_file(&dir, px.max(1));
    let _ = std::fs::remove_file(&dir);
    img
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_code_line_breaks_in_the_box_under_its_indent() {
        let rows = wrap_parts(vec![("    return repo.findById(id).orElseThrow();".to_string(), None)], 20);
        assert!(rows.len() > 1);
        assert!(rows.iter().all(|(i, p)| i + p.iter().map(|x| x.0.chars().count()).sum::<usize>() <= 20));
        assert_eq!(rows[1].0, 4);
        let all: String = rows.iter().flat_map(|r| r.1.iter().map(|x| x.0.clone())).collect::<Vec<_>>().join("");
        assert_eq!(all.replace(' ', ""), "returnrepo.findById(id).orElseThrow();");
    }

    #[test]
    fn two_clicks_take_the_word_and_three_the_line() {
        let mut p = Preview::new(Kind::Markdown, Path::new("/x.md"));
        let run = |x: f32, text: &str| Run { x, y: 10.0, h: 20.0, px: 14.0, mono: false, bold: false, text: text.into(), block: 0, kind: 0 };
        p.runs = vec![run(0.0, "Olá, "), run(40.0, "mundo_x "), run(90.0, "fim")];
        assert_eq!(p.word_at((1, 2)), ((1, 0), (1, 7)));
        assert_eq!(p.word_at((0, 1)), ((0, 0), (0, 3)));
        p.sel = Some(p.line_at(1));
        assert_eq!(p.selected_text().as_deref(), Some("Olá, mundo_x fim"));
    }

    #[test]
    fn the_selection_copies_lines_and_paragraphs() {
        let mut p = Preview::new(Kind::Markdown, Path::new("/x/a.md"));
        let run = |y: f32, text: &str, block: usize, kind: u8| Run { x: 0.0, y, h: 20.0, px: 14.0, mono: kind == 1, bold: false, text: text.into(), block, kind };
        p.runs = vec![run(0.0, "Um ", 0, 0), run(0.0, "texto ", 0, 0), run(20.0, "longo.", 0, 0), run(50.0, "public class A {", 1, 1), run(70.0, "    int x;", 1, 1), run(90.0, "}", 1, 1)];
        p.sel = Some(((0, 0), (5, 1)));
        assert_eq!(p.selected_text().unwrap(), "Um texto longo.\n\npublic class A {\n    int x;\n}");
        // From the middle of a line, backwards.
        p.sel = Some(((4, 6), (3, 7)));
        assert_eq!(p.selected_text().unwrap(), "class A {\n    in");
        p.sel = Some(((1, 2), (1, 2)));
        assert!(p.selected_text().is_none());
    }

    #[test]
    fn a_code_block_without_language_takes_it_from_the_code() {
        let id = |t: &str| guess_language(t).map(|l| l.id);
        assert_eq!(id("@SpringBootApplication\npublic class OrdemservicoApplication {\n    public static void main(String[] args) {\n        SpringApplication.run(OrdemservicoApplication.class, args);\n    }\n}"), Some("java"));
        assert_eq!(id("<dependency>\n  <groupId>a</groupId>\n</dependency>"), Some("xml"));
        assert_eq!(id("./mvnw spring-boot:run"), Some("shellscript"));
        assert_eq!(id("spring:\n  datasource:\n    url: jdbc:h2:mem:test"), Some("yaml"));
        assert_eq!(id("spring.datasource.url=jdbc:h2:mem:test\nserver.port=8081"), Some("ini"));
        assert_eq!(id("fn main() {\n    let x = 1;\n}"), Some("rust"));
        assert_eq!(id("def soma(a, b):\n    return a + b"), Some("python"));
        // A tree of folders, a text: no colors.
        assert_eq!(id("ordemservico/\n├── pom.xml\n└── target/      o que o Maven gera"), None);
        assert_eq!(id("Abra o projeto e rode os testes."), None);
    }

    #[test]
    fn code_blocks_take_the_colors_of_their_language() {
        assert_eq!(code_language("java").map(|l| l.id), Some("java"));
        assert_eq!(code_language("js").map(|l| l.id), Some("javascript"));
        assert_eq!(code_language("sh").map(|l| l.id), Some("shellscript"));
        assert_eq!(code_language("py").map(|l| l.id), Some("python"));
        assert!(code_language("").is_none() && code_language("nada-disso").is_none());
        let text = "public class A { // ok\n}";
        let spans = crate::core::colorizer::line_spans(text, code_language("java").unwrap());
        let parts = colored_parts("public class A { // ok", &spans[0]);
        assert_eq!(parts.iter().map(|p| p.0.as_str()).collect::<String>(), "public class A { // ok");
        assert!(parts.iter().any(|p| p.0 == "public" && p.1 == Some(HKind::Keyword)));
        assert!(parts.iter().any(|p| p.0.contains("// ok") && p.1 == Some(HKind::Comment)));
    }

    #[test]
    fn reads_the_markdown_in_blocks() {
        let b = parse("# Título\n\nUm **forte** e `código` com [link](https://x.org).\n\n- um\n- dois\n\n1. a\n2. b\n\n```rs\nfn x() {}\n```\n\n| a | b |\n|---|---|\n| 1 | 2 |\n\n> citação\n");
        assert!(matches!(&b[0], Block::Heading(1, s) if s[0].text == "Título"));
        assert!(matches!(&b[1], Block::Para(s) if s.iter().any(|x| x.look.bold && x.text == "forte") && s.iter().any(|x| x.look.code) && s.iter().any(|x| x.link.as_deref() == Some("https://x.org"))));
        assert!(matches!(&b[2], Block::Item(1, m, _) if m == "•"));
        assert!(matches!(&b[5], Block::Item(1, m, _) if m == "2."));
        assert!(b.iter().any(|x| matches!(x, Block::Code(l, c) if l == "rust" && c == "fn x() {}")) || b.iter().any(|x| matches!(x, Block::Code(_, c) if c == "fn x() {}")));
        assert!(b.iter().any(|x| matches!(x, Block::Table(t) if t.len() == 2 && t[1] == vec!["1", "2"])));
        assert!(b.iter().any(|x| matches!(x, Block::Quote(_))));
    }
}
