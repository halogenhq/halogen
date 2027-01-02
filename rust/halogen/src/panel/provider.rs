use std::collections::HashSet;
use std::marker::PhantomData;
use std::sync::Arc;

use laravel::config::{Config, Env};
use laravel::container::{Container, Registrar};
use laravel::foundation::{Providers, ServiceProvider};
use laravel::schedule::Schedule;

use super::Panel;
use super::mounted::Panels;
use crate::PanelUser;
use crate::accounts::current_password::CurrentPasswordCheck;
use crate::api::problem::{self, ApiPaths};
use crate::boot::BootError;
use crate::console::prune;
use crate::csp::{ContentSecurityPolicy, Directive};
use crate::http::routes::{VerifyPages, verify_page_route};
use crate::panel_id::PanelId;
use crate::plugin::{PluginProviders, Source};
use crate::renderer::{PanelRenderer, Renderer};

impl<U: PanelUser, I: PanelId> ServiceProvider for Panel<U, I> {
    /// Adds the provider that the application's panels share, and those of the panel's plugins
    /// ([`Plugin::providers`](crate::Plugin::providers)).
    fn providers(&self, providers: &mut Providers) {
        providers.add(SharedServiceProvider);
        self.plugins_providers(providers);
    }

    /// Registers the panel with its plugins, which the final configuration configures.
    fn register(&self, app: &mut Registrar) {
        app.builder::<PluginProviders>().add(self);
        let mut panel = self.with_plugins(Some(app.config()));
        panel
            .branding
            .name
            .get_or_insert_with(|| app.config().app.name.clone().into());
        if let Some(renderer) = panel.renderer {
            app.instance(renderer);
        }
        app.instance(panel.clone());
        app.instance(CurrentPasswordCheck::<U>::new());
        if let Some(store) = &panel.notifications.database {
            store.register(app);
        }
        if panel.http.broadcasting {
            crate::broadcast::listen(app, &panel);
        }
        if let Some(log) = &panel.features.activity_log {
            let without = panel
                .resources
                .iter()
                .filter(|resource| resource.activity_log().is_none())
                .map(|resource| crate::activity_log::names::name_of(&panel, &**resource))
                .chain(
                    panel
                        .pages
                        .iter()
                        .filter(|page| !page.has_activity_log())
                        .map(|page| page.slug().to_owned()),
                )
                .collect();
            crate::activity_log::listeners::listen(app, &panel, Arc::clone(&log.store), without);
        }

        // A panel that can't boot registers no routes, which could collide, so that its boot reports
        // every problem at once.
        if panel.check().is_err() {
            return;
        }
        // Every error of a request to the API, a middleware's and the router's included, is a problem.
        if panel.ai.api.is_some() {
            let paths = ApiPaths::of(&panel);
            app.errors()
                .respond(move |response, error, request| problem::respond(&paths, response, error, request));
        }
        if let Some(renderer) = panel.renderer {
            // The namespace that `vendor_asset` hashes the bundle's files under, which the renderer's
            // route serves before the framework's asset route.
            app.routing().assets(&renderer.namespace(), renderer.assets());
            if app.builder::<RoutedFiles>().0.insert(renderer.namespace()) {
                app.routing().routes(renderer.routes);
            }
        }
        for file in super::assets::public_files(&panel, &app.config().app) {
            if app.builder::<RoutedFiles>().0.insert(file.url().to_owned()) {
                app.routing()
                    .routes(move |route| crate::http::routes::public_file(route, file));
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
        // The broadcasting connection's origin, which only the final configuration names, joins the policy that
        // the routes send.
        let mut routed = panel.clone();
        if let Some(connection) = panel
            .http
            .broadcasting
            .then(|| crate::broadcast::connection(app.config(), &panel.path))
            .flatten()
        {
            let origin = crate::broadcast::websocket_origin(&connection);
            routed.http.content_security_policy = Arc::new(
                ContentSecurityPolicy::clone(&panel.http.content_security_policy).add(Directive::ConnectSrc, [origin]),
            );
        }
        // A host has one, which the first of its panels with a passkey login answers.
        #[cfg(feature = "passkeys")]
        if panel.auth.passkey_login.is_some() {
            let host = panel.domain.as_deref().unwrap_or_default().to_ascii_lowercase();
            let path = crate::http::routes::PASSKEY_ENDPOINTS_PATH;
            if app.builder::<RoutedFiles>().0.insert(format!("{host}{path}")) {
                let endpoints = routed.clone();
                app.routing()
                    .routes(move |route| crate::http::routes::passkey_endpoints::<U, I>(route, &endpoints));
            }
        }
        if let Some(verify_page) = panel.auth.verify_page {
            app.builder::<VerifyPages>().0.get_or_insert(verify_page);
        }
        app.routing()
            .routes(move |route| crate::http::routes::routes::<U, I>(route, &routed));
    }

    /// Fails with a report of every problem that keeps the panel, with its plugins, from booting
    /// (see [`assert_panel_boots`](crate::testing::assert_panel_boots)), and of its files disks, which
    /// the final configuration names.
    async fn boot(&self, app: &Container) -> laravel::Result<()> {
        let panel = app.resolve::<Self>().await?;
        let mounted = app.resolve::<Panels>().await?.mount::<U>(Arc::clone(&panel.any));
        let providers = app.resolve::<PluginProviders>().await?;
        let guard = match &panel.auth.guard {
            Some(guard) => (guard.problem)(app).await?,
            None => None,
        };
        panel
            .check_with_plugins(app.config(), &providers, guard)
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

impl<U: Send + Sync + 'static, I: PanelId> Panel<U, I> {
    pub(crate) fn plugins_providers(&self, providers: &mut Providers) {
        for plugin in &self.with_plugins(None).registered_plugins {
            plugin.providers(providers);
        }
    }
}

impl<U: PanelUser, I: PanelId> Panel<U, I> {
    // `providers` are those that the application registered for the plugins of its panels, and `guard` is what is wrong
    // with the host's.
    pub(crate) fn check_with_plugins(
        &self,
        config: &Config,
        providers: &PluginProviders,
        guard: Option<String>,
    ) -> Result<(), BootError> {
        let mut panel = self.clone();
        for problem in providers.problems(self).into_iter().chain(guard) {
            panel.checks.problem(problem);
        }
        panel.check_with(Some(config))
    }
}

// What the panels share registers once, whichever of them, or the commands' provider, brings it.
struct SharedServiceProvider;

impl ServiceProvider for SharedServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }

    fn register(&self, app: &mut Registrar) {
        app.discover(env!("CARGO_CRATE_NAME"));
        app.views().namespace("halogen", laravel::embed!("resources/views"));
        app.instance(Panels::default());
        app.instance(crate::assistant::Answering::default());
        // Without a panel that verifies addresses too, since Laravel refuses a marked page that no route uses.
        app.builder::<VerifyPages>();
        app.routing().routes(verify_page_route);
        app.errors()
            .respond(|response, _, _| crate::http::request_id::share_on_failure(response));
        schedule(app.schedule());
    }
}

// What the panels run on the application's schedule.
fn schedule(schedule: &mut Schedule) {
    // At half past, so that one which the application schedules on the hour comes first and stands for it.
    schedule
        .command("halogen:prune")
        .hourly_at(30)
        .skip(prune::ran_recently)
        .on_one_runner();
}

// The application refuses a route registered twice, and its panels may share a bundle, a theme, a module and a host's
// passkey endpoints.
#[derive(Default)]
struct RoutedFiles(HashSet<String>);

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
    fn providers(&self, providers: &mut Providers) {
        providers.add(SharedServiceProvider);
    }

    fn register(&self, app: &mut Registrar) {
        app.instance(PanelRenderer::of::<R>());
    }
}
