use std::path::Path;

use laravel::console::{Console, command};
use laravel::prelude::Inject;

use super::edit;
use super::package_scripts::PackageScripts;
use super::project::{Edit, Flags, Note, PANEL, Project, report};
use crate::renderer::PanelRenderer;

/// The theme's entry, which Tailwind compiles.
const ENTRY: &str = "resources/css/halogen/theme.css";

/// Where Tailwind writes the theme, and the URL that the panel loads it from.
const OUTPUT: &str = "public/build/halogen/theme.css";
const URL: &str = "/build/halogen/theme.css";

/// Create the panel's theme: the Tailwind entry that compiles the renderer's stylesheet with your
/// components' utilities, which the panel loads in place of its own with `Panel::theme`.
#[command("make:halogen-theme")]
pub(super) async fn make_theme(
    renderer: Inject<PanelRenderer>,
    #[command(flatten)] flags: Flags,
    console: &mut Console,
) -> u8 {
    let base = laravel::config().app.base_path.clone();
    let made = flags
        .without_model("make:halogen-theme")
        .and_then(|()| make(&base, &renderer, flags.force));
    report(console, made)
}

/// Writes the theme's entry under the project at `base`, from the `renderer`'s template, which imports
/// the renderer's stylesheet, and loads the compiled theme in the panel unless it loads one already.
pub(super) fn make(base: &Path, renderer: &PanelRenderer, force: bool) -> Result<Vec<Note>, String> {
    let project = Project { base };
    project.refuse_existing(ENTRY, force)?;
    let theme = project.render_for(
        renderer,
        "theme.css",
        &[
            ("stylesheet", renderer.stylesheet),
            ("build", "npm run build:halogen-theme"),
        ],
    );
    project.write(ENTRY, &theme)?;
    let mut notes = vec![Note::Done(format!("Created {ENTRY}."))];

    let call = format!(r#".theme("{URL}")"#);
    // A panel that loads a theme of its own keeps it.
    let loaded = project.edit(PANEL, |source| {
        (!source.contains(".theme("))
            .then(|| edit::add_to_panel(source, &call))
            .flatten()
    })?;
    if loaded == Edit::Written {
        notes.push(Note::Done(format!("Loaded the theme in the panel in {PANEL}.")));
    } else {
        notes.push(Note::Snippet(format!("Load the theme in the panel in {PANEL}"), call));
    }
    let build = format!("tailwindcss -i {ENTRY} -o {OUTPUT}");
    let scripts = PackageScripts {
        scripts: &[
            ("build:halogen-theme", format!("{build} --minify")),
            ("watch:halogen-theme", format!("{build} --watch")),
        ],
        build: Some("build:halogen-theme"),
        packages: &["tailwindcss", "@tailwindcss/cli", renderer.package],
    };
    scripts.write(&project, &mut notes)?;
    Ok(notes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::console::scratch::Scratch;
    use crate::renderer::fixture::Fixture;

    const SOURCE: &str = "pub fn panel() -> Panel<User> {\n    Panel::new(AdminPolicy::view_panel)\n        \
                          .resource::<resources::PostResource>()\n}\n";

    #[test]
    fn the_theme_compiles_the_renderers_stylesheet_and_loads_in_the_panel() {
        let project = Scratch::new(&[(PANEL, SOURCE)]);

        let notes = make(&project.0, &PanelRenderer::of::<Fixture>(), false).unwrap();

        // The renderer's template, with the command that builds it.
        let theme = project.read(ENTRY);
        assert!(theme.contains("@import '@halogenhq/fixture/app.css';"), "{theme}");
        assert!(theme.contains("`npm run build:halogen-theme`"), "{theme}");
        assert!(project.read(PANEL).contains(
            "        .resource::<resources::PostResource>()\n        .theme(\"/build/halogen/theme.css\")\n"
        ));
        assert!(notes.iter().any(|note| matches!(note, Note::Snippet(_, code)
            if code.starts_with("npm install --save-dev tailwindcss @tailwindcss/cli @halogenhq/fixture\n"))));
    }

    #[test]
    fn a_panel_keeps_its_theme_and_the_entry_needs_force() {
        let source = SOURCE.replace(")\n}", ")\n        .theme(\"/css/admin.css\")\n}");
        let project = Scratch::new(&[(PANEL, &source)]);

        let renderer = PanelRenderer::of::<Fixture>();
        let notes = make(&project.0, &renderer, false).unwrap();

        assert_eq!(project.read(PANEL), source);
        assert!(notes.contains(&Note::Snippet(
            format!("Load the theme in the panel in {PANEL}"),
            r#".theme("/build/halogen/theme.css")"#.into()
        )));
        assert!(make(&project.0, &renderer, false).unwrap_err().contains("--force"));
        assert!(make(&project.0, &renderer, true).is_ok());
    }
}
