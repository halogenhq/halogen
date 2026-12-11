//! The assets that the panel loads beside its renderer's bundle: the host's modules and stylesheets.

use std::borrow::Cow;

use laravel::auth::Authenticatable;
use serde::Serialize;

use super::Panel;
use crate::panel_id::PanelId;
use crate::plugin::{AssetModule, Stylesheet};

impl<U: Authenticatable + Serialize, I: PanelId> Panel<U, I> {
    /// Loads the host's ES module, such as `AssetModule::new::<R>("/build/halogen-extensions.js")` for the renderer `R`,
    /// before the first page of the panel's layout. The module registers the components of the host's
    /// [`custom`](crate::custom) fields, columns, entries and pages:
    ///
    /// ```js
    /// import { registerHalogenPage } from '@halogenhq/core/registry';
    ///
    /// registerHalogenPage('Reports', () => import('./reports'));
    /// ```
    ///
    /// The page's import map resolves Halogen's specifiers, `@halogenhq/core`,
    /// `@halogenhq/core/registry` and `@inertiajs/core`, and those of the panel's
    /// [`renderer`](Self::renderer) to the entries of its bundle, so the host builds the module with
    /// those left external, and its components share the panel's framework, Inertia router and
    /// registry.
    ///
    /// The module's file is in the application's `public` directory, whose content hash the page
    /// loads it with, as `?id=`, and which a deploy that changes it reloads the open pages for. A
    /// [`Plugin`] embeds its bundle with [`AssetModule::embedded`] instead, and lists what its module
    /// registers, which its boot checks:
    /// `AssetModule::embedded::<CustomElements>("redirects", laravel::embed!("dist"), "redirects.js").components(["RedirectsNotice"])`.
    ///
    /// The panel fails to boot when the module's file isn't in the public directory or the bundle,
    /// when the host's module is written for another renderer than the panel's, and when two modules
    /// that it loads list one name. A plugin's module for another renderer is left out, and so is its
    /// custom-element module when it has a module of the panel's renderer.
    ///
    /// [`Plugin`]: crate::Plugin
    pub fn asset_module(mut self, mut module: AssetModule) -> Self {
        self.checks.asset_module(&mut module);
        for problem in module.problems() {
            self.checks.problem(problem);
        }
        self.asset_modules.push(module);
        self
    }

    /// Links the stylesheet at `url` from every page, after Halogen's own stylesheet, so that its
    /// rules win over the panel's at equal specificity, as Filament's `Panel::assets` does with a
    /// `Css` asset: a path of the public directory, such as `/build/print.css`, which the page loads
    /// at its content hash, or a URL on another origin, such as a web font's, which the panel's
    /// [`content_security_policy`](Self::content_security_policy) must allow in `style-src`. A
    /// plugin's stylesheets come with its asset module ([`AssetModule::stylesheets`]).
    ///
    /// The panel fails to boot when the URL is neither, when the policy doesn't allow its origin,
    /// and when the public directory doesn't have the file.
    pub fn stylesheet(mut self, url: impl Into<Cow<'static, str>>) -> Self {
        self.stylesheets.push(Stylesheet::new(url.into()));
        self
    }
}
