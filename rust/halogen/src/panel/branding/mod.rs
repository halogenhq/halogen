//! The panel's brand: its name, logos, icons, theme, colors, fonts, the host's theme and the theme
//! presets.

mod palette;

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::fmt::Write;
use std::sync::{Arc, OnceLock};

use laravel::config::Config;
use laravel::config::app::App;
use laravel::view::Html;
use serde_json::{Value, json};

use self::palette::{Palette, Rgb, Shades};
use super::{AnyPanel, Panel};
use crate::Color;
use crate::http::PanelUser;
use crate::panel_id::PanelId;
use crate::renderer::PanelRenderer;
use crate::schema::{self, Density, Icon, IconAlias, ThemeMode};
use crate::theme::Preset;

#[derive(Debug, Clone, Default)]
pub(crate) struct Branding {
    /// The panel's name, or until it registers without one, none: it then takes the application's.
    pub(crate) name: Option<Cow<'static, str>>,
    pub(crate) logo: Option<Cow<'static, str>>,
    pub(crate) dark_mode_logo: Option<Cow<'static, str>>,
    pub(crate) logo_height: Option<Cow<'static, str>>,
    pub(crate) logo_collapsed: Option<Cow<'static, str>>,
    pub(crate) favicon: Option<Cow<'static, str>>,
    pub(crate) touch_icon: Option<Cow<'static, str>>,
    pub(crate) has_manifest: bool,
    pub(crate) theme: Theme,
    pub(crate) colors: Colors,
    pub(crate) fonts: Fonts,
    pub(crate) host_theme: Option<HostTheme>,
    /// The themes of crates that [`Panel::theme_preset`] layers over the stylesheet, in order.
    pub(crate) presets: Vec<Preset>,
    /// The icons that replace the panel's own.
    pub(crate) icons: BTreeMap<IconAlias, Icon>,
}

/// The host's theme ([`Panel::theme`](crate::Panel::theme)): the stylesheet that `make:halogen-theme`'s
/// entry compiles into the application's `public` directory, which the page loads in place of
/// the renderer's `app.css` at its content hash, as `?id=`, and whose hash joins the panel's Inertia
/// version, so that a deploy that changes it reloads the pages that browsers have open.
#[derive(Debug, Clone)]
pub(crate) struct HostTheme {
    url: Cow<'static, str>,
    /// The hash of the file, once read.
    hash: Arc<OnceLock<Option<String>>>,
}

impl HostTheme {
    pub(crate) fn new(url: Cow<'static, str>) -> Self {
        Self {
            url,
            hash: Arc::default(),
        }
    }

    /// What keeps the theme from loading, which the panel's builder notes: a URL that isn't a path of
    /// the public directory.
    pub(crate) fn problem(&self) -> Option<String> {
        let url = &self.url;
        (!url.starts_with('/') || url.starts_with("//") || url.contains(['?', '#'])).then(|| {
            format!(
                "the theme `{url}` isn't a path of the public directory, such as `/build/halogen/theme.css`, whose \
                 file the panel hashes: compile it there"
            )
        })
    }

    /// The problem of a theme that `app`'s public directory doesn't have, which the boot reports.
    pub(crate) fn file_problem(&self, app: &App) -> Option<String> {
        let path = app.public_path(self.url.trim_start_matches('/'));
        (!path.is_file()).then(|| {
            format!(
                "the theme `{}` isn't in the public directory, at `{}`: compile it before the server starts",
                self.url,
                path.display(),
            )
        })
    }

    /// The hash of the file, read once, or on each request while the application runs in debug mode,
    /// or none when it can't be read.
    pub(crate) fn version(&self) -> Option<String> {
        let read = || {
            let config = laravel::config();
            std::fs::read(config.app.public_path(self.url.trim_start_matches('/')))
                .ok()
                .map(|contents| crate::plugin::content_hash(&contents))
        };
        if laravel::config().app.debug {
            return read();
        }
        self.hash.get_or_init(read).clone()
    }

    fn versioned_url(&self) -> String {
        match self.version() {
            Some(version) => format!("{}?id={version}", self.url),
            None => self.url.to_string(),
        }
    }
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

/// The fonts that replace Halogen's Inter, JetBrains Mono and the system's serif.
#[derive(Debug, Clone, Default)]
pub(crate) struct Fonts {
    sans: Option<Font>,
    mono: Option<Font>,
    serif: Option<Font>,
}

impl<U: PanelUser, I: PanelId> Panel<U, I> {
    /// Names the panel in the sidebar and the page titles. It defaults to the application's name,
    /// `APP_NAME`, as the panel reads it from the configuration when it registers.
    pub fn brand_name(mut self, brand_name: impl Into<Cow<'static, str>>) -> Self {
        self.checks.sets("brand_name");
        self.branding.name = Some(brand_name.into());
        self
    }

    /// Shows the logo at `url`, such as `/images/logo.svg`, instead of the brand name in the sidebar and
    /// on the login page. The brand name stays its text alternative and the page titles' suffix.
    pub fn brand_logo(mut self, url: impl Into<Cow<'static, str>>) -> Self {
        self.checks.sets("brand_logo");
        self.branding.logo = Some(url.into());
        self
    }

    /// Shows the logo at `url` in dark mode instead of the [`brand_logo`](Self::brand_logo).
    pub fn dark_mode_brand_logo(mut self, url: impl Into<Cow<'static, str>>) -> Self {
        self.checks.sets("dark_mode_brand_logo");
        self.branding.dark_mode_logo = Some(url.into());
        self
    }

    /// The logo's height, a CSS length such as `2rem`. It defaults to `1.5rem`.
    pub fn brand_logo_height(mut self, height: impl Into<Cow<'static, str>>) -> Self {
        self.checks.sets("brand_logo_height");
        self.branding.logo_height = Some(height.into());
        self
    }

    /// The icon that browsers show in the panel's tabs, at `url`, such as `/favicon.svg`.
    pub fn favicon(mut self, url: impl Into<Cow<'static, str>>) -> Self {
        self.checks.sets("favicon");
        self.branding.favicon = Some(url.into());
        self
    }

    /// Replaces some of the theme's colors, such as the primary color, each derived from one brand
    /// color into its light and dark shades.
    pub fn colors(mut self, colors: Colors) -> Self {
        self.checks.sets("colors");
        self.branding.colors = colors;
        self
    }

    /// Replaces the renderer's stylesheet with the host's theme, the stylesheet at `url` that
    /// `make:halogen-theme`'s entry compiles into the public directory, such as
    /// `/build/halogen/theme.css`, as Filament's `viteTheme`. The entry imports the renderer's
    /// stylesheet ([`Renderer::STYLESHEET`]), with its tokens and the sources of its components, and
    /// adds the host's components as sources, so that Tailwind compiles the panel's utilities and the
    /// host's in one pass and in its own order, against the same tokens. It may override any of the
    /// tokens under `:root` and `.dark`, such as `--radius`. The renderer's fonts load from a
    /// stylesheet of their own beside it, and the [`theme_preset`](Self::theme_preset)s, the
    /// [`colors`](Self::colors) and the [`font`](Self::font)s apply after it.
    ///
    /// The page loads the file at its content hash, which joins the panel's Inertia version, as an
    /// [`asset_module`](Self::asset_module)'s does. The panel fails to boot when `url` isn't a path of
    /// the public directory, or its file isn't there. Rebuild the theme whenever Halogen is updated, so
    /// that it holds the classes of Halogen's components.
    ///
    /// [`Renderer::STYLESHEET`]: crate::Renderer::STYLESHEET
    pub fn theme(mut self, url: impl Into<Cow<'static, str>>) -> Self {
        self.checks.sets("theme");
        let theme = HostTheme::new(url.into());
        if let Some(problem) = theme.problem() {
            self.checks.problem(problem);
        }
        self.branding.host_theme = Some(theme);
        self
    }

    /// Layers the theme `T`, a crate's [`Theme`](crate::Theme), over the renderer's stylesheet or the host's
    /// [`theme`](Self::theme): the page links `T`'s `theme.css` after them, from `/vendor/{ID}/` at its
    /// content hash, which joins the panel's Inertia version, then the rules of the theme's colors, and
    /// the panel's own [`colors`](Self::colors) and [`font`](Self::font)s after both. Presets layer in
    /// the order the panel adds them, so a theme of density combines with a theme of colors, and a
    /// preset added twice layers once. The theme's density applies unless the panel sets one with
    /// [`density`](Self::density), and the last preset's wins.
    ///
    /// ```ignore
    /// Panel::new(AdminPolicy::view_panel)
    ///     .theme_preset::<halogen_soft_theme::Soft>()
    ///     .colors(Colors::new().primary("#1447e6"))
    /// ```
    ///
    /// The panel fails to boot when the theme's ID isn't a plain name of its own, its files have no
    /// `theme.css`, or the stylesheet loads a file that its files lack, one of the public directory, or
    /// a font, an image or a stylesheet from an origin that the panel's Content Security Policy doesn't
    /// allow.
    pub fn theme_preset<T: crate::Theme>(mut self) -> Self {
        let preset = Preset::of::<T>();
        if !self.branding.presets.iter().any(|added| added.is(&preset)) {
            self.branding.presets.push(preset);
        }
        self
    }

    /// Replaces the icons that the panel shows of its own, by the place they show in, with lucide's
    /// or with icons that an [`asset_module`](Self::asset_module) registers, as Filament's
    /// `FilamentIcon::register`:
    ///
    /// ```ignore
    /// Panel::new(AdminPolicy::view_panel).icons([
    ///     (IconAlias::DashboardNavigationItem, Icon::custom("forge-anvil")),
    ///     (IconAlias::TablesSearchField, Icon::TextSearch),
    /// ])
    /// ```
    pub fn icons(mut self, icons: impl IntoIterator<Item = (IconAlias, Icon)>) -> Self {
        self.branding.icons.extend(icons);
        self
    }

    /// Shows the logo at `url`, such as a square mark, in the sidebar collapsed to its icons, where the
    /// [`brand_logo`](Self::brand_logo) has no room.
    pub fn brand_logo_collapsed(mut self, url: impl Into<Cow<'static, str>>) -> Self {
        self.branding.logo_collapsed = Some(url.into());
        self.checks.sets("brand_logo_collapsed");
        self
    }

    /// The icon that a phone shows for the panel on its home screen, at `url`, such as
    /// `/apple-touch-icon.png`, a 180 px square PNG.
    pub fn touch_icon(mut self, url: impl Into<Cow<'static, str>>) -> Self {
        self.branding.touch_icon = Some(url.into());
        self.checks.sets("touch_icon");
        self
    }

    /// Serves a web app manifest at `{panel}/manifest.webmanifest`, of the brand name, the panel's
    /// path, the [`touch_icon`](Self::touch_icon) and the [`theme_color`](Self::theme_color), so that
    /// the panel installs as an app of its own.
    pub fn manifest(mut self) -> Self {
        self.branding.has_manifest = true;
        self.checks.sets("manifest");
        self
    }

    /// The color of the browser's chrome around the panel, such as a phone's status bar, in light and
    /// dark mode: `ThemeColor::new("#f8f9fb").dark("#0d0e11")`, the page's own.
    pub fn theme_color(mut self, color: impl Into<ThemeColor>) -> Self {
        self.branding.theme.color = Some(color.into());
        self.checks.sets("theme_color");
        self
    }

    /// The theme of a user who hasn't chosen one in the user menu: [`ThemeMode::System`], which
    /// follows the system's color scheme, unless set, as Filament's `defaultThemeMode`.
    pub fn default_theme_mode(mut self, mode: ThemeMode) -> Self {
        self.branding.theme.default_mode = mode;
        self.checks.sets("default_theme_mode");
        self
    }

    /// Shows every page light, without the user menu's theme choice, as Filament's `darkMode(false)`.
    pub fn without_dark_mode(mut self) -> Self {
        self.branding.theme.default_mode = ThemeMode::Light;
        self.branding.theme.has_switcher = false;
        self.checks.sets("default_theme_mode");
        self
    }

    /// Shows every page dark, without the user menu's theme choice, as Filament's
    /// `darkMode(isForced: true)`.
    pub fn force_dark_mode(mut self) -> Self {
        self.branding.theme.default_mode = ThemeMode::Dark;
        self.branding.theme.has_switcher = false;
        self.checks.sets("default_theme_mode");
        self
    }

    /// Leaves the theme choice out of the user menu, so that every page has the
    /// [`default_theme_mode`](Self::default_theme_mode), whatever a user chose before.
    pub fn without_theme_switcher(mut self) -> Self {
        self.branding.theme.has_switcher = false;
        self.checks.sets("theme_switcher");
        self
    }

    /// Sets the panel's text in `font` instead of Inter, as Filament's `font`:
    /// `Font::new("Lexend").url("/fonts/lexend.css")`.
    pub fn font(mut self, font: Font) -> Self {
        self.branding.fonts.sans = Some(font);
        self.checks.sets("font");
        self
    }

    /// Sets code, slugs and other monospaced text in `font` instead of JetBrains Mono, as Filament's
    /// `monoFont`.
    pub fn mono_font(mut self, font: Font) -> Self {
        self.branding.fonts.mono = Some(font);
        self.checks.sets("mono_font");
        self
    }

    /// The serif `font` of the theme's `font-serif`, the system's serif unless set, as Filament's
    /// `serifFont`.
    pub fn serif_font(mut self, font: Font) -> Self {
        self.branding.fonts.serif = Some(font);
        self.checks.sets("serif_font");
        self
    }
}

/// The problems of the panel's brand: with the application's final `config`, a host theme that the
/// public directory doesn't have, then its theme presets', and the colors that its schemas name.
pub(crate) fn problems<U: PanelUser>(panel: &AnyPanel<U>, config: Option<&Config>) -> Vec<String> {
    let mut problems: Vec<String> = config
        .and_then(|config| panel.branding.host_theme.as_ref()?.file_problem(&config.app))
        .into_iter()
        .collect();
    problems.extend(crate::theme::problems(panel));
    problems.extend(color_problems(panel));
    problems
}

/// The registered colors that the panel's schemas name and that neither its colors nor its theme
/// presets' register, and those whose name isn't kebab-case.
fn color_problems<U>(panel: &AnyPanel<U>) -> Vec<String> {
    let branding = &panel.branding;
    let registered: Vec<&str> = branding
        .colors
        .registered()
        .chain(branding.presets.iter().flat_map(|preset| preset.colors.registered()))
        .collect();
    let mut problems = Vec::new();
    for (owner, color) in &panel.checks.colors {
        match serde_json::from_value(Value::String(color.clone())) {
            Ok(schema::Color::Custom(name)) if registered.contains(&name) => {}
            Ok(schema::Color::Custom(name)) => problems.push(format!(
                "{owner} names the color `{name}`, which the panel doesn't register: add it to the panel's colors, \
                 as `Colors::new().register(\"{name}\", \"#0d9488\")`"
            )),
            _ => problems.push(format!(
                "{owner} names the color `{color}`, whose name isn't kebab-case: name it with \
                 `Color::custom(\"..\")`, such as `Color::custom(\"teal\")`"
            )),
        }
    }
    problems
}

impl<U> AnyPanel<U> {
    /// How much room the panel's controls, rows and sections take: the panel's own
    /// [`density`](Panel::density), or else the last theme preset's, or else comfortable.
    pub(crate) fn applied_density(&self) -> Density {
        self.layout
            .density
            .or_else(|| self.branding.presets.iter().rev().find_map(|preset| preset.density))
            .unwrap_or_default()
    }
}

impl Branding {
    /// The page's stylesheets: the host's theme, which compiles the `renderer`'s stylesheet with the
    /// host's utilities and so replaces it, or the renderer's own `app.css`, and then each theme preset's,
    /// followed by the rules of its colors. Loading both the host's theme and the renderer's stylesheet
    /// would put two compiles' utilities in two `utilities` layers, where the theme's `border` would beat
    /// the renderer's `data-checked:border-4` by coming later.
    pub(crate) fn stylesheet(&self, renderer: &PanelRenderer) -> Html {
        let url = match &self.host_theme {
            Some(theme) => theme.versioned_url(),
            None => renderer.url("app.css"),
        };
        let mut html = format!(r#"<link rel="stylesheet" href="{}">"#, attribute(&url));
        for preset in &self.presets {
            let _ = write!(html, r#"<link rel="stylesheet" href="{}">"#, attribute(&preset.href()));
            if let Some(css) = preset.colors.rules(Vec::new()) {
                html.push_str(&style(&css));
            }
        }
        Html::raw(html)
    }

    /// The tags that the first page's `<head>` adds after the page's stylesheet, so that the fonts and
    /// the colors override its tokens, and the page's icons and theme color in the mode it paints in,
    /// `dark` or not. They stay outside Inertia's head, whose client-side updates would remove them.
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
        for url in self.fonts.urls() {
            let _ = write!(head, r#"<link rel="stylesheet" href="{}">"#, attribute(url));
        }
        if let Some(css) = self.css() {
            head.push_str(&style(&css));
        }
        Html::raw(head)
    }

    /// The rules that set the fonts' and the colors' tokens under `:root` and `.dark`, or `None`
    /// without either.
    fn css(&self) -> Option<String> {
        self.colors.rules(self.fonts.declarations())
    }
}

/// `css` in a `<style>` element with the request's nonce, which the panel's Content Security Policy
/// asks of it.
fn style(css: &str) -> String {
    let nonce = laravel::view::csp_nonce()
        .map(|nonce| format!(r#" nonce="{}""#, attribute(&nonce)))
        .unwrap_or_default();
    format!("<style{nonce}>{css}</style>")
}

/// The colors that replace the default theme's (D45), each derived from one brand color:
///
/// ```ignore
/// Panel::new(AdminPolicy::view_panel).colors(Colors::new().primary("#1447e6").success("oklch(0.6 0.15 150)"))
/// ```
///
/// A color takes the brand's hue and chroma into the five tokens that the renderer uses, in light and
/// dark mode, where the solid and its hover soften the chroma: the solid of buttons, switches and
/// selections; the text on it, white or near-black; its hover; the subtle background of badges and
/// callouts; and its text on a page, a card or the subtle. Each starts at the default theme's
/// lightness and moves until its text reads at 4.5:1 and the primary color's focus ring and chart
/// mark at 3:1 on the theme's surfaces. The primary color sets the focus ring and the first chart
/// color too. A color that isn't set keeps the theme's, and [`register`](Self::register) derives
/// further colors beside the six, which builders name with [`Color::custom`].
#[derive(Debug, Clone, Default)]
pub struct Colors {
    palettes: Vec<(Color, Palette)>,
}

/// The names of the six colors that every panel has, which no registered color takes.
const BUILTIN: [&str; 6] = ["primary", "gray", "success", "warning", "danger", "info"];

impl Colors {
    /// The default theme's colors, none of them replaced.
    pub fn new() -> Self {
        Self::default()
    }

    /// The panel's brand color, of buttons, links, selections, focus rings and the sidebar's active
    /// items, from `color`, any opaque CSS color: a hex such as `#1447e6`, a name such as `royalblue`,
    /// or a function such as `rgb(20 71 230)`, `hsl(225 84% 49%)` or `oklch(0.505 0.2 268)`. A color
    /// outside sRGB, such as one of `color(display-p3 …)`, keeps its lightness and hue and loses chroma
    /// until it fits.
    ///
    /// # Panics
    ///
    /// When `color` isn't a CSS color, or isn't opaque, so that a typo fails at boot.
    #[track_caller]
    pub fn primary(self, color: &str) -> Self {
        self.color(Color::Primary, color)
    }

    /// The color of what went well, from `color`, a CSS color as [`primary`](Self::primary) takes it.
    ///
    /// # Panics
    ///
    /// As [`primary`](Self::primary) does.
    #[track_caller]
    pub fn success(self, color: &str) -> Self {
        self.color(Color::Success, color)
    }

    /// The color of what needs care, from `color`, a CSS color as [`primary`](Self::primary) takes it.
    ///
    /// # Panics
    ///
    /// As [`primary`](Self::primary) does.
    #[track_caller]
    pub fn warning(self, color: &str) -> Self {
        self.color(Color::Warning, color)
    }

    /// The color of what informs, from `color`, a CSS color as [`primary`](Self::primary) takes it.
    ///
    /// # Panics
    ///
    /// As [`primary`](Self::primary) does.
    #[track_caller]
    pub fn info(self, color: &str) -> Self {
        self.color(Color::Info, color)
    }

    /// The color of what failed or destroys, from `color`, a CSS color as [`primary`](Self::primary)
    /// takes it.
    ///
    /// # Panics
    ///
    /// As [`primary`](Self::primary) does.
    #[track_caller]
    pub fn danger(self, color: &str) -> Self {
        self.color(Color::Danger, color)
    }

    /// The neutral color of badges, switches and buttons that [`Color::Gray`](crate::Color::Gray)
    /// names, from `color`, a CSS color as [`primary`](Self::primary) takes it. The page's surfaces
    /// and text keep the default theme's graphite.
    ///
    /// # Panics
    ///
    /// As [`primary`](Self::primary) does.
    #[track_caller]
    pub fn gray(self, color: &str) -> Self {
        self.color(Color::Gray, color)
    }

    /// A color beside the six, named `name`, from `color`, a CSS color as [`primary`](Self::primary)
    /// takes it, which builders name with [`Color::custom`], as in `TextColumn::color(Color::custom("teal"))`.
    /// Its tokens are `--custom-{name}` and the same five, so a name never replaces one of the theme's
    /// tokens, and the panel refuses to boot when a schema names a color that it doesn't register.
    ///
    /// # Panics
    ///
    /// When `name` isn't kebab-case, as `teal` and `brand-accent` are, when it is one of the six, which
    /// their own setters replace, or when `color` isn't an opaque CSS color.
    #[track_caller]
    pub fn register(self, name: &'static str, color: &str) -> Self {
        let registered = Color::custom(name);
        assert!(
            !BUILTIN.contains(&name),
            "`{name}` is one of the panel's own colors: replace it with `Colors::{name}(..)`"
        );
        self.color(registered, color)
    }

    #[track_caller]
    fn color(mut self, name: Color, color: &str) -> Self {
        let Some(brand) = palette::parse(color) else {
            panic!(
                "`{color}` isn't a brand color: give an opaque CSS color, such as `#1447e6`, `royalblue`, \
                 `rgb(20 71 230)` or `oklch(0.505 0.2 268)`"
            );
        };
        self.palettes.retain(|(other, _)| *other != name);
        self.palettes.push((name, Palette::derive(brand)));
        self
    }

    /// The names of the colors that [`register`](Self::register) derives, which builders may name.
    pub(crate) fn registered(&self) -> impl Iterator<Item = &'static str> + '_ {
        self.palettes.iter().filter_map(|(color, _)| match color {
            Color::Custom(name) => Some(*name),
            _ => None,
        })
    }

    /// Each color's tokens and their values, in light mode, or in dark mode when `dark`.
    pub(crate) fn tokens(&self, dark: bool) -> Vec<(String, String)> {
        let mut tokens = Vec::new();
        for (color, palette) in &self.palettes {
            let shades: &Shades = if dark { &palette.dark } else { &palette.light };
            let name = token(*color);
            let mut token =
                |suffix: &str, color: Rgb| tokens.push((format!("--{name}{suffix}"), format!("#{color:x}")));
            token("", shades.solid);
            token("-foreground", shades.foreground);
            token("-hover", shades.hover);
            token("-subtle", shades.subtle);
            token("-text", shades.text);
            if *color == Color::Primary {
                tokens.extend([
                    ("--ring".to_owned(), format!("#{:x}", shades.ring)),
                    ("--chart-1".to_owned(), format!("#{:x}", shades.chart)),
                ]);
            }
        }
        tokens
    }

    /// The rules that set the colors' tokens under `:root` and `.dark`, after `root`'s declarations,
    /// and that bind each registered color's tokens to the `--tone` variables that the renderer's
    /// classes for it read, under `.custom-color-{name}`, or `None` without either.
    fn rules(&self, mut root: Vec<String>) -> Option<String> {
        let declarations = |dark| {
            self.tokens(dark)
                .into_iter()
                .map(|(name, value)| format!("{name}:{value}"))
        };
        root.extend(declarations(false));
        let dark: Vec<String> = declarations(true).collect();
        let rule = |selector: &str, declarations: Vec<String>| {
            if declarations.is_empty() {
                String::new()
            } else {
                format!("{selector}{{{}}}", declarations.join(";"))
            }
        };
        let tones: String = self
            .registered()
            .map(|name| {
                let tone = ["", "-foreground", "-hover", "-subtle", "-text"]
                    .map(|suffix| format!("--tone{suffix}:var(--custom-{name}{suffix})"));
                rule(&format!(".custom-color-{name}"), tone.to_vec())
            })
            .collect();
        (!root.is_empty()).then(|| format!("{}{}{tones}", rule(":root", root), rule(".dark", dark)))
    }
}

/// The name of `color`'s tokens, such as `primary` for `--primary` and `--primary-text`, and
/// `custom-teal` for a registered `teal`.
fn token(color: Color) -> String {
    match color {
        Color::Primary => "primary".to_owned(),
        Color::Gray => "gray".to_owned(),
        Color::Success => "success".to_owned(),
        Color::Warning => "warning".to_owned(),
        Color::Danger => "danger".to_owned(),
        Color::Info => "info".to_owned(),
        Color::Custom(name) => format!("custom-{name}"),
    }
}

/// A font family that replaces one of Halogen's, with the URL of the stylesheet of its
/// `@font-face` rules: `Font::new("Lexend").url("/fonts/lexend.css")`. The panel's Content Security
/// Policy loads styles and fonts from its own origin, so the host serves both, such as from a
/// Fontsource package's CSS and `woff2` files; a font that the system has, or whose `@font-face`
/// rules the host's [`theme`](crate::Panel::theme) holds, needs no URL.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Font {
    family: Cow<'static, str>,
    url: Option<Cow<'static, str>>,
}

impl Font {
    /// The font named `family` in its `@font-face` rules, such as `Lexend`.
    ///
    /// # Panics
    ///
    /// When `family` is empty or holds a quote, a backslash, `;`, `{`, `}`, `<` or `>`, which would
    /// break out of its CSS declaration.
    #[track_caller]
    pub fn new(family: impl Into<Cow<'static, str>>) -> Self {
        let family = family.into();
        assert!(
            !family.trim().is_empty() && !family.contains(['"', '\'', '\\', ';', '{', '}', '<', '>']),
            "`{family}` isn't a font family: give its name, such as `Lexend`"
        );
        Self { family, url: None }
    }

    /// The stylesheet of the font's `@font-face` rules, which the panel adds after its own
    /// stylesheet, such as `/fonts/lexend.css`.
    pub fn url(mut self, url: impl Into<Cow<'static, str>>) -> Self {
        self.url = Some(url.into());
        self
    }
}

impl Fonts {
    fn urls(&self) -> impl Iterator<Item = &str> {
        [&self.sans, &self.mono, &self.serif]
            .into_iter()
            .filter_map(|font| font.as_ref()?.url.as_deref())
    }

    /// The declarations of the fonts' tokens, each with the fallbacks of Halogen's own.
    fn declarations(&self) -> Vec<String> {
        [
            ("sans", &self.sans, "ui-sans-serif, system-ui, sans-serif"),
            ("mono", &self.mono, "ui-monospace, SFMono-Regular, Menlo, monospace"),
            (
                "serif",
                &self.serif,
                "ui-serif, Georgia, Cambria, 'Times New Roman', Times, serif",
            ),
        ]
        .into_iter()
        .filter_map(|(kind, font, fallback)| Some(format!("--font-{kind}:\"{}\", {fallback}", font.as_ref()?.family)))
        .collect()
    }
}

/// A CSS color for light mode and another, or the same, for dark mode, such as
/// `ThemeColor::new("#f8f9fb").dark("#0d0e11")`. A string is the same color in both modes.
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
    /// typo fails at boot rather than breaking the page's head.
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
        "`{color}` isn't a CSS color: give one such as `#f8f9fb` or `oklch(0.982 0.003 265)`"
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
            "scope": path,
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
    use crate::panel::tests::User;

    fn css(branding: Branding) -> Option<String> {
        branding.css()
    }

    #[test]
    fn colors_set_every_token_of_their_color_in_both_modes() {
        let css = css(Branding {
            colors: Colors::new().primary("#3654d5").warning("#ca8a04"),
            ..Branding::default()
        })
        .unwrap();
        let (root, dark) = css.split_once(".dark{").unwrap();
        assert!(
            root.starts_with(":root{--primary:#3654d5;--primary-foreground:#ffffff;"),
            "{css}"
        );
        for token in ["primary-hover", "primary-subtle", "primary-text", "ring", "chart-1"] {
            assert!(
                root.contains(&format!(";--{token}:#")) && dark.contains(&format!("--{token}:#")),
                "{css}"
            );
        }
        for token in [
            "warning",
            "warning-foreground",
            "warning-hover",
            "warning-subtle",
            "warning-text",
        ] {
            assert!(
                root.contains(&format!(";--{token}:#")) && dark.contains(&format!(";--{token}:#")),
                "{css}"
            );
        }
        assert!(
            !root.contains("--sidebar"),
            "the sidebar's tokens follow the primary color's: {css}"
        );
    }

    #[test]
    fn a_color_set_twice_keeps_the_last() {
        let colors = Colors::new().danger("#dc2626").danger("#b91c1c");
        assert_eq!(colors.tokens(false).len(), 5);
    }

    #[test]
    fn a_registered_color_sets_its_own_tokens_and_binds_them_to_the_tone() {
        let colors = Colors::new().register("teal", "#0d9488").register("teal", "#0f766e");
        assert_eq!(colors.registered().collect::<Vec<_>>(), ["teal"]);
        let css = css(Branding {
            colors,
            ..Branding::default()
        })
        .unwrap();
        let (root, rest) = css.split_once(".dark{").unwrap();
        let (dark, tones) = rest.split_once('}').unwrap();
        for token in ["", "-foreground", "-hover", "-subtle", "-text"] {
            let token = format!("--custom-teal{token}:#");
            assert!(root.contains(&token) && dark.contains(&token), "{css}");
        }
        assert!(!root.contains("--teal") && !root.contains("--ring"), "{css}");
        assert_eq!(
            tones,
            ".custom-color-teal{--tone:var(--custom-teal);--tone-foreground:var(--custom-teal-foreground);\
             --tone-hover:var(--custom-teal-hover);--tone-subtle:var(--custom-teal-subtle);\
             --tone-text:var(--custom-teal-text)}"
        );
    }

    #[test]
    #[should_panic(expected = "`primary` is one of the panel's own colors: replace it with `Colors::primary(..)`")]
    fn a_registered_color_is_none_of_the_six() {
        let _ = Colors::new().register("primary", "#0d9488");
    }

    #[test]
    #[should_panic(expected = "a registered color's name is kebab-case")]
    fn a_registered_colors_name_is_kebab_case() {
        let _ = Colors::new().register("Brand accent", "#0d9488");
    }

    #[test]
    #[should_panic(expected = "`teal-ish` isn't a brand color")]
    fn a_registered_color_is_a_css_color() {
        let _ = Colors::new().register("teal", "teal-ish");
    }

    #[test]
    fn nothing_replaced_adds_no_style() {
        assert_eq!(css(Branding::default()), None);
    }

    #[test]
    fn a_brand_color_is_any_css_color() {
        let colors = Colors::new()
            .primary("royalblue")
            .success("rgb(22 163 74)")
            .info("hsl(192 91% 36%)");
        assert_eq!(colors.tokens(false).len(), 17);
    }

    #[test]
    #[should_panic(expected = "`cobalt` isn't a brand color: give an opaque CSS color")]
    fn a_brand_color_is_a_css_color() {
        let _ = Colors::new().primary("cobalt");
    }

    #[test]
    #[should_panic(expected = "`rgb(54 84 213 / 50%)` isn't a brand color: give an opaque CSS color")]
    fn a_brand_color_is_opaque() {
        let _ = Colors::new().primary("rgb(54 84 213 / 50%)");
    }

    #[test]
    fn fonts_replace_the_families_and_load_their_stylesheets() {
        let branding = Branding {
            fonts: Fonts {
                sans: Some(Font::new("Lexend").url("/fonts/lexend.css")),
                mono: None,
                serif: Some(Font::new("Georgia")),
            },
            ..Branding::default()
        };
        assert_eq!(
            css(branding.clone()).unwrap(),
            r#":root{--font-sans:"Lexend", ui-sans-serif, system-ui, sans-serif;--font-serif:"Georgia", ui-serif, Georgia, Cambria, 'Times New Roman', Times, serif}"#
        );
        assert_eq!(branding.fonts.urls().collect::<Vec<_>>(), ["/fonts/lexend.css"]);
    }

    #[test]
    #[should_panic(expected = "isn't a font family")]
    fn a_font_family_cannot_end_the_declaration() {
        let _ = Font::new(r#"Inter", serif; } body { display: none"#);
    }

    #[test]
    #[should_panic(expected = "`red;} body{display:none` isn't a CSS color")]
    fn a_theme_color_cannot_end_the_tag() {
        let _ = ThemeColor::new("red").dark("red;} body{display:none");
    }

    #[test]
    fn a_theme_is_a_file_of_the_public_directory() {
        let theme = |url: &'static str| HostTheme::new(url.into());
        assert_eq!(theme("/build/halogen/theme.css").problem(), None);
        for url in [
            "build/halogen/theme.css",
            "https://cdn.example.com/theme.css",
            "//cdn.example.com/theme.css",
            "/build/halogen/theme.css?v=2",
        ] {
            let problem = theme(url).problem();
            assert!(
                problem.is_some_and(|problem| problem.contains("isn't a path of the public directory")),
                "{url}"
            );
        }
        let problem = theme("/build/missing-theme.css").file_problem(&App::default());
        assert!(problem.is_some_and(|problem| problem.contains("isn't in the public directory")));
    }

    #[test]
    fn attributes_are_escaped() {
        assert_eq!(
            attribute(r#"/logo.svg?a=1&b="2"<"#),
            "/logo.svg?a=1&amp;b=&quot;2&quot;&lt;"
        );
    }

    #[test]
    fn a_named_color_is_one_that_the_panel_registers() {
        let schema = serde_json::json!({
            "table": {
                "columns": [
                    { "name": "stage", "colors": [{ "value": "draft", "color": "custom:teal" }] },
                    { "name": "pinned", "trueColor": "custom:amber-2", "trueIcon": "custom:forge-anvil" },
                ],
                "recordActions": [{ "name": "publish", "color": "custom:teal", "icon": "custom:teal" }],
            },
            "form": { "components": [{ "component": "Text", "props": { "color": "custom:Plum" } }] },
        });
        let mut panel = Panel::new(crate::any_user::<User>).colors(crate::Colors::new().register("teal", "#0d9488"));
        panel.checks.custom_colors("PostResource", &schema);
        assert_eq!(
            color_problems(&panel),
            [
                "PostResource names the color `amber-2`, which the panel doesn't register: add it to the panel's \
                 colors, as `Colors::new().register(\"amber-2\", \"#0d9488\")`",
                "PostResource names the color `custom:Plum`, whose name isn't kebab-case: name it with \
                 `Color::custom(\"..\")`, such as `Color::custom(\"teal\")`",
            ]
        );
    }
}
