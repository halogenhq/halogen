use std::path::Path;

use laravel::console::{Console, command};
use laravel::prelude::Inject;
use laravel::str::Str;

use super::edit;
use super::make_plugin::{
    CrateOptions, HALOGEN_MINOR, copy_rustfmt, dependabot_with_ui, last_segment, part, repository_files, ui_files,
};
use super::package_scripts::PackageScripts;
use super::project::{Edit, Flags, Note, PANEL, Project, report};
use super::unreleased::Unreleased;
use crate::renderer::PanelRenderer;

/// The theme's entry, which Tailwind compiles.
const ENTRY: &str = "resources/css/halogen/theme.css";

/// Where Tailwind writes the theme, and the URL that the panel loads it from.
const OUTPUT: &str = "public/build/halogen/theme.css";
const URL: &str = "/build/halogen/theme.css";

/// Create the panel's theme: the Tailwind entry that compiles the renderer's stylesheet with your
/// components' utilities, which the panel loads in place of its own with `Panel::theme`, or with
/// `--crate`, a theme's repository under `packages/`, whose crate any panel layers with
/// `Panel::theme_preset`.
#[command("make:halogen-theme")]
pub(super) async fn make_theme(
    renderer: Inject<PanelRenderer>,
    /// With `--crate`, the theme, such as `Soft`.
    #[arg(requires = "as_crate")]
    name: Option<String>,
    /// Make the theme a repository under `packages/`, with its crate in `rust/`, its npm package in `ui/` and
    /// its CI, release and compatibility workflows, for other applications to install.
    #[arg(long = "crate", requires = "name")]
    as_crate: bool,
    /// With `--crate`, the vendor of a community theme, which names the crate
    /// `<vendor>-halogen-<name>-theme` rather than `halogen-<name>-theme`.
    #[arg(long, requires = "as_crate")]
    vendor: Option<String>,
    /// With `--crate`, the URL of the crate's repository, which its manifests name.
    #[arg(long, requires = "as_crate")]
    repository: Option<String>,
    #[command(flatten)] flags: Flags,
    console: &mut Console,
) -> u8 {
    let base = laravel::config().app.base_path.clone();
    let made = flags
        .without_model("make:halogen-theme")
        .and_then(|()| match name.as_deref().filter(|_| as_crate) {
            Some(name) => {
                let options = CrateOptions {
                    vendor: vendor.as_deref(),
                    repository: repository.as_deref(),
                    migration: false,
                };
                make_crate(&base, &renderer, name, &options, flags.force)
            }
            None => make(&base, &renderer, flags.force),
        });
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

/// Writes the theme `name` as the repository `packages/halogen-<name>-theme` under the project at
/// `base`, in a plugin repository's layout: the crate in `rust`, with its tests on `renderer`, and in `ui`
/// the stylesheet that the crate embeds a copy of, as the npm package of a host's custom theme.
fn make_crate(
    base: &Path,
    renderer: &PanelRenderer,
    name: &str,
    options: &CrateOptions,
    force: bool,
) -> Result<Vec<Note>, String> {
    let project = Project { base };
    let theme = name.studly();
    let kebab = theme.kebab();
    let kebab = kebab.strip_suffix("-theme").unwrap_or(&kebab);
    // An official theme is `halogen-<name>-theme`, a community one `<vendor>-halogen-<name>-theme`,
    // and its ID, which names the namespace of its files, is the crate's name without `halogen-`.
    let crate_name = match options.vendor {
        Some(vendor) => format!("{}-halogen-{kebab}-theme", vendor.kebab()),
        None => format!("halogen-{kebab}-theme"),
    };
    let id = crate_name.strip_prefix("halogen-").unwrap_or(&crate_name);
    let lib = crate_name.replace('-', "_");
    let title = kebab.headline();
    let root = format!("packages/{crate_name}");
    let path = |file: &str| format!("{root}/{file}");

    let mut files = repository_files(&root);
    files.extend(ui_files(&root));
    files.extend([
        (path("rust/Cargo.toml"), "theme.crate.toml.stub"),
        (path("rust/src/lib.rs"), "theme.crate.rs.stub"),
        (path("rust/dist/theme.css"), "plugin/theme.css.stub"),
        (path("rust/tests/theme.rs"), "theme.crate.test.rs.stub"),
        (path("rust/README.md"), "theme.crate.readme.md.stub"),
        (path("ui/package.json"), "plugin/theme.package.json.stub"),
        (path("ui/README.md"), "plugin/theme.package.readme.md.stub"),
        (path("ui/src/theme.css"), "plugin/theme.css.stub"),
        (path(".github/workflows/rust.yml"), "theme.crate.ci.yml.stub"),
        (path(".github/workflows/ui.yml"), "plugin/theme.ui.yml.stub"),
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
    let repository_json = options
        .repository
        .map(|url| format!("\n    \"repository\": \"{url}\","))
        .unwrap_or_default();
    let contract = crate::theme::CONTRACT.to_string();
    let renderer_crate = renderer.path.split("::").next().unwrap_or(renderer.path);
    let unreleased = Unreleased::of(project.base, renderer_crate);
    let values = [
        ("theme", theme.as_str()),
        // The compatibility check names the theme's type as it does a plugin's.
        ("plugin", theme.as_str()),
        ("title", &title),
        ("id", id),
        ("contract", &contract),
        ("name", &crate_name),
        ("kind", "theme"),
        ("lib", &lib),
        ("halogen", env!("CARGO_PKG_VERSION")),
        ("halogen_minor", HALOGEN_MINOR),
        ("laravel", laravel::VERSION),
        ("rust_version", env!("CARGO_PKG_RUST_VERSION")),
        ("repository", &repository),
        ("renderer_dev_dependency", &unreleased.renderer),
        ("halogen_patch", &unreleased.patch),
        ("repository_json", &repository_json),
        ("renderer", renderer.path),
        ("renderer_name", last_segment(renderer.path)),
        ("stylesheet", renderer.stylesheet),
        // The check runs on every renderer's stylesheet.
        ("renderers", ""),
        ("mode", "\n      mode: theme"),
        ("language", "rust"),
        ("repository_url", options.repository_url()),
        ("advisory_check", ""),
    ];
    let both = |crate_stub: &str, package_stub: &str, separator: &str| {
        format!(
            "{}{separator}{}",
            part(&project, crate_stub, &values),
            part(&project, package_stub, &values)
        )
    };
    let parts = [
        (
            "readme_languages",
            part(&project, "plugin.crate.readme.language.md.stub", &values),
        ),
        (
            "contributing_tests",
            part(&project, "plugin.crate.contributing.md.stub", &values),
        ),
        ("frontend", part(&project, "plugin/contributing.theme.md.stub", &values)),
        (
            "contributing_release",
            both(
                "plugin.crate.contributing.release.md.stub",
                "plugin/theme.contributing.release.md.stub",
                "\n",
            ),
        ),
        (
            "contributing_first_release",
            both(
                "plugin.crate.contributing.first-release.md.stub",
                "plugin/theme.contributing.first-release.md.stub",
                "\n",
            ),
        ),
        (
            "advisory_languages",
            part(&project, "plugin.crate.security.md.stub", &values),
        ),
        ("dependabot_languages", dependabot_with_ui(&project, &values)),
        (
            "compatibility_languages",
            part(&project, "plugin.crate.compatibility.yml.stub", &values),
        ),
        (
            "release_checks",
            both(
                "plugin.crate.release.check.yml.stub",
                "plugin/theme.release.check.yml.stub",
                "\n",
            ),
        ),
        (
            "release_jobs",
            both("plugin.crate.release.yml.stub", "plugin/theme.release.yml.stub", "\n\n"),
        ),
        ("copies", part(&project, "plugin/theme.package.copy.json.stub", &values)),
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
        "whose stylesheet the theme's tests check it on",
        &mut notes,
    );
    notes.push(Note::Snippet(
        "Add the crate to the application".into(),
        format!("cargo add --path {root}/rust"),
    ));
    notes.push(Note::Snippet(
        "Copy the stylesheet into the crate after each change".into(),
        format!("cd {root}/ui\nnpm run build"),
    ));
    notes.push(Note::Snippet(
        format!("Layer the theme on the panel in {PANEL}"),
        format!(".theme_preset::<{lib}::{theme}>()"),
    ));
    if options.repository.is_none() {
        notes.push(Note::Warn(format!(
            "Set the `repository` of {manifest} and {root}/ui/package.json, which crates.io and npm link to: pass \
             --repository to write it."
        )));
    }
    notes.push(Note::Warn(format!(
        "Publish {root} from a repository of its own, where its workflows run. The first version of the crate and of \
         the npm package goes out by hand; then name that repository as the trusted publisher of each, and a tag \
         `vX.Y.Z` releases the next ones."
    )));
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

    #[test]
    fn a_theme_crate_publishes_as_it_is_and_layers_on_any_panel() {
        let project = Scratch::new(&[(PANEL, SOURCE)]);
        let options = CrateOptions {
            vendor: None,
            repository: Some("https://github.com/halogenhq/halogen-soft-theme"),
            migration: false,
        };

        let notes = make_crate(&project.0, &PanelRenderer::of::<Fixture>(), "Soft", &options, false).unwrap();

        let root = "packages/halogen-soft-theme";
        let manifest = project.read(&format!("{root}/rust/Cargo.toml"));
        for line in [
            "name = \"halogen-soft-theme\"",
            "description = \"The Soft theme of Halogen panels.\"",
            "license = \"MIT\"\nrepository = \"https://github.com/halogenhq/halogen-soft-theme\"",
            "keywords = [\"halogen\", \"halogen-theme\"]",
            "include = [\"/src\", \"/dist\", \"/README.md\", \"/LICENSE\"]",
            &format!(
                "halogen = {{ version = \"{}\", default-features = false }}",
                env!("CARGO_PKG_VERSION")
            ),
            "features = [\"database-sqlite\"]",
            "[features]\ndatabase-sqlite = [\"laravel-rust/database-sqlite\"]",
            "[package.metadata.docs.rs]\nfeatures = [\"database-sqlite\"]",
        ] {
            assert!(manifest.contains(line), "{line}\n{manifest}");
        }

        // The theme's ID and namespace are the crate's name without `halogen-`.
        let lib = project.read(&format!("{root}/rust/src/lib.rs"));
        for line in [
            "pub struct Soft;",
            "impl Theme for Soft {",
            r#"const ID: &'static str = "soft-theme";"#,
            "const CONTRACT: u32 = 3;",
            r#"const ASSETS: Embedded = laravel::embed!("dist");"#,
        ] {
            assert!(lib.contains(line), "{line}\n{lib}");
        }
        let stylesheet = project.read(&format!("{root}/ui/src/theme.css"));
        assert!(
            stylesheet.contains(":root {\n    --radius: 0.75rem;\n}"),
            "{stylesheet}"
        );
        assert_eq!(project.read(&format!("{root}/rust/dist/theme.css")), stylesheet);

        // Its own tests, on the renderer's stylesheet and Halogen's plugin harness.
        let test = project.read(&format!("{root}/rust/tests/theme.rs"));
        for line in [
            "use support::renderer::Fixture;",
            "use halogen_soft_theme::Soft;",
            "assert_theme_conforms::<Soft, Fixture>();",
            ".theme_preset::<Soft>();",
            "app.get(\"/vendor/soft-theme/theme.css\").await.assert_ok();",
        ] {
            assert!(test.contains(line), "{line}\n{test}");
        }

        // The npm package, which exports the same stylesheet at the crate's version.
        let package: serde_json::Value =
            serde_json::from_str(&project.read(&format!("{root}/ui/package.json"))).expect("the package parses");
        assert_eq!(package["name"], "halogen-soft-theme");
        assert_eq!(package["version"], "0.1.0");
        assert_eq!(package["repository"], "https://github.com/halogenhq/halogen-soft-theme");
        assert_eq!(package["exports"]["./theme.css"], "./src/theme.css");
        assert_eq!(
            package["scripts"]["copy:rust"],
            "rm -rf ../rust/dist && cp -R src ../rust/dist"
        );
        let readme = project.read(&format!("{root}/rust/README.md"));
        assert!(
            readme.contains(".theme_preset::<halogen_soft_theme::Soft>()"),
            "{readme}"
        );
        let contributing = project.read(&format!("{root}/CONTRIBUTING.md"));
        for line in [
            "The build copies `ui/src/` into `rust/dist/`.",
            "**npm:** set the version in `ui/package.json`",
            "npm publish --access public",
        ] {
            assert!(contributing.contains(line), "{line}\n{contributing}");
        }
        assert!(!contributing.contains("DATABASE_URL"), "{contributing}");
        let security = project.read(&format!("{root}/SECURITY.md"));
        assert!(!security.contains("halogen:doctor"), "{security}");
        let package = project.read(&format!("{root}/ui/README.md"));
        assert!(
            package.contains("@import '@halogenhq/fixture/app.css';\n@import 'halogen-soft-theme/theme.css';"),
            "{package}"
        );

        // Its workflows, and the release, which publishes the crate and the package at the tag's version.
        let ui = project.read(&format!("{root}/.github/workflows/ui.yml"));
        assert!(ui.contains("npm pack --dry-run --json"), "{ui}");
        assert!(
            ui.contains("run: npx --yes stylelint@18.2.0 'ui/src/**/*.css'\n"),
            "{ui}"
        );
        assert!(
            project
                .read(&format!("{root}/stylelint.config.mjs"))
                .contains("ignoreProperties: ['/^--/']")
        );
        assert!(
            project
                .read(&format!("{root}/.github/workflows/rust.yml"))
                .contains("cargo package --list --locked | grep -qx dist/theme.css")
        );
        // The directory's check of a theme, against its contract on each Halogen release that the crate allows.
        let compatibility = project.read(&format!("{root}/.github/workflows/compatibility.yml"));
        assert!(
            compatibility.ends_with(
                "      package: halogen-soft-theme\n      plugin: halogen_soft_theme::Soft\n      mode: theme\n"
            ),
            "{compatibility}"
        );
        assert!(compatibility.contains("checks the theme as the directory's own runs do"));
        let release = project.read(&format!("{root}/.github/workflows/release.yml"));
        for line in [
            "rust/Cargo.toml is at $version",
            "ui/package.json is at $version",
            "  rust:\n    needs: check\n",
            "cargo publish",
            "  npm:\n    needs: check\n",
            "package-manager-cache: false",
            "npm publish --access public",
        ] {
            assert!(release.contains(line), "{line}\n{release}");
        }
        let changelog = project.read(&format!("{root}/CHANGELOG.md"));
        assert!(changelog.ends_with("- The Soft theme.\n"), "{changelog}");
        for file in [&manifest, &lib, &test, &readme, &contributing, &security, &package] {
            assert!(!file.contains("{{ "), "{file}");
        }

        assert!(notes.contains(&Note::Snippet(
            format!("Layer the theme on the panel in {PANEL}"),
            ".theme_preset::<halogen_soft_theme::Soft>()".into()
        )));
        let unreleased = Unreleased::of(&project.0, "support");
        assert!(
            manifest.contains(&format!("[dev-dependencies]{}\n", unreleased.renderer)),
            "{manifest}"
        );
        assert!(notes.contains(&Note::Snippet(
            "Write the crate's lock file, which its workflows build on, and commit it".into(),
            format!("cargo generate-lockfile --manifest-path {root}/rust/Cargo.toml"),
        )));
        assert_eq!(project.read(PANEL), SOURCE, "the application's panel stays as it is");
        assert!(
            make_crate(&project.0, &PanelRenderer::of::<Fixture>(), "Soft", &options, false)
                .unwrap_err()
                .contains("--force")
        );
    }

    #[test]
    fn a_community_theme_is_named_after_its_vendor() {
        let project = Scratch::new(&[(PANEL, SOURCE)]);
        let options = CrateOptions {
            vendor: Some("Acme"),
            repository: None,
            migration: false,
        };

        let notes = make_crate(
            &project.0,
            &PanelRenderer::of::<Fixture>(),
            "NoirTheme",
            &options,
            false,
        )
        .unwrap();

        let root = "packages/acme-halogen-noir-theme";
        assert!(
            project
                .read(&format!("{root}/rust/src/lib.rs"))
                .contains(r#"const ID: &'static str = "acme-halogen-noir-theme";"#)
        );
        assert!(!project.read(&format!("{root}/ui/package.json")).contains("repository"));
        assert!(
            notes
                .iter()
                .any(|note| matches!(note, Note::Warn(warning) if warning.contains("pass --repository")))
        );
    }
}
