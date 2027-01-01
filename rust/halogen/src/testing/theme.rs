use std::collections::{HashMap, HashSet};

use serde::Deserialize;

use crate::contrast::{self, Layer, Mode};
use crate::csp::ContentSecurityPolicy;
use crate::theme::{Preset, Selected, Sheet};
use crate::{Renderer, Theme};

const CONTRACTS: &str = include_str!("../../resources/theme-contract.json");

/// Asserts that the theme `T` keeps the rules of the version of the theme contract that it
/// [targets](Theme::CONTRACT), over the renderer `R`'s stylesheet. It loads only its own files, with no other origin.
/// It sets only the version's design tokens, and its rules select only the root, `.dark` and the version's frozen
/// `data-halogen-*` hooks. Its tokens, with its [colors](Theme::colors), keep the contrast rules of
/// `@halogenhq/core`'s `css/contrast.json` in light and dark mode and in every density, 4.5:1 for text and 3:1 for
/// boundaries, focus rings and chart marks.
///
/// ```ignore
/// #[test]
/// fn the_theme_conforms() {
///     halogen::testing::assert_theme_conforms::<halogen_soft_theme::Soft, MyRenderer>();
/// }
/// ```
///
/// # Panics
///
/// With every rule that the theme breaks, each with the modes and densities it breaks it in.
#[track_caller]
pub fn assert_theme_conforms<T: Theme, R: Renderer>() {
    let base = R::ASSETS
        .get("app.css")
        .and_then(|css| std::str::from_utf8(css).ok())
        .unwrap_or_else(|| panic!("the renderer `{}` has no `app.css`", R::ID));
    let problems = problems(&Preset::of::<T>(), &[Sheet::read("app.css", base)]);
    assert!(
        problems.is_empty(),
        "the theme `{}` doesn't conform:\n- {}",
        T::ID,
        problems.join("\n- ")
    );
}

#[derive(Deserialize)]
struct ThemeContract {
    tokens: HashSet<String>,
    hooks: HashSet<String>,
}

fn problems(preset: &Preset, base: &[Sheet]) -> Vec<String> {
    let (sheets, mut problems) = preset.stylesheets(&ContentSecurityPolicy::default());
    problems.extend(preset.contract_problem());
    let contracts: HashMap<String, ThemeContract> = serde_json::from_str(CONTRACTS).expect("the theme contract parses");
    if let Some(contract) = contracts.get(&preset.contract.to_string()) {
        problems.extend(contract_problems(preset.contract, contract, &sheets));
    }
    let mut layers: Vec<Layer<'_>> = base.iter().chain(&sheets).map(Layer::Sheet).collect();
    layers.push(Layer::Colors(&preset.colors));
    problems.extend(contrast::problems(&layers, &[Mode::Light, Mode::Dark]));
    problems
}

fn contract_problems(version: u32, contract: &ThemeContract, sheets: &[Sheet]) -> Vec<String> {
    let mut reported = HashSet::new();
    let mut problems = Vec::new();
    let mut report = |problem: String| {
        if reported.insert(problem.clone()) {
            problems.push(problem);
        }
    };
    for sheet in sheets {
        let path = &sheet.path;
        for token in sheet
            .properties
            .iter()
            .filter(|token| !contract.tokens.contains(*token))
        {
            report(format!(
                "`{path}` sets `{token}`, which isn't a token of version {version} of the theme contract: set only its \
                 tokens"
            ));
        }
        for selected in &sheet.selected {
            let what = match selected {
                Selected::Attribute(name) if contract.hooks.contains(name) => continue,
                Selected::Class(name) if name == "dark" => continue,
                Selected::Attribute(name) => format!("the attribute `{name}`"),
                Selected::Class(name) => format!("the class `.{name}`"),
                Selected::Id(name) => format!("the ID `#{name}`"),
                Selected::Element(name) => format!("the element `{name}`"),
            };
            report(format!(
                "`{path}` selects {what}, the renderer's own markup: style the root, `.dark` and the hooks of version \
                 {version} of the theme contract alone"
            ));
        }
    }
    problems
}

#[cfg(test)]
mod tests {
    use laravel::embed::Embedded;

    use super::*;
    use crate::Colors;
    use crate::contrast::{RULES, tokens};
    use crate::renderer::fixture::Fixture;
    use crate::schema::Density;

    // The renderer's stylesheet starts from core's preset and tokens, which these tests read where they live.
    const PRESET: &str = include_str!("../../../../packages/core/css/preset.css");
    const TOKENS: &str = include_str!("../../../../packages/core/css/tokens.css");

    fn base() -> Vec<Sheet> {
        vec![Sheet::read("preset.css", PRESET), Sheet::read("tokens.css", TOKENS)]
    }

    struct Soft;

    impl Theme for Soft {
        const ID: &'static str = "soft-theme";
        const CONTRACT: u32 = 3;
        const ASSETS: Embedded = laravel::embed!("tests/support/themes/soft");
    }

    struct Faded;

    impl Theme for Faded {
        const ID: &'static str = "faded-theme";
        const CONTRACT: u32 = 3;
        const ASSETS: Embedded = laravel::embed!("tests/support/themes/faded");
    }

    #[test]
    fn the_crates_contrast_rules_and_theme_contract_are_cores() {
        assert_eq!(
            RULES,
            include_str!("../../../../packages/core/css/contrast.json"),
            "copy packages/core/css/contrast.json to rust/halogen/resources/contrast.json"
        );
        assert_eq!(
            CONTRACTS,
            include_str!("../../../../packages/core/css/theme-contract.json"),
            "copy packages/core/css/theme-contract.json to rust/halogen/resources/theme-contract.json"
        );
        let contracts: HashMap<String, ThemeContract> = serde_json::from_str(CONTRACTS).expect("the contract parses");
        assert!(contracts.contains_key(&crate::theme::CONTRACT.to_string()));
    }

    #[test]
    fn halogens_own_tokens_keep_the_contrast_rules() {
        let base = base();
        let layers: Vec<Layer<'_>> = base.iter().map(Layer::Sheet).collect();
        assert_eq!(
            contrast::problems(&layers, &[Mode::Light, Mode::Dark]),
            Vec::<String>::new()
        );
    }

    #[test]
    fn a_conforming_theme_changes_the_tokens_in_both_modes() {
        let preset = Preset::of::<Soft>();
        assert_eq!(problems(&preset, &base()), Vec::<String>::new());

        let base = base();
        let (own, _) = preset.stylesheets(&ContentSecurityPolicy::default());
        let mut layers: Vec<Layer<'_>> = base.iter().chain(&own).map(Layer::Sheet).collect();
        let light = tokens(&layers, Mode::Light, Density::Comfortable);
        assert_eq!(light["--primary"], "#6d28d9");
        assert_eq!(
            light["--sidebar-primary"], "#6d28d9",
            "a token that refers to the theme's"
        );
        assert_eq!(light["--radius"], "0.75rem");
        assert_eq!(light["--spacing"], "0.25rem");
        let dark = tokens(&layers, Mode::Dark, Density::Compact);
        assert_eq!(dark["--primary"], "#7c3aed");
        assert_eq!(
            dark["--background"], "#10110f",
            "a token that the theme leaves as it is"
        );
        assert_eq!(
            dark["--spacing"], "0.2rem",
            "the density of the stylesheet that it imports"
        );

        // The theme's colors apply over its stylesheet.
        let colors = Colors::new().primary("#3654d5");
        layers.push(Layer::Colors(&colors));
        assert_eq!(
            tokens(&layers, Mode::Light, Density::Comfortable)["--primary"],
            "#3654d5"
        );
    }

    #[test]
    fn a_theme_that_breaks_a_contrast_rule_or_sets_an_unknown_token_does_not_conform() {
        let problems = problems(&Preset::of::<Faded>(), &base());
        assert!(
            problems.contains(
                &"`theme.css` sets `--glow`, which isn't a token of version 3 of the theme contract: set only its \
                 tokens"
                    .to_owned()
            ),
            "{problems:#?}"
        );
        assert!(
            problems.contains(
                &"`--muted-foreground` on `--background` is 2.33:1 in light mode, under 4.5:1 (comfortable and compact)"
                    .to_owned()
            ),
            "{problems:#?}"
        );
        assert!(
            !problems.iter().any(|problem| problem.contains("dark mode")),
            "{problems:#?}"
        );
    }

    #[test]
    fn a_theme_that_styles_the_renderers_markup_does_not_conform() {
        let contracts: HashMap<String, ThemeContract> = serde_json::from_str(CONTRACTS).expect("the contract parses");
        let sheet = Sheet::read(
            "theme.css",
            "[data-halogen-card][data-halogen-state='open']:hover, .dark { --radius: 0; }\n\
             [data-halogen-card] h2, [data-slot='card'], .card { margin: 0; }",
        );
        let problems = contract_problems(3, &contracts["3"], &[sheet]);
        for what in ["the element `h2`", "the attribute `data-slot`", "the class `.card`"] {
            assert!(
                problems.contains(&format!(
                    "`theme.css` selects {what}, the renderer's own markup: style the root, `.dark` and the hooks of \
                     version 3 of the theme contract alone"
                )),
                "{problems:#?}"
            );
        }
        assert_eq!(problems.len(), 3, "{problems:#?}");
    }

    #[test]
    #[should_panic(expected = "the theme `faded-theme` doesn't conform:\n- ")]
    fn assert_theme_conforms_reads_the_renderers_stylesheet() {
        assert_theme_conforms::<Faded, Fixture>();
    }
}
