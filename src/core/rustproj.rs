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
                "telas/principal.gform".into(),
                format!(
                    r#"<tela titulo="{title}" margem="20">
  <titulo texto="{title}"/>
  <pequeno texto="Esta tela é o arquivo telas/principal.gform: mude o XML e rode de novo."/>
  <espaco tamanho="8"/>
  <grade colunas="2" largura-rotulo="90" espaco="6">
    <rotulo texto="Nome:"/>   <campo id="nome" largura="240"/>
    <rotulo texto="E-mail:"/> <campo id="email" largura="240"/>
    <rotulo texto="Plano:"/>  <menu id="plano" itens="Grátis|Pessoal|Empresa" largura="160"/>
  </grade>
  <espaco tamanho="6"/>
  <caixa id="avisos" texto="Receber avisos" marcado="sim"/>
  <espaco tamanho="10"/>
  <rotulo id="estado" texto="" cor="tema.acento"/>
  <linha espaco="8">
    <botao id="limpar" texto="Limpar"/>
    <botao id="salvar" texto="Salvar" padrao="sim"/>
  </linha>
</tela>
"#
                ),
            ));
            out.push((
                "src/main.rs".into(),
                format!(
                    r#"//! {title}: a tela vem de telas/principal.gform (Glove Forms), e o código fala com ela
//! pelos ids.

use glove_ui::form::Form;
use glove_ui::{{run, App, Ui, WindowOptions}};

/// A tela: a do arquivo, se ele estiver ao lado (durante o desenvolvimento, mudar o XML não
/// pede compilar de novo, só rodar); senão, a que foi embutida no programa.
fn tela() -> Form {{
    let arquivo = concat!(env!("CARGO_MANIFEST_DIR"), "/telas/principal.gform");
    match Form::load(arquivo) {{
        Ok(f) => f,
        Err(e) if std::path::Path::new(arquivo).exists() => {{
            eprintln!("telas/principal.gform:{{e}}");
            std::process::exit(1);
        }}
        Err(_) => Form::parse(include_str!("../telas/principal.gform")).expect("a tela embutida"),
    }}
}}

struct {app} {{
    tela: Form,
}}

impl App for {app} {{
    fn ui(&mut self, ui: &mut Ui) {{
        self.tela.show(ui);
        if self.tela.clicked("salvar") {{
            let nome = self.tela.text("nome").trim().to_string();
            let msg = if nome.is_empty() {{ "Falta o nome.".to_string() }} else {{ format!("Salvo: {{nome}}") }};
            self.tela.set_text("estado", &msg);
        }}
        if self.tela.clicked("limpar") {{
            self.tela.set_text("nome", "");
            self.tela.set_text("email", "");
            self.tela.set_text("estado", "");
        }}
    }}
}}

fn main() {{
    let tela = tela();
    let opts = WindowOptions {{ title: tela.title().to_string(), app_id: "app.{ident}".into(), size: (440, 340), fixed: false, min_size: None }};
    if let Err(e) = run(opts, {app} {{ tela }}) {{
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
        RustKind::GloveForms => dir.join("telas/principal.gform"),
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
        let gform = std::fs::read_to_string(base.join("tela/telas/principal.gform")).unwrap();
        let f = glove_ui::form::Form::parse(&gform).unwrap();
        assert_eq!(f.title(), "Tela");
        assert!(f.node("salvar").is_some());
        assert!(create(RustKind::Bin, "prog", &base).is_err());
        std::fs::remove_dir_all(&base).unwrap();
    }
}

