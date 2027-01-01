use std::collections::HashMap;
use std::fmt;

use palette::Srgb;
use palette::color_difference::Wcag21RelativeContrast;
use serde::Deserialize;

use crate::panel::AnyPanel;
use crate::schema::{Density, ThemeMode};
use crate::theme::Sheet;
use crate::{Colors, PanelUser};

pub(crate) const RULES: &str = include_str!("../resources/contrast.json");

/// What sets design tokens: a stylesheet, or a theme's or the panel's colors.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Layer<'a> {
    Sheet(&'a Sheet),
    Colors(&'a Colors),
}

/// The pairs that the panel's own look makes hard to read, or none where it draws the renderer's. A stylesheet on another
/// origin isn't read.
pub(crate) fn of_panel<U: PanelUser>(panel: &AnyPanel<U>) -> Vec<String> {
    let branding = &panel.branding;
    let linked = panel.stylesheets();
    let Some(renderer) = panel.renderer else {
        return Vec::new();
    };
    if branding.host_theme.is_none()
        && branding.presets.is_empty()
        && linked.is_empty()
        && branding.colors.tokens(false).is_empty()
    {
        return Vec::new();
    }
    let base = match &branding.host_theme {
        Some(theme) => theme
            .contents()
            .and_then(|contents| String::from_utf8(contents.plain.to_vec()).ok()),
        None => renderer
            .assets()
            .get("app.css")
            .and_then(|css| std::str::from_utf8(css).ok())
            .map(str::to_owned),
    };
    let base = base.map(|css| Sheet::read("app.css", &css));
    let presets: Vec<(Vec<Sheet>, &Colors)> = branding
        .presets
        .iter()
        .map(|preset| {
            (
                preset.stylesheets(&panel.http.content_security_policy).0,
                &preset.colors,
            )
        })
        .collect();
    let linked: Vec<Sheet> = linked
        .iter()
        .filter_map(|stylesheet| Some(Sheet::read(&stylesheet.href(), &stylesheet.css()?)))
        .collect();
    let mut layers: Vec<Layer<'_>> = base.iter().map(Layer::Sheet).collect();
    for (sheets, colors) in &presets {
        layers.extend(sheets.iter().map(Layer::Sheet));
        layers.push(Layer::Colors(colors));
    }
    layers.extend(linked.iter().map(Layer::Sheet));
    layers.push(Layer::Colors(&branding.colors));
    let modes: &[Mode] = match branding.theme.default_mode {
        ThemeMode::Light if !branding.theme.has_switcher => &[Mode::Light],
        ThemeMode::Dark if !branding.theme.has_switcher => &[Mode::Dark],
        _ => &[Mode::Light, Mode::Dark],
    };
    problems(&layers, modes)
}

/// Each pair of tokens that its rule refuses once the layers, in the page's order, lie over each other.
pub(crate) fn problems(layers: &[Layer<'_>], modes: &[Mode]) -> Vec<String> {
    let contrast: Contrast = serde_json::from_str(RULES).expect("the contrast rules parse");
    let mut broken: Vec<(String, Vec<&str>)> = Vec::new();
    for &mode in modes {
        for density in [Density::Comfortable, Density::Compact] {
            let tokens = Tokens(tokens(layers, mode, density));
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

pub(crate) fn tokens(layers: &[Layer<'_>], mode: Mode, density: Density) -> HashMap<String, String> {
    let on_root = |selector: &str| matches!(selector, ":root" | ":host") || (mode == Mode::Dark && selector == ".dark");
    let selector = format!("[data-halogen-density={}]", density_name(density));
    let mut root: HashMap<String, String> = HashMap::new();
    let mut own: Vec<(String, String)> = Vec::new();
    for layer in layers {
        match layer {
            Layer::Sheet(sheet) => {
                for rule in &sheet.rules {
                    if rule.selectors.iter().any(|selector| on_root(selector)) {
                        root.extend(rule.declarations.iter().cloned());
                    }
                    if rule.selectors.contains(&selector) {
                        own.extend(rule.declarations.iter().cloned());
                    }
                }
            }
            Layer::Colors(colors) => {
                root.extend(colors.tokens(false));
                if mode == Mode::Dark {
                    root.extend(colors.tokens(true));
                }
            }
        }
    }
    let mut layout: HashMap<String, String> = root
        .iter()
        .filter_map(|(name, value)| Some((name.clone(), substitute(&root, value, 0)?)))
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
pub(crate) enum Mode {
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
    use super::*;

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

    #[test]
    fn a_later_layer_sets_a_token_over_an_earlier_one() {
        let sheet = |css| Sheet::read("app.css", css);
        let (base, own) = (
            sheet(":root { --primary: #111111; } .dark { --primary: #eeeeee; }"),
            sheet(":root { --primary: #222222; }"),
        );
        let colors = Colors::new().primary("#3654d5");
        let primary = |layers: &[Layer<'_>], mode| tokens(layers, mode, Density::Comfortable)["--primary"].clone();
        let layers = [Layer::Sheet(&base), Layer::Colors(&colors), Layer::Sheet(&own)];

        assert_eq!(primary(&layers[..1], Mode::Dark), "#eeeeee");
        assert_eq!(primary(&layers[..2], Mode::Light), "#3654d5");
        // `:root` and `.dark` weigh the same, so the last of them wins.
        assert_eq!(primary(&layers, Mode::Dark), "#222222");
    }
}
