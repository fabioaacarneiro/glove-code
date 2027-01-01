//! The documentation of the language servers in Portuguese or Spanish (`"docs_language"`), on
//! this computer and offline: `glove-translate` (Bergamot, the engine of the translations of
//! Firefox; its own package) with the models of Firefox, downloaded once from the server of
//! Mozilla and checked by their SHA-256.
//!
//! Only the prose is translated: the code (the blocks, and what is between backticks), the name
//! at the start of an item (a parameter) and the links stay as they are, and the known labels
//! (Parameters, Returns…) come from a table. The translations are kept on the disk, so the same
//! documentation is translated once; until one is ready, the original is shown.

use super::colorizer::WakeHandle;
use glove_config::tr;
use std::collections::{HashMap, HashSet};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc::{channel, Receiver, Sender};

/// The languages the documentation can be translated to: (key in the settings, name).
pub const LANGUAGES: [(&str, &str); 2] = [("pt", "Português"), ("es", "Español")];

/// A file of a model: its name in the folder, its place on the server of Mozilla, its SHA-256
/// and its size.
struct Part {
    name: &'static str,
    at: &'static str,
    sha: &'static str,
    size: u64,
}

const CDN: &str = "https://firefox-settings-attachments.cdn.mozilla.net/main-workspace/translations-models/";

/// The models of Firefox 2.1 (base-memory), English to Portuguese and to Spanish.
fn parts(lang: &str) -> &'static [Part] {
    match lang {
        "pt" => &[
            Part { name: "model.bin", at: "357d1004-e004-4f93-bbb5-b6b90641e9b4.bin", sha: "07892fd2544ee79dcb643615d8f2debb9793fae16842e87c328e27a3dd26a770", size: 31561787 },
            Part { name: "lex.bin", at: "c4192576-e76a-4edc-9346-1f90af10f6ae.bin", sha: "ccb4c31c9e1899d77a200e71a86958e6ef6c8649627d0bbf3f873b57d9f236bd", size: 3970340 },
            Part { name: "vocab.spm", at: "e5688e52-a5c1-458b-9dbb-459fdcec0b7d.spm", sha: "d9f46182823d5bbc84201252b2dfcac28f63e561f0ec827ed858f241864c9def", size: 816726 },
        ],
        "es" => &[
            Part { name: "model.bin", at: "a4ba0e94-16de-4058-9a44-5bbbbb3c8640.bin", sha: "3b1c399511c01c84c36fae5c0524df44096288efdc8236e182b5c97d7ad2244c", size: 31561787 },
            Part { name: "lex.bin", at: "1834a61e-0331-4c4a-bbc0-dda02afa8188.bin", sha: "7d51237c0a07027dcd61643cfbbb0f8c48597d19907ef53d2cae9d6bec2cf25c", size: 4198436 },
            Part { name: "vocab.spm", at: "170634fd-511a-4a28-b723-0a1025c67feb.spm", sha: "5ae254fa9b15aa182e70fd2a6186b1333c63a29a48043a9224c6aa4fcac058ad", size: 816054 },
        ],
        _ => &[],
    }
}

fn home() -> PathBuf {
    PathBuf::from(std::env::var_os("HOME").unwrap_or_default())
}

fn models_dir(lang: &str) -> PathBuf {
    std::env::var_os("XDG_DATA_HOME").map(PathBuf::from).unwrap_or_else(|| home().join(".local/share")).join("glove/code/translate").join(format!("en-{lang}"))
}

fn cache_file(lang: &str) -> PathBuf {
    super::servers::cache_dir().join(format!("translations-{lang}.tsv"))
}

/// The program: `GLOVE_TRANSLATE` (to try a build), else the one of the package.
fn program() -> Option<PathBuf> {
    if let Some(p) = std::env::var_os("GLOVE_TRANSLATE").map(PathBuf::from).filter(|p| p.is_file()) {
        return Some(p);
    }
    std::env::var_os("PATH").and_then(|path| std::env::split_paths(&path).map(|d| d.join("glove-translate")).find(|p| p.is_file()))
}

/// One line in the protocol of glove-translate (a line break `\n`, a backslash `\\`).
fn escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('\n', "\\n")
}

fn unescape(s: &str) -> String {
    let mut o = String::new();
    let mut it = s.chars();
    while let Some(c) = it.next() {
        if c == '\\' {
            match it.next() {
                Some('n') => o.push('\n'),
                Some(x) => o.push(x),
                None => o.push('\\'),
            }
        } else {
            o.push(c);
        }
    }
    o
}

/// The labels of the documentation (Javadoc, rustdoc, TSDoc, docstrings…), in a table: the
/// model translates a word alone badly.
fn label(s: &str, lang: &str) -> Option<String> {
    let t = s.trim();
    let (word, colon) = match t.strip_suffix(':') {
        Some(w) => (w.trim(), ":"),
        None => (t, ""),
    };
    let pt = |w: &str| -> Option<(&str, &str)> {
        Some(match w.to_ascii_lowercase().as_str() {
            "parameters" | "params" | "arguments" | "args" => ("Parâmetros", "Parámetros"),
            "type parameters" => ("Parâmetros de tipo", "Parámetros de tipo"),
            "returns" | "return" => ("Retorna", "Devuelve"),
            "throws" | "raises" | "exceptions" => ("Lança", "Lanza"),
            "errors" => ("Erros", "Errores"),
            "panics" => ("Pânicos", "Pánicos"),
            "safety" => ("Segurança", "Seguridad"),
            "examples" => ("Exemplos", "Ejemplos"),
            "example" => ("Exemplo", "Ejemplo"),
            "see also" | "see" => ("Veja também", "Véase también"),
            "since" => ("Desde", "Desde"),
            "deprecated" => ("Obsoleto", "Obsoleto"),
            "author" | "authors" => ("Autor", "Autor"),
            "note" => ("Nota", "Nota"),
            "notes" => ("Notas", "Notas"),
            "overrides" => ("Sobrescreve", "Sobrescribe"),
            "specified by" => ("Especificado por", "Especificado por"),
            "implementation note" => ("Nota de implementação", "Nota de implementación"),
            "api note" => ("Nota da API", "Nota de la API"),
            _ => return None,
        })
    };
    let (p, e) = pt(word)?;
    Some(format!("{}{colon}", if lang == "es" { e } else { p }))
}

/// A line of prose split in what stays (the bullet of an item and, after it, a name in
/// backticks with its separator) and what is translated.
pub fn split(line: &str) -> (String, String) {
    let mut keep = String::new();
    let mut rest = line;
    if let Some(r) = rest.strip_prefix("• ") {
        keep.push_str("• ");
        rest = r;
    }
    if let Some(r) = rest.strip_prefix('`') {
        if let Some(end) = r.find('`') {
            let name = &r[..end];
            let after = &r[end + 1..];
            let sep = [" - ", " – ", " — ", ": ", " "].iter().find(|s| after.starts_with(**s)).copied().unwrap_or("");
            keep.push_str(&format!("`{name}`{sep}"));
            rest = &after[sep.len()..];
        }
    }
    (keep, rest.to_string())
}

/// Worth the model: some words (not code, a path, a number or a symbol alone).
fn worth(s: &str) -> bool {
    let words = s.split_whitespace().filter(|w| w.chars().filter(|c| c.is_alphabetic()).count() >= 2).count();
    words >= 1 && s.chars().any(|c| c.is_alphabetic())
}

enum Msg {
    Done(String, String),
    Status(String),
}

/// The translator of the documentation: the one of the language in the settings, started when
/// a first documentation asks for it.
#[derive(Default)]
pub struct Docs {
    lang: String,
    wake: Option<WakeHandle>,
    jobs: Option<Sender<String>>,
    done: Option<Receiver<Msg>>,
    /// The translations (the line as sent → the translation), from the disk and of this run.
    cache: HashMap<String, String>,
    asked: HashSet<String>,
    /// What the translator is doing, for the settings (downloading, ready, a fault).
    pub status: String,
    /// It could not start (no program, no model): the original is shown.
    pub failed: bool,
}

impl Docs {
    pub fn new(wake: WakeHandle) -> Self {
        Docs { wake: Some(wake), ..Default::default() }
    }

    /// The language of the settings: another one starts again (its cache read from the disk).
    pub fn set_lang(&mut self, lang: &str) {
        if self.lang == lang {
            return;
        }
        *self = Docs { wake: self.wake.take(), lang: lang.to_string(), ..Default::default() };
        if let Ok(s) = std::fs::read_to_string(cache_file(lang)) {
            for l in s.lines() {
                if let Some((a, b)) = l.split_once('\t') {
                    self.cache.insert(unescape(a), unescape(b));
                }
            }
        }
    }

    pub fn lang(&self) -> &str {
        &self.lang
    }

    /// The answers that came. True when something new came (a redraw).
    pub fn poll(&mut self) -> bool {
        let Some(rx) = &self.done else { return false };
        let mut new = false;
        let mut keep = Vec::new();
        while let Ok(m) = rx.try_recv() {
            match m {
                Msg::Done(a, b) => {
                    keep.push(format!("{}\t{}\n", escape(&a).replace('\t', " "), escape(&b).replace('\t', " ")));
                    self.cache.insert(a, b);
                }
                Msg::Status(s) => {
                    self.failed = s.starts_with('!');
                    self.status = s.trim_start_matches('!').to_string();
                }
            }
            new = true;
        }
        if !keep.is_empty() {
            let f = cache_file(&self.lang);
            let _ = std::fs::create_dir_all(f.parent().unwrap_or(Path::new("/")));
            if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(f) {
                let _ = f.write_all(keep.concat().as_bytes());
            }
        }
        new
    }

    /// A line of prose translated (the backticks still there), or None while it is not ready
    /// (it is asked for).
    fn line(&mut self, s: &str) -> Option<String> {
        if let Some(l) = label(s, &self.lang) {
            return Some(l);
        }
        let (keep, prose) = split(s);
        // A label in bold as an item of its own (`• **Parameters:**`): from the table too.
        if prose.trim().is_empty() {
            let name = keep.trim_start_matches("• ").trim().trim_matches('`');
            if let Some(l) = label(name, &self.lang) {
                return Some(format!("{}{l}", if keep.starts_with("• ") { "• " } else { "" }));
            }
        }
        if !worth(&prose) {
            return Some(s.to_string());
        }
        if let Some(t) = self.cache.get(&prose) {
            return Some(format!("{keep}{t}"));
        }
        if self.failed {
            return Some(s.to_string());
        }
        if self.asked.insert(prose.clone()) {
            self.start();
            if let Some(tx) = &self.jobs {
                let _ = tx.send(prose);
            }
        }
        None
    }

    /// The lines of a documentation (from `md_lines` with the backticks kept): all translated,
    /// or None while one of them is not ready.
    pub fn lines(&mut self, lines: &[(String, bool)]) -> Option<Vec<(String, bool)>> {
        let mut out = Vec::with_capacity(lines.len());
        let mut ready = true;
        for (l, code) in lines {
            if *code || l.trim().is_empty() {
                out.push((l.clone(), *code));
                continue;
            }
            match self.line(l) {
                Some(t) => out.push((t, false)),
                None => ready = false,
            }
        }
        ready.then_some(out)
    }

    /// The worker: the model downloaded if missing, then glove-translate started; it answers
    /// the lines one by one.
    fn start(&mut self) {
        if self.jobs.is_some() || self.lang.is_empty() {
            return;
        }
        let (tx, jobs) = channel::<String>();
        let (done_tx, done) = channel::<Msg>();
        self.jobs = Some(tx);
        self.done = Some(done);
        let lang = self.lang.clone();
        let wake = self.wake.clone();
        std::thread::Builder::new()
            .name("translate".into())
            .spawn(move || {
                let say = |m: Msg| {
                    let _ = done_tx.send(m);
                    if let Some(w) = &wake {
                        w.wake();
                    }
                };
                let Some(prog) = program() else {
                    say(Msg::Status(format!("!{}", tr!("Falta o pacote glove-translate (sudo apt install glove-translate)."))));
                    return;
                };
                let dir = models_dir(&lang);
                if let Err(e) = fetch(&lang, &dir, &|s| say(Msg::Status(s))) {
                    say(Msg::Status(format!("!{}", tr!("Não deu para baixar o modelo de tradução: {}", e))));
                    return;
                }
                let child = Command::new(prog).arg(&dir).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn();
                let Ok(mut child) = child else {
                    say(Msg::Status(format!("!{}", tr!("O tradutor não abriu."))));
                    return;
                };
                let (Some(mut stdin), Some(stdout)) = (child.stdin.take(), child.stdout.take()) else { return };
                let mut out = BufReader::new(stdout);
                let mut l = String::new();
                if out.read_line(&mut l).unwrap_or(0) == 0 || l.trim() != "ready" {
                    say(Msg::Status(format!("!{}", tr!("O tradutor não abriu."))));
                    return;
                }
                say(Msg::Status(tr!("Pronto.").to_string()));
                for job in jobs {
                    if writeln!(stdin, "{}", escape(&job)).and_then(|_| stdin.flush()).is_err() {
                        say(Msg::Status(format!("!{}", tr!("O tradutor parou."))));
                        return;
                    }
                    l.clear();
                    if out.read_line(&mut l).unwrap_or(0) == 0 {
                        say(Msg::Status(format!("!{}", tr!("O tradutor parou."))));
                        return;
                    }
                    say(Msg::Done(job, unescape(l.trim_end_matches('\n'))));
                }
                let _ = child.kill();
                let _ = child.wait();
            })
            .ok();
    }
}

/// The model in the folder, downloaded and checked when a file is missing or not whole.
fn fetch(lang: &str, dir: &Path, say: &dyn Fn(String)) -> Result<(), String> {
    let parts = parts(lang);
    if parts.is_empty() {
        return Err(lang.to_string());
    }
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    for p in parts {
        let file = dir.join(p.name);
        if std::fs::metadata(&file).is_ok_and(|m| m.len() == p.size) {
            continue;
        }
        say(tr!("Baixando o modelo de tradução ({} MB)…", parts.iter().map(|p| p.size).sum::<u64>() / 1_000_000).to_string());
        let part = dir.join(format!("{}.part", p.name));
        let st = Command::new("curl").args(["-fsSL", "--max-time", "900", "-o"]).arg(&part).arg(format!("{CDN}{}", p.at)).status().map_err(|e| e.to_string())?;
        if !st.success() {
            let _ = std::fs::remove_file(&part);
            return Err(tr!("sem conexão com o servidor da Mozilla").to_string());
        }
        let sum = Command::new("sha256sum").arg(&part).output().map_err(|e| e.to_string())?;
        if !String::from_utf8_lossy(&sum.stdout).starts_with(p.sha) {
            let _ = std::fs::remove_file(&part);
            return Err(tr!("o arquivo baixado não confere").to_string());
        }
        std::fs::rename(&part, &file).map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_stays_and_what_is_translated() {
        assert_eq!(split("• `format` A format string"), ("• `format` ".into(), "A format string".into()));
        assert_eq!(split("• `args` - Arguments referenced"), ("• `args` - ".into(), "Arguments referenced".into()));
        assert_eq!(split("Returns the `size` of it."), (String::new(), "Returns the `size` of it.".into()));
        assert_eq!(label("Parameters:", "pt").as_deref(), Some("Parâmetros:"));
        assert_eq!(label("Returns", "es").as_deref(), Some("Devuelve"));
        assert!(label("Returns the size", "pt").is_none());
        assert!(!worth("`x`"));
        assert!(!worth("42"));
        assert!(worth("Returns the size"));
        assert_eq!(unescape(&escape("a\\b\nc")), "a\\b\nc");
    }

    #[test]
    fn the_lines_wait_for_the_translation() {
        let mut d = Docs { lang: "pt".into(), failed: false, ..Default::default() };
        d.cache.insert("A format string".into(), "Uma string de formato".into());
        let lines = vec![("Parameters:".to_string(), false), ("• `format` A format string".to_string(), false), ("String.format(x)".to_string(), true)];
        let out = d.lines(&lines).unwrap();
        assert_eq!(out[0].0, "Parâmetros:");
        assert_eq!(out[1].0, "• `format` Uma string de formato");
        assert_eq!(out[2], ("String.format(x)".to_string(), true));
        // A line not in the cache: not ready (it is asked for; here no worker, no language
        // model: it fails and the original is shown the next time).
        d.failed = true;
        let out = d.lines(&[("Something new here".to_string(), false)]).unwrap();
        assert_eq!(out[0].0, "Something new here");
    }
}
