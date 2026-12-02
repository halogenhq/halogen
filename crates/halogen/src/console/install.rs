use std::fs;
use std::path::Path;

use laravel::console::{Console, command};

use super::edit;
use super::make_resource::Note;
use super::model::Model;

const PANEL: &str = "src/admin/mod.rs";
const RESOURCES: &str = "src/admin/resources/mod.rs";
const POLICY: &str = "src/policies/admin.rs";
const POLICIES: &str = "src/policies/mod.rs";
const LIB: &str = "src/lib.rs";
const APP: &str = "src/app.rs";

const PANEL_STUB: &str = "pub mod resources;

use halogen::Panel;

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
}
";

const PROVIDER: &str = "providers.add(admin::panel());";

/// Scaffold the admin panel and its policy, and register the panel in `src/app.rs`.
#[command("halogen:install")]
pub async fn install(console: &mut Console) -> u8 {
    let base = laravel::config().app.base_path.clone();
    match scaffold(&base) {
        Ok(notes) => {
            for note in notes {
                match note {
                    Note::Done(message) => console.success(message),
                    Note::Warn(message) => console.warn(message),
                    Note::Snippet(title, code) => console.note(title, code),
                }
            }
            0
        }
        Err(error) => {
            console.error(error);
            1
        }
    }
}

/// Scaffolds the panel under the project at `base`. Leaves what exists as it is, so it can run again.
pub(crate) fn scaffold(base: &Path) -> Result<Vec<Note>, String> {
    let project = Project { base };
    let mut notes = Vec::new();

    let user = project.read("src/models/user.rs").ok();
    let verified = user
        .and_then(|source| Model::parse(&source, "User").ok())
        .is_some_and(|user| user.fields.iter().any(|f| f.name == "email_verified_at"));
    project.policy(verified, &mut notes)?;
    project.panel(&mut notes)?;
    project.declare_modules(&mut notes)?;
    project.register(&mut notes)?;

    if notes.is_empty() {
        notes.push(Note::Done("Halogen is already installed.".to_owned()));
    }
    notes.push(Note::Done(
        "Add a resource with `make:halogen-resource User --generate`, then open /admin.".to_owned(),
    ));
    Ok(notes)
}

struct Project<'a> {
    base: &'a Path,
}

impl Project<'_> {
    fn exists(&self, file: &str) -> bool {
        self.base.join(file).exists()
    }

    fn read(&self, file: &str) -> Result<String, String> {
        fs::read_to_string(self.base.join(file)).map_err(|error| format!("Can't read {file}: {error}"))
    }

    fn write(&self, file: &str, contents: &str) -> Result<(), String> {
        let path = self.base.join(file);
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir).map_err(|error| format!("Can't create {}: {error}", dir.display()))?;
        }
        fs::write(&path, contents).map_err(|error| format!("Can't write {file}: {error}"))
    }

    /// Writes `src/policies/admin.rs` and exports `AdminPolicy` from `crate::policies`.
    fn policy(&self, verified: bool, notes: &mut Vec<Note>) -> Result<(), String> {
        let code = admin_policy(verified);
        match self.read(POLICY) {
            Ok(source) if edit::declares_struct(&source, "AdminPolicy") => {}
            Ok(_) => notes.push(Note::Snippet(format!("Add `AdminPolicy` to {POLICY}"), code)),
            Err(_) => {
                self.write(POLICY, &code)?;
                let who = match verified {
                    true => "users with a verified email address",
                    false => "every user",
                };
                notes.push(Note::Warn(format!(
                    "Created {POLICY}, which lets {who} into the panel only when APP_ENV is local. \
                     Edit `view_panel` in {POLICY} to choose who may use the panel elsewhere."
                )));
            }
        }

        let source = self.read(POLICIES).unwrap_or_default();
        let edited = edit::add_module(&source, "admin", "AdminPolicy");
        if edited != source {
            self.write(POLICIES, &edited)?;
            notes.push(Note::Done(format!("Exported `AdminPolicy` from {POLICIES}.")));
        }
        Ok(())
    }

    /// Writes `src/admin/mod.rs`, the panel, with an empty `resources` module.
    fn panel(&self, notes: &mut Vec<Note>) -> Result<(), String> {
        match self.read(PANEL) {
            Ok(source) if source.contains("fn panel(") => {}
            Ok(_) => notes.push(Note::Snippet(
                format!("Add the panel to {PANEL}"),
                PANEL_STUB.to_owned(),
            )),
            Err(_) => {
                self.write(PANEL, PANEL_STUB)?;
                notes.push(Note::Done(format!("Created the panel in {PANEL}.")));
            }
        }
        if !self.exists(RESOURCES) {
            self.write(RESOURCES, "")?;
            notes.push(Note::Done(format!("Created {RESOURCES}.")));
        }
        Ok(())
    }

    /// Declares `pub mod admin;` and `pub mod policies;` in `src/lib.rs`.
    fn declare_modules(&self, notes: &mut Vec<Note>) -> Result<(), String> {
        let source = self.read(LIB).unwrap_or_default();
        let mut edited = source.clone();
        for module in ["admin", "policies"] {
            match declare_module(&edited, module) {
                Some(next) => edited = next,
                None => notes.push(Note::Snippet(
                    format!("Declare the module in {LIB}"),
                    format!("pub mod {module};"),
                )),
            }
        }
        if edited != source {
            self.write(LIB, &edited)?;
            notes.push(Note::Done(format!(
                "Declared the `admin` and `policies` modules in {LIB}."
            )));
        }
        Ok(())
    }

    /// Adds the panel to the application's providers in `src/app.rs`.
    fn register(&self, notes: &mut Vec<Note>) -> Result<(), String> {
        let source = self.read(APP).unwrap_or_default();
        match add_provider(&source) {
            Some(edited) if edited == source => {}
            Some(edited) => {
                self.write(APP, &edited)?;
                notes.push(Note::Done(format!("Registered the panel in {APP}.")));
            }
            None => notes.push(Note::Snippet(
                format!("Register the panel in {APP}: import `crate::admin` and add it to the providers"),
                format!("use crate::admin;\n\n.with_providers(|providers| {{\n    {PROVIDER}\n}})"),
            )),
        }
        Ok(())
    }
}

fn admin_policy(verified: bool) -> String {
    let (doc, method) = match verified {
        true => (
            "Lets users with a verified email address into the panel, in the local environment only.\n\
             /// Replace it with your own rule, such as an `is_admin` column.",
            "pub fn view_panel(user: &User) -> bool {\n        \
             laravel::config().app.env.is_local() && user.email_verified_at.is_some()\n    }",
        ),
        false => (
            "Lets every user into the panel, in the local environment only. Replace it with your own rule,\n\
             /// such as an `is_admin` column.",
            "pub fn view_panel(_user: &User) -> bool {\n        laravel::config().app.env.is_local()\n    }",
        ),
    };
    format!(
        "use laravel::auth::policy;

use crate::models::User;

pub struct AdminPolicy;

/// {doc}
#[policy]
impl AdminPolicy {{
    {method}
}}
"
    )
}

/// Declares `pub mod module;` in order among the file's top-level modules, or `None` when it has none.
fn declare_module(source: &str, module: &str) -> Option<String> {
    let mut lines: Vec<String> = source.lines().map(str::to_owned).collect();
    let modules: Vec<usize> = (0..lines.len()).filter(|&i| module_name(&lines[i]).is_some()).collect();
    if modules.iter().any(|&i| module_name(&lines[i]) == Some(module)) {
        return Some(source.to_owned());
    }
    let at = match modules
        .iter()
        .find(|&&i| module_name(&lines[i]).is_some_and(|name| name > module))
    {
        Some(&next) => edit::attached_start(&lines, next),
        None => modules.last()? + 1,
    };
    lines.insert(at, format!("pub mod {module};"));
    Some(lines.join("\n") + "\n")
}

/// `name` in a top-level `mod name;` or `pub mod name;` line.
fn module_name(line: &str) -> Option<&str> {
    let line = line.strip_prefix("pub ").unwrap_or(line);
    line.strip_prefix("mod ")?.strip_suffix(';').map(str::trim)
}

/// Adds `providers.add(admin::panel());` to the application's `with_providers`, or a
/// `with_providers` call to the end of the builder chain in `configure`, and imports `crate::admin`.
fn add_provider(source: &str) -> Option<String> {
    if source.contains("admin::panel()") {
        return Some(source.to_owned());
    }
    let mut lines: Vec<String> = source.lines().map(str::to_owned).collect();
    let indent = |line: &str| line[..line.len() - line.trim_start().len()].to_owned();

    if let Some(at) = lines
        .iter()
        .position(|line| line.trim_start().starts_with(".with_providers(|"))
    {
        let line = lines[at].trim_end();
        let param = line.split('|').nth(1)?.trim();
        if !line.ends_with('{') || param.is_empty() || param.contains(['(', ':']) {
            return None;
        }
        let add = format!("{}    {param}.add(admin::panel());", indent(line));
        lines.insert(at + 1, add);
    } else {
        let start = lines.iter().position(|line| {
            let line = line.trim_start();
            line.strip_prefix("pub ").unwrap_or(line).starts_with("fn configure(")
        })?;
        let close = format!("{}}}", indent(&lines[start]));
        let end = (start + 1..lines.len()).find(|&i| lines[i].trim_end() == close)?;
        let chain = (start..end).find(|&i| lines[i].trim_start().starts_with("Application::configure()"))?;
        let last = (chain..end).rfind(|&i| !lines[i].trim().is_empty())?;
        if !lines[last].trim_end().ends_with(')') {
            return None;
        }
        let indent = indent(&lines[chain]) + "    ";
        let call = [
            format!("{indent}.with_providers(|providers| {{"),
            format!("{indent}    {PROVIDER}"),
            format!("{indent}}})"),
        ];
        lines.splice(last + 1..last + 1, call);
    }

    add_import(&mut lines, "use crate::admin;")?;
    Some(lines.join("\n") + "\n")
}

/// Adds `import` in order among the file's `use crate::` lines, or after its last `use`.
fn add_import(lines: &mut Vec<String>, import: &str) -> Option<()> {
    if lines.iter().any(|line| line == import) {
        return Some(());
    }
    let crate_uses: Vec<usize> = (0..lines.len())
        .filter(|&i| lines[i].starts_with("use crate::"))
        .collect();
    if let Some(&next) = crate_uses.iter().find(|&&i| lines[i].as_str() > import) {
        lines.insert(next, import.to_owned());
        return Some(());
    }
    let last = crate_uses
        .last()
        .or((0..lines.len()).rfind(|&i| lines[i].starts_with("use ")).as_ref())
        .copied()?;
    let end = (last..lines.len()).find(|&i| lines[i].contains(';'))?;
    if crate_uses.is_empty() {
        lines.splice(end + 1..end + 1, [String::new(), import.to_owned()]);
    } else {
        lines.insert(end + 1, import.to_owned());
    }
    Some(())
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    const APP_RS: &str = "use laravel::foundation::ApplicationBuilder;
use laravel::{Application, inertia, model};

use crate::http::middleware::{HandleInertiaRequests, example_middleware};
use crate::models::User;
use crate::routes;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_middleware(|middleware, _| {
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests));
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
";

    const LIB_RS: &str = "mod app;
pub mod config;
mod console;
pub mod models;
pub mod routes;
#[path = \"../database/seeders/mod.rs\"]
pub mod seeders;
pub mod testing;

pub use app::{configure, create};
";

    /// A scratch project with the skeleton's layout.
    struct Scratch(PathBuf);

    impl Scratch {
        fn new(name: &str) -> Self {
            let dir = std::env::temp_dir().join(format!("halogen-install-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&dir);
            let scratch = Self(dir);
            scratch.write("src/app.rs", APP_RS);
            scratch.write("src/lib.rs", LIB_RS);
            scratch.write(
                "src/models/user.rs",
                "#[model]\npub struct User {\n    pub id: i64,\n    pub email_verified_at: Option<Timestamp>,\n}\n",
            );
            scratch
        }

        fn write(&self, file: &str, contents: &str) {
            let path = self.0.join(file);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, contents).unwrap();
        }

        fn read(&self, file: &str) -> String {
            fs::read_to_string(self.0.join(file)).unwrap()
        }

        fn files(&self) -> Vec<(String, String)> {
            [PANEL, RESOURCES, POLICY, POLICIES, LIB, APP]
                .iter()
                .map(|file| (file.to_string(), self.read(file)))
                .collect()
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn scaffolds_the_panel_and_runs_again_without_changes() {
        let project = Scratch::new("fresh");

        let notes = scaffold(&project.0).unwrap();
        let warnings: Vec<&Note> = notes.iter().filter(|note| !matches!(note, Note::Done(_))).collect();
        assert!(
            matches!(warnings[..], [Note::Warn(warning)] if warning.contains("Edit `view_panel` in src/policies/admin.rs")),
            "{notes:?}"
        );
        assert_eq!(project.read(PANEL), PANEL_STUB);
        assert_eq!(project.read(RESOURCES), "");
        assert!(
            project
                .read(POLICY)
                .contains("laravel::config().app.env.is_local() && user.email_verified_at.is_some()")
        );
        assert_eq!(project.read(POLICIES), "mod admin;\n\npub use admin::AdminPolicy;\n");
        assert_eq!(
            project.read(LIB),
            LIB_RS
                .replace("mod app;", "pub mod admin;\nmod app;")
                .replace("pub mod routes;", "pub mod policies;\npub mod routes;")
        );
        let app = project.read(APP);
        assert!(app.contains("use crate::admin;\nuse crate::http::middleware::"));
        assert!(app.contains(
            "            });
        })
        .with_providers(|providers| {
            providers.add(admin::panel());
        })
}
"
        ));

        let installed = project.files();
        let notes = scaffold(&project.0).unwrap();
        assert_eq!(project.files(), installed);
        assert_eq!(notes[0], Note::Done("Halogen is already installed.".to_owned()));
    }

    #[test]
    fn adds_the_panel_to_existing_providers_and_policies() {
        let project = Scratch::new("existing");
        project.write(
            APP,
            &APP_RS.replace(
                "        })\n}\n\npub fn create",
                "        })\n        .with_providers(|p| {\n            p.add(Other);\n        })\n}\n\npub fn create",
            ),
        );
        project.write(POLICIES, "mod post;\n\npub use post::PostPolicy;\n");
        project.write(
            "src/models/user.rs",
            "#[model]\npub struct User {\n    pub id: i64,\n}\n",
        );

        let notes = scaffold(&project.0).unwrap();
        assert!(project.read(APP).contains(
            "        .with_providers(|p| {\n            p.add(admin::panel());\n            p.add(Other);\n"
        ));
        assert_eq!(
            project.read(POLICIES),
            "mod admin;\nmod post;\n\npub use admin::AdminPolicy;\npub use post::PostPolicy;\n"
        );
        assert!(
            project
                .read(POLICY)
                .contains("pub fn view_panel(_user: &User) -> bool {\n        laravel::config().app.env.is_local()\n")
        );
        assert!(
            notes
                .iter()
                .any(|note| matches!(note, Note::Warn(warning) if warning.contains("lets every user")))
        );
    }

    #[test]
    fn prints_what_it_cannot_add() {
        let project = Scratch::new("unknown");
        project.write(APP, "pub fn create() -> Application {\n    build()\n}\n");
        project.write(LIB, "");
        project.write(PANEL, "// mine\n");

        let notes = scaffold(&project.0).unwrap();
        assert_eq!(project.read(APP), "pub fn create() -> Application {\n    build()\n}\n");
        assert_eq!(project.read(LIB), "");
        assert_eq!(project.read(PANEL), "// mine\n");
        let snippets: Vec<&str> = notes
            .iter()
            .filter_map(|note| match note {
                Note::Snippet(_, code) => Some(code.as_str()),
                _ => None,
            })
            .collect();
        assert_eq!(snippets.len(), 4, "{notes:?}");
        assert!(snippets.contains(&PANEL_STUB));
        assert!(snippets.contains(&"pub mod admin;"));
        assert!(snippets.contains(&"pub mod policies;"));
    }
}
