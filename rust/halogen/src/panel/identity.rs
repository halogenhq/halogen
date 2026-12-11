//! The panel's identity and its place: its ID type, its path and domain, and its renderer.

use std::borrow::Cow;
use std::sync::Arc;

use laravel::auth::Authenticatable;
use serde::Serialize;

use super::{AnyPanel, LOGIN_PAGE, Panel, root};
use crate::auth::PanelLogin;
use crate::boot::short_name;
use crate::http::handlers::auth as login;
use crate::panel_id::{PanelId, PanelKey};
use crate::renderer::{PanelRenderer, Renderer};

impl<U: Authenticatable + Serialize, I: PanelId> Panel<U, I> {
    /// Names the panel by the ID type `W`, as Filament's `id('write')`: the container holds it as
    /// `Panel<U, W>`, which its handlers inject, its routes are its own instantiations, and
    /// `url_in::<W>` links into it. Call it right after [`Panel::new`]: the panel fails to boot when
    /// it already registered pages, login pages, plugins or boot callbacks, which are bound to the
    /// ID they were added under.
    ///
    /// ```ignore
    /// pub struct Write;
    ///
    /// impl halogen::PanelId for Write {
    ///     const ID: &'static str = "write";
    /// }
    ///
    /// Panel::new(PortalPolicy::view_portal).id::<Write>().path("/write")
    /// ```
    pub fn id<W: PanelId>(self) -> Panel<U, W> {
        let Self {
            mut any,
            plugins,
            on_boot,
            ..
        } = self;
        let panel = Arc::make_mut(&mut any);
        let mut bound = std::mem::take(&mut panel.bound);
        if !plugins.is_empty() {
            bound.push("its plugins".to_owned());
        }
        if !on_boot.is_empty() {
            bound.push("its `on_boot` callbacks".to_owned());
        }
        if !bound.is_empty() {
            panel.checks.problem(format!(
                "`.id::<{}>()` comes right after `Panel::new`, but {} came before it, bound to the panel `{}`: \
                 call `.id` first",
                short_name::<W>(),
                bound.join(", "),
                panel.id.id,
            ));
        }
        panel.id = PanelKey::of::<W>();
        panel.root = root::<U, W>;
        if panel.login.is_some() && !bound.iter().any(|what| what == LOGIN_PAGE) {
            panel.login = Some(login::routes::<PanelLogin<U>, W>);
        }
        Panel {
            any,
            plugins: Vec::new(),
            registered_plugins: Vec::new(),
            on_boot: Vec::new(),
        }
    }

    /// The panel, its type erased, as the code that outlives the request keeps it.
    pub(crate) fn erased(&self) -> Arc<AnyPanel<U>> {
        Arc::clone(&self.any)
    }

    /// Records that the builder bound `what` to the panel's ID type, which [`id`](Self::id) can't
    /// carry over to another.
    pub(super) fn bind(&mut self, what: impl Into<String>) {
        self.bound.push(what.into());
    }

    /// The URL path the panel serves under, `/admin` unless set.
    pub fn path(mut self, path: impl Into<Cow<'static, str>>) -> Self {
        self.checks.sets("path");
        self.path = path.into();
        self
    }

    /// Mounts the panel on the host `domain` alone, such as `write.example.com`, at its
    /// [`path`](Self::path), as laravel-rust's domain routing does: its routes answer requests for
    /// that host, and its URLs name it. A domain other than `APP_URL`'s and its subdomains is one of
    /// the application's trusted hosts. The application fails to boot when two panels share a domain
    /// and a path.
    pub fn domain(mut self, domain: impl Into<Cow<'static, str>>) -> Self {
        let domain = domain.into();
        if domain.is_empty() || domain.contains('/') {
            self.checks.problem(format!(
                "its domain `{domain}` isn't a host, such as `write.example.com`"
            ));
        }
        self.checks.sets("domain");
        self.domain = Some(domain);
        self
    }

    /// Draws the panel's pages with the renderer `R`, the type that a renderer crate exports (see
    /// [`Renderer`]). The panel serves `R`'s bundle at `/vendor/halogen-{id}/`, links its script and
    /// stylesheets from every page, and resolves the shared imports of its asset modules to the
    /// bundle's entries.
    ///
    /// The panel fails to boot without a renderer, when `R` was built for another
    /// [`schema::VERSION`](crate::schema::VERSION), and when its bundle lacks a file of the contract (`app.js`, `app.css`,
    /// `fonts.css` and Vite's `manifest.json`) or the entry of a shared module.
    pub fn renderer<R: Renderer>(mut self) -> Self {
        self.checks.sets("renderer");
        self.renderer = Some(PanelRenderer::of::<R>());
        self
    }
}
