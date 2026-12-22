//! `Panel::ssr`, against a stand-in for Inertia's SSR server: the panel asks it for its own pages
//! alone and only when the option and `INERTIA_SSR` are both on, a page that it draws has no painted
//! shell, and one that it can't keeps the shell. Then what `halogen:ssr` writes for the real one, and
//! the boot problem of a renderer that has none.

use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::thread;

use halogen::{Panel, PanelId, Renderer, any_user};
use laravel::embed::Embedded;
use laravel::foundation::ApplicationBuilder;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

pub mod support;

use support::renderer::Fixture;
use support::{EDITOR, User, Write as WritePanel, boot_report};

const SHELL: &str = r#"<div data-halogen-shell="app""#;

/// A stand-in for the server, at a port of its own, which gives every page the same answer and
/// keeps the pages that it was asked for.
struct Server {
    url: String,
    pages: Arc<Mutex<Vec<Value>>>,
}

impl Server {
    fn answering(status: &'static str, answer: &Value) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let pages = Arc::<Mutex<Vec<Value>>>::default();
        let (asked, answer) = (Arc::clone(&pages), answer.to_string());
        thread::spawn(move || {
            for stream in listener.incoming() {
                let mut stream = BufReader::new(stream.unwrap());
                let mut length = 0;
                loop {
                    let mut line = String::new();
                    stream.read_line(&mut line).unwrap();
                    let Some((name, value)) = line.trim().split_once(": ") else {
                        if line.trim().is_empty() {
                            break;
                        }
                        continue;
                    };
                    if name.eq_ignore_ascii_case("content-length") {
                        length = value.parse().unwrap();
                    }
                }
                let mut body = vec![0; length];
                stream.read_exact(&mut body).unwrap();
                asked.lock().unwrap().push(serde_json::from_slice(&body).unwrap());
                write!(
                    stream.get_mut(),
                    "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: \
                     close\r\n\r\n{answer}",
                    answer.len(),
                )
                .unwrap();
            }
        });
        Self { url, pages }
    }

    fn drawing() -> Self {
        Self::answering(
            "200 OK",
            &json!({
                "head": [r#"<title data-inertia="title">Dashboard</title>"#],
                "body": r#"<div data-server-rendered="true" id="app">Drawn on the server</div>"#,
            }),
        )
    }

    /// The components that the server was asked for.
    fn components(&self) -> Vec<String> {
        let pages = self.pages.lock().unwrap();
        pages
            .iter()
            .map(|page| page["component"].as_str().unwrap().to_owned())
            .collect()
    }
}

/// An application's directory, which goes with the test.
struct Base(PathBuf);

impl Base {
    fn new(name: &str) -> Self {
        let base = std::env::temp_dir().join(format!("halogen-ssr-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(base.join("public")).unwrap();
        Self(base)
    }

    /// The gateway asks the URL in Vite's hot file ahead of the server's fixed port, which tests that
    /// run at once can't share.
    fn rendered_by(name: &str, server: &Server) -> Self {
        let base = Self::new(name);
        fs::write(base.0.join("public/hot"), &server.url).unwrap();
        base
    }

    fn app<I: PanelId>(&self, panel: Panel<User, I>) -> ApplicationBuilder {
        support::configure(panel)
            .with_env("APP_BASE_PATH", self.0.to_string_lossy())
            .with_env("INERTIA_SSR", "true")
    }

    fn read(&self, file: &str) -> String {
        let path = self.0.join("bootstrap/ssr").join(file);
        fs::read_to_string(&path).unwrap_or_else(|error| panic!("{file}: {error}"))
    }
}

impl Drop for Base {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn panel() -> Panel<User> {
    Panel::new(any_user::<User>).renderer::<Fixture>()
}

#[laravel::test]
async fn a_panel_leaves_its_pages_to_the_browser_by_default() {
    let server = Server::drawing();
    let base = Base::rendered_by("default", &server);
    let app = base.app(panel()).create();

    let html = app.get("/admin").acting_as(&EDITOR).await.assert_ok().text();

    assert!(html.contains(SHELL) && !html.contains("Drawn on the server"), "{html}");
    assert_eq!(server.components(), Vec::<String>::new());
}

#[laravel::test]
async fn a_panel_with_ssr_asks_the_server_for_its_pages() {
    let server = Server::drawing();
    let base = Base::rendered_by("drawn", &server);
    let app = base.app(panel().ssr()).create();

    let html = app.get("/admin").acting_as(&EDITOR).await.assert_ok().text();

    assert!(html.contains("Drawn on the server"), "{html}");
    assert!(!html.contains("data-halogen-shell"), "{html}");
    assert_eq!(html.matches("<title").count(), 1, "{html}");
    assert_eq!(server.components(), ["Halogen/Dashboard"]);
}

#[laravel::test]
async fn a_guest_page_stays_in_the_browser() {
    let server = Server::drawing();
    let base = Base::rendered_by("guest", &server);
    let app = base.app(panel().ssr()).create();

    let html = app.get("/admin/login").await.assert_ok().text();

    assert!(html.contains("data-halogen-login"), "{html}");
    assert_eq!(server.components(), Vec::<String>::new());
}

#[laravel::test]
async fn the_applications_inertia_ssr_switches_it() {
    let server = Server::drawing();
    let base = Base::rendered_by("off", &server);
    let app = base.app(panel().ssr()).with_env("INERTIA_SSR", "false").create();

    let html = app.get("/admin").acting_as(&EDITOR).await.assert_ok().text();

    assert!(html.contains(SHELL), "{html}");
    assert_eq!(server.components(), Vec::<String>::new());
}

#[laravel::test]
async fn a_failed_render_answers_with_the_painted_shell() {
    let failures = [
        (
            "thrown",
            "500 Internal Server Error",
            json!({ "error": "document is not defined" }),
        ),
        ("declined", "200 OK", Value::Null),
    ];
    for (name, status, answer) in failures {
        let server = Server::answering(status, &answer);
        let base = Base::rendered_by(name, &server);
        let app = base.app(panel().ssr()).create();

        let html = app.get("/admin").acting_as(&EDITOR).await.assert_ok().text();

        assert!(html.contains(SHELL), "{name}: {html}");
        assert_eq!(server.components(), ["Halogen/Dashboard"], "{name}");
    }
}

#[laravel::test]
async fn the_command_writes_the_server_that_the_gateway_looks_for() {
    let base = Base::new("command");
    let app = base.app(panel().ssr()).create();
    let stale = "`bootstrap/ssr` lacks this build's pages";
    app.command("halogen:doctor").await.assert_error_output_contains(stale);

    app.command("halogen:ssr").await.assert_successful();

    assert_eq!(
        base.read("app.js"),
        "import { serve } from './halogen.js';\n\nawait serve();\n"
    );
    let bundle: &[u8] = Fixture::SSR.unwrap();
    assert_eq!(base.read("halogen.js").as_bytes(), bundle);
    let written: Value = serde_json::from_str(&base.read("halogen.json")).unwrap();
    let doctor = app.command("halogen:doctor").await;
    assert!(!doctor.error_output().contains(stale), "{}", doctor.error_output());

    // A page names its messages and its version as the server knows them.
    let server = Server::drawing();
    fs::write(base.0.join("public/hot"), &server.url).unwrap();
    let app = base.app(panel().ssr()).create();
    app.get("/admin").acting_as(&EDITOR).await.assert_ok();
    let page = server.pages.lock().unwrap().remove(0);
    assert_eq!(written["versions"], json!([page["version"]]));
    let messages = &written["messages"][page["props"]["panel"]["catalogUrl"].as_str().unwrap()];
    assert_eq!(messages["layout.direction"], "ltr", "{written}");
}

#[laravel::test]
async fn the_command_keeps_the_applications_own_server() {
    let base = Base::new("own");
    let own = "import { render } from './halogen.js';\n";
    fs::create_dir_all(base.0.join("bootstrap/ssr")).unwrap();
    fs::write(base.0.join("bootstrap/ssr/app.js"), own).unwrap();

    base.app(panel().ssr())
        .create()
        .command("halogen:ssr")
        .await
        .assert_successful()
        .assert_error_output_contains("`bootstrap/ssr/app.js` is the application's own");

    assert_eq!(base.read("app.js"), own);
}

#[laravel::test]
async fn the_command_serves_every_panel_with_ssr() {
    let base = Base::new("panels");
    let write = Panel::new(any_user::<User>)
        .id::<WritePanel>()
        .path("/write")
        .renderer::<Fixture>()
        .ssr();
    base.app(panel().ssr())
        .with_providers(|providers| {
            providers.add(write);
        })
        .create()
        .command("halogen:ssr")
        .await
        .assert_successful();

    let written: Value = serde_json::from_str(&base.read("halogen.json")).unwrap();
    let urls: Vec<&str> = written["messages"]
        .as_object()
        .unwrap()
        .keys()
        .map(|url| url.split_once('?').unwrap().0)
        .collect();
    assert_eq!(
        urls,
        [
            "/admin/lang/en.js",
            "/admin/lang/vi.js",
            "/write/lang/en.js",
            "/write/lang/vi.js"
        ]
    );
}

#[laravel::test]
async fn the_command_fails_when_no_panel_renders_on_the_server() {
    let base = Base::new("none");
    base.app(panel())
        .create()
        .command("halogen:ssr")
        .await
        .assert_failed()
        .assert_error_output_contains("No panel renders on the server: add `.ssr()` to one.");
    assert!(!base.0.join("bootstrap/ssr").exists());
}

/// The fixture without its server module.
struct BrowserOnly;

impl Renderer for BrowserOnly {
    const ID: &'static str = "browser-only";
    const PATH: &'static str = "BrowserOnly";
    const PACKAGE: &'static str = Fixture::PACKAGE;
    const STYLESHEET: &'static str = Fixture::STYLESHEET;
    const ASSETS: Embedded = laravel::embed!("tests/support/renderer/stale");
    const DIST: &'static str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/support/renderer/stale");
    const SHARED_MODULES: &'static [(&'static str, &'static str)] = &[];
    const EXTENSION: &'static str = Fixture::EXTENSION;
    const PAGES: &'static str = Fixture::PAGES;
    const STUBS: &'static [(&'static str, &'static str)] = &[];
}

#[test]
fn a_renderer_without_a_server_module_fails_the_boot() {
    let panel = Panel::new(any_user::<User>).renderer::<BrowserOnly>();
    let problem = "the renderer `browser-only` (BrowserOnly) has no module to render the pages on the server with";
    assert!(!boot_report(&panel).contains(problem));
    let report = boot_report(&panel.ssr());
    assert!(report.contains(problem), "{report}");
}
