use std::path::Path;

use laravel::console::{Console, command};
use laravel::prelude::Inject;
use laravel::str::Str;

use super::project::{Flags, Note, Project, report};
use crate::renderer::PanelRenderer;

/// Create another panel beside the admin panel: `src/<name>/mod.rs` with the panel's ID type, which
/// `url_in::<Write>` and `app.halogen().panel::<Write>()` name, and the panel at `/<name>`, drawn by the
/// renderer that `HalogenServiceProvider` names, then declare the module and register the panel in
/// `src/app.rs`, as `halogen:install` does the admin panel.
#[command("make:halogen-panel")]
pub(super) async fn make_panel(
    renderer: Inject<PanelRenderer>,
    /// The panel's ID type, such as `Write`, whose snake case names its module and its path.
    name: String,
    #[command(flatten)] flags: Flags,
    console: &mut Console,
) -> u8 {
    let base = laravel::config().app.base_path.clone();
    let made = flags
        .without_model("make:halogen-panel")
        .and_then(|()| make(&base, &renderer, &name, flags.force));
    report(console, made)
}

/// Writes the panel `name` under the project at `base`, drawn by `renderer`, and registers it.
pub(crate) fn make(base: &Path, renderer: &PanelRenderer, name: &str, force: bool) -> Result<Vec<Note>, String> {
    let id = name.studly();
    let (module, slug) = (id.snake(), id.kebab());
    if id.is_empty() || module == "admin" {
        return Err(format!(
            "`{name}` can't name another panel: `halogen:install` writes the admin panel, whose ID type is \
             `halogen::Admin`."
        ));
    }
    let project = Project { base };
    let file = format!("src/{module}/mod.rs");
    project.refuse_existing(&file, force)?;

    let title = id.headline();
    let values = [
        ("id", id.as_str()),
        ("slug", &slug),
        ("title", &title),
        ("renderer", renderer.path),
    ];
    project.write(&file, &project.render("panel.rs.stub", &values))?;
    let mut notes = vec![Note::Done(format!("Created the {title} panel in {file}."))];

    project.declare_in_lib(&module, &mut notes)?;
    project.register_panel(&module, &mut notes)?;
    notes.push(Note::Warn(format!(
        "The panel lets in whom `AdminPolicy::view_panel` admits: give it a rule of its own in {file}, then open \
         /{slug}."
    )));
    Ok(notes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Renderer;
    use crate::console::scratch::Scratch;
    use crate::renderer::fixture::Fixture;

    const APP_RS: &str = "use laravel::Application;
use laravel::foundation::ApplicationBuilder;

use crate::admin;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_providers(|providers| {
            providers.add(admin::panel());
        })
}
";

    const LIB_RS: &str = "pub mod admin;\nmod app;\npub mod models;\npub mod policies;\n\npub use \
                          app::create;\n\n#[cfg(doctest)]\nmod docs;\n";

    /// An application whose `halogen:install` has run.
    fn installed() -> Scratch {
        Scratch::new(&[
            ("rustfmt.toml", "max_width = 120\n"),
            ("src/app.rs", APP_RS),
            ("src/lib.rs", LIB_RS),
        ])
    }

    #[test]
    fn writes_the_panels_id_type_and_registers_it_beside_the_admin_panel() {
        let project = installed();

        let notes = make(&project.0, &PanelRenderer::of::<Fixture>(), "Write", false).unwrap();

        let panel = project.read("src/write/mod.rs");
        assert!(
            panel.contains("pub struct Write;\n\nimpl PanelId for Write {\n"),
            "{panel}"
        );
        assert!(panel.contains(r#"const ID: &'static str = "write";"#), "{panel}");
        assert!(
            panel.contains(&format!(
                "pub fn panel() -> Panel<User, Write> {{\n    Panel::new(AdminPolicy::view_panel)\n        \
                 .id::<Write>()\n        .path(\"/write\")\n        .renderer::<{}>()\n}}\n",
                Fixture::PATH
            )),
            "{panel}"
        );
        assert_eq!(
            project.read("src/lib.rs"),
            "pub mod admin;\nmod app;\npub mod models;\npub mod policies;\npub mod write;\n\npub use app::create;\n\n#[cfg(doctest)]\nmod docs;\n"
        );
        let app = project.read("src/app.rs");
        assert!(app.contains("use crate::admin;\nuse crate::write;\n"), "{app}");
        assert!(
            app.contains("        providers.add(admin::panel());\n        providers.add(write::panel());\n"),
            "{app}"
        );
        assert!(
            notes.contains(&Note::Done("Registered the panel in src/app.rs.".into())),
            "{notes:?}"
        );

        // Once written, the panel stays as it is, and its registration once.
        assert_eq!(
            make(&project.0, &PanelRenderer::of::<Fixture>(), "Write", false).unwrap_err(),
            "src/write/mod.rs already exists. Pass --force to overwrite it."
        );
        make(&project.0, &PanelRenderer::of::<Fixture>(), "Write", true).unwrap();
        assert_eq!(project.read("src/app.rs"), app);
    }

    #[test]
    fn a_name_of_words_is_a_kebab_case_path_and_a_snake_case_module() {
        let project = installed();

        make(&project.0, &PanelRenderer::of::<Fixture>(), "ContributorPortal", false).unwrap();

        let panel = project.read("src/contributor_portal/mod.rs");
        assert!(
            panel.contains(r#"const ID: &'static str = "contributor-portal";"#),
            "{panel}"
        );
        assert!(panel.contains(r#".path("/contributor-portal")"#), "{panel}");
        assert!(
            project
                .read("src/app.rs")
                .contains("providers.add(contributor_portal::panel());")
        );
    }

    #[test]
    fn the_admin_panel_is_installs_and_an_app_it_cannot_read_gets_the_lines_to_paste() {
        let project = installed();
        assert!(
            make(&project.0, &PanelRenderer::of::<Fixture>(), "Admin", false)
                .unwrap_err()
                .contains("`halogen:install` writes the admin panel")
        );

        project.write("src/app.rs", "pub fn create() -> Application {\n    build()\n}\n");
        let notes = make(&project.0, &PanelRenderer::of::<Fixture>(), "Write", false).unwrap();
        assert!(
            notes.contains(&Note::Snippet(
                "Register the panel in src/app.rs: import `crate::write` and add it to the providers".into(),
                "use crate::write;\n\n.with_providers(|providers| {\n    providers.add(write::panel());\n})".into(),
            )),
            "{notes:?}"
        );
    }
}
