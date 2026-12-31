//! New Rust projects: a program, a library, an app with a Glove window (glove-ui) or an app
//! whose screen is a Glove Forms file (`.gform`). The files are written here (no `cargo`
//! needed to create; `git init` when git is there), like `cargo new` does.

use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RustKind {
    Bin,
    Lib,
    GloveApp,
    GloveForms,
}

pub const RUST_KINDS: [RustKind; 4] = [RustKind::Bin, RustKind::Lib, RustKind::GloveApp, RustKind::GloveForms];

/// Where glove-ui comes from in a new project.
pub const GLOVE_UI_GIT: &str = "https://github.com/fabioaacarneiro/glove-ui";

/// A crate name: letters, digits, `-` and `_`, not starting with a digit, not a keyword.
pub fn valid_crate(n: &str) -> bool {
    const KEYWORDS: &[&str] = &["as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum", "extern", "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub", "ref", "return", "self", "Self", "static", "struct", "super", "trait", "true", "type", "unsafe", "use", "where", "while", "test", "core", "std"];
    !n.is_empty() && n.len() <= 64 && n.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') && !n.starts_with(|c: char| c.is_ascii_digit() || c == '-') && !KEYWORDS.contains(&n)
}

/// A title for the window from the crate name: "minha-loja" → "Minha Loja".
fn title_of(name: &str) -> String {
    name.split(['-', '_'])
        .filter(|w| !w.is_empty())
        .map(|w| {
            let mut c = w.chars();
            c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// The files of a new project: (path inside the project, content).
pub fn files(kind: RustKind, name: &str) -> Vec<(PathBuf, String)> {
    let title = title_of(name);
    let ident = name.replace('-', "_");
    let deps = match kind {
        RustKind::GloveApp | RustKind::GloveForms => format!("\n[dependencies]\nglove-ui = {{ git = \"{GLOVE_UI_GIT}\" }}\n"),
        _ => "\n[dependencies]\n".to_string(),
    };
    let cargo = format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n{deps}");
    let mut out = vec![(PathBuf::from("Cargo.toml"), cargo), (PathBuf::from(".gitignore"), "/target\n".to_string())];
    match kind {
        RustKind::Bin => out.push(("src/main.rs".into(), "fn main() {\n    println!(\"Olá, mundo!\");\n}\n".into())),
        RustKind::Lib => out.push((
            "src/lib.rs".into(),
            format!("pub fn somar(a: i32, b: i32) -> i32 {{\n    a + b\n}}\n\n#[cfg(test)]\nmod tests {{\n    use super::*;\n\n    #[test]\n    fn soma() {{\n        assert_eq!(somar(2, 2), 4);\n    }}\n}}\n"),
        )),
        RustKind::GloveApp => out.push((
            "src/main.rs".into(),
            format!(
                r#"//! {title}: uma janela do Glove (glove-ui), desenhada na GPU.

use glove_ui::{{run, App, Ui, WindowOptions}};

struct {app} {{
    nome: String,
    cliques: u32,
}}

impl App for {app} {{
    fn ui(&mut self, ui: &mut Ui) {{
        ui.heading("{title}");
        ui.space(8.0);
        ui.form_row("Seu nome:", 90.0, |ui| {{
            ui.text_field(&mut self.nome, 220.0);
        }});
        ui.space(8.0);
        if ui.default_button("Clique aqui") {{
            self.cliques += 1;
        }}
        if self.cliques > 0 {{
            let quem = if self.nome.trim().is_empty() {{ "você" }} else {{ self.nome.trim() }};
            ui.label(&format!("Olá, {{quem}}! {{}} clique(s).", self.cliques));
        }}
    }}
}}

fn main() {{
    let opts = WindowOptions {{ title: "{title}".into(), app_id: "app.{ident}".into(), size: (420, 220), fixed: false, min_size: None }};
    if let Err(e) = run(opts, {app} {{ nome: String::new(), cliques: 0 }}) {{
        eprintln!("{{e}}");
    }}
}}
"#,
                app = app_struct(name)
            ),
        )),
        RustKind::GloveForms => {
            out.push((
                "screens/main.gform".into(),
                format!(
                    r#"<!-- The screen of the app. Open it in Glove Forms (or in the Design tab of Glove Code)
     to draw it: each component is held by its anchors (top, bottom, start, end) to the
     parent or to another component, as in the ConstraintLayout of Android. -->
<screen title="{title}" width="460" height="360" min-width="360" min-height="300" padding="0">
  <!-- The menus go in the menu bar of Glove, at the top of the screen (not in the window).
       The order here is the order of the bar; a <menu> inside a <menu> is a submenu. -->
  <menubar>
    <menu title="Arquivo">
      <item id="file-save" text="Salvar" shortcut="Ctrl+S"/>
      <item id="file-clear" text="Limpar"/>
    </menu>
  </menubar>
  <!-- How the screen looks is in its style file (a small CSS): this file says where the
       components are, styles/main.css how they look. -->
  <style src="../styles/main.css"/>
  <constraints width="fill" height="fill">
    <title id="heading" text="{title}" top="parent.top" start="parent.start" margin-top="20" margin-start="20"/>
    <small id="hint" text="Esta tela é o arquivo screens/main.gform: mude e rode de novo."
           top="heading.bottom" start="parent.start" end="parent.end" width="match"
           margin-top="4" margin-start="20" margin-end="20"/>
    <label id="name-label" text="Nome:" baseline="name" start="parent.start" margin-start="20"/>
    <field id="name" top="hint.bottom" start="parent.start" end="parent.end" width="match"
           margin-top="16" margin-start="100" margin-end="20"/>
    <label id="email-label" text="E-mail:" baseline="email" start="parent.start" margin-start="20"/>
    <field id="email" top="name.bottom" start="name.start" end="parent.end" width="match" margin-top="8" margin-end="20"/>
    <checkbox id="news" text="Receber avisos" top="email.bottom" start="name.start" margin-top="12"/>
    <label id="status" text="" top="news.bottom" start="name.start" margin-top="12"/>
    <button id="clear" text="Limpar" bottom="parent.bottom" end="save.start" margin-end="8" margin-bottom="20"/>
    <button id="save" text="Salvar" default="yes" bottom="parent.bottom" end="parent.end" margin-end="20" margin-bottom="20"/>
  </constraints>
</screen>
"#
                ),
            ));
            out.push((
                "styles/main.css".into(),
                format!(
                    "{}\n/* The message after Salvar: in the accent of the theme, in bold. */\n#status {{ color: theme.accent; font-weight: bold; }}\n",
                    crate::core::gform::style_base("screens/main.gform")
                ),
            ));
            out.push((
                "src/main.rs".into(),
                format!(
                    r#"//! {title}: the screen comes from screens/main.gform (Glove Forms), its look from
//! styles/main.css, and the code talks to the screen by the ids of its components.

use glove_ui::form::Form;
use glove_ui::{{run, App, Menu, Ui, WindowOptions}};

/// The screen: the file's, if it is beside the program (while developing, changing the XML or
/// the style needs no build, only a new run); otherwise the one built into the program, with
/// its style.
fn screen() -> Form {{
    let file = concat!(env!("CARGO_MANIFEST_DIR"), "/screens/main.gform");
    match Form::load(file) {{
        Ok(f) => f,
        Err(e) if std::path::Path::new(file).exists() => {{
            eprintln!("screens/main.gform:{{e}}");
            std::process::exit(1);
        }}
        Err(_) => Form::parse_with(
            include_str!("../screens/main.gform"),
            &[("../styles/main.css", include_str!("../styles/main.css"))],
        )
        .expect("the built-in screen"),
    }}
}}

struct {app} {{
    screen: Form,
}}

impl App for {app} {{
    fn ui(&mut self, ui: &mut Ui) {{
        self.screen.show(ui);
        // The button and the item of the menu (or its shortcut) do the same.
        if self.screen.clicked("save") || self.screen.clicked("file-save") {{
            let name = self.screen.text("name").trim().to_string();
            let msg = if name.is_empty() {{ "Falta o nome.".to_string() }} else {{ format!("Salvo: {{name}}") }};
            self.screen.set_text("status", &msg);
        }}
        if self.screen.clicked("clear") || self.screen.clicked("file-clear") {{
            self.screen.set_text("name", "");
            self.screen.set_text("email", "");
            self.screen.set_text("status", "");
        }}
    }}

    /// The menus of the screen, for the menu bar of Glove.
    fn menus(&self) -> Vec<Menu> {{
        self.screen.menus()
    }}
}}

fn main() {{
    let screen = screen();
    // The window the <screen> asks for: its size, its minimum and whether it can be resized.
    let win = screen.window();
    let size = win.size.map_or((460, 360), |(w, h)| (w as u32, h as u32));
    let min_size = win.min.map(|(w, h)| (w as u32, h as u32));
    let opts = WindowOptions {{ title: screen.title().to_string(), app_id: "app.{ident}".into(), size, fixed: !win.resizable, min_size }};
    if let Err(e) = run(opts, {app} {{ screen }}) {{
        eprintln!("{{e}}");
    }}
}}
"#,
                    app = app_struct(name)
                ),
            ));
        }
    }
    out
}

/// The struct of the app: the name in CamelCase ("minha-loja" → "MinhaLoja").
fn app_struct(name: &str) -> String {
    let s: String = title_of(name).split(' ').collect();
    if s.is_empty() || s.starts_with(|c: char| c.is_ascii_digit()) { "Aplicativo".into() } else { s }
}

/// Creates the project in `parent/name`; returns the folder and the file to open.
pub fn create(kind: RustKind, name: &str, parent: &Path) -> Result<(PathBuf, PathBuf), String> {
    if !valid_crate(name) {
        return Err(glove_ui::tr!("O nome de um projeto Rust só pode ter letras, números, - e _, e não pode começar com número.").to_string());
    }
    let dir = parent.join(name);
    if dir.exists() && std::fs::read_dir(&dir).map(|mut d| d.next().is_some()).unwrap_or(true) {
        return Err(glove_ui::tr!("Já existe uma pasta {} com arquivos: escolha outro nome.", name).to_string());
    }
    for (rel, text) in files(kind, name) {
        let p = dir.join(&rel);
        if let Some(d) = p.parent() {
            std::fs::create_dir_all(d).map_err(|e| format!("{}: {e}", d.display()))?;
        }
        std::fs::write(&p, text).map_err(|e| format!("{}: {e}", p.display()))?;
    }
    // A repository, like cargo new (without git, the project is created all the same).
    let _ = std::process::Command::new("git").arg("init").arg("-q").current_dir(&dir).status();
    let open = match kind {
        RustKind::GloveForms => dir.join("screens/main.gform"),
        RustKind::Lib => dir.join("src/lib.rs"),
        _ => dir.join("src/main.rs"),
    };
    Ok((dir, open))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn os_nomes() {
        assert!(valid_crate("minha-loja"));
        assert!(valid_crate("app_2"));
        assert!(!valid_crate("2app"));
        assert!(!valid_crate("minha loja"));
        assert!(!valid_crate("fn"));
        assert_eq!(app_struct("minha-loja"), "MinhaLoja");
        assert_eq!(title_of("minha_loja"), "Minha Loja");
    }

    #[test]
    fn cria_os_quatro() {
        let base = std::env::temp_dir().join(format!("gcode-rust-{}", std::process::id()));
        for (k, n) in RUST_KINDS.iter().zip(["prog", "bib", "janela", "tela"]) {
            let (dir, open) = create(*k, n, &base).unwrap();
            assert!(dir.join("Cargo.toml").is_file());
            assert!(open.is_file(), "{open:?}");
        }
        // A tela gerada abre no Glove Forms do glove-ui.
        // With its style file, linked.
        let f = glove_ui::form::Form::load(base.join("tela/screens/main.gform")).unwrap();
        assert_eq!(f.style_files(), [base.join("tela/screens/../styles/main.css")]);
        assert_eq!(f.title(), "Tela");
        assert!(f.node("save").is_some());
        assert!(f.build_problems().is_empty(), "{:?}", f.build_problems());
        // Its menus go to the bar of Glove, without a fault.
        assert_eq!(f.menus().len(), 1);
        assert!(f.menu_problems().is_empty(), "{:?}", f.menu_problems());
        assert_eq!(f.window().min, Some((360.0, 300.0)));
        assert!(create(RustKind::Bin, "prog", &base).is_err());
        std::fs::remove_dir_all(&base).unwrap();
    }
}

