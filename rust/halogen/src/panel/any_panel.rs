//! [`AnyPanel`]: what the handlers, middleware and jobs read of a booted panel, its ID type erased.

use std::any::TypeId;
use std::fmt::Display;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::Arc;

use laravel::auth::Authenticatable;
use laravel::http::Request;
use serde::Serialize;

use super::mounted::current_name;
use super::{AnyPanel, HomeUrl};
use crate::action::PageActions;
use crate::form::item_form_fields;
use crate::http::middleware::request_user;
use crate::page::{AnyPage, Page, PanelPage, Registered};
use crate::plugin::{AssetModule, Stylesheet};
use crate::resource::Resource;
use crate::theme::Preset;
use crate::{i18n, schema, tenancy};

impl<U> AnyPanel<U> {
    /// The panel's name in the context: its ID type's and its user type's paths, as
    /// `halogen::Admin@app::models::User`, since panels of two user types may share an ID, and two
    /// panels on two hosts a path.
    pub(crate) fn name(&self) -> String {
        format!("{}@{}", self.id.name, std::any::type_name::<U>())
    }

    /// The panel's path after its domain when it has one, as `write.example.com/admin`, which its
    /// channels' names hold, so that two panels on two hosts that share a path broadcast apart.
    pub(crate) fn channel_path(&self) -> String {
        match &self.domain {
            Some(domain) => format!("{}{}", domain.to_ascii_lowercase(), self.path),
            None => self.path.to_string(),
        }
    }

    /// The asset modules that the page loads: those of the panel's renderer, and the custom-element
    /// modules, but a plugin's when the plugin has a module of the renderer, whose components it
    /// stands in for. A plugin's module for another renderer is left out, and so is a host's, which
    /// fails the boot.
    pub(crate) fn loaded_modules(&self) -> impl Iterator<Item = &AssetModule> {
        let renderer = self.renderer.map(|renderer| renderer.id());
        self.assets.modules.iter().filter(move |module| {
            renderer.is_some_and(|renderer| {
                let has_renderer_module = module.plugin.is_some_and(|plugin| {
                    self.assets
                        .modules
                        .iter()
                        .any(|other| other.plugin == Some(plugin) && other.target.is_of(renderer))
                });
                module.target.is_loaded_by(renderer, has_renderer_module)
            })
        })
    }

    /// The message of `key` in the request's locale, with its `:name` placeholders replaced.
    pub(crate) fn trans(&self, key: &str, replacements: &[(&str, &dyn Display)]) -> String {
        i18n::replace(self.localization.translator.message(&i18n::locale(), key), replacements)
    }

    /// The form of the plural message `key` for `count` in the request's locale, with `count` for its
    /// `:count`.
    pub(crate) fn trans_choice(&self, key: &str, count: usize) -> String {
        let message = self.localization.translator.plural_message(&i18n::locale(), key, count);
        i18n::replace(message, &[("count", &count)])
    }

    /// The path that the request's pages and resources answer under: `{panel}/{tenant}` under a
    /// tenant, or else the panel's own path.
    pub(crate) fn base_path(&self) -> String {
        format!("{}{}", self.path, self.tenant_path().unwrap_or_default())
    }

    /// The request's tenant's path under the panel's, `/{tenant}` or `/{prefix}/{tenant}`, or none
    /// past the panel's with a [tenant domain](Panel::tenant_domain), when the request is this
    /// panel's and [`IdentifyTenant`](crate::http::middleware::IdentifyTenant) found its tenant.
    fn tenant_path(&self) -> Option<String> {
        if !self.tenancy.is_enabled() || !self.is_current() {
            return None;
        }
        let current = tenancy::current()?;
        Some(match self.tenancy.domain {
            Some(_) => String::new(),
            None => tenancy::tenant_path(self.tenancy.route_prefix.as_deref(), &current.segment),
        })
    }

    /// Whether the panel serves the current request, or served the request that dispatched the job.
    pub(crate) fn is_current(&self) -> bool {
        current_name().is_some_and(|current| current == self.name())
    }
}

/// What a plugin's [`boot`](crate::Plugin::boot) and the panel's [`on_boot`](crate::Panel::on_boot)
/// read of the panel, as its builder and its plugins made it, as Filament's `Panel::getPath` and
/// `Panel::hasPlugin`.
impl<U> AnyPanel<U> {
    /// The panel's ID, its ID type's [`PanelId::ID`](crate::PanelId::ID), such as `admin`.
    pub fn id(&self) -> &'static str {
        self.id.id
    }

    /// The panel's path, such as `/admin`.
    pub fn path(&self) -> &str {
        &self.path
    }

    /// The host that the panel answers on alone, if it has one.
    pub fn domain(&self) -> Option<&str> {
        self.domain.as_deref()
    }

    /// The ID of the renderer that draws the panel's pages, as its [`Renderer::ID`](crate::Renderer::ID),
    /// if the panel has one.
    pub fn renderer(&self) -> Option<&'static str> {
        self.renderer.map(|renderer| renderer.id())
    }

    /// The locale that the panel speaks unless a request's resolver picks another, such as `en`.
    pub fn locale(&self) -> &str {
        &self.localization.locale
    }

    /// The tags of the locales that the panel has messages for, `en` among them.
    pub fn locales(&self) -> Vec<&str> {
        self.localization.translator.locales()
    }

    /// Whether the panel's users work inside tenants ([`tenant`](crate::Panel::tenant)).
    pub fn has_tenancy(&self) -> bool {
        self.tenancy.is_enabled()
    }

    /// The type of the panel's tenants' model, when it has tenants: compare it with
    /// `TypeId::of::<Team>()`.
    pub fn tenant_model(&self) -> Option<TypeId> {
        self.tenancy.model().map(|(model, _)| model)
    }

    /// The panel's resources, its plugins' among them, in the order they registered.
    pub fn resources(&self) -> impl Iterator<Item = &dyn Resource<U>> {
        self.resources.iter().map(|resource| &**resource)
    }

    /// Whether the panel registered the resource `R`.
    pub fn has_resource<R: 'static>(&self) -> bool {
        self.resource_slugs.contains_key(&TypeId::of::<R>())
    }

    /// The IDs of the panel's plugins, in the order they registered.
    pub fn plugin_ids(&self) -> impl Iterator<Item = &'static str> {
        self.installed_plugins.iter().map(|plugin| plugin.id)
    }

    /// Whether the panel added the plugin `P`, as a plugin that builds on another checks for it.
    pub fn has_plugin<P: 'static>(&self) -> bool {
        self.installed_plugins
            .iter()
            .any(|plugin| plugin.type_id == TypeId::of::<P>())
    }
}

impl<U: Authenticatable + Serialize> AnyPanel<U> {
    /// The locale of `request`: the one that [`locale_with`](Self::locale_with) picks, or without it
    /// the one that the user chose in the user menu, when it has messages, or else the panel's. While
    /// maintenance holds the request, the resolvers here see no user.
    pub(crate) async fn resolve_locale(&self, request: &Request) -> laravel::Result<&str> {
        let user = match self.localization.locale_resolver {
            Some(_) => request_user::<U>(request).await?,
            None => None,
        };
        Ok(self.locale_of(request, user.as_ref()))
    }

    /// The locale of `request` by `user`, as [`resolve_locale`](Self::resolve_locale) picks it.
    fn locale_of(&self, request: &Request, user: Option<&U>) -> &str {
        let chosen = match &self.localization.locale_resolver {
            Some(resolve) => resolve(request, user),
            None => i18n::chosen_locale(request)
                .filter(|locale| self.localization.translator.offered_locale(locale).is_some()),
        };
        if let Some(locale) = chosen.and_then(|locale| self.localization.translator.negotiate(&locale)) {
            return locale;
        }
        self.localization
            .translator
            .negotiate(&self.localization.locale)
            .unwrap_or(i18n::FALLBACK)
    }

    /// The time zone of `request`: the one that [`timezone_with`](Self::timezone_with) picks for
    /// its user, when it is a zone, or else the panel's.
    pub(crate) async fn resolve_timezone(&self, request: &Request) -> laravel::Result<String> {
        let user = match self.localization.timezone_resolver {
            Some(_) => request_user::<U>(request).await?,
            None => None,
        };
        Ok(self.timezone_of(user.as_ref()))
    }

    /// The time zone of `user`'s requests, as [`resolve_timezone`](Self::resolve_timezone) picks it.
    fn timezone_of(&self, user: Option<&U>) -> String {
        if let Some(resolve) = &self.localization.timezone_resolver
            && let Some(user) = user
            && let Some(zone) = resolve(user).filter(|zone| i18n::zone_problem(zone).is_none())
        {
            return zone;
        }
        self.localization.timezone.to_string()
    }

    /// The formatting locale of `request`, whose catalog's locale is `locale`: the one that
    /// [`formatting_locale_with`](Self::formatting_locale_with) picks, when it is a language tag,
    /// or else the panel's, or else `locale`.
    pub(crate) async fn resolve_formatting_locale(&self, request: &Request, locale: &str) -> laravel::Result<String> {
        let user = match self.localization.formatting_locale_resolver {
            Some(_) => request_user::<U>(request).await?,
            None => None,
        };
        Ok(self.formatting_locale_of(request, user.as_ref(), locale))
    }

    /// The formatting locale of `request` by `user`, as
    /// [`resolve_formatting_locale`](Self::resolve_formatting_locale) picks it.
    fn formatting_locale_of(&self, request: &Request, user: Option<&U>, locale: &str) -> String {
        if let Some(resolve) = &self.localization.formatting_locale_resolver
            && let Some(tag) = resolve(request, user).filter(|tag| i18n::tag_problem(tag).is_none())
        {
            return tag;
        }
        self.localization
            .formatting_locale
            .as_deref()
            .unwrap_or(locale)
            .to_owned()
    }

    /// Keeps the panel's name and URL in the context of a request that a credential authenticated as
    /// `user`, with the locale, the formatting locale and the time zone that the panel picks for
    /// them, as [`SetLocale`](crate::http::middleware::SetLocale) keeps them for a page's request.
    pub(crate) fn enter_as(&self, request: &Request, user: &U) {
        laravel::context::add_hidden(super::CURRENT, self.name());
        if let Ok(url) = (self.root)() {
            laravel::context::add_hidden(super::CURRENT_URL, url);
        }
        let locale = self.locale_of(request, Some(user));
        i18n::set_locale(locale);
        i18n::set_formatting_locale(&self.formatting_locale_of(request, Some(user), locale));
        i18n::set_timezone(&self.timezone_of(Some(user)));
    }

    /// The stylesheets that the page links after Halogen's own: the loaded asset modules', and then
    /// the panel's, so that the host's rules win over its plugins'.
    pub(crate) fn stylesheets(&self) -> Vec<Stylesheet> {
        self.loaded_modules()
            .flat_map(AssetModule::stylesheet_files)
            .chain(self.assets.stylesheets.iter().cloned())
            .collect()
    }

    /// The panel's Inertia asset version: the content hashes of the renderer's script and fonts, of
    /// the page's stylesheet, the renderer's or the host's theme that replaces it, of the asset
    /// modules, of the theme presets' stylesheets and of the stylesheets that the host and the plugins
    /// add, folded into one, so that a deploy that changes any of them reloads the pages that browsers
    /// have open. It holds no origin, so that every host name of the application agrees on it. None
    /// for a panel without a renderer.
    pub(crate) fn asset_version(&self) -> Option<String> {
        let renderer = self.renderer?;
        let stylesheet = match &self.branding.host_theme {
            Some(theme) => theme.version(),
            None => renderer.hash("app.css"),
        };
        let bundle = [renderer.hash("app.js"), renderer.hash("fonts.css"), stylesheet];
        let modules = self.loaded_modules().map(|module| module.versioned().version);
        let presets = self.branding.presets.iter().map(Preset::version);
        let stylesheets = self.stylesheets().into_iter().map(|stylesheet| stylesheet.version());
        Some(fold_hashes(
            bundle.into_iter().chain(modules).chain(presets).chain(stylesheets),
        ))
    }

    /// The palette's search as the pages share it: none when the panel turned it off, or none of its
    /// resources is searchable and it has no global search provider, so that the endpoint has no route
    /// and the palette searches no records.
    pub(crate) fn global_search_schema(&self) -> Option<schema::GlobalSearch> {
        let search = self.features.global_search.as_ref()?;
        (!search.providers.is_empty() || self.resources.iter().any(|resource| resource.global_search().is_some())).then(
            || schema::GlobalSearch {
                debounce: u64::try_from(search.debounce.as_millis()).unwrap_or(u64::MAX),
                key_bindings: search.key_bindings.clone(),
            },
        )
    }

    pub(crate) fn brand(&self) -> &str {
        self.branding.name.as_deref().unwrap_or_default()
    }

    /// The absolute URL of `path` under the request's tenant in a panel with
    /// [`tenant`](Panel::tenant)s, `{panel}/{tenant}{path}` or on the tenant's host, or else under
    /// the panel's own path, on its [`domain`](Panel::domain) when it has one: the URL of a page, a
    /// resource or a write.
    pub(crate) fn url(&self, path: &str) -> String {
        let tenant = self
            .tenant_path()
            .and_then(|_| tenancy::current())
            .and_then(|current| self.tenant_url(&current.segment, path));
        tenant.unwrap_or_else(|| self.root_url(path))
    }

    /// The absolute URL of `path` under the tenant whose segment is `segment`, or none for a segment
    /// that can't be a label of the panel's tenant domain.
    pub(crate) fn tenant_url(&self, segment: &str, path: &str) -> Option<String> {
        tenancy::tenant_url(
            &self.root_url(""),
            &self.path,
            self.tenancy.route_prefix.as_deref(),
            self.tenancy.domain.as_deref(),
            segment,
            path,
        )
    }

    /// The absolute URL of `path` under the panel's own path, whatever the request's tenant: the URL
    /// of a login page, or of the user's account. It is on the panel's [`domain`](Panel::domain) when
    /// it has one, and with a [tenant domain](Panel::tenant_domain) on `APP_URL`'s host, since a
    /// tenant's host answers the tenant's pages alone.
    pub(crate) fn root_url(&self, path: &str) -> String {
        match (&self.domain, &self.tenancy.domain) {
            (Some(_), _) => match (self.root)() {
                Ok(root) => format!("{}{path}", root.trim_end_matches('/')),
                Err(_) => laravel::url::to(&format!("{}{path}", self.path)),
            },
            (None, Some(_)) => format!("{}{}{path}", laravel::config().app.url.trim_end_matches('/'), self.path),
            (None, None) => laravel::url::to(&format!("{}{path}", self.path)),
        }
    }

    /// Whether the panel has tenants and the request identified none, as on the page that registers a
    /// tenant: its navigation, which leads into a tenant, is then empty.
    pub(crate) fn is_outside_tenant(&self) -> bool {
        self.tenancy.is_enabled() && self.tenant_path().is_none()
    }

    /// Where the panel's own path and its logo lead `user` in place of a home dashboard: none without a
    /// [`home_url`](Panel::home_url), for a guest when the URL is the user's, and outside a tenant in a
    /// panel with tenants, whose home is a tenant's.
    pub(crate) fn home_url_for(&self, user: Option<&U>) -> laravel::Result<Option<String>> {
        match (&self.home_url, user) {
            (None, _) | (Some(HomeUrl::Callback(_)), None) => Ok(None),
            (Some(_), _) if self.is_outside_tenant() => Ok(None),
            (Some(HomeUrl::Url(url)), _) => Ok(Some(url.to_string())),
            (Some(HomeUrl::Callback(url)), Some(user)) => url(user).map(Some),
        }
    }

    /// The page where users log in: the panel's, or else the panel's own path, where the application's
    /// login page, marked `#[laravel::auth::page(login)]`, takes a guest and returns them once they log
    /// in.
    pub(crate) fn login_url(&self) -> String {
        match self.auth.login {
            Some(_) => self.root_url(&format!("/{}", self.auth.slugs.login)),
            None => self.root_url(""),
        }
    }

    /// A redirect with `status` to `url`, one of the panel's own pages, which stay on the panel's host.
    /// With a [tenant domain](Self::tenant_domain), the request may come from a tenant's host, from
    /// which an Inertia visit can't follow a redirect to another origin, so the panel sends any
    /// request there through a full page load (`inertia::location`).
    ///
    /// # Errors
    ///
    /// Fails on a route without Inertia's middleware.
    pub(crate) fn redirect_to_own_page(
        &self,
        url: String,
        status: laravel::http::StatusCode,
    ) -> laravel::Result<laravel::http::Response> {
        use laravel::http::IntoResponse;
        match self.tenancy.domain {
            Some(_) => Ok(laravel::inertia::location(url)?.into_response()),
            None => Ok(laravel::http::Redirect::to(url).status(status).into_response()),
        }
    }

    /// Whether `page` is the user's [`profile`](Self::profile).
    pub(crate) fn is_profile(&self, page: TypeId) -> bool {
        self.auth.profile.is_some_and(|profile| profile.page == page)
    }

    /// The registered page `P`, which only its own routes reach.
    pub(crate) fn find_page<P: Page<User = U>>(&self) -> laravel::Result<&Registered<P>> {
        self.pages
            .iter()
            .find(|page| page.page_type() == TypeId::of::<P>())
            .and_then(|page| page.as_any().downcast_ref())
            .ok_or_else(|| laravel::abort(404))
    }

    /// The registered page `P`, schema or custom, with the actions in its header.
    pub(crate) fn find_page_actions<P: PanelPage<User = U>>(
        &self,
    ) -> laravel::Result<(&dyn AnyPage<U>, &PageActions<P>)> {
        self.pages
            .iter()
            .find(|page| page.page_type() == TypeId::of::<P>())
            .and_then(|page| Some((&**page, page.header_actions().downcast_ref()?)))
            .ok_or_else(|| laravel::abort(404))
    }

    /// The resource at `slug`, other than a nested resource, whose pages live under a parent record
    /// alone. Under a cluster's prefix, `slug` is the resource's own under the cluster's: a resource of
    /// a cluster is found under the cluster's prefix alone, and any other outside every prefix. The
    /// request keeps the registration of a configurable resource that it finds, whose type's built-in
    /// actions link to it.
    pub(crate) fn find(&self, slug: &str) -> laravel::Result<&Arc<dyn Resource<U>>> {
        let path = match crate::cluster::current() {
            Some(cluster) => format!("{cluster}/{slug}"),
            None => slug.to_owned(),
        };
        let resource = self
            .resources
            .iter()
            .find(|r| r.identity().slug() == path && r.identity().parent_model().is_none())
            .ok_or_else(|| laravel::abort(404))?;
        crate::resource::bind_registration(&**resource);
        Ok(resource)
    }

    /// The resource at `slug` nested under `parent`'s records.
    pub(crate) fn find_nested(&self, parent: &dyn Resource<U>, slug: &str) -> Option<&Arc<dyn Resource<U>>> {
        self.resources
            .iter()
            .find(|r| r.identity().slug() == slug && r.identity().parent_model() == Some(parent.identity().model()))
    }

    /// The resource at `path`, its whole slug as [`ResourceIdentity::slug`](crate::ResourceIdentity::slug)
    /// gives it, as the panel registered it: for a nested resource, `meetups/12/agenda-items`, the
    /// resource that no parent record binds, whose relation managers and widgets the bound one shares.
    /// It reaches no record: [`resource_at`](Self::resource_at) binds it.
    pub(crate) fn registered(&self, path: &str) -> laravel::Result<&Arc<dyn Resource<U>>> {
        if let Ok(resource) = self.find(path) {
            return Ok(resource);
        }
        let (parent, _, slug) = crate::page::parse_record_page_path(path).ok_or_else(|| laravel::abort(404))?;
        self.find_nested(&**self.find(parent)?, slug)
            .ok_or_else(|| laravel::abort(404))
    }

    /// The resource at `path`, its whole slug as [`ResourceIdentity::slug`](crate::ResourceIdentity::slug)
    /// gives it, for `user`: a resource at its slug, or a nested resource under a parent record, as
    /// `meetups/12/agenda-items`, bound to that record, which the parent's resource finds in `user`'s
    /// query scope and under its policy's `view`. A record outside the scope is a `404` and a denial a
    /// `403`, and a nested resource's slug without a parent record is a `404`, so that leaving the
    /// parent out never reaches more records.
    pub(crate) async fn resource_at(&self, user: &U, path: &str) -> laravel::Result<Arc<dyn Resource<U>>> {
        if let Ok(resource) = self.find(path) {
            return Ok(Arc::clone(resource));
        }
        let (parent, key, slug) = crate::page::parse_record_page_path(path).ok_or_else(|| laravel::abort(404))?;
        let parent = self.find(parent)?;
        let nested = self.find_nested(&**parent, slug).ok_or_else(|| laravel::abort(404))?;
        let owner = parent
            .authorization()
            .owner(user, crate::ResourcePage::View(&key))
            .await?;
        self.nest(&**parent, &key, nested, owner)
    }

    /// The nested resource `nested` bound to `owner`, the record of `parent` whose route key is `key`,
    /// which `parent` found and authorized, with the breadcrumbs above its pages.
    pub(crate) fn nest(
        &self,
        parent: &dyn Resource<U>,
        key: &str,
        nested: &Arc<dyn Resource<U>>,
        owner: crate::ErasedRecord<'static>,
    ) -> laravel::Result<Arc<dyn Resource<U>>> {
        let path = format!("{}/{}", parent.identity().slug(), crate::resource::key_segment(key));
        crate::resource::bind_parent(
            nested.identity().slug(),
            key,
            &format!("{path}/{}", nested.identity().slug()),
        );
        let cluster = parent.identity().cluster().map(|cluster| cluster.breadcrumb(self));
        let breadcrumbs = cluster.into_iter().chain([
            schema::Breadcrumb {
                title: parent.navigation().navigation_label(),
                url: Some(self.url(&format!("/{}", parent.identity().slug()))),
            },
            schema::Breadcrumb {
                title: parent.identity().record_title(&owner)?,
                url: Some(self.url(&format!("/{path}"))),
            },
        ]);
        Arc::clone(nested).nest(crate::resource::ParentRecord {
            record: owner,
            path,
            breadcrumbs: breadcrumbs.collect(),
        })
    }

    /// The resource of `nested`'s parent records: the panel's resource of its parent model that isn't
    /// nested, under whose records its pages live.
    pub(crate) fn parent_of(&self, nested: &dyn Resource<U>) -> Option<&Arc<dyn Resource<U>>> {
        let model = nested.identity().parent_model()?;
        self.resources
            .iter()
            .find(|r| r.identity().model() == model && r.identity().parent_model().is_none())
    }

    /// The resource of the model whose `TypeId` is `model` nested under `parent`'s records.
    pub(crate) fn nested_resource_of(&self, parent: &dyn Resource<U>, model: TypeId) -> Option<&Arc<dyn Resource<U>>> {
        self.resources
            .iter()
            .find(|r| r.identity().model() == model && r.identity().parent_model() == Some(parent.identity().model()))
    }

    /// The panel's resource of the model whose `TypeId` is `model`.
    pub(crate) fn resource_of(&self, model: TypeId) -> Option<&Arc<dyn Resource<U>>> {
        self.resources
            .iter()
            .find(|resource| resource.identity().model() == model)
    }

    /// The resources of the related models of `resource`'s relationships that the panel has, by
    /// foreign key column, whatever the user may see of them: their query scopes bound the records
    /// a write may choose. Those of the relationship selects in its lists' items follow, by the
    /// select's name in its item.
    pub(crate) fn related_resources(&self, resource: &dyn Resource<U>) -> Vec<(&'static str, &dyn Resource<U>)> {
        let items: Vec<(&'static str, TypeId)> = item_form_fields(resource.schema().form_fields())
            .into_iter()
            .filter_map(|(_, field)| Some((field.name(), field.relationship()?.model()?)))
            .collect();
        resource
            .identity()
            .relationships()
            .into_iter()
            .chain(items)
            .filter_map(|(field, model)| {
                let related = self.resources.iter().find(|r| r.identity().model() == model)?;
                Some((field, &**related))
            })
            .collect()
    }

    /// The resources of the related models of `resource`'s entry relations that the panel has, by
    /// relation, whose query scopes and policies bound the related records that the View page shows.
    pub(crate) fn entry_resources(&self, resource: &dyn Resource<U>) -> Vec<(&'static str, &dyn Resource<U>)> {
        resource
            .identity()
            .entry_relations()
            .into_iter()
            .filter_map(|(relation, model)| {
                let related = self.resources.iter().find(|r| r.identity().model() == model)?;
                Some((relation, &**related))
            })
            .collect()
    }

    /// The resource of the related model of `resource`'s relationship on `field`, when the panel
    /// has one whose policy allows `user` to `view_any`. None otherwise, and when `field` isn't a
    /// relationship of `resource`.
    pub(crate) async fn related(
        &self,
        user: &U,
        resource: &dyn Resource<U>,
        field: &str,
    ) -> laravel::Result<Option<&dyn Resource<U>>> {
        let related = self
            .related_resources(resource)
            .into_iter()
            .find(|(name, _)| *name == field);
        match related {
            Some((_, related)) if related.authorization().can_view_any(Some(user)).await? => Ok(Some(related)),
            _ => Ok(None),
        }
    }
}

impl<U> Clone for AnyPanel<U> {
    fn clone(&self) -> Self {
        Self {
            id: self.id,
            root: self.root,
            bound: self.bound.clone(),
            domain: self.domain.clone(),
            path: self.path.clone(),
            renderer: self.renderer,
            has_ui: self.has_ui,
            resources: self.resources.clone(),
            resources_with: self.resources_with.clone(),
            resource_slugs: self.resource_slugs.clone(),
            pages: self.pages.clone(),
            page_actions: self.page_actions.clone(),
            dashboard: self.dashboard.clone(),
            widgets: self.widgets.clone(),
            home_url: self.home_url.clone(),
            installed_plugins: self.installed_plugins.clone(),
            checks: self.checks.clone(),
            access: self.access.clone(),
            auth: self.auth.clone(),
            branding: self.branding.clone(),
            layout: self.layout,
            navigation: self.navigation.clone(),
            localization: self.localization.clone(),
            notifications: self.notifications.clone(),
            features: self.features.clone(),
            ai: self.ai.clone(),
            assets: self.assets.clone(),
            http: self.http.clone(),
            files: self.files.clone(),
            writes: self.writes,
            tenancy: self.tenancy.clone(),
        }
    }
}

/// The asset version of the content `hashes`, in order: a hash of them all, in hex. An asset whose
/// hash is unknown counts as such.
fn fold_hashes(hashes: impl IntoIterator<Item = Option<String>>) -> String {
    let mut hasher = DefaultHasher::new();
    for hash in hashes {
        hash.hash(&mut hasher);
    }
    format!("{:016x}", hasher.finish())
}

#[cfg(test)]
mod asset_version_tests {
    use super::fold_hashes;

    #[test]
    fn a_changed_module_hash_changes_the_version() {
        let hashes = |module: &str| [Some("app".into()), Some("css".into()), Some(module.into())];
        let current = fold_hashes(hashes("3f9a"));
        assert_eq!(current, fold_hashes(hashes("3f9a")));
        assert_ne!(current, fold_hashes(hashes("b71c")));
        assert_ne!(
            current,
            fold_hashes([Some("app".into()), Some("css".into())]),
            "a new module changes it"
        );
        assert!(
            current.len() == 16 && current.bytes().all(|byte| byte.is_ascii_hexdigit()),
            "{current}"
        );
    }
}
