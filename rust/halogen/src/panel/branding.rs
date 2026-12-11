//! The panel's brand: its name, logo and favicon, its colors, theme, theme presets and icons.

use std::borrow::Cow;

use laravel::auth::Authenticatable;
use serde::Serialize;

use super::{AnyPanel, Panel};
use crate::Theme;
use crate::branding::{Colors, HostTheme};
use crate::panel_id::PanelId;
use crate::schema::{Density, Icon, IconAlias};
use crate::theme::Preset;

impl<U: Authenticatable + Serialize, I: PanelId> Panel<U, I> {
    /// Names the panel in the sidebar and the page titles. It defaults to the application's name,
    /// `APP_NAME`, as the panel reads it from the configuration when it registers.
    pub fn brand_name(mut self, brand_name: impl Into<Cow<'static, str>>) -> Self {
        self.checks.sets("brand_name");
        self.brand_name = Some(brand_name.into());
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

    /// Layers the theme `T`, a crate's [`Theme`], over the renderer's stylesheet or the host's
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
    pub fn theme_preset<T: Theme>(mut self) -> Self {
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
        self.icons.extend(icons);
        self
    }
}

impl<U> AnyPanel<U> {
    /// How much room the panel's controls, rows and sections take: the panel's own
    /// [`density`](Panel::density), or else the last theme preset's, or else comfortable.
    pub(crate) fn applied_density(&self) -> Density {
        self.density
            .or_else(|| self.branding.presets.iter().rev().find_map(|preset| preset.density))
            .unwrap_or_default()
    }
}
