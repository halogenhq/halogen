use std::path::Path;

use laravel::console::{Console, command};
use laravel::prelude::Inject;
use laravel::str::Str;

use super::make_plugin::{CrateOptions, HALOGEN_MINOR, copy_rustfmt, last_segment, part, repository_files};
use super::project::{Flags, Note, PANEL, Project, report};
use super::unreleased::Unreleased;
use crate::renderer::PanelRenderer;

/// Create an icon set, as a repository under `packages/` whose crate any panel adds with `Panel::icon_set`: the
/// drawings of its icons, a placeholder for each place where a panel shows an icon of its own, with its tests and its
/// CI, release and compatibility workflows.
#[command("make:halogen-icon-set")]
pub(super) async fn make_icon_set(
    renderer: Inject<PanelRenderer>,
    /// The icon set, such as `Phosphor`.
    name: String,
    /// The vendor of a community set, which names the crate `<vendor>-halogen-<name>-icons` rather than
    /// `halogen-<name>-icons`.
    #[arg(long)]
    vendor: Option<String>,
    /// The URL of the crate's repository, which its manifest names.
    #[arg(long)]
    repository: Option<String>,
    #[command(flatten)] flags: Flags,
    console: &mut Console,
) -> u8 {
    let base = laravel::config().app.base_path.clone();
    let options = CrateOptions {
        vendor: vendor.as_deref(),
        repository: repository.as_deref(),
        migration: false,
    };
    let made = flags
        .without_model("make:halogen-icon-set")
        .and_then(|()| make(&base, &renderer, &name, &options, flags.force));
    report(console, made)
}

/// Writes the icon set `name` as the repository `packages/halogen-<name>-icons` under the project at `base`, with its
/// crate in `rust`, whose tests run on `renderer`.
fn make(
    base: &Path,
    renderer: &PanelRenderer,
    name: &str,
    options: &CrateOptions,
    force: bool,
) -> Result<Vec<Note>, String> {
    let project = Project { base };
    let kebab = name.studly().kebab();
    let kebab = kebab.strip_suffix("-icons").unwrap_or(&kebab);
    let set = kebab.studly();
    // An official set is `halogen-<name>-icons`, a community one `<vendor>-halogen-<name>-icons`, and its ID, which
    // starts the names of its icons, is the crate's name without `halogen-`.
    let crate_name = match options.vendor {
        Some(vendor) => format!("{}-halogen-{kebab}-icons", vendor.kebab()),
        None => format!("halogen-{kebab}-icons"),
    };
    let id = crate_name.strip_prefix("halogen-").unwrap_or(&crate_name);
    let lib = crate_name.replace('-', "_");
    let title = kebab.headline();
    let root = format!("packages/{crate_name}");
    let path = |file: &str| format!("{root}/{file}");

    let mut files = repository_files(&root);
    files.extend([
        (path("rust/Cargo.toml"), "icon-set.crate.toml.stub"),
        (path("rust/src/lib.rs"), "icon-set.crate.rs.stub"),
        (path("rust/icons.json"), "plugin/icons.json.stub"),
        (path("rust/tests/icon_set.rs"), "icon-set.crate.test.rs.stub"),
        (path("rust/README.md"), "icon-set.crate.readme.md.stub"),
        (path(".github/workflows/rust.yml"), "icon-set.crate.ci.yml.stub"),
        (
            path(".github/workflows/compatibility.yml"),
            "plugin/compatibility.yml.stub",
        ),
    ]);
    for (file, _) in &files {
        project.refuse_existing(file, force)?;
    }

    let repository = options
        .repository
        .map(|url| format!("\nrepository = \"{url}\""))
        .unwrap_or_default();
    let renderer_crate = renderer.path.split("::").next().unwrap_or(renderer.path);
    let unreleased = Unreleased::of(project.base, renderer_crate);
    let values = [
        ("set", set.as_str()),
        // The compatibility check names the set's type as it does a plugin's.
        ("plugin", set.as_str()),
        ("title", &title),
        ("id", id),
        ("name", &crate_name),
        ("kind", "icon set"),
        ("lib", &lib),
        ("halogen", env!("CARGO_PKG_VERSION")),
        ("halogen_minor", HALOGEN_MINOR),
        ("laravel", laravel::VERSION),
        ("rust_version", env!("CARGO_PKG_RUST_VERSION")),
        ("repository", &repository),
        ("renderer_dev_dependency", &unreleased.renderer),
        ("halogen_patch", &unreleased.patch),
        ("renderer", renderer.path),
        ("renderer_name", last_segment(renderer.path)),
        // The check runs on every renderer, since a set draws the same on each.
        ("renderers", ""),
        ("mode", "\n      mode: icon-set"),
        ("language", "rust"),
        ("repository_url", options.repository_url()),
        ("advisory_check", ""),
    ];
    let parts = [
        (
            "readme_languages",
            part(&project, "plugin.crate.readme.language.md.stub", &values),
        ),
        (
            "contributing_tests",
            part(&project, "plugin.crate.contributing.md.stub", &values),
        ),
        (
            "frontend",
            part(&project, "plugin/contributing.icon-set.md.stub", &values),
        ),
        (
            "contributing_release",
            part(&project, "plugin.crate.contributing.release.md.stub", &values),
        ),
        (
            "contributing_first_release",
            part(&project, "plugin.crate.contributing.first-release.md.stub", &values),
        ),
        (
            "advisory_languages",
            part(&project, "plugin.crate.security.md.stub", &values),
        ),
        (
            "dependabot_languages",
            part(&project, "plugin.crate.dependabot.yml.stub", &values),
        ),
        (
            "compatibility_languages",
            part(&project, "plugin.crate.compatibility.yml.stub", &values),
        ),
        (
            "release_checks",
            part(&project, "plugin.crate.release.check.yml.stub", &values),
        ),
        ("release_jobs", part(&project, "plugin.crate.release.yml.stub", &values)),
    ];
    let values: Vec<_> = values
        .into_iter()
        .chain(parts.iter().map(|(key, part)| (*key, part.as_str())))
        .collect();

    let mut notes = Vec::new();
    for (file, stub) in &files {
        project.write(file, &project.render(stub, &values))?;
        notes.push(Note::Done(format!("Created {file}.")));
    }
    copy_rustfmt(&project, &root, &mut notes)?;
    let manifest = path("rust/Cargo.toml");
    unreleased.notes(
        &manifest,
        renderer_crate,
        "on which the set's tests boot a panel",
        &mut notes,
    );
    notes.push(Note::Snippet(
        "Add the crate to the application".into(),
        format!("cargo add --path {root}/rust"),
    ));
    notes.push(Note::Snippet(
        format!("Add the set to the panel in {PANEL}"),
        format!(".icon_set::<{lib}::{set}>()"),
    ));
    notes.push(Note::Warn(format!(
        "Draw each icon of {root}/rust/icons.json, which starts as a square for each place of the panel."
    )));
    if options.repository.is_none() {
        notes.push(Note::Warn(format!(
            "Set the `repository` of {manifest}, which crates.io links to: pass --repository to write it."
        )));
    }
    notes.push(Note::Warn(format!(
        "Publish {root} from a repository of its own, where its workflows run. The first version of the crate goes \
         out by hand; then name that repository as its trusted publisher, and a tag `vX.Y.Z` releases the next ones."
    )));
    Ok(notes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::console::scratch::Scratch;
    use crate::renderer::fixture::Fixture;

    const SOURCE: &str = "pub fn panel() -> Panel<User> {\n    Panel::new(AdminPolicy::view_panel)\n}\n";

    #[test]
    fn an_icon_set_publishes_as_it_is_and_draws_every_place() {
        let project = Scratch::new(&[(PANEL, SOURCE)]);
        let options = CrateOptions {
            vendor: None,
            repository: Some("https://github.com/halogenhq/halogen-phosphor-icons"),
            migration: false,
        };

        let notes = make(
            &project.0,
            &PanelRenderer::of::<Fixture>(),
            "PhosphorIcons",
            &options,
            false,
        )
        .unwrap();

        let root = "packages/halogen-phosphor-icons";
        let manifest = project.read(&format!("{root}/rust/Cargo.toml"));
        for line in [
            "name = \"halogen-phosphor-icons\"",
            "description = \"The Phosphor icon set of Halogen panels.\"",
            "keywords = [\"halogen\", \"halogen-icons\"]",
            "include = [\"/src\", \"/icons.json\", \"/README.md\", \"/LICENSE\"]",
            "repository = \"https://github.com/halogenhq/halogen-phosphor-icons\"",
        ] {
            assert!(manifest.contains(line), "{line}\n{manifest}");
        }

        // The set's ID starts the names of its icons, each of which it draws.
        let lib = project.read(&format!("{root}/rust/src/lib.rs"));
        for line in [
            "pub struct Phosphor;",
            "impl IconSet for Phosphor {",
            r#"const ID: &'static str = "phosphor-icons";"#,
            r#"const DRAWINGS: &'static str = include_str!("../icons.json");"#,
            "(IconAlias::DashboardNavigationItem, DASHBOARD),",
            "(IconAlias::ForceDeleteAction, TRASH),",
            r#"pub const DASHBOARD: Icon = Icon::custom("phosphor-icons-dashboard");"#,
        ] {
            assert!(lib.contains(line), "{line}\n{lib}");
        }
        let drawings: serde_json::Map<String, serde_json::Value> =
            serde_json::from_str(&project.read(&format!("{root}/rust/icons.json"))).expect("the drawings parse");
        for icon in lib.lines().filter_map(|line| line.split("Icon::custom(\"").nth(1)) {
            let name = icon.split('"').next().unwrap_or_default();
            assert!(drawings.contains_key(name), "{name}");
        }
        assert_eq!(drawings.len(), 18);

        let test = project.read(&format!("{root}/rust/tests/icon_set.rs"));
        for line in [
            "use halogen_phosphor_icons::Phosphor;",
            "assert_icon_set_conforms::<Phosphor>();",
            ".icon_set::<Phosphor>();",
            r#""panel.icons.dashboardNavigationItem","#,
            "halogen_phosphor_icons::DASHBOARD,",
            r#".has("panel.iconNodes.custom:phosphor-icons-dashboard");"#,
        ] {
            assert!(test.contains(line), "{line}\n{test}");
        }

        // The directory's check of an icon set, with no frontend of its own to update.
        let compatibility = project.read(&format!("{root}/.github/workflows/compatibility.yml"));
        assert!(
            compatibility.ends_with(
                "      package: halogen-phosphor-icons\n      plugin: halogen_phosphor_icons::Phosphor\n      mode: \
                 icon-set\n"
            ),
            "{compatibility}"
        );
        assert!(compatibility.contains("checks the icon set as the directory's own runs do"));
        let dependabot = project.read(&format!("{root}/.github/dependabot.yml"));
        assert!(!dependabot.contains("npm"), "{dependabot}");
        assert!(!project.exists(&format!("{root}/ui/.gitignore")));
        assert!(!project.exists(&format!("{root}/stylelint.config.mjs")));
        let readme = project.read(&format!("{root}/README.md"));
        assert!(readme.contains("The Phosphor icon set for"), "{readme}");
        let contributing = project.read(&format!("{root}/CONTRIBUTING.md"));
        assert!(contributing.contains("starts with `phosphor-icons-`"), "{contributing}");
        assert!(!contributing.contains("npm"), "{contributing}");
        assert!(
            project
                .read(&format!("{root}/CHANGELOG.md"))
                .ends_with("- The Phosphor icon set.\n")
        );
        for (file, _) in repository_files(root) {
            let text = project.read(&file);
            assert!(!text.replace("${{", "").contains("{{"), "{file}\n{text}");
        }
        for file in [&manifest, &lib, &test, &compatibility] {
            assert!(!file.replace("${{", "").contains("{{"), "{file}");
        }

        assert!(notes.contains(&Note::Snippet(
            format!("Add the set to the panel in {PANEL}"),
            ".icon_set::<halogen_phosphor_icons::Phosphor>()".into()
        )));
        assert_eq!(project.read(PANEL), SOURCE, "the application's panel stays as it is");
        assert!(
            make(&project.0, &PanelRenderer::of::<Fixture>(), "Phosphor", &options, false)
                .unwrap_err()
                .contains("--force")
        );
    }

    #[test]
    fn a_community_set_is_named_after_its_vendor() {
        let project = Scratch::new(&[(PANEL, SOURCE)]);
        let options = CrateOptions {
            vendor: Some("Acme"),
            repository: None,
            migration: false,
        };

        let notes = make(&project.0, &PanelRenderer::of::<Fixture>(), "Duotone", &options, false).unwrap();

        let root = "packages/acme-halogen-duotone-icons";
        let lib = project.read(&format!("{root}/rust/src/lib.rs"));
        assert!(
            lib.contains(r#"const ID: &'static str = "acme-halogen-duotone-icons";"#),
            "{lib}"
        );
        assert!(
            lib.contains(r#"Icon::custom("acme-halogen-duotone-icons-search")"#),
            "{lib}"
        );
        assert!(
            project
                .read(&format!("{root}/rust/icons.json"))
                .contains("\"acme-halogen-duotone-icons-search\": ")
        );
        assert!(
            notes
                .iter()
                .any(|note| matches!(note, Note::Warn(warning) if warning.contains("pass --repository")))
        );
    }
}
