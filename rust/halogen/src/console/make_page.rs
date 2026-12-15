use std::path::Path;

use laravel::console::{Console, command};
use laravel::prelude::Inject;
use laravel::str::Str;

use super::edit;
use super::make_component::{ELEMENTS, EXTENSIONS, Listed, Module, Registration, app_tag};
use super::project::{Flags, Note, Project, report};
use super::stubs::render;
use crate::renderer::PanelRenderer;

/// What `make:halogen-page` writes.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    /// A schema page, which lays out its form in Rust.
    Schema,
    /// A schema page whose form `mount` fills and `submit` saves.
    Form,
    /// A schema page whose entries show what `mount` reads.
    ReadOnly,
    /// A `CustomPage`, which a component of the host's asset module renders.
    Custom,
    /// The user's profile: a schema page of their name and email, and their AI access.
    Profile,
    /// The sign-up page: a [`Registration`](crate::auth::Registration) that creates the user.
    Registration,
    /// A schema page that registers a new tenant, with the user as its first member.
    TenantRegistration,
    /// A schema page that edits the current tenant.
    TenantProfile,
}

/// Create a page of the panel: a schema page and its test, with `--form` one that edits its data and
/// with `--read-only` one that shows it, or with `--custom`, a page that a component of the host's
/// asset module renders, written for the panel's renderer, or with `--element` too, as a custom
/// element, which every renderer hosts. `--profile` makes the user's profile, and `--registration`
/// the page where guests sign up. In a panel with tenants, `--tenant-registration` makes the page that
/// registers a new tenant and `--tenant-profile` the tenant's profile, for the model that `--model` names
/// or else the page's name, as `Publication` in `RegisterPublication` and `EditPublicationProfile`. The page
/// joins the admin panel, or with `--panel Write` the panel of that ID type, in its module `src/write`.
#[command("make:halogen-page")]
pub(super) async fn make_page(
    renderer: Inject<PanelRenderer>,
    /// The page, such as `Settings` or `Reports`.
    name: String,
    /// Make a schema page whose form `mount` fills and `submit` saves.
    #[arg(long, conflicts_with_all = ["read_only", "custom", "profile", "registration", "tenant_registration", "tenant_profile"])]
    form: bool,
    /// Make a schema page whose entries show what `mount` reads, with no submit.
    #[arg(long, conflicts_with_all = ["custom", "profile", "registration", "tenant_registration", "tenant_profile"])]
    read_only: bool,
    /// Make a custom page, which a component of the host's asset module renders with typed props.
    #[arg(long, conflicts_with_all = ["profile", "registration", "tenant_registration", "tenant_profile"])]
    custom: bool,
    /// Write the custom page's component as a custom element, which imports no framework, rather than
    /// for the panel's renderer.
    #[arg(long, requires = "custom")]
    element: bool,
    /// Make the page the user's profile, which edits their name and email, shows their AI access and
    /// leads the user menu.
    #[arg(long, conflicts_with_all = ["registration", "tenant_registration", "tenant_profile"])]
    profile: bool,
    /// Make the page where guests sign up, whose `register` creates the user.
    #[arg(long, conflicts_with_all = ["tenant_registration", "tenant_profile"])]
    registration: bool,
    /// Make the page that registers a new tenant, whose `submit` creates it with the user as its member.
    #[arg(long, conflicts_with = "tenant_profile")]
    tenant_registration: bool,
    /// Make the current tenant's profile, whose `submit` updates the tenant.
    #[arg(long)]
    tenant_profile: bool,
    /// The panel that the page joins, by its ID type, such as `Write`: the page goes in its module,
    /// `src/write/pages/`. The admin panel by default.
    #[arg(long, value_name = "PANEL")]
    panel: Option<String>,
    #[command(flatten)] flags: Flags,
    console: &mut Console,
) -> u8 {
    let base = laravel::config().app.base_path.clone();
    let kind = match (
        form,
        read_only,
        custom,
        profile,
        registration,
        tenant_registration,
        tenant_profile,
    ) {
        (true, ..) => Kind::Form,
        (_, true, ..) => Kind::ReadOnly,
        (_, _, true, ..) => Kind::Custom,
        (_, _, _, true, ..) => Kind::Profile,
        (.., true, _, _) => Kind::Registration,
        (.., true, _) => Kind::TenantRegistration,
        (.., true) => Kind::TenantProfile,
        _ => Kind::Schema,
    };
    let module = match element {
        true => Module::Elements,
        false => Module::Extensions(&renderer),
    };
    let made = match kind {
        Kind::TenantRegistration | Kind::TenantProfile => tenant_model(&flags, &name).and_then(|tenant| {
            make(
                &base,
                &module,
                &name,
                kind,
                Some(&tenant),
                panel.as_deref(),
                flags.force,
            )
        }),
        _ => flags
            .without_model("make:halogen-page")
            .and_then(|()| make(&base, &module, &name, kind, None, panel.as_deref(), flags.force)),
    };
    report(console, made)
}

/// The model of a tenant's page: the one that `--model` names, or else the page's name without its `Register` or
/// `Edit` and its `Profile`, as `Publication` in `RegisterPublication` and `EditPublicationProfile`.
fn tenant_model(flags: &Flags, name: &str) -> Result<String, String> {
    let given: Vec<&str> = [(flags.path.is_some(), "--path"), (flags.generate, "--generate")]
        .into_iter()
        .filter_map(|(given, flag)| given.then_some(flag))
        .collect();
    if !given.is_empty() {
        return Err(format!(
            "A tenant's page reads no model's fields, so it takes no {}.",
            given.join(" or ")
        ));
    }
    if let Some(model) = &flags.model {
        return Ok(model.studly());
    }
    let studly = name.studly();
    let page = studly.strip_suffix("Page").unwrap_or(&studly);
    let page = page.strip_suffix("Profile").unwrap_or(page);
    let model = ["Register", "Edit"]
        .into_iter()
        .find_map(|verb| page.strip_prefix(verb))
        .unwrap_or(page);
    match model.is_empty() {
        true => Err("Name the tenant's model with --model, such as `--model Publication`.".to_owned()),
        false => Ok(model.to_owned()),
    }
}

/// Writes `src/<panel>/pages/<name>.rs` under the project at `base`, with the test of a schema page,
/// or the component of a [`Kind::Custom`] page from the renderer's template or the custom element's,
/// registered in `module`, and adds it to the panel whose ID type is `panel`, or else to the admin
/// panel. A tenant's page is for the model `tenant`.
pub(crate) fn make(
    base: &Path,
    module: &Module,
    name: &str,
    kind: Kind,
    tenant: Option<&str>,
    panel: Option<&str>,
    force: bool,
) -> Result<Vec<Note>, String> {
    let custom = kind == Kind::Custom;
    let panel = panel.map(Str::studly).filter(|panel| panel != "Admin");
    let directory = panel.as_deref().map_or_else(|| "admin".to_owned(), Str::snake);
    let studly = name.studly();
    let base_name = studly
        .strip_suffix("Page")
        .filter(|base| !base.is_empty())
        .unwrap_or(&studly);
    let (page, snake, kebab) = (format!("{base_name}Page"), base_name.snake(), base_name.kebab());
    let project = Project { base };
    let file = format!("src/{directory}/pages/{snake}.rs");
    let component = module.file("pages", &kebab);
    let test_stub = match kind {
        Kind::Schema | Kind::ReadOnly => Some("page.test.rs.stub"),
        Kind::Form => Some("page.form.test.rs.stub"),
        Kind::Custom | Kind::Profile | Kind::Registration | Kind::TenantRegistration | Kind::TenantProfile => None,
    };
    let test = test_stub.map(|_| format!("tests/{snake}_page.rs"));
    let schema = format!("resources/js/halogen/{kebab}.schema.json");
    for file in [
        Some(&file),
        custom.then_some(&component),
        custom.then_some(&schema),
        test.as_ref(),
    ]
    .into_iter()
    .flatten()
    {
        project.refuse_existing(file, force)?;
    }

    let mut notes = Vec::new();
    let title = base_name.headline();
    let tag = app_tag(&format!("{kebab}-page"));
    let (types, props) = (
        format!("../../../resources/js/halogen/{kebab}.schema"),
        format!("{base_name}Props"),
    );
    let tenant = tenant.unwrap_or_default();
    let tenant_headline = tenant.headline();
    let tenant_title = tenant_headline.to_lowercase();
    let tenant_slug = tenant.kebab();
    let exported = match kind {
        Kind::Form | Kind::ReadOnly => format!("{{{base_name}, {page}}}"),
        _ => page.clone(),
    };
    // The test names the panel's ID type and its pages, in the order that `cargo fmt` keeps.
    let tested = match kind {
        Kind::Form => exported.as_str(),
        _ => page.as_str(),
    };
    let mut imports = vec![
        format!("use app::{directory}::pages::{tested};"),
        "use app::models::User;".to_owned(),
    ];
    imports.extend(panel.iter().map(|panel| format!("use app::{directory}::{panel};")));
    imports.sort();
    let imports = imports.join("\n");
    let in_panel = panel
        .as_deref()
        .map(|panel| format!("\n        .panel::<{panel}>()"))
        .unwrap_or_default();
    let panel_slug = panel.as_deref().map_or_else(|| "admin".to_owned(), Str::kebab);
    let values = [
        ("tenant", tenant),
        ("tenant_headline", &tenant_headline),
        ("tenant_title", &tenant_title),
        ("tenant_slug", &tenant_slug),
        ("panel_slug", &panel_slug),
        ("imports", &imports),
        ("in_panel", &in_panel),
        ("page", page.as_str()),
        ("name", base_name),
        ("snake", &snake),
        ("kebab", &kebab),
        ("title", &title),
        ("tag", &tag),
        ("types", &types),
        ("props", &props),
    ];
    let stub = match kind {
        Kind::Schema => "page.rs.stub",
        Kind::Form => "page.form.rs.stub",
        Kind::ReadOnly => "page.read-only.rs.stub",
        Kind::Custom => "page.custom.rs.stub",
        Kind::Profile => "page.profile.rs.stub",
        Kind::Registration => "page.registration.rs.stub",
        Kind::TenantRegistration => "page.tenant-registration.rs.stub",
        Kind::TenantProfile => "page.tenant-profile.rs.stub",
    };
    project.write(&file, &render(&project.stub(stub), &values))?;
    notes.push(Note::Done(format!("Created {file}.")));
    if let (Some(test), Some(stub)) = (&test, test_stub) {
        project.write(test, &render(&project.stub(stub), &values))?;
        notes.push(Note::Done(format!("Created {test}.")));
    }

    let pages = format!("src/{directory}/pages/mod.rs");
    let source = project.read(&pages).unwrap_or_default();
    project.write(&pages, &edit::add_module(&source, &snake, &exported))?;
    let admin = format!("src/{directory}/mod.rs");
    let call = match kind {
        Kind::Schema | Kind::Form | Kind::ReadOnly => format!(".page::<pages::{page}>()"),
        Kind::Custom => format!(".custom_page::<pages::{page}>()"),
        Kind::Profile => format!(".profile::<pages::{page}>()"),
        Kind::Registration => format!(".registration::<pages::{page}>()"),
        Kind::TenantRegistration => format!(".tenant_registration::<pages::{page}>()"),
        Kind::TenantProfile => format!(".tenant_profile::<pages::{page}>()"),
    };
    match project.read(&admin) {
        Ok(source) => {
            let declared = edit::add_public_module(&source, "pages");
            match edit::add_to_panel(&declared, &call) {
                Some(edited) => {
                    project.write(&admin, &edited)?;
                    notes.push(Note::Done(format!("Added {page} to the panel in {admin}.")));
                }
                None => {
                    project.write(&admin, &declared)?;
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
        project.write(&schema, &render(&project.stub("component.schema.json.stub"), &values))?;
        notes.push(Note::Done(format!("Created {schema}.")));
        let registration = Registration {
            name: base_name,
            tag: &tag,
            file: &component,
            listed: Listed::Page,
            rust_type: format!("pages::{page}"),
            trait_path: "halogen::custom::CustomPage",
        };
        module.register(&project, &admin, &registration, &mut notes)?;
        notes.push(Note::Warn(match module {
            Module::Extensions(_) => format!(
                "Describe `{props}` in resources/js/halogen/{kebab}.schema.json, from which `npx json2ts -i \
                 'resources/js/halogen/*.schema.json' -o resources/js/halogen --unreachableDefinitions` generates its \
                 TypeScript, and run `npm run build:halogen` to build {EXTENSIONS}."
            ),
            Module::Elements => format!(
                "Describe `{props}` in resources/js/halogen/{kebab}.schema.json, from which `npx json2ts -i \
                 'resources/js/halogen/*.schema.json' -o resources/js/halogen --unreachableDefinitions` generates its \
                 TypeScript. {ELEMENTS} registers the page."
            ),
        }));
    }
    Ok(notes)
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;

    use super::super::make_component::without_layout;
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
            None,
            None,
            false,
        )
        .unwrap();

        let page = project.read("src/admin/pages/sales_reports.rs");
        assert!(page.contains("impl PanelPage for SalesReportsPage {"), "{page}");
        assert!(page.contains("impl CustomPage for SalesReportsPage {"), "{page}");
        assert!(page.contains(r#"const COMPONENT: &'static str = "SalesReports";"#));
        assert!(page.contains(r#"const SLUG: &'static str = "sales-reports";"#));
        assert!(page.contains(r#""Sales Reports".into()"#), "{page}");
        assert!(
            project
                .read("resources/js/halogen/sales-reports.schema.json")
                .contains(r#""title": "SalesReportsProps""#)
        );
        assert_eq!(
            project.read("src/admin/pages/mod.rs"),
            "mod sales_reports;\n\npub use sales_reports::SalesReportsPage;\n"
        );
        let admin = project.read("src/admin/mod.rs");
        assert!(admin.contains("pub mod pages;"), "{admin}");
        // The page, and the module that registers its component, whose manifest lists it.
        assert!(
            without_layout(&admin).contains(
                ".resource::<resources::UserResource>().custom_page::<pages::SalesReportsPage>().asset_module(\
                 halogen::AssetModule::new::<support::renderer::Fixture>(\"/build/halogen-extensions/extensions.js\").pages([\
                 pages::SalesReportsPage::COMPONENT]))}"
            ),
            "{admin}"
        );
        assert!(admin.contains("use halogen::custom::CustomPage;"), "{admin}");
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
            None,
            None,
            true,
        )
        .unwrap();
        let again = project.read("src/admin/mod.rs");
        assert_eq!(
            again.matches("custom_page::<pages::SalesReportsPage>").count(),
            1,
            "{again}"
        );
        assert_eq!(again.matches("SalesReportsPage::COMPONENT").count(), 1, "{again}");
        assert_eq!(project.read(EXTENSIONS).matches("'SalesReports'").count(), 1);
    }

    #[test]
    fn a_custom_page_joins_the_manifest_of_a_module_that_lists_only_components() {
        let project = Scratch::new("manifest");
        project.write(
            "src/admin/mod.rs",
            "pub mod components;\npub mod pages;\n\nuse halogen::custom::CustomField;\nuse halogen::{AssetModule, Panel};\n\n\
             pub fn panel() -> Panel<User> {\n    Panel::new(AdminPolicy::view_panel)\n        \
             .asset_module(AssetModule::new::<halogen::CustomElements>(\"/halogen/elements.js\").components([\
             components::Rating::COMPONENT]))\n}\n",
        );
        project.write(
            ELEMENTS,
            "registerHalogenElement('Rating', 'app-rating', () => import('./rating.js'));\n",
        );

        let notes = make(
            &project.0,
            &Module::Elements,
            "Calendar",
            Kind::Custom,
            None,
            None,
            false,
        )
        .unwrap();

        let admin = project.read("src/admin/mod.rs");
        assert_eq!(admin.matches(".asset_module(").count(), 1, "{admin}");
        assert!(
            without_layout(&admin)
                .contains(".components([components::Rating::COMPONENT]).pages([pages::CalendarPage::COMPONENT]))"),
            "{admin}"
        );
        assert!(admin.contains("CustomPage"), "{admin}");
        assert!(notes.contains(&Note::Done(
            "Listed Calendar in the manifest of the module that the panel in src/admin/mod.rs loads.".into()
        )));
    }

    #[test]
    fn a_custom_page_keeps_the_props_schema_of_a_component_of_its_name() {
        let project = Scratch::new("schema-collision");
        project.write(
            "resources/js/halogen/rating.schema.json",
            r#"{ "title": "RatingProps" }"#,
        );

        assert_eq!(
            make(&project.0, &Module::Elements, "Rating", Kind::Custom, None, None, false).unwrap_err(),
            "resources/js/halogen/rating.schema.json already exists. Pass --force to overwrite it."
        );
        assert!(!project.0.join("src/admin/pages/rating.rs").exists());
        assert_eq!(
            project.read("resources/js/halogen/rating.schema.json"),
            r#"{ "title": "RatingProps" }"#
        );
    }

    #[test]
    fn a_custom_pages_element_is_registered_for_every_renderer() {
        let project = Scratch::new("element");

        let notes = make(
            &project.0,
            &Module::Elements,
            "SalesReports",
            Kind::Custom,
            None,
            None,
            false,
        )
        .unwrap();

        let page = project.read("src/admin/pages/sales_reports.rs");
        assert!(page.contains("impl CustomPage for SalesReportsPage {"), "{page}");
        let element = project.read("public/halogen/pages/sales-reports.js");
        assert!(
            element.contains("class SalesReports extends HTMLElement {"),
            "{element}"
        );
        assert!(
            element.contains(
                "import('@halogenhq/core').HalogenPageElement<import('../../../resources/js/halogen/sales-reports.schema').SalesReportsProps>"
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
        let admin = project.read("src/admin/mod.rs");
        assert!(
            without_layout(&admin).contains(
                ".custom_page::<pages::SalesReportsPage>().asset_module(halogen::AssetModule::new::<\
                 halogen::CustomElements>(\"/halogen/elements.js\").pages([pages::SalesReportsPage::COMPONENT]))"
            ),
            "{admin}"
        );
        assert!(!notes.iter().any(|note| matches!(note, Note::Snippet(..))), "{notes:?}");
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
            None,
            None,
            false,
        )
        .unwrap();

        let page = project.read("src/admin/pages/settings.rs");
        assert!(
            page.contains("#[halogen::page(policy = AdminPolicy::view_panel)]\nimpl halogen::Page for SettingsPage {")
        );
        assert!(
            project
                .read("src/admin/mod.rs")
                .contains(".page::<pages::SettingsPage>()")
        );
        assert!(!project.0.join(EXTENSIONS).exists());
        let test = project.read("tests/settings_page.rs");
        assert!(test.contains("use app::admin::pages::SettingsPage;\n"), "{test}");
        assert!(test.contains("async fn the_settings_page_opens("), "{test}");
        assert!(test.contains(".page::<SettingsPage>()"), "{test}");
        assert!(test.contains(r#".equals("page.title", "Settings");"#), "{test}");
        assert_eq!(
            make(
                &project.0,
                &Module::Extensions(&renderer),
                "Settings",
                Kind::Schema,
                None,
                None,
                false
            )
            .unwrap_err(),
            "src/admin/pages/settings.rs already exists. Pass --force to overwrite it."
        );
    }

    #[test]
    fn a_page_of_another_panel_goes_in_its_module_and_joins_it() {
        let project = Scratch::new("other-panel");
        project.write(
            "src/write/mod.rs",
            "use halogen::Panel;\n\npub fn panel() -> Panel<User, Write> {\n    Panel::new(PortalPolicy::view_portal)\n        \
             .id::<Write>()\n        .path(\"/write\")\n}\n",
        );
        let renderer = PanelRenderer::of::<Fixture>();

        make(
            &project.0,
            &Module::Extensions(&renderer),
            "Guidelines",
            Kind::Form,
            None,
            Some("write"),
            false,
        )
        .unwrap();

        assert!(
            project
                .read("src/write/pages/guidelines.rs")
                .contains("impl halogen::Page for GuidelinesPage {")
        );
        assert_eq!(
            project.read("src/write/pages/mod.rs"),
            "mod guidelines;\n\npub use guidelines::{Guidelines, GuidelinesPage};\n"
        );
        let panel = project.read("src/write/mod.rs");
        assert!(panel.contains("pub mod pages;"), "{panel}");
        assert!(
            panel.contains(
                "        .id::<Write>()\n        .page::<pages::GuidelinesPage>()\n        .path(\"/write\")\n}"
            ),
            "{panel}"
        );
        assert!(!project.read("src/admin/mod.rs").contains("Guidelines"));
        let test = project.read("tests/guidelines_page.rs");
        assert!(
            test.contains(
                "use app::models::User;\nuse app::write::Write;\nuse app::write::pages::{Guidelines, GuidelinesPage};\n"
            ),
            "{test}"
        );
        assert!(
            test.contains("    app.halogen()\n        .panel::<Write>()\n        .page::<GuidelinesPage>()\n"),
            "{test}"
        );
        assert!(
            test.contains("    app.halogen()\n        .panel::<Write>()\n        .submit::<GuidelinesPage>("),
            "{test}"
        );

        // A custom page loads the asset module in its own panel.
        make(
            &project.0,
            &Module::Elements,
            "Schedule",
            Kind::Custom,
            None,
            Some("Write"),
            false,
        )
        .unwrap();
        assert!(without_layout(&project.read("src/write/mod.rs")).contains(
            ".asset_module(halogen::AssetModule::new::<halogen::CustomElements>(\"/halogen/elements.js\").pages([\
                 pages::SchedulePage::COMPONENT]))"
        ));
        assert!(!project.read("src/admin/mod.rs").contains("asset_module"));
    }

    #[test]
    fn a_form_page_has_its_data_a_field_mount_submit_and_a_test() {
        let project = Scratch::new("form");

        let renderer = PanelRenderer::of::<Fixture>();
        let notes = make(
            &project.0,
            &Module::Extensions(&renderer),
            "Newsletter",
            Kind::Form,
            None,
            None,
            false,
        )
        .unwrap();

        let page = project.read("src/admin/pages/newsletter.rs");
        assert!(
            page.contains("pub struct Newsletter {\n    pub title: String,\n}"),
            "{page}"
        );
        assert!(page.contains("impl halogen::Page for NewsletterPage {"), "{page}");
        assert!(page.contains("TextInput::new(Newsletter::title).required()"), "{page}");
        assert!(page.contains("async fn mount(_user: &User) -> laravel::Result<Option<Newsletter>> {"));
        assert!(page.contains("async fn submit(_user: &User, _data: Newsletter) -> laravel::Result<ActionResult> {"));
        assert_eq!(
            project.read("src/admin/pages/mod.rs"),
            "mod newsletter;\n\npub use newsletter::{Newsletter, NewsletterPage};\n"
        );
        let test = project.read("tests/newsletter_page.rs");
        assert!(
            test.contains("use app::admin::pages::{Newsletter, NewsletterPage};\n"),
            "{test}"
        );
        assert!(test.contains(r#".equals("record.title", "Newsletter");"#), "{test}");
        assert!(
            test.contains(r#".submit::<NewsletterPage>(FormData::new().set(Newsletter::title, "Newsletter"))"#),
            "{test}"
        );
        assert!(
            test.contains(r#".assert_notified(Status::Success, "Saved.");"#),
            "{test}"
        );
        assert!(!test.contains("{{"), "{test}");
        assert!(notes.contains(&Note::Done("Created tests/newsletter_page.rs.".into())));
        assert!(!project.0.join(EXTENSIONS).exists());
        assert_eq!(
            make(
                &project.0,
                &Module::Extensions(&renderer),
                "Newsletter",
                Kind::Form,
                None,
                None,
                false
            )
            .unwrap_err(),
            "src/admin/pages/newsletter.rs already exists. Pass --force to overwrite it."
        );
    }

    #[test]
    fn a_read_only_page_shows_its_data_with_no_submit() {
        let project = Scratch::new("read-only");

        let renderer = PanelRenderer::of::<Fixture>();
        make(
            &project.0,
            &Module::Extensions(&renderer),
            "Usage",
            Kind::ReadOnly,
            None,
            None,
            false,
        )
        .unwrap();

        let page = project.read("src/admin/pages/usage.rs");
        assert!(page.contains("TextEntry::new(Usage::title)"), "{page}");
        assert!(page.contains("async fn mount(_user: &User) -> laravel::Result<Option<Usage>> {"));
        assert!(!page.contains("submit"), "{page}");
        let test = project.read("tests/usage_page.rs");
        assert!(test.contains("async fn the_usage_page_opens("), "{test}");
        assert!(!test.contains(".submit::<"), "{test}");
    }

    #[test]
    fn a_profile_page_edits_the_name_and_email_and_leads_the_user_menu() {
        let project = Scratch::new("profile");

        make(
            &project.0,
            &Module::Extensions(&PanelRenderer::of::<Fixture>()),
            "EditProfile",
            Kind::Profile,
            None,
            None,
            false,
        )
        .unwrap();

        let page = project.read("src/admin/pages/edit_profile.rs");
        assert!(
            page.contains(r#"#[halogen::page(slug = "profile", title = "Profile", policy = AdminPolicy::view_panel)]"#),
            "{page}"
        );
        assert!(page.contains("impl halogen::Page for EditProfilePage {"));
        assert!(page.contains("TextInput::new(Profile::current_password)"));
        assert!(
            without_layout(&page).contains("halogen::auth::check_current_password(user,"),
            "{page}"
        );
        assert!(page.contains("Rule::unique(User::email).ignore(user.id)"));
        assert!(page.contains(".email_verified_at(None::<Timestamp>)"));
        assert!(page.contains("AiAccess::new(),"), "{page}");
        let admin = project.read("src/admin/mod.rs");
        assert!(
            admin.contains(
                "        .resource::<resources::UserResource>()\n        .profile::<pages::EditProfilePage>()\n}"
            ),
            "{admin}"
        );
        assert!(!project.0.join(EXTENSIONS).exists());
    }

    #[test]
    fn a_registration_page_creates_the_user_and_joins_the_panel() {
        let project = Scratch::new("registration");

        make(
            &project.0,
            &Module::Extensions(&PanelRenderer::of::<Fixture>()),
            "Register",
            Kind::Registration,
            None,
            None,
            false,
        )
        .unwrap();

        let page = project.read("src/admin/pages/register.rs");
        assert!(page.contains("pub struct RegisterPage;"), "{page}");
        assert!(page.contains("impl Registration for RegisterPage {"), "{page}");
        assert!(page.contains("Rule::unique(User::email)"), "{page}");
        assert!(!project.0.join("tests/register_page.rs").exists());
        let admin = project.read("src/admin/mod.rs");
        assert!(
            admin.contains(
                "        .resource::<resources::UserResource>()\n        .registration::<pages::RegisterPage>()\n}"
            ),
            "{admin}"
        );
    }

    #[test]
    fn a_tenant_registration_page_creates_the_tenant_unless_its_slug_is_the_panels() {
        let project = Scratch::new("tenant-registration");
        let flags = Flags::default();
        let tenant = tenant_model(&flags, "RegisterPublication").unwrap();
        assert_eq!(tenant, "Publication");

        make(
            &project.0,
            &Module::Extensions(&PanelRenderer::of::<Fixture>()),
            "RegisterPublication",
            Kind::TenantRegistration,
            Some(&tenant),
            None,
            false,
        )
        .unwrap();

        let page = project.read("src/admin/pages/register_publication.rs");
        assert!(
            page.contains(
                r#"#[halogen::page(slug = "new", title = "Register publication", policy = PublicationPolicy::create)]"#
            ),
            "{page}"
        );
        assert!(
            page.contains("impl halogen::Page for RegisterPublicationPage {"),
            "{page}"
        );
        assert!(page.contains("pub struct NewPublication {"), "{page}");
        assert!(
            page.contains("if halogen::tenancy::is_reserved_slug(&data.slug) {"),
            "{page}"
        );
        assert!(page.contains("Rule::unique(Publication::slug)"), "{page}");
        assert!(page.contains("tenant.users().attach(user).await?;"), "{page}");
        assert!(!page.contains("{{"), "{page}");
        assert!(
            project
                .read("src/admin/mod.rs")
                .contains("        .tenant_registration::<pages::RegisterPublicationPage>()\n}")
        );
    }

    #[test]
    fn a_tenant_profile_edits_the_current_tenant() {
        let project = Scratch::new("tenant-profile");
        assert_eq!(
            tenant_model(&Flags::default(), "EditPublicationProfile").as_deref(),
            Ok("Publication")
        );
        let flags = Flags {
            model: Some("blog_publication".into()),
            ..Flags::default()
        };
        let tenant = tenant_model(&flags, "Settings").unwrap();

        make(
            &project.0,
            &Module::Extensions(&PanelRenderer::of::<Fixture>()),
            "EditBlogProfile",
            Kind::TenantProfile,
            Some(&tenant),
            None,
            false,
        )
        .unwrap();

        let page = project.read("src/admin/pages/edit_blog_profile.rs");
        assert!(
            page.contains(
                r#"#[halogen::page(slug = "blog-publication", title = "Blog Publication profile", policy = BlogPublicationPolicy::update)]"#
            ),
            "{page}"
        );
        assert!(
            page.contains("let key = halogen::tenancy::key::<BlogPublication>()?;"),
            "{page}"
        );
        assert!(page.contains("pub struct BlogPublicationProfile {"), "{page}");
        assert!(
            project
                .read("src/admin/mod.rs")
                .contains(".tenant_profile::<pages::EditBlogProfilePage>()")
        );
        assert_eq!(
            tenant_model(&Flags::default(), "EditProfile").unwrap_err(),
            "Name the tenant's model with --model, such as `--model Publication`."
        );
        assert!(tenant_model(&Flags::with(true, false), "RegisterPublication").is_err());
    }
}
