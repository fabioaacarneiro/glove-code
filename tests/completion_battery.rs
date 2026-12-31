//! The completion of Java with the real jdtls, as the editor ranks it: what is typed, and the
//! item that comes selected (the first of `rank_completions`). `cargo test --release --test
//! completion_battery -- --ignored --nocapture` (needs jdtls installed; the JPA cases need
//! `jakarta.persistence-api` in a Maven repository).

use glove_code::core::lsp::{self, Client, Completion, Event};
use glove_code::core::servers;
use ropey::Rope;
use glove_code::core::colorizer::Waker;
use std::path::PathBuf;
use std::time::{Duration, Instant};

fn jpa_jar() -> Option<PathBuf> {
    let homes = [std::env::var("HOME").map(PathBuf::from).unwrap_or_default(), PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../glove/target/hidden-session/sess/home")];
    for h in homes {
        let d = h.join(".m2/repository/jakarta/persistence/jakarta.persistence-api");
        for v in std::fs::read_dir(&d).into_iter().flatten().flatten() {
            let name = v.file_name().to_string_lossy().into_owned();
            let jar = v.path().join(format!("jakarta.persistence-api-{name}.jar"));
            if jar.is_file() {
                return Some(jar);
            }
        }
    }
    None
}

struct Session {
    client: Client,
    _waker: Waker,
    file: PathBuf,
    version_text: String,
}

impl Session {
    fn wait_ready(&mut self) {
        let t = Instant::now();
        while t.elapsed() < Duration::from_secs(120) {
            for e in self.client.poll() {
                if let Event::Progress { token, text: None } = &e {
                    if token == "language/status" {
                        return;
                    }
                }
            }
            std::thread::sleep(Duration::from_millis(30));
        }
        panic!("jdtls not ready");
    }

    /// The list at `ch` of the text (the whole list, asked again while it is incomplete).
    fn complete(&mut self, text: &str, ch: usize) -> (Vec<Completion>, bool) {
        if text != self.version_text {
            self.client.replace(&self.file, &Rope::from_str(text));
            self.version_text = text.to_string();
        }
        let t = Instant::now();
        loop {
            let id = self.client.completion(&self.file, ch, None);
            let t2 = Instant::now();
            while t2.elapsed() < Duration::from_secs(30) {
                for e in self.client.poll() {
                    if let Event::Completions { id: got, items, incomplete } = e {
                        if got == id && (!items.is_empty() || t.elapsed() > Duration::from_secs(20)) {
                            return (items, incomplete);
                        }
                    }
                }
                std::thread::sleep(Duration::from_millis(10));
            }
            if t.elapsed() > Duration::from_secs(60) {
                return (Vec::new(), false);
            }
        }
    }
}

fn name(c: &Completion) -> String {
    if c.filter.is_empty() { c.label.clone() } else { c.filter.clone() }
}

#[test]
#[ignore]
fn completion_battery() {
    let Some(spec) = servers::by_id("jdtls") else { return };
    if !servers::installed(spec) {
        eprintln!("jdtls not installed");
        return;
    }
    let dir = std::env::temp_dir().join(format!("gcode-complete-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("src/app")).unwrap();
    let jpa = jpa_jar();
    let lib = jpa.as_ref().map(|j| format!("\t<classpathentry kind=\"lib\" path=\"{}\"/>\n", j.display())).unwrap_or_default();
    std::fs::write(dir.join(".classpath"), format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<classpath>\n\t<classpathentry kind=\"src\" path=\"src\"/>\n\t<classpathentry kind=\"con\" path=\"org.eclipse.jdt.launching.JRE_CONTAINER\"/>\n{lib}\t<classpathentry kind=\"output\" path=\"bin\"/>\n</classpath>\n")).unwrap();
    std::fs::write(dir.join(".project"), "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<projectDescription><name>complete</name><buildSpec><buildCommand><name>org.eclipse.jdt.core.javabuilder</name></buildCommand></buildSpec><natures><nature>org.eclipse.jdt.core.javanature</nature></natures></projectDescription>\n").unwrap();
    let file = dir.join("src/app/Cliente.java");
    let base = "package app;\n\npublic class Cliente {\n    private Long id;\n\n    void run() {\n        \n    }\n}\n";
    std::fs::write(&file, base).unwrap();
    let l = servers::launch(spec, &dir).unwrap();
    let waker = Waker::new().unwrap();
    let client = Client::start(&l.program, &l.args, &dir, &l.env, l.init, l.settings, waker.handle()).unwrap();
    let mut s = Session { client, _waker: waker, file: file.clone(), version_text: base.to_string() };
    s.client.did_open(&file, "java", &Rope::from_str(base));
    s.wait_ready();
    // (where: in the method or before the class, what is typed, what should come selected).
    let mut cases: Vec<(&str, &str, &str)> = vec![
        ("body", "Str", "String"),
        ("body", "Stri", "String"),
        ("body", "Lis", "List"),
        ("body", "Arr", "ArrayList"),
        ("body", "Sys", "System"),
        ("body", "Int", "Integer"),
        ("body", "Map", "Map"),
        ("body", "Opt", "Optional"),
        ("body", "Obj", "Object"),
        ("body", "Thr", "Thread"),
        ("body", "Big", "BigDecimal"),
        ("body", "Loc", "LocalDate"),
        ("body", "LocalD", "LocalDate"),
        ("body", "Has", "HashMap"),
        ("body", "Exc", "Exception"),
    ];
    if jpa.is_some() {
        cases.extend([("class", "@Ent", "Entity"), ("class", "@Ett", "Entity"), ("class", "@Tab", "Table"), ("field", "@Id", "Id"), ("field", "@GeneratedV", "GeneratedValue"), ("field", "@Col", "Column")]);
    }
    let mut bad = Vec::new();
    for (place, typed, want) in cases {
        let text = match place {
            "body" => base.replace("        \n", &format!("        {typed}\n")),
            "class" => base.replace("public class Cliente", &format!("{typed}\npublic class Cliente")),
            _ => base.replace("    private Long id;", &format!("    {typed}\n    private Long id;")),
        };
        let offset = text.find(typed).unwrap();
        let start = text[..offset].chars().count() + typed.starts_with('@') as usize;
        let word = typed.trim_start_matches('@');
        // As the editor: asked at the first letter (then filtered here), and asked again with
        // the whole word while the list is incomplete.
        let first: String = text.chars().take(start + 1).collect::<String>() + &text.chars().skip(start + word.chars().count()).collect::<String>();
        let (mut items, incomplete) = s.complete(&first, start + 1);
        if incomplete {
            items = s.complete(&text, start + word.chars().count()).0;
        }
        let order = lsp::rank_completions(&items, word);
        let top: Vec<String> = order.iter().take(5).map(|&i| format!("{} [{}]", name(&items[i]), items[i].sort)).collect();
        let got = order.first().map(|&i| name(&items[i])).unwrap_or_default();
        let ok = got == want || got.starts_with(&format!("{want} "));
        println!("{} {typed:<12} → {got:<16} (lista {}{}): {}", if ok { "ok " } else { "ERR" }, items.len(), if incomplete { ", incompleta" } else { "" }, top.join(", "));
        if !ok {
            bad.push(format!("{typed} → {got} (queria {want})"));
        }
    }
    s.client.shutdown();
    let _ = std::fs::remove_dir_all(&dir);
    assert!(bad.is_empty(), "{bad:?}");
}
