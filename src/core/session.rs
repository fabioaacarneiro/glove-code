//! Estado do Glove Code guardado entre uma vez e outra: o projeto aberto, os arquivos
//! das abas e a aba escolhida. Aberto sem argumentos, o Code volta como estava
//! (reabrir o projeto da última vez, E11).
//!
//! Fica em `~/.local/state/glove/code-session.toml` (respeitando `XDG_STATE_HOME`).

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Session {
    pub root: Option<PathBuf>,
    pub files: Vec<PathBuf>,
    pub current: usize,
    /// Pastas abertas na gaveta.
    pub expanded: Vec<PathBuf>,
    /// Os projetos da janela (com mais de um; o primeiro é o `root`).
    pub roots: Vec<PathBuf>,
}

/// `~/.local/state/glove/code-session.toml`.
pub fn path() -> Option<PathBuf> {
    let base = std::env::var_os("XDG_STATE_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local").join("state")))?;
    Some(base.join("glove").join("code-session.toml"))
}

impl Session {
    pub fn load() -> Option<Self> {
        Self::load_from(&path()?)
    }

    /// Lê a sessão, sem os arquivos e pastas que não existem mais.
    pub fn load_from(file: &Path) -> Option<Self> {
        let mut s: Session = toml::from_str(&std::fs::read_to_string(file).ok()?).ok()?;
        let cur = s.files.get(s.current).cloned();
        s.files.retain(|f| f.is_file());
        s.current = cur.and_then(|c| s.files.iter().position(|f| *f == c)).unwrap_or(0);
        s.root = s.root.filter(|r| r.is_dir());
        s.roots.retain(|r| r.is_dir());
        s.expanded.retain(|d| d.is_dir());
        Some(s)
    }

    pub fn save(&self) -> std::io::Result<()> {
        self.save_to(&path().ok_or_else(|| std::io::Error::other("sem pasta de estado"))?)
    }

    pub fn save_to(&self, file: &Path) -> std::io::Result<()> {
        if let Some(dir) = file.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let text = toml::to_string(self).map_err(std::io::Error::other)?;
        super::write_atomic(file, text.as_bytes())
    }
}

/// How a project was left, to open the same way: the files of the tabs (the cursor, the
/// scroll and the preview of each), the groups of the split and which one had the keyboard,
/// and the folders open in the tree. One file for each project, in
/// `~/.local/state/glove/code-projects/`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ProjectState {
    pub files: Vec<OpenFile>,
    /// The tab shown (an index into `files`).
    pub current: usize,
    /// The groups side by side (indexes into `files`); None, one group with all.
    pub layout: Option<Layout>,
    /// The group with the keyboard: its place among the groups of `layout`, left to right.
    pub focus: usize,
    pub expanded: Vec<PathBuf>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OpenFile {
    pub path: PathBuf,
    /// The cursor (chars from the start).
    pub cursor: usize,
    /// The scroll of the text (pixels).
    pub scroll: f32,
    /// The preview of a Markdown or an SVG: Some(true) alone in the place of the text,
    /// Some(false) beside it.
    pub preview: Option<bool>,
    /// The place of the preview: the text at its top (an offset of the preview's text) and
    /// its distance from the top of the view.
    pub preview_at: Option<(usize, f32)>,
    /// The zoom of the preview of a Markdown (0: the normal one).
    pub preview_zoom: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Layout {
    Group { files: Vec<usize>, active: usize },
    /// `row`: side by side (else one over the other); `ratio`: the share of `a`.
    Split { row: bool, ratio: f32, a: Box<Layout>, b: Box<Layout> },
}

/// The file of a project's state: its name and a hash of its path (two projects of the same
/// name apart).
fn project_path(root: &Path) -> Option<PathBuf> {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in root.as_os_str().as_encoded_bytes() {
        h = (h ^ *b as u64).wrapping_mul(0x0100_0000_01b3);
    }
    let name: String = root.file_name().map(|n| n.to_string_lossy().chars().map(|c| if c.is_alphanumeric() || c == '-' || c == '_' { c } else { '_' }).collect()).unwrap_or_default();
    Some(path()?.with_file_name("code-projects").join(format!("{name}-{h:016x}.json")))
}

impl ProjectState {
    pub fn load(root: &Path) -> Option<Self> {
        Self::load_from(&project_path(root)?)
    }

    pub fn load_from(file: &Path) -> Option<Self> {
        let mut s: ProjectState = serde_json::from_str(&std::fs::read_to_string(file).ok()?).ok()?;
        s.expanded.retain(|d| d.is_dir());
        Some(s)
    }

    pub fn save(&self, root: &Path) -> std::io::Result<()> {
        self.save_to(&project_path(root).ok_or_else(|| std::io::Error::other("sem pasta de estado"))?)
    }

    pub fn save_to(&self, file: &Path) -> std::io::Result<()> {
        if let Some(dir) = file.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let text = serde_json::to_string_pretty(self).map_err(std::io::Error::other)?;
        super::write_atomic(file, text.as_bytes())
    }
}

/// `~/.local/state/glove/code-recent.toml`: os projetos abertos por último.
fn recent_path() -> Option<PathBuf> {
    Some(path()?.with_file_name("code-recent.toml"))
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
struct Recent {
    projects: Vec<PathBuf>,
}

/// Os projetos abertos por último (o mais novo primeiro), só os que ainda existem.
pub fn recent_projects() -> Vec<PathBuf> {
    let Some(p) = recent_path() else { return Vec::new() };
    let r: Recent = std::fs::read_to_string(p).ok().and_then(|t| toml::from_str(&t).ok()).unwrap_or_default();
    r.projects.into_iter().filter(|p| p.is_dir()).collect()
}

/// Põe o projeto no começo da lista (no máximo 15).
pub fn remember_project(project: &Path) {
    let Some(file) = recent_path() else { return };
    let mut list = recent_projects();
    list.retain(|p| p != project);
    list.insert(0, project.to_path_buf());
    list.truncate(15);
    if let Ok(text) = toml::to_string(&Recent { projects: list }) {
        if let Some(d) = file.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        let _ = super::write_atomic(&file, text.as_bytes());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guarda_e_volta_sem_o_que_sumiu() {
        let dir = std::env::temp_dir().join(format!("glove-code-sessao-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("proj/src")).unwrap();
        std::fs::write(dir.join("proj/a.rs"), "").unwrap();
        std::fs::write(dir.join("proj/b.rs"), "").unwrap();
        let s = Session {
            root: Some(dir.join("proj")),
            files: vec![dir.join("proj/a.rs"), dir.join("proj/sumiu.rs"), dir.join("proj/b.rs")],
            current: 2,
            expanded: vec![dir.join("proj/src"), dir.join("proj/nada")],
            roots: Vec::new(),
        };
        let file = dir.join("estado/code-session.toml");
        s.save_to(&file).unwrap();
        let back = Session::load_from(&file).unwrap();
        assert_eq!(back.files, vec![dir.join("proj/a.rs"), dir.join("proj/b.rs")]);
        // A aba escolhida continua sendo o b.rs.
        assert_eq!(back.current, 1);
        assert_eq!(back.expanded, vec![dir.join("proj/src")]);
        assert_eq!(back.root, Some(dir.join("proj")));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_state_of_a_project_comes_back() {
        let dir = std::env::temp_dir().join(format!("glove-code-projeto-{}", std::process::id()));
        let st = ProjectState {
            files: vec![OpenFile { path: dir.join("a.rs"), cursor: 12, scroll: 40.0, ..Default::default() }, OpenFile { path: dir.join("README.md"), cursor: 0, scroll: 0.0, preview: Some(true), preview_at: Some((4210, -12.0)), preview_zoom: 1.2 }],
            current: 1,
            layout: Some(Layout::Split { row: true, ratio: 0.4, a: Box::new(Layout::Group { files: vec![0], active: 0 }), b: Box::new(Layout::Group { files: vec![1], active: 0 }) }),
            focus: 1,
            expanded: Vec::new(),
        };
        let file = dir.join("p.json");
        st.save_to(&file).unwrap();
        assert_eq!(ProjectState::load_from(&file).unwrap(), st);
        // Two projects of the same name, two files.
        assert_ne!(project_path(Path::new("/a/app")), project_path(Path::new("/b/app")));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
