use std::path::Path;

use laravel::console::{Console, command};
use laravel::str::Str;

use super::edit;
use super::make_component::{EXTENSIONS, register_in_extensions};
use super::make_resource::{Note, Project, rustfmt};

/// Create a page of the panel: a schema page, or with `--react`, a page that the host's React renders.
#[command("make:halogen-page")]
pub async fn make_page(
    /// The page, such as `Settings` or `Reports`.
    name: String,
    /// Render the page with a React component of the host's asset module, with typed props.
    #[arg(long)]
    react: bool,
    /// Overwrite the page if it exists.
    #[arg(long)]
    force: bool,
    console: &mut Console,
) -> u8 {
    let base = laravel::config().app.base_path.clone();
    match make(&base, &name, react, force) {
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

/// Writes `src/admin/pages/<name>.rs` under the project at `base`, with its React component when
/// `react`, and adds it to the panel.
pub(crate) fn make(base: &Path, name: &str, react: bool, force: bool) -> Result<Vec<Note>, String> {
    let studly = name.studly();
    let base_name = studly
        .strip_suffix("Page")
        .filter(|base| !base.is_empty())
        .unwrap_or(&studly);
    let (page, snake, kebab) = (format!("{base_name}Page"), base_name.snake(), base_name.kebab());
    let project = Project { base };
    let file = format!("src/admin/pages/{snake}.rs");
    let component = format!("resources/js/halogen/pages/{kebab}.tsx");
    for file in std::iter::once(&file).chain(react.then_some(&component)) {
        if project.path(file).exists() && !force {
            return Err(format!("{file} already exists. Pass --force to overwrite it."));
        }
    }

    let mut notes = Vec::new();
    let code = match react {
        true => react_page(base_name, &page, &kebab),
        false => schema_page(&page),
    };
    project.write(&file, &code)?;
    rustfmt(&project.path(&file));
    notes.push(Note::Done(format!("Created {file}.")));

    let pages = "src/admin/pages/mod.rs";
    let source = project.read(pages).unwrap_or_default();
    project.write(pages, &edit::add_module(&source, &snake, &page))?;
    let admin = "src/admin/mod.rs";
    let call = match react {
        true => format!(".custom_page::<pages::{page}>()"),
        false => format!(".page::<pages::{page}>()"),
    };
    match project.read(admin) {
        Ok(source) => {
            let declared = edit::add_public_module(&source, "pages");
            match add_page(&declared, &call) {
                Some(edited) => {
                    project.write(admin, &edited)?;
                    notes.push(Note::Done(format!("Added {page} to the panel in {admin}.")));
                }
                None => {
                    project.write(admin, &declared)?;
                    notes.push(Note::Snippet(format!("Add the page to the panel in {admin}"), call));
                }
            }
        }
        Err(_) => notes.push(Note::Snippet("Add the page to the panel".into(), call)),
    }

    if react {
        project.write(&component, &page_component(base_name, &kebab))?;
        notes.push(Note::Done(format!("Created {component}.")));
        let registration = format!("registerHalogenPage('{base_name}', () => import('./halogen/pages/{kebab}'));");
        register_in_extensions(&project, "registerHalogenPage", false, &registration, &mut notes)?;
        notes.push(Note::Warn(format!(
            "Run `cargo test` to export `{base_name}Props` to resources/js/halogen/{kebab}.gen.ts, and build {EXTENSIONS}."
        )));
    }
    Ok(notes)
}

/// Adds `call` to the panel: after its last `.resource(..)`, `.page::<..>()` or `.custom_page::<..>()`,
/// or else after `Panel::new(..)`. The source as it is when the panel has the page already, and none
/// when there is no panel to add it to.
fn add_page(source: &str, call: &str) -> Option<String> {
    if source.contains(call) {
        return Some(source.to_owned());
    }
    let lines: Vec<&str> = source.lines().collect();
    let indent = |line: &str| line[..line.len() - line.trim_start().len()].to_owned();
    let is_registration = |line: &&str| {
        let line = line.trim_start();
        [".resource(", ".page::<", ".custom_page::<"]
            .iter()
            .any(|start| line.starts_with(start))
            && line.trim_end().trim_end_matches(';').ends_with(')')
    };
    let (at, indent) = lines
        .iter()
        .rposition(is_registration)
        .map(|i| (i, indent(lines[i])))
        .or_else(|| {
            lines
                .iter()
                .rposition(|line| line.contains("Panel::new(") && line.trim_end().ends_with(')'))
                .map(|i| (i, indent(lines[i]) + "    "))
        })?;
    let anchor = lines[at].trim_end();
    let (anchor, semicolon) = match anchor.strip_suffix(';') {
        Some(anchor) => (anchor, ";"),
        None => (anchor, ""),
    };
    let mut out: Vec<String> = lines.iter().map(|line| (*line).to_owned()).collect();
    out[at] = anchor.to_owned();
    out.insert(at + 1, format!("{indent}{call}{semicolon}"));
    Some(out.join("\n") + "\n")
}

fn schema_page(page: &str) -> String {
    format!(
        r#"use halogen::form::Form;

use crate::policies::AdminPolicy;

/// A schema page of the panel, which needs no Node: its form lays out fields, entries and layouts.
#[halogen::page(policy = AdminPolicy::view_panel)]
impl {page} {{
    fn components(form: Form<()>) -> Form<()> {{
        form
    }}
}}
"#
    )
}

fn react_page(base: &str, page: &str, kebab: &str) -> String {
    let title = base.headline();
    format!(
        r#"use std::future::Future;

use halogen::custom::CustomPage;
use laravel::auth::{{Ability, Access}};
use serde::Serialize;

use crate::models::User;
use crate::policies::AdminPolicy;

/// What the `{base}` page component receives as `props`, which `cargo test` exports to
/// `resources/js/halogen/{kebab}.gen.ts`.
#[derive(Serialize, halogen::TS)]
#[ts(crate = "halogen::ts_rs", export, export_to = "../resources/js/halogen/{kebab}.gen.ts")]
#[serde(rename_all = "camelCase")]
pub struct {base}Props {{}}

/// A page of the panel that the `{base}` component of the asset module renders.
pub struct {page};

impl CustomPage for {page} {{
    type User = User;
    type Props = {base}Props;

    const COMPONENT: &'static str = "{base}";
    const SLUG: &'static str = "{kebab}";
    const TITLE: &'static str = "{title}";

    fn authorize(user: &User) -> impl Future<Output = laravel::Result<Access>> + Send {{
        Ability::check(AdminPolicy::view_panel, Some(user), ())
    }}

    async fn props(_user: &User) -> laravel::Result<{base}Props> {{
        Ok({base}Props {{}})
    }}
}}
"#
    )
}

fn page_component(base: &str, kebab: &str) -> String {
    format!(
        r#"import type {{ CustomPageProps }} from '@halogenhq/react';
import type {{ {base}Props }} from '../{kebab}.gen';

/** The `{base}` page, inside the panel's layout, which shows its title. */
export default function {base}({{ props }}: CustomPageProps<{base}Props>) {{
    return <div className="rounded-lg border bg-card p-6">{{JSON.stringify(props)}}</div>;
}}
"#
    )
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;

    use super::*;

    struct Scratch(PathBuf);

    impl Scratch {
        fn new(name: &str) -> Self {
            let dir = std::env::temp_dir().join(format!("halogen-make-page-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&dir);
            let scratch = Self(dir);
            scratch.write(
                "src/admin/mod.rs",
                "pub mod resources;\n\nuse halogen::Panel;\n\npub fn panel() -> Panel<User> {\n    \
                 Panel::new(AdminPolicy::view_panel)\n        .resource(resources::UserResource::new())\n}\n",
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
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn a_react_page_has_typed_props_a_component_and_a_registration() {
        let project = Scratch::new("react");

        make(&project.0, "SalesReports", true, false).unwrap();

        let page = project.read("src/admin/pages/sales_reports.rs");
        assert!(page.contains("impl CustomPage for SalesReportsPage {"), "{page}");
        assert!(page.contains(r#"const COMPONENT: &'static str = "SalesReports";"#));
        assert!(page.contains(r#"const SLUG: &'static str = "sales-reports";"#));
        assert!(page.contains(r#"const TITLE: &'static str = "Sales Reports";"#));
        assert!(page.contains(r#"export_to = "../resources/js/halogen/sales-reports.gen.ts""#));
        assert_eq!(
            project.read("src/admin/pages/mod.rs"),
            "mod sales_reports;\n\npub use sales_reports::SalesReportsPage;\n"
        );
        let admin = project.read("src/admin/mod.rs");
        assert!(admin.contains("pub mod pages;"), "{admin}");
        assert!(admin.contains(
            "        .resource(resources::UserResource::new())\n        .custom_page::<pages::SalesReportsPage>()\n}"
        ));
        let component = project.read("resources/js/halogen/pages/sales-reports.tsx");
        assert!(component.contains("CustomPageProps<SalesReportsProps>"), "{component}");
        assert!(component.contains("from '../sales-reports.gen'"));
        let extensions = project.read(EXTENSIONS);
        assert!(
            extensions.contains("registerHalogenPage('SalesReports', () => import('./halogen/pages/sales-reports'));"),
            "{extensions}"
        );
        assert!(
            !extensions.contains("lazy"),
            "a page loads through its own loader: {extensions}"
        );

        // Making it again keeps one registration of each.
        make(&project.0, "SalesReports", true, true).unwrap();
        assert_eq!(project.read("src/admin/mod.rs").matches("SalesReportsPage").count(), 1);
        assert_eq!(project.read(EXTENSIONS).matches("'SalesReports'").count(), 1);
    }

    #[test]
    fn a_schema_page_needs_no_component() {
        let project = Scratch::new("schema");

        make(&project.0, "SettingsPage", false, false).unwrap();

        let page = project.read("src/admin/pages/settings.rs");
        assert!(page.contains("#[halogen::page(policy = AdminPolicy::view_panel)]\nimpl SettingsPage {"));
        assert!(
            project
                .read("src/admin/mod.rs")
                .contains(".page::<pages::SettingsPage>()")
        );
        assert!(!project.0.join(EXTENSIONS).exists());
        assert_eq!(
            make(&project.0, "Settings", false, false).unwrap_err(),
            "src/admin/pages/settings.rs already exists. Pass --force to overwrite it."
        );
    }
}
