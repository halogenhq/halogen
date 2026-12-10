use std::path::Path;

use laravel::console::{Console, command};
use laravel::prelude::Inject;

use super::edit;
use super::project::{Flags, Note, Project, report};
use super::stubs::render;
use crate::renderer::PanelRenderer;

/// The theme's entry, which Tailwind compiles.
const ENTRY: &str = "resources/css/halogen/theme.css";

/// Where Tailwind writes the theme, and the URL that the panel loads it from.
const OUTPUT: &str = "public/build/halogen/theme.css";
const URL: &str = "/build/halogen/theme.css";

const PANEL: &str = "src/admin/mod.rs";

/// Create the panel's theme: the Tailwind entry that compiles the renderer's stylesheet with your
/// components' utilities, which the panel loads in place of its own with `Panel::theme`.
#[command("make:halogen-theme")]
pub(super) async fn make_theme(
    renderer: Inject<PanelRenderer>,
    #[command(flatten)] flags: Flags,
    console: &mut Console,
) -> u8 {
    let base = laravel::config().app.base_path.clone();
    report(
        console,
        flags
            .without_model("make:halogen-theme")
            .and_then(|()| make(&base, &renderer, flags.force)),
    )
}

/// Writes the theme's entry under the project at `base`, from the `renderer`'s template, which imports
/// the renderer's stylesheet, and loads the compiled theme in the panel unless it loads one already.
fn make(base: &Path, renderer: &PanelRenderer, force: bool) -> Result<Vec<Note>, String> {
    let project = Project { base };
    project.refuse_existing(ENTRY, force)?;
    let build = format!("npx @tailwindcss/cli -i {ENTRY} -o {OUTPUT} --minify");
    let theme = render(
        &project.renderer_stub(renderer, "theme.css"),
        &[("stylesheet", renderer.stylesheet), ("build", &build)],
    );
    project.write(ENTRY, &theme)?;
    let mut notes = vec![Note::Done(format!("Created {ENTRY}."))];

    let call = format!(r#".theme("{URL}")"#);
    let loaded = project
        .read(PANEL)
        .ok()
        .filter(|source| !source.contains(".theme("))
        .and_then(|source| edit::add_to_panel(&source, &call));
    match loaded {
        Some(edited) => {
            project.write(PANEL, &edited)?;
            notes.push(Note::Done(format!("Loaded the theme in the panel in {PANEL}.")));
        }
        None => notes.push(Note::Snippet(format!("Load the theme in the panel in {PANEL}"), call)),
    }
    notes.push(Note::Snippet(
        "Install Tailwind beside the renderer's package, then compile the theme into the public directory".into(),
        format!(
            "npm install --save-dev tailwindcss @tailwindcss/cli {}\n{build}",
            renderer.package
        ),
    ));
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
        fn new(name: &str, panel: &str) -> Self {
            let dir = std::env::temp_dir().join(format!("halogen-make-theme-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&dir);
            fs::create_dir_all(dir.join("src/admin")).unwrap();
            fs::write(dir.join(PANEL), panel).unwrap();
            Self(dir)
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

    const SOURCE: &str = "pub fn panel() -> Panel<User> {\n    Panel::new(AdminPolicy::view_panel)\n        \
                          .resource::<resources::PostResource>()\n}\n";

    #[test]
    fn the_theme_compiles_the_renderers_stylesheet_and_loads_in_the_panel() {
        let project = Scratch::new("new", SOURCE);

        let notes = make(&project.0, &PanelRenderer::of::<Fixture>(), false).unwrap();

        // The renderer's template, with the command that builds it.
        let theme = project.read(ENTRY);
        assert!(theme.contains("@import '@halogenhq/fixture/app.css';"), "{theme}");
        assert!(theme.contains(&format!("-i {ENTRY} -o {OUTPUT}")), "{theme}");
        assert!(project.read(PANEL).contains(
            "        .resource::<resources::PostResource>()\n        .theme(\"/build/halogen/theme.css\")\n"
        ));
        assert!(notes.iter().any(|note| matches!(note, Note::Snippet(_, code)
            if code.starts_with("npm install --save-dev tailwindcss @tailwindcss/cli @halogenhq/fixture\n"))));
    }

    #[test]
    fn a_panel_keeps_its_theme_and_the_entry_needs_force() {
        let source = SOURCE.replace(")\n}", ")\n        .theme(\"/css/admin.css\")\n}");
        let project = Scratch::new("existing", &source);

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
