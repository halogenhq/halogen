use std::borrow::Cow;
use std::fmt::Write;

use laravel::view::Html;
use serde_json::{Value, json};

use crate::Panel;
use crate::http::PanelUser;
use crate::schema::ThemeMode;

/// How a panel looks besides its name: its logos, icons, theme, colors and stylesheet.
#[derive(Debug, Clone, Default)]
pub(crate) struct Branding {
    pub(crate) logo: Option<Cow<'static, str>>,
    pub(crate) dark_mode_logo: Option<Cow<'static, str>>,
    pub(crate) logo_height: Option<Cow<'static, str>>,
    pub(crate) logo_collapsed: Option<Cow<'static, str>>,
    pub(crate) favicon: Option<Cow<'static, str>>,
    pub(crate) touch_icon: Option<Cow<'static, str>>,
    pub(crate) has_manifest: bool,
    pub(crate) theme: Theme,
    pub(crate) colors: Colors,
    pub(crate) theme_stylesheet: Option<Cow<'static, str>>,
}

/// The panel's theme: the mode of a user who hasn't chosen one, whether the user menu lets them
/// choose, and the color of the browser's chrome around the page.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Theme {
    pub(crate) default_mode: ThemeMode,
    pub(crate) has_switcher: bool,
    pub(crate) color: Option<ThemeColor>,
}

impl Default for Theme {
    fn default() -> Self {
        Self {
            default_mode: ThemeMode::System,
            has_switcher: true,
            color: None,
        }
    }
}

impl<U: PanelUser> Panel<U> {
    /// Shows the logo at `url`, such as a square mark, in the sidebar collapsed to its icons, where the
    /// [`brand_logo`](Self::brand_logo) has no room.
    pub fn brand_logo_collapsed(mut self, url: impl Into<Cow<'static, str>>) -> Self {
        self.branding.logo_collapsed = Some(url.into());
        self
    }

    /// The icon that a phone shows for the panel on its home screen, at `url`, such as
    /// `/apple-touch-icon.png`, a 180 px square PNG.
    pub fn touch_icon(mut self, url: impl Into<Cow<'static, str>>) -> Self {
        self.branding.touch_icon = Some(url.into());
        self
    }

    /// Serves a web app manifest at `{panel}/manifest.webmanifest`, of the brand name, the panel's
    /// path, the [`touch_icon`](Self::touch_icon) and the [`theme_color`](Self::theme_color), so that
    /// the panel installs as an app of its own.
    pub fn manifest(mut self) -> Self {
        self.branding.has_manifest = true;
        self
    }

    /// The color of the browser's chrome around the panel, such as a phone's status bar, in light and
    /// dark mode: `ThemeColor::new("#ffffff").dark("#0a0a0a")`.
    pub fn theme_color(mut self, color: impl Into<ThemeColor>) -> Self {
        self.branding.theme.color = Some(color.into());
        self
    }

    /// The theme of a user who hasn't chosen one in the user menu: [`ThemeMode::System`], which
    /// follows the system's color scheme, unless set, as Filament's `defaultThemeMode`.
    pub fn default_theme_mode(mut self, mode: ThemeMode) -> Self {
        self.branding.theme.default_mode = mode;
        self
    }

    /// Shows every page light, without the user menu's theme choice, as Filament's `darkMode(false)`.
    pub fn without_dark_mode(mut self) -> Self {
        self.branding.theme.default_mode = ThemeMode::Light;
        self.branding.theme.has_switcher = false;
        self
    }

    /// Shows every page dark, without the user menu's theme choice, as Filament's
    /// `darkMode(isForced: true)`.
    pub fn force_dark_mode(mut self) -> Self {
        self.branding.theme.default_mode = ThemeMode::Dark;
        self.branding.theme.has_switcher = false;
        self
    }

    /// Leaves the theme choice out of the user menu, so that every page has the
    /// [`default_theme_mode`](Self::default_theme_mode), whatever a user chose before.
    pub fn without_theme_switcher(mut self) -> Self {
        self.branding.theme.has_switcher = false;
        self
    }
}

impl Branding {
    /// The tags that the first page's `<head>` adds after Halogen's stylesheet, so that the theme
    /// stylesheet and the colors override its tokens, and the page's icons and theme color in the mode
    /// it paints in, `dark` or not. They stay outside Inertia's head, whose client-side updates would
    /// remove them.
    pub(crate) fn head(&self, path: &str, dark: bool) -> Html {
        let mut head = String::new();
        if let Some(favicon) = &self.favicon {
            let _ = write!(head, r#"<link rel="icon" href="{}">"#, attribute(favicon));
        }
        if let Some(icon) = &self.touch_icon {
            let _ = write!(head, r#"<link rel="apple-touch-icon" href="{}">"#, attribute(icon));
        }
        if self.has_manifest {
            let _ = write!(
                head,
                r#"<link rel="manifest" href="{}">"#,
                attribute(&format!("{path}/manifest.webmanifest"))
            );
        }
        // The bundle switches the color with the theme, from the two that the tag carries.
        if let Some(color) = self.theme.color {
            let _ = write!(
                head,
                r#"<meta name="theme-color" content="{}" data-light="{}" data-dark="{}">"#,
                attribute(if dark { color.dark } else { color.light }),
                attribute(color.light),
                attribute(color.dark),
            );
        }
        if let Some(stylesheet) = &self.theme_stylesheet {
            let _ = write!(head, r#"<link rel="stylesheet" href="{}">"#, attribute(stylesheet));
        }
        if let Some(css) = self.colors.css() {
            let nonce = laravel::view::csp_nonce()
                .map(|nonce| format!(r#" nonce="{}""#, attribute(&nonce)))
                .unwrap_or_default();
            let _ = write!(head, "<style{nonce}>{css}</style>");
        }
        Html::raw(head)
    }
}

/// The colors that replace the theme's, as CSS variables of shadcn's tokens in light and dark mode:
///
/// ```ignore
/// Panel::new(AdminPolicy::view_panel).colors(
///     Colors::new()
///         .primary(ThemeColor::new("oklch(0.488 0.243 264.376)").dark("oklch(0.707 0.165 254.624)"))
///         .primary_foreground(ThemeColor::new("oklch(0.985 0 0)").dark("oklch(0.205 0 0)")),
/// )
/// ```
///
/// A token that isn't set keeps the theme's color. For any other token, add a
/// [`theme_stylesheet`](crate::Panel::theme_stylesheet).
#[derive(Debug, Clone, Default)]
pub struct Colors {
    primary: Option<ThemeColor>,
    primary_foreground: Option<ThemeColor>,
}

impl Colors {
    /// The theme's colors, none of them overridden.
    pub fn new() -> Self {
        Self::default()
    }

    /// The color of buttons, selected states and the sidebar's active items: the `primary` and
    /// `sidebar-primary` tokens.
    pub fn primary(mut self, color: impl Into<ThemeColor>) -> Self {
        self.primary = Some(color.into());
        self
    }

    /// The color of text and icons on the primary color: the `primary-foreground` and
    /// `sidebar-primary-foreground` tokens. Pick one that contrasts with the primary color.
    pub fn primary_foreground(mut self, color: impl Into<ThemeColor>) -> Self {
        self.primary_foreground = Some(color.into());
        self
    }

    /// The rules that set the tokens under `:root` and `.dark`, or `None` without a color.
    fn css(&self) -> Option<String> {
        let tokens = [
            (self.primary, ["primary", "sidebar-primary"]),
            (
                self.primary_foreground,
                ["primary-foreground", "sidebar-primary-foreground"],
            ),
        ];
        let rule = |selector: &str, mode: fn(&ThemeColor) -> &'static str| {
            let declarations: Vec<String> = tokens
                .iter()
                .filter_map(|(color, names)| Some((mode(color.as_ref()?), names)))
                .flat_map(|(color, names)| names.map(|name| format!("--{name}:{color}")))
                .collect();
            format!("{selector}{{{}}}", declarations.join(";"))
        };
        tokens.iter().any(|(color, _)| color.is_some()).then(|| {
            format!(
                "{}{}",
                rule(":root", |color| color.light),
                rule(".dark", |color| color.dark)
            )
        })
    }
}

/// A CSS color for light mode and another, or the same, for dark mode, such as
/// `ThemeColor::new("oklch(0.488 0.243 264.376)").dark("oklch(0.707 0.165 254.624)")`. A string
/// is the same color in both modes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThemeColor {
    light: &'static str,
    dark: &'static str,
}

impl ThemeColor {
    /// The color in both modes, until [`dark`](Self::dark) sets another for dark mode.
    ///
    /// # Panics
    ///
    /// When `color` is empty or holds `;`, `{`, `}`, `<` or `>`, which no CSS color has, so that a
    /// typo fails at boot rather than breaking the page's styles.
    #[track_caller]
    pub fn new(color: &'static str) -> Self {
        let color = css_color(color);
        Self {
            light: color,
            dark: color,
        }
    }

    /// The color in dark mode.
    ///
    /// # Panics
    ///
    /// As [`new`](Self::new) does.
    #[track_caller]
    pub fn dark(mut self, color: &'static str) -> Self {
        self.dark = css_color(color);
        self
    }
}

impl From<&'static str> for ThemeColor {
    #[track_caller]
    fn from(color: &'static str) -> Self {
        Self::new(color)
    }
}

/// `length`, a CSS length such as `18rem`, which can't break out of the declaration it goes in.
#[track_caller]
pub(crate) fn css_length(length: Cow<'static, str>) -> Cow<'static, str> {
    assert!(
        !length.trim().is_empty() && !length.contains([';', '{', '}', '<', '>']),
        "`{length}` isn't a CSS length: give one such as `18rem` or `280px`"
    );
    length
}

#[track_caller]
fn css_color(color: &'static str) -> &'static str {
    assert!(
        !color.trim().is_empty() && !color.contains([';', '{', '}', '<', '>']),
        "`{color}` isn't a CSS color: give one such as `oklch(0.488 0.243 264.376)` or `#2563eb`"
    );
    color
}

impl Branding {
    /// The web app manifest of the panel at `path`, named `name`.
    pub(crate) fn manifest(&self, name: &str, path: &str) -> Value {
        let mut manifest = json!({
            "name": name,
            "short_name": name,
            "start_url": path,
            "scope": format!("{path}/"),
            "display": "standalone",
        });
        if let Some(icon) = &self.touch_icon {
            manifest["icons"] = json!([{ "src": icon, "sizes": "180x180" }]);
        }
        if let Some(color) = self.theme.color {
            manifest["theme_color"] = json!(color.light);
        }
        manifest
    }
}

/// `value` escaped for a double-quoted HTML attribute.
pub(crate) fn attribute(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('"', "&quot;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colors_override_the_tokens_in_both_modes() {
        let colors = Colors::new()
            .primary(ThemeColor::new("oklch(0.5 0.2 260)").dark("oklch(0.7 0.1 250 / 90%)"))
            .primary_foreground("#fff");
        assert_eq!(
            colors.css().unwrap(),
            ":root{--primary:oklch(0.5 0.2 260);--sidebar-primary:oklch(0.5 0.2 260);\
             --primary-foreground:#fff;--sidebar-primary-foreground:#fff}\
             .dark{--primary:oklch(0.7 0.1 250 / 90%);--sidebar-primary:oklch(0.7 0.1 250 / 90%);\
             --primary-foreground:#fff;--sidebar-primary-foreground:#fff}"
        );
    }

    #[test]
    fn a_token_without_a_color_keeps_the_theme() {
        assert_eq!(Colors::new().css(), None);
        assert_eq!(
            Colors::new().primary_foreground("white").css().unwrap(),
            ":root{--primary-foreground:white;--sidebar-primary-foreground:white}\
             .dark{--primary-foreground:white;--sidebar-primary-foreground:white}"
        );
    }

    #[test]
    #[should_panic(expected = "`red;} body{display:none` isn't a CSS color")]
    fn a_color_cannot_end_the_rule() {
        let _ = ThemeColor::new("red").dark("red;} body{display:none");
    }

    #[test]
    fn attributes_are_escaped() {
        assert_eq!(
            attribute(r#"/logo.svg?a=1&b="2"<"#),
            "/logo.svg?a=1&amp;b=&quot;2&quot;&lt;"
        );
    }
}
