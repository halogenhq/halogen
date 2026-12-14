use crate::Renderer;
use crate::plugin::SHARED_MODULES;
use crate::renderer::{Manifest, PanelRenderer, STUBS, page_entry};
use crate::schema::PageComponent;

/// Asserts that the renderer `R` keeps the renderer contract: the panel's boot check of it passes,
/// so its ID is a plain name, its bundle holds `app.js`, `app.css`, `fonts.css`, Vite's
/// `manifest.json`, a `version.json` of this Halogen's [`schema::VERSION`](crate::schema::VERSION) and
/// every shared module's entry, Halogen's and its own; and beyond the boot, its manifest parses and
/// lists every shared module's entry, every page of [`PageComponent::ALL`] is an entry of the
/// manifest under [`Renderer::PAGES`] whose file is in the bundle, it has a stub of each of the
/// contract's names, and its stylesheet is a file of its npm package.
///
/// ```ignore
/// #[test]
/// fn the_renderer_conforms() {
///     halogen::testing::assert_renderer_conforms::<MyRenderer>();
/// }
/// ```
///
/// # Panics
///
/// With every way that the renderer breaks the contract.
#[track_caller]
pub fn assert_renderer_conforms<R: Renderer>() {
    let mut problems = PanelRenderer::of::<R>().problems();
    let file = R::ASSETS.get("manifest.json");
    let manifest: Option<Manifest> = file.and_then(|manifest| serde_json::from_slice(manifest).ok());
    if file.is_some() && manifest.is_none() {
        problems.push("its `manifest.json` isn't a Vite manifest".to_owned());
    }
    if let Some(manifest) = &manifest {
        let entries: Vec<&str> = manifest
            .values()
            .filter(|chunk| chunk.is_entry)
            .map(|chunk| chunk.file.as_str())
            .collect();
        for (specifier, entry) in SHARED_MODULES.into_iter().chain(R::SHARED_MODULES.iter().copied()) {
            if R::ASSETS.get(entry).is_some() && !entries.contains(&entry) {
                problems.push(format!("its manifest has no entry `{entry}`, of `{specifier}`"));
            }
        }
        for page in PageComponent::ALL {
            let key = page_entry(R::PAGES, R::EXTENSION, page.as_str()).expect("one of Halogen's pages");
            match manifest.get(&key) {
                None => problems.push(format!("its manifest has no entry `{key}`, of the page `{page}`")),
                Some(chunk) if R::ASSETS.get(&chunk.file).is_none() => problems.push(format!(
                    "its bundle has no `{}`, the chunk of the page `{page}`",
                    chunk.file
                )),
                Some(_) => {}
            }
        }
    }
    for name in STUBS {
        if !R::STUBS.iter().any(|(stub, _)| *stub == name) {
            problems.push(format!("it has no `{name}` stub"));
        }
    }
    let in_package = R::STYLESHEET
        .strip_prefix(R::PACKAGE)
        .is_some_and(|file| file.len() > 1 && file.starts_with('/'));
    if !in_package {
        problems.push(format!(
            "its stylesheet `{}` isn't a file of its package `{}`",
            R::STYLESHEET,
            R::PACKAGE
        ));
    }
    assert!(
        problems.is_empty(),
        "the renderer `{}` doesn't conform:\n- {}",
        R::ID,
        problems.join("\n- ")
    );
}

#[cfg(test)]
mod tests {
    use std::panic::catch_unwind;

    use laravel::embed::Embedded;

    use super::*;
    use crate::renderer::fixture::Fixture;
    use crate::schema;

    #[test]
    fn the_fixture_conforms() {
        assert_renderer_conforms::<Fixture>();
    }

    /// The fixture, with what breaks each rule of the contract.
    struct Broken;

    impl Renderer for Broken {
        const ID: &'static str = "broken";
        const PATH: &'static str = "support::renderer::Broken";
        const PACKAGE: &'static str = Fixture::PACKAGE;
        const STYLESHEET: &'static str = "@example/elsewhere/app.css";
        const ASSETS: Embedded = laravel::embed!("tests/support/renderer/dist/runtime");
        const DIST: &'static str = Fixture::DIST;
        const SHARED_MODULES: &'static [(&'static str, &'static str)] = Fixture::SHARED_MODULES;
        const EXTENSION: &'static str = Fixture::EXTENSION;
        const PAGES: &'static str = Fixture::PAGES;
        const STUBS: &'static [(&'static str, &'static str)] = &[];
    }

    #[test]
    fn a_renderer_that_breaks_the_contract_fails_naming_each_break() {
        let panic = catch_unwind(assert_renderer_conforms::<Broken>).expect_err("the renderer doesn't conform");
        let report = panic.downcast::<String>().expect("the report");
        for problem in [
            "- the renderer `broken` (Broken)'s bundle has no `app.js`, `app.css`, `fonts.css`, `manifest.json`, \
             `version.json`, `runtime/halogen-core.js`, the entry of `@halogenhq/core`, ",
            "`runtime/fixture.js`, the entry of `@halogenhq/fixture`: build it",
            "- it has no `component.field` stub",
            "- it has no `theme.css` stub",
            "- its stylesheet `@example/elsewhere/app.css` isn't a file of its package `@halogenhq/fixture`",
        ] {
            assert!(report.contains(problem), "{problem}\n{report}");
        }
    }

    /// The fixture, built for schema version 0.
    struct Stale;

    impl Renderer for Stale {
        const ID: &'static str = "stale";
        const PATH: &'static str = "support::renderer::Stale";
        const PACKAGE: &'static str = Fixture::PACKAGE;
        const STYLESHEET: &'static str = Fixture::STYLESHEET;
        const ASSETS: Embedded = laravel::embed!("tests/support/renderer/stale");
        const DIST: &'static str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/support/renderer/stale");
        const SHARED_MODULES: &'static [(&'static str, &'static str)] = &[];
        const EXTENSION: &'static str = Fixture::EXTENSION;
        const PAGES: &'static str = Fixture::PAGES;
        const STUBS: &'static [(&'static str, &'static str)] = Fixture::STUBS;
    }

    #[test]
    fn a_renderer_of_another_schema_version_fails_naming_both_versions() {
        let panic = catch_unwind(assert_renderer_conforms::<Stale>).expect_err("the renderer doesn't conform");
        let report = panic.downcast::<String>().expect("the report");
        let problem = format!(
            "- the renderer `stale` (Stale) was built for schema version 0, but this Halogen's is version {}",
            schema::VERSION
        );
        assert!(report.contains(&problem), "{problem}\n{report}");
    }

    /// The fixture, whose pages are elsewhere than its manifest keys them.
    struct Misplaced;

    impl Renderer for Misplaced {
        const ID: &'static str = "misplaced";
        const PATH: &'static str = "support::renderer::Misplaced";
        const PACKAGE: &'static str = Fixture::PACKAGE;
        const STYLESHEET: &'static str = Fixture::STYLESHEET;
        const ASSETS: Embedded = Fixture::ASSETS;
        const DIST: &'static str = Fixture::DIST;
        const SHARED_MODULES: &'static [(&'static str, &'static str)] = Fixture::SHARED_MODULES;
        const EXTENSION: &'static str = Fixture::EXTENSION;
        const PAGES: &'static str = "src/views";
        const STUBS: &'static [(&'static str, &'static str)] = Fixture::STUBS;
    }

    #[test]
    fn a_renderer_without_a_page_in_its_manifest_fails_naming_the_page() {
        let panic = catch_unwind(assert_renderer_conforms::<Misplaced>).expect_err("the renderer doesn't conform");
        let report = panic.downcast::<String>().expect("the report");
        for page in PageComponent::ALL {
            let problem = format!(
                "- its manifest has no entry `src/views/{}.js`, of the page `{page}`",
                page.as_str().trim_start_matches("Halogen/")
            );
            assert!(report.contains(&problem), "{problem}\n{report}");
        }
    }
}
