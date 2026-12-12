//! The templates of the files that the `make:halogen-*` generators write, and `halogen:stubs`, which
//! copies them into the application so that it can change what the generators write. Halogen's own
//! templates write Rust and the custom elements that every renderer hosts; the renderer's write its
//! components, its pages, the asset module's build and the theme ([`Renderer::STUBS`](crate::Renderer::STUBS)).

use laravel::console::{Console, command};
use laravel::prelude::Inject;

use super::project::{Note, Project, report};
use crate::renderer::PanelRenderer;

/// Where `halogen:stubs` copies the templates, which a generator prefers to its own.
pub(super) const DIRECTORY: &str = "stubs/halogen";

/// Halogen's own templates, by name. A `{{ key }}` is a value that the generator fills in.
const STUBS: [(&str, &str); 67] = [
    ("action.bulk.rs.stub", include_str!("stubs/action.bulk.rs.stub")),
    (
        "action.bulk.test.rs.stub",
        include_str!("stubs/action.bulk.test.rs.stub"),
    ),
    ("action.page.rs.stub", include_str!("stubs/action.page.rs.stub")),
    (
        "action.page.test.rs.stub",
        include_str!("stubs/action.page.test.rs.stub"),
    ),
    ("action.rs.stub", include_str!("stubs/action.rs.stub")),
    ("action.test.rs.stub", include_str!("stubs/action.test.rs.stub")),
    ("cluster.rs.stub", include_str!("stubs/cluster.rs.stub")),
    ("component.hook.rs.stub", include_str!("stubs/component.hook.rs.stub")),
    ("component.rs.stub", include_str!("stubs/component.rs.stub")),
    (
        "component.schema.json.stub",
        include_str!("stubs/component.schema.json.stub"),
    ),
    (
        "component.value.schema.json.stub",
        include_str!("stubs/component.value.schema.json.stub"),
    ),
    (
        "component.widget.rs.stub",
        include_str!("stubs/component.widget.rs.stub"),
    ),
    ("dashboard.rs.stub", include_str!("stubs/dashboard.rs.stub")),
    ("element.column.js.stub", include_str!("stubs/element.column.js.stub")),
    ("element.entry.js.stub", include_str!("stubs/element.entry.js.stub")),
    ("element.field.js.stub", include_str!("stubs/element.field.js.stub")),
    ("element.hook.js.stub", include_str!("stubs/element.hook.js.stub")),
    ("element.page.js.stub", include_str!("stubs/element.page.js.stub")),
    ("element.widget.js.stub", include_str!("stubs/element.widget.js.stub")),
    ("page.custom.rs.stub", include_str!("stubs/page.custom.rs.stub")),
    ("page.form.rs.stub", include_str!("stubs/page.form.rs.stub")),
    ("page.form.test.rs.stub", include_str!("stubs/page.form.test.rs.stub")),
    ("page.profile.rs.stub", include_str!("stubs/page.profile.rs.stub")),
    (
        "page.registration.rs.stub",
        include_str!("stubs/page.registration.rs.stub"),
    ),
    ("page.read-only.rs.stub", include_str!("stubs/page.read-only.rs.stub")),
    ("page.rs.stub", include_str!("stubs/page.rs.stub")),
    ("page.test.rs.stub", include_str!("stubs/page.test.rs.stub")),
    (
        "page.tenant-profile.rs.stub",
        include_str!("stubs/page.tenant-profile.rs.stub"),
    ),
    (
        "page.tenant-registration.rs.stub",
        include_str!("stubs/page.tenant-registration.rs.stub"),
    ),
    ("panel.rs.stub", include_str!("stubs/panel.rs.stub")),
    (
        "plugin.crate.build.rs.stub",
        include_str!("stubs/plugin.crate.build.rs.stub"),
    ),
    (
        "plugin.crate.changelog.md.stub",
        include_str!("stubs/plugin.crate.changelog.md.stub"),
    ),
    (
        "plugin.crate.ci.test.engines.yml.stub",
        include_str!("stubs/plugin.crate.ci.test.engines.yml.stub"),
    ),
    (
        "plugin.crate.ci.test.yml.stub",
        include_str!("stubs/plugin.crate.ci.test.yml.stub"),
    ),
    (
        "plugin.crate.ci.yml.stub",
        include_str!("stubs/plugin.crate.ci.yml.stub"),
    ),
    (
        "plugin.crate.dependabot.yml.stub",
        include_str!("stubs/plugin.crate.dependabot.yml.stub"),
    ),
    (
        "plugin.crate.elements.test.ts.stub",
        include_str!("stubs/plugin.crate.elements.test.ts.stub"),
    ),
    (
        "plugin.crate.gitignore.stub",
        include_str!("stubs/plugin.crate.gitignore.stub"),
    ),
    (
        "plugin.crate.license-apache.stub",
        include_str!("stubs/plugin.crate.license-apache.stub"),
    ),
    (
        "plugin.crate.license-mit.stub",
        include_str!("stubs/plugin.crate.license-mit.stub"),
    ),
    (
        "plugin.crate.migration.rs.stub",
        include_str!("stubs/plugin.crate.migration.rs.stub"),
    ),
    (
        "plugin.crate.package.json.stub",
        include_str!("stubs/plugin.crate.package.json.stub"),
    ),
    (
        "plugin.crate.readme.md.stub",
        include_str!("stubs/plugin.crate.readme.md.stub"),
    ),
    (
        "plugin.crate.release.yml.stub",
        include_str!("stubs/plugin.crate.release.yml.stub"),
    ),
    ("plugin.crate.rs.stub", include_str!("stubs/plugin.crate.rs.stub")),
    (
        "plugin.crate.test.rs.stub",
        include_str!("stubs/plugin.crate.test.rs.stub"),
    ),
    ("plugin.crate.toml.stub", include_str!("stubs/plugin.crate.toml.stub")),
    ("plugin.rs.stub", include_str!("stubs/plugin.rs.stub")),
    ("plugin.test.rs.stub", include_str!("stubs/plugin.test.rs.stub")),
    ("policy.rs.stub", include_str!("stubs/policy.rs.stub")),
    (
        "relation-manager.rs.stub",
        include_str!("stubs/relation-manager.rs.stub"),
    ),
    ("resource.rs.stub", include_str!("stubs/resource.rs.stub")),
    ("resource.test.rs.stub", include_str!("stubs/resource.test.rs.stub")),
    (
        "theme.crate.changelog.md.stub",
        include_str!("stubs/theme.crate.changelog.md.stub"),
    ),
    ("theme.crate.ci.yml.stub", include_str!("stubs/theme.crate.ci.yml.stub")),
    ("theme.crate.css.stub", include_str!("stubs/theme.crate.css.stub")),
    (
        "theme.crate.package.json.stub",
        include_str!("stubs/theme.crate.package.json.stub"),
    ),
    (
        "theme.crate.readme.md.stub",
        include_str!("stubs/theme.crate.readme.md.stub"),
    ),
    (
        "theme.crate.release.yml.stub",
        include_str!("stubs/theme.crate.release.yml.stub"),
    ),
    ("theme.crate.rs.stub", include_str!("stubs/theme.crate.rs.stub")),
    (
        "theme.crate.test.rs.stub",
        include_str!("stubs/theme.crate.test.rs.stub"),
    ),
    ("theme.crate.toml.stub", include_str!("stubs/theme.crate.toml.stub")),
    (
        "widget.chart.model.rs.stub",
        include_str!("stubs/widget.chart.model.rs.stub"),
    ),
    ("widget.chart.rs.stub", include_str!("stubs/widget.chart.rs.stub")),
    (
        "widget.stats.model.rs.stub",
        include_str!("stubs/widget.stats.model.rs.stub"),
    ),
    ("widget.stats.rs.stub", include_str!("stubs/widget.stats.rs.stub")),
    ("widget.table.rs.stub", include_str!("stubs/widget.table.rs.stub")),
];

/// Copy the templates of the `make:halogen-*` generators, Halogen's and the panel's renderer's, to
/// `stubs/halogen`, where the generators read them from instead of their own.
#[command("halogen:stubs")]
pub(super) async fn publish_stubs(
    renderer: Inject<PanelRenderer>,
    /// Overwrite the templates that `stubs/halogen` has already.
    #[arg(short = 'F', long)]
    force: bool,
    console: &mut Console,
) -> u8 {
    let base = laravel::config().app.base_path.clone();
    report(console, publish(&Project { base: &base }, &renderer, force))
}

/// Writes each template that the application hasn't got, or with `force`, every template.
pub(super) fn publish(project: &Project, renderer: &PanelRenderer, force: bool) -> Result<Vec<Note>, String> {
    let mut written = 0;
    let stubs = STUBS.into_iter().map(|(name, stub)| (name.to_owned(), stub));
    for (name, stub) in stubs.chain(renderer.stubs()) {
        let file = format!("{DIRECTORY}/{name}");
        if project.exists(&file) && !force {
            continue;
        }
        project.write(&file, stub)?;
        written += 1;
    }
    Ok(vec![match written {
        0 => Note::Done(format!(
            "{DIRECTORY} has every template already. Pass --force to replace them with Halogen's."
        )),
        _ => Note::Done(format!(
            "Copied {written} templates to {DIRECTORY}. The `make:halogen-*` commands write from them."
        )),
    }])
}

impl Project<'_> {
    /// The template `name`: the application's copy in `stubs/halogen`, or else Halogen's own.
    pub(super) fn stub(&self, name: &str) -> String {
        self.read(&format!("{DIRECTORY}/{name}"))
            .unwrap_or_else(|_| builtin(name).to_owned())
    }

    /// The renderer's template of the contract's `name`, such as `component.field`: the
    /// application's copy in `stubs/halogen`, or else the renderer's own.
    pub(super) fn renderer_stub(&self, renderer: &PanelRenderer, name: &str) -> String {
        let (file, stub) = renderer
            .stub(name)
            .unwrap_or_else(|| panic!("the renderer `{}` has no template `{name}`", renderer.id()));
        self.read(&format!("{DIRECTORY}/{file}"))
            .unwrap_or_else(|_| stub.to_owned())
    }
}

/// Halogen's own template `name`.
pub(super) fn builtin(name: &str) -> &'static str {
    STUBS
        .iter()
        .find(|(stub, _)| *stub == name)
        .map(|(_, stub)| *stub)
        .unwrap_or_else(|| panic!("Halogen has no template `{name}`"))
}

/// Replaces each `{{ key }}` of `stub` with its value.
pub(super) fn render(stub: &str, values: &[(&str, &str)]) -> String {
    values.iter().fold(stub.to_owned(), |out, (key, value)| {
        out.replace(&format!("{{{{ {key} }}}}"), value)
    })
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;
    use crate::renderer::fixture::Fixture;

    #[test]
    fn a_stub_fills_its_placeholders() {
        assert_eq!(
            render(
                "impl {{ name }} {}\n// {{ name }} of {{ model }}\n",
                &[("name", "PostResource"), ("model", "Post")]
            ),
            "impl PostResource {}\n// PostResource of Post\n"
        );
    }

    #[test]
    fn the_applications_copy_of_a_stub_wins() {
        let base = std::env::temp_dir().join(format!("halogen-stubs-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let project = Project { base: &base };
        assert_eq!(project.stub("page.rs.stub"), builtin("page.rs.stub"));

        let renderer = PanelRenderer::of::<Fixture>();
        let notes = publish(&project, &renderer, false).unwrap();
        assert_eq!(
            notes,
            [Note::Done(
                "Copied 69 templates to stubs/halogen. The `make:halogen-*` commands write from them.".into()
            )]
        );
        // The renderer's, by their contract's names, with a component's and a page's in its extension.
        assert_eq!(
            project.read("stubs/halogen/component.field.js.stub").unwrap(),
            renderer.stub("component.field").unwrap().1
        );
        assert!(project.exists("stubs/halogen/page.custom.js.stub"));
        assert!(project.exists("stubs/halogen/theme.css.stub"));
        // Halogen's custom elements, which every renderer hosts.
        assert!(project.exists("stubs/halogen/element.field.js.stub"));
        fs::write(base.join("stubs/halogen/theme.css.stub"), "/* ours */\n").unwrap();
        assert_eq!(project.renderer_stub(&renderer, "theme.css"), "/* ours */\n");
        let copy = format!("{DIRECTORY}/page.rs.stub");
        assert_eq!(project.read(&copy).unwrap(), builtin("page.rs.stub"));
        fs::write(base.join(&copy), "// ours {{ page }}\n").unwrap();
        assert_eq!(project.stub("page.rs.stub"), "// ours {{ page }}\n");
        // Publishing again keeps the application's copies, unless forced.
        publish(&project, &renderer, false).unwrap();
        assert_eq!(project.stub("page.rs.stub"), "// ours {{ page }}\n");
        publish(&project, &renderer, true).unwrap();
        assert_eq!(project.stub("page.rs.stub"), builtin("page.rs.stub"));
        let _ = fs::remove_dir_all(&base);
    }
}
