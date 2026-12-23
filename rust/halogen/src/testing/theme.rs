use std::collections::{HashMap, HashSet};
use std::fmt;

use palette::Srgb;
use palette::color_difference::Wcag21RelativeContrast;
use serde::Deserialize;

use crate::Colors;
use crate::csp::ContentSecurityPolicy;
use crate::schema::Density;
use crate::theme::{Preset, Selected, Sheet};
use crate::{Renderer, Theme};

const CONTRAST: &str = include_str!("../../resources/contrast.json");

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
    let sheets: Vec<&Sheet> = base.iter().chain(&sheets).collect();
    problems.extend(contrast_problems(&sheets, &preset.colors));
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

fn contrast_problems(sheets: &[&Sheet], colors: &Colors) -> Vec<String> {
    let contrast: Contrast = serde_json::from_str(CONTRAST).expect("the contrast rules parse");
    let mut broken: Vec<(String, Vec<&str>)> = Vec::new();
    for mode in [Mode::Light, Mode::Dark] {
        for density in [Density::Comfortable, Density::Compact] {
            let tokens = Tokens(tokens(sheets, colors, mode, density));
            let rules = contrast
                .rules
                .iter()
                .filter(|rule| rule.modes.is_empty() || rule.modes.contains(&mode));
            for rule in rules {
                for [foreground, background] in &rule.pairs {
                    let problem = match tokens.contrast(foreground, background, rule.opacity.unwrap_or(1.0)) {
                        Ok(ratio) if ratio >= rule.ratio => continue,
                        Ok(ratio) => format!(
                            "`--{foreground}` on `--{background}` is {ratio:.2}:1 in {mode} mode, under {}:1",
                            rule.ratio
                        ),
                        Err(problem) => format!("{problem} in {mode} mode"),
                    };
                    let density = density_name(density);
                    match broken.iter_mut().find(|(other, _)| *other == problem) {
                        Some((_, densities)) => densities.push(density),
                        None => broken.push((problem, vec![density])),
                    }
                }
            }
        }
    }
    broken
        .into_iter()
        .map(|(problem, densities)| format!("{problem} ({})", densities.join(" and ")))
        .collect()
}

fn tokens(sheets: &[&Sheet], colors: &Colors, mode: Mode, density: Density) -> HashMap<String, String> {
    let rules = || sheets.iter().flat_map(|sheet| &sheet.rules);
    let on_root = |selector: &str| matches!(selector, ":root" | ":host") || (mode == Mode::Dark && selector == ".dark");
    let mut root: HashMap<String, String> = HashMap::new();
    for rule in rules().filter(|rule| rule.selectors.iter().any(|selector| on_root(selector))) {
        root.extend(rule.declarations.iter().cloned());
    }
    root.extend(colors.tokens(false));
    if mode == Mode::Dark {
        root.extend(colors.tokens(true));
    }
    let mut layout: HashMap<String, String> = root
        .iter()
        .filter_map(|(name, value)| Some((name.clone(), substitute(&root, value, 0)?)))
        .collect();
    let selector = format!("[data-halogen-density={}]", density_name(density));
    let own: Vec<(String, String)> = rules()
        .filter(|rule| rule.selectors.contains(&selector))
        .flat_map(|rule| rule.declarations.iter().cloned())
        .collect();
    let declared: HashMap<String, String> = layout.clone().into_iter().chain(own.iter().cloned()).collect();
    for (name, _) in own {
        match substitute(&declared, &declared[&name], 0) {
            Some(value) => layout.insert(name, value),
            None => layout.remove(&name),
        };
    }
    layout
}

fn substitute(tokens: &HashMap<String, String>, value: &str, depth: usize) -> Option<String> {
    let Some(start) = value.find("var(") else {
        return Some(value.to_owned());
    };
    if depth > 32 {
        return None;
    }
    let inside = start + "var(".len();
    let mut open = 1;
    let end = value[inside..].char_indices().find_map(|(index, char)| {
        match char {
            '(' => open += 1,
            ')' => open -= 1,
            _ => {}
        }
        (open == 0).then_some(inside + index)
    })?;
    let (name, fallback) = match value[inside..end].split_once(',') {
        Some((name, fallback)) => (name.trim(), Some(fallback.trim())),
        None => (value[inside..end].trim(), None),
    };
    let replacement = match tokens.get(name) {
        Some(token) => substitute(tokens, token, depth + 1)?,
        None => substitute(tokens, fallback?, depth + 1)?,
    };
    substitute(
        tokens,
        &format!("{}{replacement}{}", &value[..start], &value[end + 1..]),
        depth + 1,
    )
}

fn density_name(density: Density) -> &'static str {
    match density {
        Density::Comfortable => "comfortable",
        Density::Compact => "compact",
    }
}

struct Tokens(HashMap<String, String>);

impl Tokens {
    fn color(&self, token: &str) -> Result<[f64; 4], String> {
        let name = format!("--{token}");
        let value = self.0.get(&name).ok_or_else(|| format!("`{name}` isn't defined"))?;
        let color = csscolorparser::parse(value)
            .map_err(|_| format!("`{name}` is `{value}`, which isn't a color that the check reads"))?;
        Ok([color.r, color.g, color.b, color.a].map(f64::from))
    }

    fn contrast(&self, foreground: &str, background: &str, opacity: f64) -> Result<f64, String> {
        let mut below = self.color(background)?;
        if below[3] < 1.0 {
            below = over(below, below[3], self.color("background")?);
        }
        let top = self.color(foreground)?;
        let drawn = over(top, top[3] * opacity, below);
        let srgb = |[red, green, blue, _]: [f64; 4]| Srgb::new(red, green, blue);
        Ok(srgb(drawn).relative_contrast(srgb(below)))
    }
}

fn over(color: [f64; 4], alpha: f64, below: [f64; 4]) -> [f64; 4] {
    let mix = |index: usize| color[index] * alpha + below[index] * (1.0 - alpha);
    [mix(0), mix(1), mix(2), 1.0]
}

#[derive(Deserialize)]
struct Contrast {
    rules: Vec<ContrastRule>,
}

#[derive(Deserialize)]
struct ContrastRule {
    ratio: f64,
    opacity: Option<f64>,
    #[serde(default)]
    modes: Vec<Mode>,
    pairs: Vec<[String; 2]>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Mode {
    Light,
    Dark,
}

impl fmt::Display for Mode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Light => "light",
            Self::Dark => "dark",
        })
    }
}

#[cfg(test)]
mod tests {
    use laravel::embed::Embedded;

    use super::*;
    use crate::renderer::fixture::Fixture;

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
            CONTRAST,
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
        let sheets: Vec<&Sheet> = base.iter().collect();
        assert_eq!(contrast_problems(&sheets, &Colors::new()), Vec::<String>::new());
    }

    #[test]
    fn a_conforming_theme_changes_the_tokens_in_both_modes() {
        let preset = Preset::of::<Soft>();
        assert_eq!(problems(&preset, &base()), Vec::<String>::new());

        let base = base();
        let (own, _) = preset.stylesheets(&ContentSecurityPolicy::default());
        let sheets: Vec<&Sheet> = base.iter().chain(&own).collect();
        let light = tokens(&sheets, &preset.colors, Mode::Light, Density::Comfortable);
        assert_eq!(light["--primary"], "#6d28d9");
        assert_eq!(
            light["--sidebar-primary"], "#6d28d9",
            "a token that refers to the theme's"
        );
        assert_eq!(light["--radius"], "0.75rem");
        assert_eq!(light["--spacing"], "0.25rem");
        let dark = tokens(&sheets, &preset.colors, Mode::Dark, Density::Compact);
        assert_eq!(dark["--primary"], "#7c3aed");
        assert_eq!(
            dark["--background"], "oklch(0.145 0 0)",
            "a token that the theme leaves as it is"
        );
        assert_eq!(
            dark["--spacing"], "0.2rem",
            "the density of the stylesheet that it imports"
        );

        // The theme's colors apply over its stylesheet.
        let colors = Colors::new().primary("#3654d5");
        assert_eq!(
            tokens(&sheets, &colors, Mode::Light, Density::Comfortable)["--primary"],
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
                &"`--muted-foreground` on `--background` is 2.44:1 in light mode, under 4.5:1 (comfortable and compact)"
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

    #[test]
    fn a_var_resolves_to_its_token_or_its_fallback() {
        let tokens: HashMap<String, String> = [
            ("--a", "#ffffff"),
            ("--b", "var(--a)"),
            ("--c", "var(--missing, var(--b))"),
            ("--d", "var(--e)"),
            ("--e", "var(--d)"),
        ]
        .into_iter()
        .map(|(name, value)| (name.to_owned(), value.to_owned()))
        .collect();
        assert_eq!(substitute(&tokens, "var(--c)", 0).as_deref(), Some("#ffffff"));
        assert_eq!(
            substitute(&tokens, "0 0 1px var(--b)", 0).as_deref(),
            Some("0 0 1px #ffffff")
        );
        assert_eq!(substitute(&tokens, "var(--d)", 0), None);
        assert_eq!(substitute(&tokens, "var(--missing)", 0), None);
    }
}
