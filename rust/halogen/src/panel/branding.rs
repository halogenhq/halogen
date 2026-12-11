//! The panel's brand: its name, logo and favicon, its colors, theme and icons.

use std::borrow::Cow;

use laravel::auth::Authenticatable;
use serde::Serialize;

use super::Panel;
use crate::branding::{Colors, HostTheme};
use crate::panel_id::PanelId;
use crate::schema::{Icon, IconAlias};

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
    /// stylesheet of their own beside it, and the [`colors`](Self::colors) and the [`font`](Self::font)s
    /// apply after it.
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
