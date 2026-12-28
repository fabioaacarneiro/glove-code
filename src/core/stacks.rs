//! The languages of New Project and the back-ends of each: what is installed (only those are
//! offered), and for each framework the files of a project that answers `GET /api/hello` on
//! the port 8080, the command that sets it up (in the terminal) and the one that runs it.
//!
//! A full stack is one of these in `backend/` and a front-end (web.rs) in `frontend/`, the
//! development server of the front-end passing `/api` on to the back-end.

use glove_config::tr;
use std::path::{Path, PathBuf};

/// The port of every back-end (the proxy of the front-ends points there).
pub const API_PORT: u16 = 8080;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    Java,
    Js,
    Go,
    Rust,
    Python,
    Php,
    Ruby,
}

pub const LANGS: [Lang; 7] = [Lang::Java, Lang::Js, Lang::Go, Lang::Rust, Lang::Python, Lang::Php, Lang::Ruby];

/// A program in the PATH (or in the folder of the user's cargo).
pub fn has_program(name: &str) -> bool {
    let home = std::env::var_os("HOME").map(PathBuf::from);
    let extra = home.iter().flat_map(|h| [h.join(".cargo/bin"), h.join("go/bin"), h.join(".local/bin")]);
    std::env::var_os("PATH").map(|p| std::env::split_paths(&p).collect::<Vec<_>>()).unwrap_or_default().into_iter().chain(extra).any(|d| d.join(name).is_file())
}

impl Lang {
    pub fn name(self) -> &'static str {
        match self {
            Lang::Java => "Java",
            Lang::Js => "JavaScript",
            Lang::Go => "Go",
            Lang::Rust => "Rust",
            Lang::Python => "Python",
            Lang::Php => "PHP",
            Lang::Ruby => "Ruby",
        }
    }

    pub fn note(self) -> &'static str {
        match self {
            Lang::Java => tr!("Java, Maven, Gradle, Spring Boot, full stack."),
            Lang::Js => tr!("Front-end, back-end (Express, NestJS, Fastify), full stack."),
            Lang::Go => tr!("Programa, API (net/http, Gin, Echo, Fiber), full stack."),
            Lang::Rust => tr!("Programa, biblioteca, apps do Glove, API, full stack."),
            Lang::Python => tr!("Script, API (FastAPI, Flask, Django), full stack."),
            Lang::Php => tr!("Script, API (PHP puro, Slim), full stack."),
            Lang::Ruby => tr!("Script, API (Sinatra), full stack."),
        }
    }

    /// The tool that says the language is installed.
    fn program(self) -> &'static str {
        match self {
            Lang::Java => "javac",
            Lang::Js => "node",
            Lang::Go => "go",
            Lang::Rust => "cargo",
            Lang::Python => "python3",
            Lang::Php => "php",
            Lang::Ruby => "ruby",
        }
    }

    pub fn installed(self) -> bool {
        has_program(self.program())
    }

    /// Its back-ends, in the order of the menu.
    pub fn backs(self) -> &'static [Back] {
        match self {
            Lang::Java => &[],
            Lang::Js => &[Back::Express, Back::Nest, Back::Fastify],
            Lang::Go => &[Back::GoHttp, Back::Gin, Back::Echo, Back::Fiber],
            Lang::Rust => &[Back::Axum, Back::Actix],
            Lang::Python => &[Back::FastApi, Back::Flask, Back::Django],
            Lang::Php => &[Back::PhpApi, Back::Slim],
            Lang::Ruby => &[Back::Sinatra],
        }
    }

    /// What is missing to make its projects (None: nothing).
    pub fn missing(self) -> Option<&'static str> {
        match self {
            Lang::Python if !python_venv() => Some(tr!("Falta o python3-venv (o ambiente de cada projeto).")),
            Lang::Php if !has_program("composer") => Some(tr!("Falta o Composer (para o Slim).")),
            Lang::Ruby if !has_program("bundle") => Some(tr!("Falta o Bundler (para o Sinatra).")),
            _ => None,
        }
    }
}

/// The venv of Python works (Debian puts ensurepip in python3-venv).
fn python_venv() -> bool {
    std::process::Command::new("python3").args(["-c", "import venv, ensurepip"]).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).status().is_ok_and(|s| s.success())
}

/// The languages installed now, in the order of LANGS.
pub fn installed() -> Vec<Lang> {
    LANGS.iter().copied().filter(|l| l.installed()).collect()
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Back {
    Express,
    Nest,
    Fastify,
    GoHttp,
    Gin,
    Echo,
    Fiber,
    Axum,
    Actix,
    FastApi,
    Flask,
    Django,
    PhpApi,
    Slim,
    Sinatra,
}

/// A program with no server: the "hello" of the language.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Script {
    Go,
    Python,
    Php,
    Ruby,
}

impl Back {
    pub fn name(self) -> &'static str {
        match self {
            Back::Express => "Express",
            Back::Nest => "NestJS",
            Back::Fastify => "Fastify",
            Back::GoHttp => "net/http",
            Back::Gin => "Gin",
            Back::Echo => "Echo",
            Back::Fiber => "Fiber",
            Back::Axum => "Axum",
            Back::Actix => "Actix Web",
            Back::FastApi => "FastAPI",
            Back::Flask => "Flask",
            Back::Django => "Django",
            Back::PhpApi => tr!("PHP puro"),
            Back::Slim => "Slim",
            Back::Sinatra => "Sinatra",
        }
    }

    pub fn lang(self) -> Lang {
        match self {
            Back::Express | Back::Nest | Back::Fastify => Lang::Js,
            Back::GoHttp | Back::Gin | Back::Echo | Back::Fiber => Lang::Go,
            Back::Axum | Back::Actix => Lang::Rust,
            Back::FastApi | Back::Flask | Back::Django => Lang::Python,
            Back::PhpApi | Back::Slim => Lang::Php,
            Back::Sinatra => Lang::Ruby,
        }
    }

    pub fn note(self) -> &'static str {
        match self {
            Back::Express => tr!("src/index.js com o Express 5; o npm instala no terminal."),
            Back::Nest => tr!("Pelo criador do NestJS (@nestjs/cli), em TypeScript, com a API em /api."),
            Back::Fastify => tr!("src/index.js com o Fastify 5; o npm instala no terminal."),
            Back::GoHttp => tr!("main.go só com a biblioteca do Go (as rotas do net/http)."),
            Back::Gin => tr!("main.go com o Gin; o go mod tidy baixa no terminal."),
            Back::Echo => tr!("main.go com o Echo; o go mod tidy baixa no terminal."),
            Back::Fiber => tr!("main.go com o Fiber; o go mod tidy baixa no terminal."),
            Back::Axum => tr!("src/main.rs com o Axum e o Tokio; o cargo baixa no terminal."),
            Back::Actix => tr!("src/main.rs com o Actix Web; o cargo baixa no terminal."),
            Back::FastApi => tr!("main.py com o FastAPI num ambiente .venv; o pip instala no terminal."),
            Back::Flask => tr!("app.py com o Flask num ambiente .venv; o pip instala no terminal."),
            Back::Django => tr!("O projeto do django-admin num ambiente .venv, com a API em /api."),
            Back::PhpApi => tr!("public/index.php, servido pelo servidor do próprio PHP."),
            Back::Slim => tr!("public/index.php com o Slim 4; o Composer instala no terminal."),
            Back::Sinatra => tr!("app.rb com o Sinatra; o Bundler instala no terminal."),
        }
    }

    /// The file to open when it is made.
    pub fn main_file(self) -> &'static str {
        match self {
            Back::Express | Back::Fastify => "src/index.js",
            Back::Nest => "src/app.controller.ts",
            Back::GoHttp | Back::Gin | Back::Echo | Back::Fiber => "main.go",
            Back::Axum | Back::Actix => "src/main.rs",
            Back::FastApi => "main.py",
            Back::Flask => "app.py",
            Back::Django => "config/urls.py",
            Back::PhpApi | Back::Slim => "public/index.php",
            Back::Sinatra => "app.rb",
        }
    }

    /// The creator of the framework makes the folder itself (no files of ours).
    pub fn made_by_creator(self) -> bool {
        self == Back::Nest
    }

    /// What runs it while it is developed (in its folder).
    pub fn run(self, pm: &str) -> String {
        match self {
            Back::Express | Back::Fastify => format!("{pm} run dev"),
            Back::Nest => format!("{pm} run start:dev"),
            Back::GoHttp | Back::Gin | Back::Echo | Back::Fiber => "go run .".into(),
            Back::Axum | Back::Actix => "cargo run".into(),
            Back::FastApi => format!(".venv/bin/uvicorn main:app --reload --port {API_PORT}"),
            Back::Flask => format!(".venv/bin/flask --app app run --debug --port {API_PORT}"),
            Back::Django => format!(".venv/bin/python manage.py runserver {API_PORT}"),
            Back::PhpApi | Back::Slim => format!("php -S localhost:{API_PORT} public/index.php"),
            Back::Sinatra => "bundle exec ruby app.rb".into(),
        }
    }

    /// What sets it up in the terminal: `folder` is the name of its folder (Nest makes it,
    /// from the folder above; the others run inside it). None: nothing to do.
    pub fn setup(self, folder: &str, pm: &str) -> Option<String> {
        match self {
            Back::Express | Back::Fastify => Some(format!("{pm} install")),
            Back::Nest => {
                // The Nest creator takes npm, yarn or pnpm.
                let pm = if matches!(pm, "yarn" | "pnpm") { pm } else { "npm" };
                Some(format!("npx --yes @nestjs/cli@latest new {} --package-manager {pm} --skip-git", crate::core::java::sh_quote(folder)))
            }
            Back::GoHttp => None,
            Back::Gin | Back::Echo | Back::Fiber => Some("go mod tidy".into()),
            Back::Axum | Back::Actix => Some("cargo fetch".into()),
            Back::FastApi | Back::Flask => Some("python3 -m venv .venv && .venv/bin/pip install -r requirements.txt".into()),
            Back::Django => Some("python3 -m venv .venv && .venv/bin/pip install -r requirements.txt && .venv/bin/django-admin startproject config .".into()),
            Back::PhpApi => None,
            Back::Slim => Some("composer install".into()),
            Back::Sinatra => Some("bundle config set --local path vendor/bundle && bundle install".into()),
        }
    }

    /// Its files, `name` the name of the project (the module of Go, the crate of Rust).
    pub fn files(self, name: &str) -> Vec<(&'static str, String)> {
        let hello = |who: &str| tr!("Olá do {}", who).to_string();
        match self {
            Back::Express => vec![
                ("package.json", node_package(name, "node --watch src/index.js", "node src/index.js", &[("express", "^5.1.0")])),
                ("src/index.js", format!("import express from \"express\";\n\nconst app = express();\napp.use(express.json());\n\napp.get(\"/api/hello\", (req, res) => {{\n  res.json({{ message: \"{}\" }});\n}});\n\nconst port = Number(process.env.PORT ?? {API_PORT});\napp.listen(port, () => {{\n  console.log(`API em http://localhost:${{port}}`);\n}});\n", hello("Express"))),
                (".gitignore", "node_modules/\n".into()),
            ],
            Back::Fastify => vec![
                ("package.json", node_package(name, "node --watch src/index.js", "node src/index.js", &[("fastify", "^5.2.0")])),
                ("src/index.js", format!("import Fastify from \"fastify\";\n\nconst app = Fastify({{ logger: true }});\n\napp.get(\"/api/hello\", async () => {{\n  return {{ message: \"{}\" }};\n}});\n\nconst port = Number(process.env.PORT ?? {API_PORT});\nawait app.listen({{ port, host: \"0.0.0.0\" }});\n", hello("Fastify"))),
                (".gitignore", "node_modules/\n".into()),
            ],
            Back::Nest => Vec::new(),
            Back::GoHttp | Back::Gin | Back::Echo | Back::Fiber => vec![("go.mod", format!("module {name}\n\ngo 1.22\n")), ("main.go", go_main(self, &hello(if self == Back::GoHttp { "Go" } else { self.name() })))],
            Back::Axum => vec![
                ("Cargo.toml", format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\naxum = \"0.8\"\ntokio = {{ version = \"1\", features = [\"full\"] }}\nserde_json = \"1\"\n")),
                ("src/main.rs", format!("use axum::{{routing::get, Json, Router}};\nuse serde_json::{{json, Value}};\n\nasync fn hello() -> Json<Value> {{\n    Json(json!({{ \"message\": \"{}\" }}))\n}}\n\n#[tokio::main]\nasync fn main() {{\n    let app = Router::new().route(\"/api/hello\", get(hello));\n    let listener = tokio::net::TcpListener::bind(\"0.0.0.0:{API_PORT}\").await.unwrap();\n    println!(\"API em http://localhost:{API_PORT}\");\n    axum::serve(listener, app).await.unwrap();\n}}\n", hello("Axum"))),
                (".gitignore", "/target\n".into()),
            ],
            Back::Actix => vec![
                ("Cargo.toml", format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\nactix-web = \"4\"\nserde_json = \"1\"\n")),
                ("src/main.rs", format!("use actix_web::{{get, App, HttpResponse, HttpServer, Responder}};\nuse serde_json::json;\n\n#[get(\"/api/hello\")]\nasync fn hello() -> impl Responder {{\n    HttpResponse::Ok().json(json!({{ \"message\": \"{}\" }}))\n}}\n\n#[actix_web::main]\nasync fn main() -> std::io::Result<()> {{\n    println!(\"API em http://localhost:{API_PORT}\");\n    HttpServer::new(|| App::new().service(hello)).bind((\"0.0.0.0\", {API_PORT}))?.run().await\n}}\n", hello("Actix"))),
                (".gitignore", "/target\n".into()),
            ],
            Back::FastApi => vec![
                ("requirements.txt", "fastapi\nuvicorn[standard]\n".into()),
                ("main.py", format!("from fastapi import FastAPI\n\napp = FastAPI()\n\n\n@app.get(\"/api/hello\")\ndef hello():\n    return {{\"message\": \"{}\"}}\n", hello("FastAPI"))),
                (".gitignore", ".venv/\n__pycache__/\n".into()),
            ],
            Back::Flask => vec![
                ("requirements.txt", "flask\n".into()),
                ("app.py", format!("from flask import Flask, jsonify\n\napp = Flask(__name__)\n\n\n@app.get(\"/api/hello\")\ndef hello():\n    return jsonify(message=\"{}\")\n", hello("Flask"))),
                (".gitignore", ".venv/\n__pycache__/\n".into()),
            ],
            Back::Django => vec![("requirements.txt", "django\n".into()), (".gitignore", ".venv/\n__pycache__/\ndb.sqlite3\n".into())],
            Back::PhpApi => vec![(
                "public/index.php",
                format!("<?php\n// The router of the server of PHP (php -S): one route, the rest is not found.\nheader('Content-Type: application/json');\n$path = parse_url($_SERVER['REQUEST_URI'], PHP_URL_PATH);\nif ($_SERVER['REQUEST_METHOD'] === 'GET' && $path === '/api/hello') {{\n    echo json_encode(['message' => '{}']);\n    return;\n}}\nhttp_response_code(404);\necho json_encode(['error' => 'not found']);\n", hello("PHP")),
            )],
            Back::Slim => vec![
                ("composer.json", "{\n    \"require\": {\n        \"slim/slim\": \"^4.14\",\n        \"slim/psr7\": \"^1.7\"\n    }\n}\n".into()),
                (
                    "public/index.php",
                    format!("<?php\nuse Psr\\Http\\Message\\ResponseInterface as Response;\nuse Psr\\Http\\Message\\ServerRequestInterface as Request;\nuse Slim\\Factory\\AppFactory;\n\nrequire __DIR__ . '/../vendor/autoload.php';\n\n$app = AppFactory::create();\n\n$app->get('/api/hello', function (Request $request, Response $response) {{\n    $response->getBody()->write(json_encode(['message' => '{}']));\n    return $response->withHeader('Content-Type', 'application/json');\n}});\n\n$app->run();\n", hello("Slim")),
                ),
                (".gitignore", "vendor/\n".into()),
            ],
            Back::Sinatra => vec![
                ("Gemfile", "source \"https://rubygems.org\"\n\ngem \"sinatra\", \"~> 4.1\"\ngem \"rackup\"\ngem \"puma\"\n".into()),
                ("app.rb", format!("require \"sinatra\"\nrequire \"json\"\n\nset :port, {API_PORT}\n\nget \"/api/hello\" do\n  content_type :json\n  {{ message: \"{}\" }}.to_json\nend\n", hello("Sinatra"))),
                (".gitignore", "vendor/\n.bundle/\n".into()),
            ],
        }
    }

    /// After the setup: what the creators made, set for /api on the port 8080.
    pub fn after(self, dir: &Path) -> Result<(), String> {
        match self {
            Back::Nest => {
                let main = dir.join("src/main.ts");
                let t = std::fs::read_to_string(&main).map_err(|e| format!("{}: {e}", main.display()))?;
                let mut t = t.replace("?? 3000", &format!("?? {API_PORT}"));
                if !t.contains("setGlobalPrefix") {
                    t = t.replacen("await app.listen(", "app.setGlobalPrefix('api');\n  await app.listen(", 1);
                }
                std::fs::write(&main, t).map_err(|e| e.to_string())?;
                let ctl = dir.join("src/app.controller.ts");
                if let Ok(t) = std::fs::read_to_string(&ctl) {
                    let _ = std::fs::write(&ctl, t.replacen("@Get()", "@Get('hello')", 1));
                }
                Ok(())
            }
            Back::Django => {
                let urls = dir.join("config/urls.py");
                let t = std::fs::read_to_string(&urls).map_err(|e| format!("{}: {e}", urls.display()))?;
                if !t.contains("api/hello") {
                    let add = format!("\nfrom django.http import JsonResponse\n\n\ndef hello(request):\n    return JsonResponse({{\"message\": \"{}\"}})\n\n\nurlpatterns += [path(\"api/hello\", hello)]\n", tr!("Olá do {}", "Django"));
                    std::fs::write(&urls, t + &add).map_err(|e| e.to_string())?;
                }
                Ok(())
            }
            _ => Ok(()),
        }
    }
}

impl Script {
    pub fn of(lang: Lang) -> Option<Script> {
        match lang {
            Lang::Go => Some(Script::Go),
            Lang::Python => Some(Script::Python),
            Lang::Php => Some(Script::Php),
            Lang::Ruby => Some(Script::Ruby),
            _ => None,
        }
    }

    pub fn note(self) -> &'static str {
        match self {
            Script::Go => tr!("go.mod e main.go, para o terminal (como o go mod init)."),
            Script::Python => tr!("main.py num ambiente .venv próprio."),
            Script::Php => tr!("main.php, para o terminal."),
            Script::Ruby => tr!("main.rb, para o terminal."),
        }
    }

    pub fn files(self, name: &str) -> Vec<(&'static str, String)> {
        let hi = tr!("Olá, mundo!");
        match self {
            Script::Go => vec![("go.mod", format!("module {name}\n\ngo 1.22\n")), ("main.go", format!("package main\n\nimport \"fmt\"\n\nfunc main() {{\n\tfmt.Println(\"{hi}\")\n}}\n"))],
            Script::Python => vec![("main.py", format!("def main():\n    print(\"{hi}\")\n\n\nif __name__ == \"__main__\":\n    main()\n")), (".gitignore", ".venv/\n__pycache__/\n".into())],
            Script::Php => vec![("main.php", format!("<?php\n\necho \"{hi}\\n\";\n"))],
            Script::Ruby => vec![("main.rb", format!("puts \"{hi}\"\n"))],
        }
    }

    pub fn main_file(self) -> &'static str {
        match self {
            Script::Go => "main.go",
            Script::Python => "main.py",
            Script::Php => "main.php",
            Script::Ruby => "main.rb",
        }
    }

    pub fn setup(self) -> Option<String> {
        match self {
            Script::Python => Some("python3 -m venv .venv".into()),
            _ => None,
        }
    }
}

fn node_package(name: &str, dev: &str, start: &str, deps: &[(&str, &str)]) -> String {
    let deps: Vec<String> = deps.iter().map(|(n, v)| format!("    \"{n}\": \"{v}\"")).collect();
    format!("{{\n  \"name\": \"{name}\",\n  \"version\": \"0.1.0\",\n  \"private\": true,\n  \"type\": \"module\",\n  \"scripts\": {{\n    \"dev\": \"{dev}\",\n    \"start\": \"{start}\"\n  }},\n  \"dependencies\": {{\n{}\n  }}\n}}\n", deps.join(",\n"))
}

fn go_main(b: Back, hello: &str) -> String {
    match b {
        Back::Gin => format!("package main\n\nimport (\n\t\"net/http\"\n\n\t\"github.com/gin-gonic/gin\"\n)\n\nfunc main() {{\n\tr := gin.Default()\n\tr.GET(\"/api/hello\", func(c *gin.Context) {{\n\t\tc.JSON(http.StatusOK, gin.H{{\"message\": \"{hello}\"}})\n\t}})\n\tr.Run(\":{API_PORT}\")\n}}\n"),
        Back::Echo => format!("package main\n\nimport (\n\t\"net/http\"\n\n\t\"github.com/labstack/echo/v4\"\n)\n\nfunc main() {{\n\te := echo.New()\n\te.GET(\"/api/hello\", func(c echo.Context) error {{\n\t\treturn c.JSON(http.StatusOK, map[string]string{{\"message\": \"{hello}\"}})\n\t}})\n\te.Logger.Fatal(e.Start(\":{API_PORT}\"))\n}}\n"),
        Back::Fiber => format!("package main\n\nimport (\n\t\"log\"\n\n\t\"github.com/gofiber/fiber/v2\"\n)\n\nfunc main() {{\n\tapp := fiber.New()\n\tapp.Get(\"/api/hello\", func(c *fiber.Ctx) error {{\n\t\treturn c.JSON(fiber.Map{{\"message\": \"{hello}\"}})\n\t}})\n\tlog.Fatal(app.Listen(\":{API_PORT}\"))\n}}\n"),
        _ => format!("package main\n\nimport (\n\t\"encoding/json\"\n\t\"log\"\n\t\"net/http\"\n)\n\nfunc main() {{\n\tmux := http.NewServeMux()\n\tmux.HandleFunc(\"GET /api/hello\", func(w http.ResponseWriter, r *http.Request) {{\n\t\tw.Header().Set(\"Content-Type\", \"application/json\")\n\t\tjson.NewEncoder(w).Encode(map[string]string{{\"message\": \"{hello}\"}})\n\t}})\n\tlog.Println(\"API em http://localhost:{API_PORT}\")\n\tlog.Fatal(http.ListenAndServe(\":{API_PORT}\", mux))\n}}\n"),
    }
}

/// Writes `files` in `dir` (made if missing).
pub fn write_files(dir: &Path, files: &[(&str, String)]) -> Result<(), String> {
    for (rel, text) in files {
        let p = dir.join(rel);
        if let Some(d) = p.parent() {
            std::fs::create_dir_all(d).map_err(|e| format!("{}: {e}", d.display()))?;
        }
        std::fs::write(&p, text).map_err(|e| format!("{}: {e}", p.display()))?;
    }
    Ok(())
}

/// A run configuration with one part: what PROJETO ▸ Rodar runs.
pub fn save_run(dir: &Path, name: &str, command: &str) -> Result<(), String> {
    let mut confs = crate::core::runconf::RunConfigs::load(dir);
    confs.compounds.retain(|c| c.name != name);
    confs.compounds.push(crate::core::runconf::Compound { name: name.into(), parts: vec![crate::core::runconf::Part { name: name.into(), dir: ".".into(), command: command.into() }] });
    confs.save(dir).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_back_end_answers_on_the_port() {
        for l in LANGS {
            for b in l.backs() {
                assert_eq!(b.lang(), l);
                if b.made_by_creator() {
                    continue;
                }
                let files = b.files("demo");
                let all: String = files.iter().map(|f| f.1.clone()).collect();
                assert!(all.contains("/api/hello") || *b == Back::Django, "{b:?}");
                assert!(all.contains(&API_PORT.to_string()) || b.run("npm").contains(&API_PORT.to_string()), "{b:?}");
                assert!(files.iter().any(|f| f.0 == b.main_file()) || *b == Back::Django, "{b:?}");
            }
        }
    }

    #[test]
    fn nest_and_django_are_set_after_their_creators() {
        let d = std::env::temp_dir().join(format!("gcode-stacks-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("src")).unwrap();
        std::fs::write(d.join("src/main.ts"), "async function bootstrap() {\n  const app = await NestFactory.create(AppModule);\n  await app.listen(process.env.PORT ?? 3000);\n}\n").unwrap();
        std::fs::write(d.join("src/app.controller.ts"), "@Get()\n  getHello(): string {").unwrap();
        Back::Nest.after(&d).unwrap();
        let t = std::fs::read_to_string(d.join("src/main.ts")).unwrap();
        assert!(t.contains("app.setGlobalPrefix('api');") && t.contains("?? 8080"), "{t}");
        assert!(std::fs::read_to_string(d.join("src/app.controller.ts")).unwrap().contains("@Get('hello')"));
        std::fs::create_dir_all(d.join("config")).unwrap();
        std::fs::write(d.join("config/urls.py"), "from django.urls import path\n\nurlpatterns = [\n]\n").unwrap();
        Back::Django.after(&d).unwrap();
        assert!(std::fs::read_to_string(d.join("config/urls.py")).unwrap().contains("path(\"api/hello\", hello)"));
        let _ = std::fs::remove_dir_all(&d);
    }
}

#[cfg(test)]
mod materialize {
    /// GCODE_STACKS_DIR=… cargo test -- --ignored materialize: every back-end in a folder
    /// of its own (with its setup and run commands in setup.sh and run.sh), to try them.
    #[test]
    #[ignore]
    fn materialize() {
        let Some(root) = std::env::var_os("GCODE_STACKS_DIR") else { return };
        let root = std::path::PathBuf::from(root);
        for l in super::LANGS {
            for b in l.backs() {
                let name = format!("{b:?}").to_lowercase();
                let d = root.join(&name);
                if !b.made_by_creator() {
                    super::write_files(&d, &b.files(&name)).unwrap();
                }
                std::fs::create_dir_all(&d).unwrap();
                std::fs::write(d.join("setup.sh"), b.setup(&name, "npm").unwrap_or_default()).unwrap();
                std::fs::write(d.join("run.sh"), b.run("npm")).unwrap();
            }
        }
    }
}
