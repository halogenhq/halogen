use std::path::Path;

use laravel::console::{Console, command};
use laravel::str::Str;

use super::edit;
use super::make_component::{EXTENSIONS, register_in_extensions};
use super::make_resource::{Note, Project, rustfmt};

/// What `make:halogen-page` writes.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    /// A schema page, which lays out its form in Rust.
    Schema,
    /// A page that a React component of the host's asset module renders.
    React,
    /// The user's profile: a schema page of their name and email.
    Profile,
}

/// Create a page of the panel: a schema page, or with `--react`, a page that the host's React renders.
#[command("make:halogen-page")]
pub async fn make_page(
    /// The page, such as `Settings` or `Reports`.
    name: String,
    /// Render the page with a React component of the host's asset module, with typed props.
    #[arg(long, conflicts_with = "profile")]
    react: bool,
    /// Make the page the user's profile, which edits their name and email and leads the user menu.
    #[arg(long)]
    profile: bool,
    /// Overwrite the page if it exists.
    #[arg(long)]
    force: bool,
    console: &mut Console,
) -> u8 {
    let base = laravel::config().app.base_path.clone();
    let kind = match (react, profile) {
        (true, _) => Kind::React,
        (_, true) => Kind::Profile,
        _ => Kind::Schema,
    };
    match make(&base, &name, kind, force) {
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

/// Writes `src/admin/pages/<name>.rs` under the project at `base`, with its React component for a
/// [`Kind::React`] page, and adds it to the panel.
pub(crate) fn make(base: &Path, name: &str, kind: Kind, force: bool) -> Result<Vec<Note>, String> {
    let react = kind == Kind::React;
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
    let code = match kind {
        Kind::Schema => schema_page(&page),
        Kind::React => react_page(base_name, &page, &kebab),
        Kind::Profile => profile_page(&page),
    };
    project.write(&file, &code)?;
    rustfmt(&project.path(&file));
    notes.push(Note::Done(format!("Created {file}.")));

    let pages = "src/admin/pages/mod.rs";
    let source = project.read(pages).unwrap_or_default();
    project.write(pages, &edit::add_module(&source, &snake, &page))?;
    let admin = "src/admin/mod.rs";
    let call = match kind {
        Kind::Schema => format!(".page::<pages::{page}>()"),
        Kind::React => format!(".custom_page::<pages::{page}>()"),
        Kind::Profile => format!(".profile::<pages::{page}>()"),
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

/// Adds `call` to the panel: after its last `.resource(..)`, `.page::<..>()`, `.custom_page::<..>()` or
/// `.profile::<..>()`, or else after `Panel::new(..)`. The source as it is when the panel has the page already, and none
/// when there is no panel to add it to.
fn add_page(source: &str, call: &str) -> Option<String> {
    if source.contains(call) {
        return Some(source.to_owned());
    }
    let lines: Vec<&str> = source.lines().collect();
    let indent = |line: &str| line[..line.len() - line.trim_start().len()].to_owned();
    let is_registration = |line: &&str| {
        let line = line.trim_start();
        [".resource(", ".page::<", ".custom_page::<", ".profile::<"]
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

/// The user's profile, which edits the name and the email of the skeleton's `User`. A new email needs
/// the current password, isn't another user's, and is unverified until the user opens the link that
/// the panel's `email_verification` sends it.
fn profile_page(page: &str) -> String {
    format!(
        r#"use halogen::form::{{Form, TextInput}};
use halogen::json::{{Map, Value}};
use halogen::{{ActionResult, Input}};
use laravel::auth::Authenticatable;
use laravel::time::Timestamp;
use laravel::validation::{{DatabaseRules, InvalidInput, Rule, Rules}};
use serde::{{Deserialize, Serialize}};

use crate::models::User;
use crate::policies::AdminPolicy;

/// What the profile edits of the logged-in user.
#[derive(Input, Serialize, Deserialize)]
pub struct Profile {{
    pub name: String,
    pub email: String,
    /// The current password, which a new email needs, and which the page never shows.
    #[serde(default, skip_serializing)]
    pub current_password: Option<String>,
}}

/// The logged-in user's profile, which leads the user menu, with the form that changes their password
/// below it. Add any other column of the user to `Profile`, the form and the update.
#[halogen::page(slug = "profile", title = "Profile", policy = AdminPolicy::view_panel)]
impl {page} {{
    fn components(form: Form<Profile>) -> Form<Profile> {{
        form.components((
            TextInput::new(Profile::name).required().max_length(255),
            TextInput::new(Profile::email).email().required().max_length(255),
            TextInput::new(Profile::current_password)
                .label("Current password")
                .password()
                .hint("Needed to change your email address."),
        ))
    }}

    fn mount(user: &User) -> laravel::Result<Profile> {{
        Ok(Profile {{
            name: user.name.clone(),
            email: user.email.clone(),
            current_password: None,
        }})
    }}

    async fn submit(user: &User, profile: Profile) -> laravel::Result<ActionResult> {{
        let is_new_email = profile.email != user.email;
        if is_new_email {{
            let current = profile.current_password.unwrap_or_default();
            let is_current = match user.auth_password() {{
                Some(hash) => laravel::hash::check(&current, hash).await,
                None => false,
            }};
            if !is_current {{
                return Err(InvalidInput::new()
                    .with("current_password", "The password is incorrect.")
                    .into());
            }}
            let input = Map::from_iter([("email".to_owned(), Value::from(profile.email.as_str()))]);
            Rules::new()
                .field("email", [Rule::unique(User::email).ignore(user.id)])
                .validate(&input)
                .await?;
        }}

        let mut user = user.clone();
        let mut update = user.update().name(profile.name).email(profile.email);
        // A new address is unverified until its owner opens the link that the panel sends it.
        if is_new_email {{
            update = update.email_verified_at(None::<Timestamp>);
        }}
        update.await?;
        Ok(ActionResult::default())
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

        make(&project.0, "SalesReports", Kind::React, false).unwrap();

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
        make(&project.0, "SalesReports", Kind::React, true).unwrap();
        assert_eq!(project.read("src/admin/mod.rs").matches("SalesReportsPage").count(), 1);
        assert_eq!(project.read(EXTENSIONS).matches("'SalesReports'").count(), 1);
    }

    #[test]
    fn a_schema_page_needs_no_component() {
        let project = Scratch::new("schema");

        make(&project.0, "SettingsPage", Kind::Schema, false).unwrap();

        let page = project.read("src/admin/pages/settings.rs");
        assert!(page.contains("#[halogen::page(policy = AdminPolicy::view_panel)]\nimpl SettingsPage {"));
        assert!(
            project
                .read("src/admin/mod.rs")
                .contains(".page::<pages::SettingsPage>()")
        );
        assert!(!project.0.join(EXTENSIONS).exists());
        assert_eq!(
            make(&project.0, "Settings", Kind::Schema, false).unwrap_err(),
            "src/admin/pages/settings.rs already exists. Pass --force to overwrite it."
        );
    }

    #[test]
    fn a_profile_page_edits_the_name_and_email_and_leads_the_user_menu() {
        let project = Scratch::new("profile");

        make(&project.0, "EditProfile", Kind::Profile, false).unwrap();

        let page = project.read("src/admin/pages/edit_profile.rs");
        assert!(
            page.contains(r#"#[halogen::page(slug = "profile", title = "Profile", policy = AdminPolicy::view_panel)]"#),
            "{page}"
        );
        assert!(page.contains("impl EditProfilePage {"));
        assert!(page.contains("TextInput::new(Profile::current_password)"));
        assert!(page.contains("Rule::unique(User::email).ignore(user.id)"));
        assert!(page.contains(".email_verified_at(None::<Timestamp>)"));
        let admin = project.read("src/admin/mod.rs");
        assert!(
            admin.contains(
                "        .resource(resources::UserResource::new())\n        .profile::<pages::EditProfilePage>()\n}"
            ),
            "{admin}"
        );
        assert!(!project.0.join(EXTENSIONS).exists());
    }
}
