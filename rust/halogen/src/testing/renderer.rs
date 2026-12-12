use serde_json::{Map, Value};

use crate::plugin::{SHARED_MODULES, is_plain_name};
use crate::renderer::{BUNDLE, STUBS, page_entry};
use crate::schema::PageComponent;
use crate::{Renderer, schema};

/// Asserts that the renderer `R` keeps the renderer contract: its ID is a plain name, it was built
/// for this Halogen's [`schema::VERSION`], its bundle holds `app.js`, `app.css`, `fonts.css` and a
/// Vite manifest that parses, every shared module's entry, Halogen's and its own, is a file of the
/// bundle and an entry of the manifest, every page of [`PageComponent::ALL`] is an entry of the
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
    let mut problems = Vec::new();
    if !is_plain_name(R::ID) {
        problems.push(format!("its ID `{}` isn't a plain name, such as `fixture`", R::ID));
    }
    if R::SCHEMA != schema::VERSION {
        problems.push(format!(
            "it was built for schema version {}, but this Halogen's is version {}",
            R::SCHEMA,
            schema::VERSION
        ));
    }
    for file in BUNDLE.into_iter().filter(|file| R::ASSETS.get(file).is_none()) {
        problems.push(format!("its bundle has no `{file}`"));
    }
    let manifest: Option<Map<String, Value>> = R::ASSETS
        .get("manifest.json")
        .and_then(|manifest| serde_json::from_slice(manifest).ok());
    if manifest.is_none() && R::ASSETS.get("manifest.json").is_some() {
        problems.push("its `manifest.json` isn't a Vite manifest".to_owned());
    }
    let entries: Vec<&str> = manifest
        .iter()
        .flat_map(Map::values)
        .filter(|chunk| chunk["isEntry"] == Value::Bool(true))
        .filter_map(|chunk| chunk["file"].as_str())
        .collect();
    for (specifier, entry) in SHARED_MODULES.into_iter().chain(R::SHARED_MODULES.iter().copied()) {
        if R::ASSETS.get(entry).is_none() {
            problems.push(format!("its bundle has no `{entry}`, the entry of `{specifier}`"));
        } else if manifest.is_some() && !entries.contains(&entry) {
            problems.push(format!("its manifest has no entry `{entry}`, of `{specifier}`"));
        }
    }
    for page in PageComponent::ALL.into_iter().filter(|_| manifest.is_some()) {
        let key = page_entry(R::PAGES, R::EXTENSION, page.as_str()).expect("one of Halogen's pages");
        match manifest.as_ref().and_then(|manifest| manifest.get(&key)) {
            None => problems.push(format!("its manifest has no entry `{key}`, of the page `{page}`")),
            Some(chunk) => {
                let file = chunk["file"].as_str().unwrap_or_default();
                if R::ASSETS.get(file).is_none() {
                    problems.push(format!("its bundle has no `{file}`, the chunk of the page `{page}`"));
                }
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
        const SCHEMA: u32 = schema::VERSION + 1;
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
            format!("- it was built for schema version {}", schema::VERSION + 1),
            "- its bundle has no `app.js`".to_owned(),
            "- its bundle has no `manifest.json`".to_owned(),
            "- its bundle has no `runtime/fixture.js`, the entry of `@halogenhq/fixture`".to_owned(),
            "- it has no `component.field` stub".to_owned(),
            "- it has no `theme.css` stub".to_owned(),
            "- its stylesheet `@example/elsewhere/app.css` isn't a file of its package `@halogenhq/fixture`".to_owned(),
        ] {
            assert!(report.contains(&problem), "{problem}\n{report}");
        }
    }

    /// The fixture, whose pages are elsewhere than its manifest keys them.
    struct Misplaced;

    impl Renderer for Misplaced {
        const ID: &'static str = "misplaced";
        const PATH: &'static str = "support::renderer::Misplaced";
        const PACKAGE: &'static str = Fixture::PACKAGE;
        const STYLESHEET: &'static str = Fixture::STYLESHEET;
        const SCHEMA: u32 = schema::VERSION;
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
