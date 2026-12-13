//! The panel as the application's service provider: what it registers and boots, with the route
//! of its renderer's bundle that the application's panels share, and [`HalogenServiceProvider`],
//! which registers Halogen's commands without a panel.

use std::marker::PhantomData;
use std::sync::{Arc, Mutex, PoisonError, Weak};

use laravel::auth::Authenticatable;
use laravel::container::{Container, Registrar};
use laravel::foundation::ServiceProvider;
use laravel::http::MiddlewareGroup;
use serde::Serialize;

use super::Panel;
use super::mounted::Panels;
use crate::api::problem::{self, ApiPaths};
use crate::csp::{ContentSecurityPolicy, Directive, SendContentSecurityPolicy};
use crate::http::handlers::passwords::CurrentPasswordCheck;
use crate::panel_id::PanelId;
use crate::plugin::{PluginInstalls, Source};
use crate::renderer::{PanelRenderer, Renderer};

impl<U: Authenticatable + Serialize, I: PanelId> ServiceProvider for Panel<U, I> {
    /// Loads Halogen's config sections, such as enterprise-managed authorization's, from the
    /// environment, and the sections of the plugins that no panel before this one added
    /// ([`Plugin::config`](crate::Plugin::config)).
    fn config(&self, config: &mut laravel::config::Config, env: &laravel::config::Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
        PluginInstalls::config(self, config, env);
    }

    /// Registers the panel with its plugins, which the final configuration configures, and what the
    /// plugins that this panel installs bring to the application
    /// ([`Plugin::services`](crate::Plugin::services)).
    fn register(&self, app: &mut Registrar) {
        let mut panel = self.with_plugins(Some(app.config()));
        PluginInstalls::services(&mut panel, app);
        panel
            .brand_name
            .get_or_insert_with(|| app.config().app.name.clone().into());
        app.discover(env!("CARGO_CRATE_NAME"));
        app.views().namespace("halogen", laravel::embed!("resources/views"));
        if let Some(renderer) = panel.renderer {
            app.instance(renderer);
        }
        app.instance(panel.clone());
        app.instance(Panels::default());

        app.instance(CurrentPasswordCheck::<U>::new());
        if let Some(store) = &panel.database_notifications {
            store.register(app);
        }
        if panel.broadcasting {
            crate::broadcast::listen(app, &panel);
        }
        if let Some(log) = &panel.activity_log {
            let without = panel
                .resources
                .iter()
                .filter(|resource| resource.activity_log().is_none())
                .map(|resource| resource.identity().slug().to_owned())
                .collect();
            crate::activity_log::listeners::listen(app, &panel, Arc::clone(&log.store), without);
        }

        // A panel that can't boot registers no routes, which could collide, so that its boot reports
        // every problem at once.
        if panel.check().is_err() {
            return;
        }
        // Every error of a request to the API, a middleware's and the router's included, is a problem.
        if panel.api.is_some() {
            let paths = ApiPaths::of(&panel);
            app.errors()
                .respond(move |response, error, request| problem::respond(&paths, response, error, request));
        }
        if let Some(renderer) = panel.renderer {
            // The namespace that `vendor_asset` hashes the bundle's files under, which the renderer's
            // route serves before the framework's asset route.
            app.routing().assets(&renderer.namespace(), renderer.assets());
            if routes_bundle(app, renderer.id()) {
                app.routing().routes(renderer.routes);
            }
        }
        for module in panel.loaded_modules() {
            if let Source::Embedded { namespace, files, .. } = module.source {
                app.routing().assets(namespace, files);
            }
        }
        for preset in &panel.branding.presets {
            app.routing().assets(preset.id, preset.assets);
        }
        // The policy's nonce comes first in the host's middleware, which may read it.
        let mut routed = panel.clone();
        if let Some(connection) = panel
            .broadcasting
            .then(|| crate::broadcast::connection(app.config(), &panel.path))
            .flatten()
        {
            let origin = crate::broadcast::websocket_origin(&connection);
            routed.content_security_policy = Arc::new(
                ContentSecurityPolicy::clone(&panel.content_security_policy).add(Directive::ConnectSrc, [origin]),
            );
        }
        routed.middleware = MiddlewareGroup::new()
            .with(SendContentSecurityPolicy(
                Arc::clone(&routed.content_security_policy),
                panel.path.clone(),
            ))
            .with(panel.middleware.clone());
        app.routing()
            .routes(move |route| crate::routes::routes::<U, I>(route, &routed));
    }

    /// Fails with a report of every problem that keeps the panel, with its plugins, from booting
    /// (see [`assert_panel_boots`](crate::testing::assert_panel_boots)), and of its files disks, which
    /// the final configuration names.
    async fn boot(&self, app: &Container) -> laravel::Result<()> {
        let panel = app.resolve::<Self>().await?;
        let mounted = app.resolve::<Panels>().await?.mount::<U>(Arc::clone(&panel.any));
        panel
            .check_with(Some(app.config()))
            .map_err(|error| laravel::Error::msg(error.to_string()))?;
        mounted.map_err(laravel::Error::msg)?;
        for plugin in &panel.registered_plugins {
            plugin.boot(&panel.any, Some(app.config())).await?;
        }
        for boot in &panel.on_boot {
            boot(&panel.any).await?;
        }
        Ok(())
    }
}

/// Registers Halogen's commands, `halogen:install` and the `make:halogen-*` generators, with the
/// renderer `R`, without a panel. Add it to a new application's providers to run `halogen:install`,
/// which scaffolds the panel with `R`, as in `HalogenServiceProvider::<R>::new()`. The panel
/// registers the same commands with its own renderer, so this provider is optional once the panel
/// is registered.
pub struct HalogenServiceProvider<R>(PhantomData<fn() -> R>);

impl<R> std::fmt::Debug for HalogenServiceProvider<R> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("HalogenServiceProvider").finish_non_exhaustive()
    }
}

impl<R: Renderer> HalogenServiceProvider<R> {
    /// The provider of the commands with the renderer `R`.
    pub fn new() -> Self {
        Self(PhantomData)
    }
}

impl<R: Renderer> Default for HalogenServiceProvider<R> {
    fn default() -> Self {
        Self::new()
    }
}

impl<R: Renderer> ServiceProvider for HalogenServiceProvider<R> {
    fn register(&self, app: &mut Registrar) {
        app.discover(env!("CARGO_CRATE_NAME"));
        app.instance(PanelRenderer::of::<R>());
    }
}

/// The renderers whose bundle's route each application has, by the address of its configuration,
/// with a token that its container keeps, so that the entry lives as long as the application: a
/// configuration's address is the application's own only while its token lives.
static BUNDLE_ROUTES: Mutex<Vec<Routed>> = Mutex::new(Vec::new());

/// An application's entry in [`BUNDLE_ROUTES`]: its configuration's address, its token and the IDs
/// of the renderers whose bundle it routes.
type Routed = (usize, Weak<BundleRoutes>, Vec<&'static str>);

/// The token of an application's entry in [`BUNDLE_ROUTES`], which its container keeps.
struct BundleRoutes;

/// Whether the panel that `app` registers adds the route of the bundle of the renderer `id`: the
/// application's first panel with that renderer does, and the others share its route, since the
/// application refuses a route registered twice.
fn routes_bundle(app: &mut Registrar, id: &'static str) -> bool {
    let address = std::ptr::from_ref(app.config()) as usize;
    let mut applications = BUNDLE_ROUTES.lock().unwrap_or_else(PoisonError::into_inner);
    applications.retain(|(_, token, _)| token.strong_count() > 0);
    if let Some((_, _, renderers)) = applications.iter_mut().find(|(other, ..)| *other == address) {
        if renderers.contains(&id) {
            return false;
        }
        renderers.push(id);
        return true;
    }
    let token = Arc::new(BundleRoutes);
    applications.push((address, Arc::downgrade(&token), vec![id]));
    app.instance_as(token);
    true
}
