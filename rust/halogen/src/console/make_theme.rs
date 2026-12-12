use std::path::Path;

use laravel::console::{Console, command};
use laravel::prelude::Inject;
use laravel::str::Str;

use super::edit;
use super::make_plugin::CrateOptions;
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
/// components' utilities, which the panel loads in place of its own with `Panel::theme`, or with
/// `--crate`, a theme crate under `packages/` that any panel layers with `Panel::theme_preset`.
#[command("make:halogen-theme")]
pub(super) async fn make_theme(
    renderer: Inject<PanelRenderer>,
    /// With `--crate`, the theme, such as `Soft`.
    #[arg(requires = "as_crate")]
    name: Option<String>,
    /// Make the theme a crate under `packages/`, with its tests, CI and release workflows and its
    /// npm package, for other applications to install.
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

/// Writes the theme `name` as the crate `packages/halogen-<name>-theme` under the project at `base`,
/// with its tests on `renderer`, its CI and release workflows, and its npm package, which exports the
/// same stylesheet for a host's custom theme.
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

    let files = [
        (path("Cargo.toml"), "theme.crate.toml.stub"),
        (path("src/lib.rs"), "theme.crate.rs.stub"),
        (path("dist/theme.css"), "theme.crate.css.stub"),
        (path("tests/theme.rs"), "theme.crate.test.rs.stub"),
        (path("package.json"), "theme.crate.package.json.stub"),
        (path("README.md"), "theme.crate.readme.md.stub"),
        (path("CHANGELOG.md"), "theme.crate.changelog.md.stub"),
        (path("LICENSE-MIT"), "plugin.crate.license-mit.stub"),
        (path("LICENSE-APACHE"), "plugin.crate.license-apache.stub"),
        (path(".gitignore"), "plugin.crate.gitignore.stub"),
        (path(".github/dependabot.yml"), "plugin.crate.dependabot.yml.stub"),
        (path(".github/workflows/ci.yml"), "theme.crate.ci.yml.stub"),
        (path(".github/workflows/release.yml"), "theme.crate.release.yml.stub"),
    ];
    for (file, _) in &files {
        project.refuse_existing(file, force)?;
    }

    let renderer_name = renderer.path.rsplit("::").next().unwrap_or(renderer.path);
    let halogen_minor = env!("CARGO_PKG_VERSION")
        .rsplit_once('.')
        .map_or(env!("CARGO_PKG_VERSION"), |(minor, _)| minor);
    let repository = options
        .repository
        .map(|url| format!("\nrepository = \"{url}\""))
        .unwrap_or_default();
    let repository_json = options
        .repository
        .map(|url| format!("\n    \"repository\": \"{url}\","))
        .unwrap_or_default();
    let values = [
        ("theme", theme.as_str()),
        ("title", &title),
        ("id", id),
        ("crate_name", &crate_name),
        ("lib", &lib),
        ("halogen", env!("CARGO_PKG_VERSION")),
        ("halogen_minor", halogen_minor),
        ("laravel", laravel::VERSION),
        ("rust_version", env!("CARGO_PKG_RUST_VERSION")),
        ("repository", &repository),
        ("repository_json", &repository_json),
        ("renderer", renderer.path),
        ("renderer_name", renderer_name),
        ("stylesheet", renderer.stylesheet),
    ];

    let mut notes = Vec::new();
    for (file, stub) in &files {
        project.write(file, &render(&project.stub(stub), &values))?;
        notes.push(Note::Done(format!("Created {file}.")));
    }
    let renderer_crate = renderer.path.split("::").next().unwrap_or(renderer.path);
    let manifest = path("Cargo.toml");
    notes.push(Note::Snippet(
        "Add the panel's renderer, whose stylesheet the theme's tests check it on, to the crate".into(),
        format!("cargo add --dev --manifest-path {manifest} {renderer_crate}"),
    ));
    notes.push(Note::Snippet(
        "Add the crate to the application".into(),
        format!("cargo add --path {root}"),
    ));
    notes.push(Note::Snippet(
        format!("Layer the theme on the panel in {PANEL}"),
        format!(".theme_preset::<{lib}::{theme}>()"),
    ));
    if options.repository.is_none() {
        notes.push(Note::Warn(format!(
            "Set the `repository` of {manifest} and {root}/package.json, which crates.io and npm link to: pass \
             --repository to write it."
        )));
    }
    notes.push(Note::Warn(format!(
        "Publish {root} from a repository of its own, where its CI and release workflows run, after its first \
         release with a token of each registry names that repository as the trusted publisher of the crate on \
         crates.io and of the package on npm."
    )));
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

    #[test]
    fn a_theme_crate_publishes_as_it_is_and_layers_on_any_panel() {
        let project = Scratch::new("crate", SOURCE);
        let options = CrateOptions {
            vendor: None,
            repository: Some("https://github.com/halogenhq/halogen-soft-theme"),
            migration: false,
        };

        let notes = make_crate(&project.0, &PanelRenderer::of::<Fixture>(), "Soft", &options, false).unwrap();

        let root = "packages/halogen-soft-theme";
        let manifest = project.read(&format!("{root}/Cargo.toml"));
        for line in [
            "name = \"halogen-soft-theme\"",
            "description = \"The Soft theme of Halogen panels.\"",
            "license = \"MIT OR Apache-2.0\"\nrepository = \"https://github.com/halogenhq/halogen-soft-theme\"",
            "keywords = [\"halogen\", \"halogen-theme\"]",
            "include = [\"/src\", \"/dist\", \"/README.md\", \"/CHANGELOG.md\", \"/LICENSE-MIT\", \"/LICENSE-APACHE\"]",
            &format!(
                "halogen = {{ version = \"{}\", default-features = false }}",
                env!("CARGO_PKG_VERSION")
            ),
            "features = [\"database-sqlite\"]",
            "[package.metadata.docs.rs]\nfeatures = [\"laravel-rust/database-sqlite\"]",
        ] {
            assert!(manifest.contains(line), "{line}\n{manifest}");
        }

        // The theme's ID and namespace are the crate's name without `halogen-`.
        let lib = project.read(&format!("{root}/src/lib.rs"));
        for line in [
            "pub struct Soft;",
            "impl Theme for Soft {",
            r#"const ID: &'static str = "soft-theme";"#,
            r#"const ASSETS: Embedded = laravel::embed!("dist");"#,
        ] {
            assert!(lib.contains(line), "{line}\n{lib}");
        }
        assert!(
            project
                .read(&format!("{root}/dist/theme.css"))
                .contains(":root {\n    --radius: 0.5rem;\n}")
        );

        // Its own tests, on the renderer's stylesheet and Halogen's plugin harness.
        let test = project.read(&format!("{root}/tests/theme.rs"));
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
            serde_json::from_str(&project.read(&format!("{root}/package.json"))).expect("the package parses");
        assert_eq!(package["name"], "halogen-soft-theme");
        assert_eq!(package["version"], "0.1.0");
        assert_eq!(package["repository"], "https://github.com/halogenhq/halogen-soft-theme");
        assert_eq!(package["exports"]["./theme.css"], "./dist/theme.css");
        let readme = project.read(&format!("{root}/README.md"));
        assert!(
            readme.contains(".theme_preset::<halogen_soft_theme::Soft>()"),
            "{readme}"
        );
        assert!(
            readme.contains("@import '@halogenhq/fixture/app.css';\n@import 'halogen-soft-theme/theme.css';"),
            "{readme}"
        );

        // Its CI and release, which publish the crate and the package at one version.
        let ci = project.read(&format!("{root}/.github/workflows/ci.yml"));
        assert!(ci.contains("npm pack --dry-run --json"), "{ci}");
        assert!(ci.contains("${{ github.workflow }}"), "{ci}");
        let release = project.read(&format!("{root}/.github/workflows/release.yml"));
        assert!(release.contains("cargo publish") && release.contains("npm publish --access public"));
        for file in [&manifest, &lib, &test, &readme] {
            assert!(!file.contains("{{ "), "{file}");
        }

        assert!(notes.contains(&Note::Snippet(
            format!("Layer the theme on the panel in {PANEL}"),
            ".theme_preset::<halogen_soft_theme::Soft>()".into()
        )));
        assert!(notes.contains(&Note::Snippet(
            "Add the panel's renderer, whose stylesheet the theme's tests check it on, to the crate".into(),
            format!("cargo add --dev --manifest-path {root}/Cargo.toml support"),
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
        let project = Scratch::new("vendor", SOURCE);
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
                .read(&format!("{root}/src/lib.rs"))
                .contains(r#"const ID: &'static str = "acme-halogen-noir-theme";"#)
        );
        assert!(!project.read(&format!("{root}/package.json")).contains("repository"));
        assert!(
            notes
                .iter()
                .any(|note| matches!(note, Note::Warn(warning) if warning.contains("pass --repository")))
        );
    }
}
