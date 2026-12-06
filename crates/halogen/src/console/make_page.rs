use std::path::Path;

use laravel::console::{Console, command};
use laravel::prelude::Inject;
use laravel::str::Str;

use super::edit;
use super::make_component::{ELEMENTS, EXTENSIONS, Module, app_tag};
use super::project::{Flags, Note, Project, report};
use super::stubs::render;
use crate::renderer::PanelRenderer;

/// What `make:halogen-page` writes.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    /// A schema page, which lays out its form in Rust.
    Schema,
    /// A `CustomPage`, which a component of the host's asset module renders.
    Custom,
    /// The user's profile: a schema page of their name and email.
    Profile,
}

/// Create a page of the panel: a schema page, or with `--custom`, a page that a component of the host's
/// asset module renders, written for the panel's renderer, or with `--element` too, as a custom
/// element, which every renderer hosts.
#[command("make:halogen-page")]
pub async fn make_page(
    renderer: Inject<PanelRenderer>,
    /// The page, such as `Settings` or `Reports`.
    name: String,
    /// Make a custom page, which a component of the host's asset module renders with typed props.
    #[arg(long, conflicts_with = "profile")]
    custom: bool,
    /// Write the custom page's component as a custom element, which imports no framework, rather than
    /// for the panel's renderer.
    #[arg(long, requires = "custom")]
    element: bool,
    /// Make the page the user's profile, which edits their name and email and leads the user menu.
    #[arg(long)]
    profile: bool,
    #[command(flatten)] flags: Flags,
    console: &mut Console,
) -> u8 {
    let base = laravel::config().app.base_path.clone();
    let kind = match (custom, profile) {
        (true, _) => Kind::Custom,
        (_, true) => Kind::Profile,
        _ => Kind::Schema,
    };
    let module = match element {
        true => Module::Elements,
        false => Module::Extensions(&renderer),
    };
    let made = flags
        .without_model("make:halogen-page")
        .and_then(|()| make(&base, &module, &name, kind, flags.force));
    report(console, made)
}

/// Writes `src/admin/pages/<name>.rs` under the project at `base`, with its component for a
/// [`Kind::Custom`] page from the renderer's template or the custom element's, registered in
/// `module`, and adds it to the panel.
pub(crate) fn make(base: &Path, module: &Module, name: &str, kind: Kind, force: bool) -> Result<Vec<Note>, String> {
    let custom = kind == Kind::Custom;
    let studly = name.studly();
    let base_name = studly
        .strip_suffix("Page")
        .filter(|base| !base.is_empty())
        .unwrap_or(&studly);
    let (page, snake, kebab) = (format!("{base_name}Page"), base_name.snake(), base_name.kebab());
    let project = Project { base };
    let file = format!("src/admin/pages/{snake}.rs");
    let component = module.file("pages", &kebab);
    for file in std::iter::once(&file).chain(custom.then_some(&component)) {
        project.refuse_existing(file, force)?;
    }

    let mut notes = Vec::new();
    let title = base_name.headline();
    let tag = app_tag(&format!("{kebab}-page"));
    let (types, props) = (
        format!("../../../resources/js/halogen/{kebab}.gen"),
        format!("{base_name}Props"),
    );
    let values = [
        ("page", page.as_str()),
        ("name", base_name),
        ("kebab", &kebab),
        ("title", &title),
        ("tag", &tag),
        ("types", &types),
        ("props", &props),
    ];
    let code = match kind {
        Kind::Schema => render(&project.stub("page.rs.stub"), &values),
        Kind::Custom => render(&project.stub("page.custom.rs.stub"), &values),
        Kind::Profile => render(&project.stub("page.profile.rs.stub"), &values),
    };
    project.write(&file, &code)?;
    notes.push(Note::Done(format!("Created {file}.")));

    let pages = "src/admin/pages/mod.rs";
    let source = project.read(pages).unwrap_or_default();
    project.write(pages, &edit::add_module(&source, &snake, &page))?;
    let admin = "src/admin/mod.rs";
    let call = match kind {
        Kind::Schema => format!(".page::<pages::{page}>()"),
        Kind::Custom => format!(".custom_page::<pages::{page}>()"),
        Kind::Profile => format!(".profile::<pages::{page}>()"),
    };
    match project.read(admin) {
        Ok(source) => {
            let declared = edit::add_public_module(&source, "pages");
            match edit::add_to_panel(&declared, &call) {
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

    if custom {
        let template = match module {
            Module::Extensions(renderer) => project.renderer_stub(renderer, "page.custom"),
            Module::Elements => project.stub("element.page.js.stub"),
        };
        project.write(&component, &render(&template, &values))?;
        notes.push(Note::Done(format!("Created {component}.")));
        module.register(&project, "registerHalogenPage", base_name, &tag, &component, &mut notes)?;
        notes.push(Note::Warn(match module {
            Module::Extensions(_) => format!(
                "Run `cargo test` to export `{props}` to resources/js/halogen/{kebab}.gen.ts, and build {EXTENSIONS}."
            ),
            Module::Elements => format!(
                "Run `cargo test` to export `{props}` to resources/js/halogen/{kebab}.gen.ts. {ELEMENTS} registers \
                 the page."
            ),
        }));
    }
    Ok(notes)
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;

    use super::*;
    use crate::renderer::fixture::Fixture;

    struct Scratch(PathBuf);

    impl Scratch {
        fn new(name: &str) -> Self {
            let dir = std::env::temp_dir().join(format!("halogen-make-page-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&dir);
            let scratch = Self(dir);
            scratch.write(
                "src/admin/mod.rs",
                "pub mod resources;\n\nuse halogen::Panel;\n\npub fn panel() -> Panel<User> {\n    \
                 Panel::new(AdminPolicy::view_panel)\n        .resource::<resources::UserResource>()\n}\n",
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
    fn a_custom_page_has_typed_props_a_component_and_a_registration() {
        let project = Scratch::new("custom");
        let renderer = PanelRenderer::of::<Fixture>();

        make(
            &project.0,
            &Module::Extensions(&renderer),
            "SalesReports",
            Kind::Custom,
            false,
        )
        .unwrap();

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
            "        .resource::<resources::UserResource>()\n        .custom_page::<pages::SalesReportsPage>()\n}"
        ));
        // The renderer's template, in its extension.
        let component = project.read("resources/js/halogen/pages/sales-reports.js");
        assert!(component.contains("The `SalesReports` page."), "{component}");
        let extensions = project.read(EXTENSIONS);
        assert!(
            extensions.contains("registerHalogenPage('SalesReports', () => import('./halogen/pages/sales-reports'));"),
            "{extensions}"
        );
        assert!(
            extensions.contains("import { registerHalogenPage } from '@halogenhq/core/registry';"),
            "{extensions}"
        );

        // Making it again keeps one registration of each.
        make(
            &project.0,
            &Module::Extensions(&renderer),
            "SalesReports",
            Kind::Custom,
            true,
        )
        .unwrap();
        assert_eq!(project.read("src/admin/mod.rs").matches("SalesReportsPage").count(), 1);
        assert_eq!(project.read(EXTENSIONS).matches("'SalesReports'").count(), 1);
    }

    #[test]
    fn a_custom_pages_element_is_registered_for_every_renderer() {
        let project = Scratch::new("element");

        let notes = make(&project.0, &Module::Elements, "SalesReports", Kind::Custom, false).unwrap();

        let page = project.read("src/admin/pages/sales_reports.rs");
        assert!(page.contains("impl CustomPage for SalesReportsPage {"), "{page}");
        let element = project.read("public/halogen/pages/sales-reports.js");
        assert!(
            element.contains("class SalesReports extends HTMLElement {"),
            "{element}"
        );
        assert!(
            element.contains(
                "import('@halogenhq/core').HalogenPageElement<import('../../../resources/js/halogen/sales-reports.gen').SalesReportsProps>"
            ),
            "{element}"
        );
        assert!(element.contains("customElements.define('app-sales-reports-page', SalesReports);"));
        assert!(
            project.read(ELEMENTS).contains(
                "registerHalogenElement('SalesReports', 'app-sales-reports-page', () => import('./pages/sales-reports.js'));"
            )
        );
        assert!(!project.0.join(EXTENSIONS).exists());
        assert!(
            notes
                .iter()
                .any(|note| matches!(note, Note::Snippet(_, code) if code.contains("CustomElements")))
        );
    }

    #[test]
    fn a_schema_page_needs_no_component() {
        let project = Scratch::new("schema");

        let renderer = PanelRenderer::of::<Fixture>();
        make(
            &project.0,
            &Module::Extensions(&renderer),
            "SettingsPage",
            Kind::Schema,
            false,
        )
        .unwrap();

        let page = project.read("src/admin/pages/settings.rs");
        assert!(page.contains("#[halogen::page(policy = AdminPolicy::view_panel)]\nimpl SettingsPage {"));
        assert!(
            project
                .read("src/admin/mod.rs")
                .contains(".page::<pages::SettingsPage>()")
        );
        assert!(!project.0.join(EXTENSIONS).exists());
        assert_eq!(
            make(
                &project.0,
                &Module::Extensions(&renderer),
                "Settings",
                Kind::Schema,
                false
            )
            .unwrap_err(),
            "src/admin/pages/settings.rs already exists. Pass --force to overwrite it."
        );
    }

    #[test]
    fn a_profile_page_edits_the_name_and_email_and_leads_the_user_menu() {
        let project = Scratch::new("profile");

        make(
            &project.0,
            &Module::Extensions(&PanelRenderer::of::<Fixture>()),
            "EditProfile",
            Kind::Profile,
            false,
        )
        .unwrap();

        let page = project.read("src/admin/pages/edit_profile.rs");
        assert!(
            page.contains(r#"#[halogen::page(slug = "profile", title = "Profile", policy = AdminPolicy::view_panel)]"#),
            "{page}"
        );
        assert!(page.contains("impl EditProfilePage {"));
        assert!(page.contains("TextInput::new(Profile::current_password)"));
        assert!(page.contains("halogen::check_current_password(user, "));
        assert!(page.contains("Rule::unique(User::email).ignore(user.id)"));
        assert!(page.contains(".email_verified_at(None::<Timestamp>)"));
        let admin = project.read("src/admin/mod.rs");
        assert!(
            admin.contains(
                "        .resource::<resources::UserResource>()\n        .profile::<pages::EditProfilePage>()\n}"
            ),
            "{admin}"
        );
        assert!(!project.0.join(EXTENSIONS).exists());
    }
}
