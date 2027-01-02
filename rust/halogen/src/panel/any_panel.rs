use std::any::TypeId;
use std::fmt::Display;
use std::sync::Arc;

use laravel::db::Builder;
use laravel::http::Request;
use laravel::model::Model;
use serde_json::Value;

use super::mounted::current_name;
use super::{AnyPanel, HomeUrl, RowsPlace};
use crate::accounts::LOGIN_PATH;
use crate::action::PageActions;
use crate::boot::short_name;
use crate::console::PanelSsr;
use crate::form::{Field, item_form_fields};
use crate::global_search::SearchText;
use crate::hash::content_hash;
use crate::http::middleware::request_user;
use crate::model_type::ModelType;
use crate::page::{AnyPage, Page, PanelPage, Registered};
use crate::plugin::{AssetModule, Stylesheet};
use crate::records::{ResourceError, UserRecords};
use crate::resource::engine::managers::RelatedResource;
use crate::resource::engine::writes::EditForm;
use crate::resource::{ModelQuery, Resource, ResourceIdentity};
use crate::theme::Preset;
use crate::workplace::Workplace;
use crate::{PanelUser, i18n, schema, tenancy};

impl<U> AnyPanel<U> {
    // Panels of two user types may share an ID, and two panels on two hosts a path, so the name holds both types.
    pub(crate) fn name(&self) -> String {
        format!("{}@{}", self.id.name, std::any::type_name::<U>())
    }

    // With the domain, so that two panels on two hosts that share a path broadcast apart.
    pub(crate) fn channel_path(&self) -> String {
        match &self.domain {
            Some(domain) => format!("{}{}", domain.to_ascii_lowercase(), self.path),
            None => self.path.to_string(),
        }
    }

    pub(crate) fn rows_place(&self) -> RowsPlace {
        RowsPlace {
            path: self.path.to_string(),
            shared_key: match &self.domain {
                Some(_) => self.channel_path(),
                None => format!("*{}", self.path),
            },
            shares_path: Arc::clone(&self.shares_path),
        }
    }

    // Where the rows of one user's saved views and dashboard layouts are, which each tenant keeps apart.
    pub(crate) fn user_rows_scope(&self) -> String {
        let place = self.rows_place();
        match tenancy::current_key().filter(|_| self.tenancy.is_enabled()) {
            Some(key) => format!("{}/{key}", place.key()),
            None => place.key().to_owned(),
        }
    }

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

    pub(crate) fn trans(&self, key: &str, replacements: &[(&str, &dyn Display)]) -> String {
        i18n::replace(
            &self.localization.translator.message(&i18n::locale(), key),
            replacements,
        )
    }

    pub(crate) fn trans_in_each_locale(&self, key: &str) -> Vec<String> {
        let translator = &self.localization.translator;
        let locales = translator.locales().into_iter();
        locales.map(|locale| translator.message(locale, key)).collect()
    }

    pub(crate) fn trans_choice(&self, key: &str, count: usize) -> String {
        let counted = u64::try_from(count).unwrap_or(u64::MAX);
        let message = self
            .localization
            .translator
            .plural_message(&i18n::locale(), key, counted);
        i18n::replace(&message, &[("count", &count)])
    }

    // Where the browser loads the messages of the request's locale, at their hash. The panel's path holds no tenant, so
    // every tenant's pages, and those on a tenant's own domain, load the same module.
    pub(crate) fn catalog_url(&self) -> String {
        self.catalog_url_of(&i18n::locale())
    }

    fn catalog_url_of(&self, locale: &str) -> String {
        let module = self.localization.translator.module(locale);
        let hash = module.map_or("", |module| &module.hash);
        format!("{}/lang/{locale}.js?id={hash}", self.url_prefix())
    }

    // What a page's path follows. A panel at a host's root has nothing there, since a browser reads `//posts` as the
    // host `posts`.
    pub(crate) fn url_prefix(&self) -> &str {
        self.path.trim_end_matches('/')
    }

    pub(crate) fn base_path(&self) -> String {
        format!("{}{}", self.url_prefix(), self.tenant_path().unwrap_or_default())
    }

    /// The path of one of the panel's pages under the request's tenant, which the sidebar, the breadcrumbs and a
    /// sub-navigation link to.
    pub(crate) fn link(&self, path: &str) -> String {
        format!("{}{path}", self.base_path())
    }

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

    /// Whether the application's own [`guard`](crate::Panel::guard) logs the panel's users in, and not
    /// Laravel's session guard.
    pub fn has_guard(&self) -> bool {
        self.auth.guard.is_some()
    }

    /// The locale that the panel speaks unless a request's resolver picks another, such as `en`.
    pub fn locale(&self) -> &str {
        &self.localization.locale
    }

    /// The tags of the locales that the panel has messages for, including `en` and `vi`.
    pub fn locales(&self) -> Vec<&str> {
        self.localization.translator.locales()
    }

    /// The languages that the panel's records are written in, each [`content_locale`](crate::Panel::content_locale)
    /// with its label, the main one first. None in a panel that names none.
    pub fn content_locales(&self) -> Vec<(&str, &i18n::Label)> {
        let locales = self.localization.content_locales.iter();
        locales.map(|locale| (locale.code.as_str(), &locale.label)).collect()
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

    /// Runs `work` in the panel under `tenant`, for code that no request of the panel runs, such as a
    /// command or a scheduled task: a resource's `scoped_query` and [`tenancy::key`] reach the tenant as a
    /// request's do, and the jobs that `work` dispatches carry it. Nobody's access is checked.
    ///
    /// ```ignore
    /// let panel = halogen::panel::<User>().await?;
    /// for store in Store::query().get().await? {
    ///     panel.in_tenant(&store, async || remind(&store).await).await?;
    /// }
    /// ```
    ///
    /// [`panel`](crate::panel) gives the first panel of the users `U` outside a request. For another,
    /// resolve it by its ID, as `laravel::resolve::<Panel<User, Write>>().await?`.
    ///
    /// # Errors
    ///
    /// Fails in a panel without tenants or with those of another model, as `work` fails, and before it runs
    /// `work` where the context is under a tenant already: in a request or a job of one, inside another
    /// `in_tenant`, or beside one that runs at the same time. Everything that shares the context shares the
    /// tenant, so run one after the other, and wait for each task that `work` spawns.
    pub async fn in_tenant<T: tenancy::Tenant, R>(
        &self,
        tenant: &T,
        work: impl AsyncFnOnce() -> laravel::Result<R>,
    ) -> laravel::Result<R>
    where
        U: PanelUser,
    {
        let Some((model, name)) = self.tenancy.model() else {
            return Err(laravel::Error::msg(format!(
                "the panel `{}` has no tenants: name them with `.tenant::<{}>()`",
                self.id(),
                short_name::<T>()
            )));
        };
        if model != TypeId::of::<T>() {
            return Err(laravel::Error::msg(format!(
                "the panel `{}` has `{name}` tenants, not `{}`",
                self.id(),
                short_name::<T>()
            )));
        }
        let tenant = tenancy::Identified::of(tenant, self.tenancy.attribute())?;
        Workplace::of(self, Some(tenant.clone()))
            .scope_alone(work())
            .await
            .unwrap_or_else(|current| {
                Err(laravel::Error::msg(format!(
                    "the context is under the tenant `{}` already, so `in_tenant` can't enter `{}`: run one tenant \
                     after the other",
                    current.id(),
                    tenant.id()
                )))
            })
    }

    /// Who each of the panel's resources is, its plugins' among them, in the order they registered.
    pub fn resources(&self) -> impl Iterator<Item = &dyn ResourceIdentity<U>> {
        self.resources.iter().map(|resource| resource.identity())
    }

    /// The records of the resource at `path` as `user` reaches them: its slug, such as `orders`, or
    /// `orders/12/items` for a nested resource's, those of one order. A resource that tenants own has
    /// the records of the request's tenant, and none outside one.
    ///
    /// # Errors
    ///
    /// [`NotFound`](ResourceError::NotFound) when the panel has no resource there or the user doesn't
    /// reach its parent record.
    pub async fn records<'a>(&'a self, user: &'a U, path: &str) -> Result<UserRecords<'a, U>, ResourceError>
    where
        U: PanelUser,
    {
        Ok(UserRecords::open(self, user, self.reached(user, path).await?))
    }

    // The resource at `path`, as a program reaches it: a resource without pages too, and a nested one under its parent
    // record alone.
    pub(crate) async fn reached(&self, user: &U, path: &str) -> Result<Arc<dyn Resource<U>>, ResourceError>
    where
        U: PanelUser,
    {
        if let Ok(resource) = self.find_at(path) {
            return Ok(Arc::clone(resource));
        }
        let (parent, key, slug) = crate::page::parse_record_page_path(path).ok_or(ResourceError::NotFound)?;
        Ok(self.nested_at(user, self.find_at(parent)?, &key, slug).await?)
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

    // The forms that the resources save their records with.
    pub(crate) fn edit_forms(&self) -> impl Iterator<Item = EditForm<'_>> {
        self.resources
            .iter()
            .filter_map(|resource| resource.writes()?.edit_form())
    }

    pub(crate) fn resource_of(&self, model: impl Into<TypeId>) -> Option<&Arc<dyn Resource<U>>> {
        let model = model.into();
        self.resources
            .iter()
            .find(|resource| resource.identity().model() == model)
    }

    // Its URLs name no parent record.
    pub(crate) fn unnested_resource_of(&self, model: impl Into<TypeId>) -> Option<&Arc<dyn Resource<U>>> {
        let model = model.into();
        self.resources
            .iter()
            .find(|r| r.identity().model() == model && r.identity().parent_model().is_none())
    }

    pub(crate) fn parent_of(&self, nested: &dyn Resource<U>) -> Option<&Arc<dyn Resource<U>>> {
        self.unnested_resource_of(nested.identity().parent_model()?)
    }
}

impl<U: PanelUser> AnyPanel<U> {
    /// A query of the records that `user` reaches through the resource of the model `M`, for code that knows the model
    /// alone, as a resource's own `scoped_query` is: those that its `query` hook keeps, in the request's tenant. The
    /// policy's `view` still says which of them the user may see, as [`record_links`](crate::record_links) answers.
    ///
    /// # Errors
    ///
    /// Fails when the panel has no resource of `M`, or only one nested under a parent record.
    pub fn scoped_query<M: Model>(&self, user: &U) -> laravel::Result<Builder<M>> {
        self.unnested_resource_of(TypeId::of::<M>())
            .and_then(|resource| resource.authorization().scoped_query(user))
            .map(ModelQuery::downcast)
            .ok_or_else(|| {
                laravel::Error::msg(format!(
                    "the panel `{}` has no resource of `{}`",
                    self.id(),
                    short_name::<M>()
                ))
            })
    }

    pub(crate) async fn resolve_locale(&self, request: &Request) -> laravel::Result<&str> {
        let user = match self.localization.locale_resolver {
            Some(_) => request_user::<U>(request).await?,
            None => None,
        };
        Ok(self.locale_of(request, user.as_ref()))
    }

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

    pub(crate) async fn resolve_timezone(&self, request: &Request) -> laravel::Result<String> {
        let user = match self.localization.timezone_resolver {
            Some(_) => request_user::<U>(request).await?,
            None => None,
        };
        Ok(self.timezone_of(user.as_ref()))
    }

    pub(crate) fn timezone_of(&self, user: Option<&U>) -> String {
        if let Some(resolve) = &self.localization.timezone_resolver
            && let Some(user) = user
            && let Some(zone) = resolve(user).filter(|zone| i18n::zone_problem(zone).is_none())
        {
            return zone;
        }
        self.localization.timezone.to_string()
    }

    pub(crate) async fn resolve_formatting_locale(&self, request: &Request, locale: &str) -> laravel::Result<String> {
        let user = match self.localization.formatting_locale_resolver {
            Some(_) => request_user::<U>(request).await?,
            None => None,
        };
        Ok(self.formatting_locale_of(request, user.as_ref(), locale))
    }

    fn formatting_locale_of(&self, request: &Request, user: Option<&U>, locale: &str) -> String {
        if let Some(resolve) = &self.localization.formatting_locale_resolver
            && let Some(tag) = resolve(request, user).and_then(|locale| i18n::tag_of(&locale).ok())
        {
            return tag;
        }
        self.localization
            .formatting_locale
            .as_deref()
            .unwrap_or(locale)
            .to_owned()
    }

    pub(crate) fn enter_as(&self, request: &Request, user: &U) {
        laravel::context::add_hidden(super::CURRENT, self.name());
        if let Ok(url) = (self.root)() {
            laravel::context::add_hidden(super::CURRENT_URL, url);
        }
        let locale = self.locale_of(request, Some(user));
        i18n::set_locale(locale);
        i18n::share_attributes(&self.localization.translator, locale);
        i18n::set_formatting_locale(&self.formatting_locale_of(request, Some(user), locale));
        i18n::set_timezone(&self.timezone_of(Some(user)));
    }

    // What the panel serves and versions; the root view links the panel's own last, so that the host's rules win over its
    // plugins'.
    pub(crate) fn stylesheets(&self) -> Vec<Stylesheet> {
        self.loaded_modules()
            .flat_map(|module| module.stylesheets.iter().cloned())
            .chain(self.assets.stylesheets.iter().cloned())
            .collect()
    }

    // It holds no origin, so that every host name of the application agrees on it.
    pub(crate) fn asset_version(&self) -> Option<String> {
        let renderer = self.renderer?;
        let stylesheet = match &self.branding.host_theme {
            Some(theme) => theme.hash(),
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

    pub(crate) fn server_rendering(&self) -> Option<PanelSsr> {
        let translator = &self.localization.translator;
        Some(PanelSsr {
            id: self.id.id,
            renderer: self.renderer.filter(|_| self.http.ssr)?,
            messages: translator
                .locales()
                .into_iter()
                .map(|locale| (self.catalog_url_of(locale), translator.messages(locale)))
                .collect(),
            version: self.asset_version()?,
        })
    }

    pub(crate) fn global_search_schema(&self) -> Option<schema::GlobalSearch> {
        let search = self.features.global_search.as_ref()?;
        (!search.providers.is_empty() || self.resources.iter().any(|resource| resource.global_search().is_some())).then(
            || schema::GlobalSearch {
                debounce: u64::try_from(search.debounce.as_millis()).unwrap_or(u64::MAX),
                key_bindings: search.key_bindings.clone(),
            },
        )
    }

    pub(crate) fn search_text<'a>(&self, text: &'a str) -> SearchText<'a> {
        let is_phrase = self
            .features
            .global_search
            .as_ref()
            .is_some_and(|search| search.is_phrase);
        SearchText { text, is_phrase }
    }

    pub(crate) fn brand(&self) -> &str {
        self.branding.name.as_deref().unwrap_or_default()
    }

    pub(crate) fn url(&self, path: &str) -> String {
        let tenant = self
            .tenant_path()
            .and_then(|_| tenancy::current())
            .and_then(|current| self.tenant_url(&current.segment, path));
        tenant.unwrap_or_else(|| self.root_url(path))
    }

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

    // On `APP_URL`'s host with a tenant domain, since a tenant's host answers the tenant's pages alone.
    pub(crate) fn root_url(&self, path: &str) -> String {
        match (&self.domain, &self.tenancy.domain) {
            (Some(_), _) => match (self.root)() {
                Ok(root) => format!("{}{path}", root.trim_end_matches('/')),
                Err(_) => laravel::url::to(&format!("{}{path}", self.url_prefix())),
            },
            (None, Some(_)) => self.canonical_url(path),
            (None, None) => laravel::url::to(&format!("{}{path}", self.url_prefix())),
        }
    }

    // At `APP_URL`'s origin whatever the request names, on the panel's domain if it has one. What an identity provider
    // signs for the panel names it, and the application may answer on the host of another of the provider's servers.
    pub(crate) fn canonical_url(&self, path: &str) -> String {
        let origin = crate::url::app_origin(self.domain.as_deref());
        format!("{origin}{}{path}", self.url_prefix())
    }

    // Where a person opens the panel, which a command prints.
    pub(crate) fn address(&self) -> String {
        crate::url::app_address(self.domain.as_deref(), self.url_prefix())
    }

    pub(crate) fn is_outside_tenant(&self) -> bool {
        self.tenancy.is_enabled() && self.tenant_path().is_none()
    }

    pub(crate) fn home_url_for(&self, user: Option<&U>) -> laravel::Result<Option<String>> {
        match (&self.home_url, user) {
            (None, _) | (Some(HomeUrl::Callback(_)), None) => Ok(None),
            (Some(_), _) if self.is_outside_tenant() => Ok(None),
            (Some(HomeUrl::Url(url)), _) => Ok(Some(url.to_string())),
            (Some(HomeUrl::Callback(url)), Some(user)) => url(user).map(Some),
        }
    }

    pub(crate) fn login_url(&self) -> String {
        match self.auth.login {
            Some(_) => self.root_url(LOGIN_PATH),
            None => self.root_url(""),
        }
    }

    // An Inertia visit from a tenant's host can't follow a redirect to another origin, so it gets a full page load.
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

    pub(crate) fn is_profile(&self, page: TypeId) -> bool {
        self.auth.profile.is_some_and(|profile| profile.page == page)
    }

    pub(crate) fn profile_slug(&self) -> Option<&str> {
        let profile = self.auth.profile?;
        let page = self.pages.iter().find(|page| page.page_type() == profile.page)?;
        Some(page.slug())
    }

    /// Whether the profile has the switch of the discussions' emails.
    pub(crate) fn switches_discussion_mail(&self) -> bool {
        self.features
            .discussions
            .as_ref()
            .is_some_and(|discussions| discussions.mail.is_some() && discussions.mutes.is_some())
    }

    pub(crate) fn find_page<P: Page<User = U>>(&self) -> laravel::Result<&Registered<P>> {
        self.pages
            .iter()
            .find(|page| page.page_type() == TypeId::of::<P>())
            .and_then(|page| page.as_any().downcast_ref())
            .ok_or_else(|| laravel::abort(404))
    }

    pub(crate) fn find_page_actions<P: PanelPage<User = U>>(
        &self,
    ) -> laravel::Result<(&dyn AnyPage<U>, &PageActions<P>)> {
        self.pages
            .iter()
            .find(|page| page.page_type() == TypeId::of::<P>())
            .and_then(|page| Some((&**page, page.header_actions().downcast_ref()?)))
            .ok_or_else(|| laravel::abort(404))
    }

    // The resource whose pages are at `slug`. A cluster's resource is found under the cluster's prefix alone, a nested
    // one under its parent record alone, and one without pages not at all.
    pub(crate) fn find(&self, slug: &str) -> laravel::Result<&Arc<dyn Resource<U>>> {
        let path = match crate::cluster::current() {
            Some(cluster) => format!("{cluster}/{slug}"),
            None => slug.to_owned(),
        };
        let resource = self.find_at(&path)?;
        if !resource.identity().has_pages() {
            return Err(laravel::abort(404));
        }
        Ok(resource)
    }

    fn find_at(&self, path: &str) -> laravel::Result<&Arc<dyn Resource<U>>> {
        let resource = self
            .resources
            .iter()
            .find(|r| r.identity().slug() == path && r.identity().parent_model().is_none())
            .ok_or_else(|| laravel::abort(404))?;
        crate::resource::bind_registration(&**resource);
        Ok(resource)
    }

    pub(crate) fn find_nested(&self, parent: &dyn Resource<U>, slug: &str) -> Option<&Arc<dyn Resource<U>>> {
        self.resources
            .iter()
            .find(|r| r.identity().slug() == slug && r.identity().parent_model() == Some(parent.identity().model()))
    }

    pub(crate) fn registered(&self, path: &str) -> laravel::Result<&Arc<dyn Resource<U>>> {
        if let Ok(resource) = self.find(path) {
            return Ok(resource);
        }
        let (parent, _, slug) = crate::page::parse_record_page_path(path).ok_or_else(|| laravel::abort(404))?;
        self.find_nested(&**self.find(parent)?, slug)
            .ok_or_else(|| laravel::abort(404))
    }

    // A nested resource's slug without a parent record is a `404`, so that leaving the parent out never reaches more
    // records.
    pub(crate) async fn resource_at(&self, user: &U, path: &str) -> laravel::Result<Arc<dyn Resource<U>>> {
        if let Ok(resource) = self.find(path) {
            return Ok(Arc::clone(resource));
        }
        let (parent, key, slug) = crate::page::parse_record_page_path(path).ok_or_else(|| laravel::abort(404))?;
        self.nested_at(user, self.find(parent)?, &key, slug).await
    }

    async fn nested_at(
        &self,
        user: &U,
        parent: &Arc<dyn Resource<U>>,
        key: &str,
        slug: &str,
    ) -> laravel::Result<Arc<dyn Resource<U>>> {
        let nested = self.find_nested(&**parent, slug).ok_or_else(|| laravel::abort(404))?;
        let owner = parent
            .authorization()
            .owner(user, crate::ResourcePage::View(key))
            .await?;
        self.nest(&**parent, key, nested, owner)
    }

    // The resource that the list at `path` shows, with its lens in place for the path of one. What isn't the list's,
    // such as a record's pages and actions, has no lens in its path.
    pub(crate) async fn list_at(&self, user: &U, path: &str) -> laravel::Result<Arc<dyn Resource<U>>> {
        let segments = crate::page::parse_record_page_path(path);
        match segments.and_then(|(slug, key, page)| self.lens(slug, &key, page)) {
            Some(lens) => Ok(lens),
            None => self.resource_at(user, path).await,
        }
    }

    // A lens's path reads as that of a page of the record `lenses`.
    pub(crate) fn lens(&self, slug: &str, key: &str, page: &str) -> Option<Arc<dyn Resource<U>>> {
        if key != crate::resource::LENSES {
            return None;
        }
        self.find(slug).ok()?.lens(page)
    }

    pub(crate) fn nest(
        &self,
        parent: &dyn Resource<U>,
        key: &str,
        nested: &Arc<dyn Resource<U>>,
        owner: crate::ErasedRecord<'static>,
    ) -> laravel::Result<Arc<dyn Resource<U>>> {
        let owner = crate::resource::outside_trash(parent, owner)?;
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
                url: Some(self.link(&format!("/{}", parent.identity().slug()))),
            },
            schema::Breadcrumb {
                title: parent.identity().record_title(&owner)?,
                url: Some(self.link(&format!("/{path}"))),
            },
        ]);
        nested.nest(crate::resource::ParentRecord {
            record: owner,
            path,
            breadcrumbs: breadcrumbs.collect(),
            is_managed: false,
        })
    }

    pub(crate) fn managed_resource_of(&self, model: impl Into<TypeId>) -> Option<RelatedResource<'_, U>> {
        let resource = &**self.resource_of(model)?;
        Some(RelatedResource {
            resource,
            parent: self.parent_of(resource).map(|parent| &**parent),
        })
    }

    // As `unnested_resource_of`, of the model whose morph name is `morph`.
    pub(crate) fn unnested_resource_named(&self, morph: &str) -> Option<&Arc<dyn Resource<U>>> {
        self.resources
            .iter()
            .find(|r| r.identity().morph_name() == Some(morph) && r.identity().parent_model().is_none())
    }

    pub(crate) fn nested_resource_of(&self, parent: &dyn Resource<U>, model: TypeId) -> Option<&Arc<dyn Resource<U>>> {
        self.resources
            .iter()
            .find(|r| r.identity().model() == model && r.identity().parent_model() == Some(parent.identity().model()))
    }

    // Whatever the user may see of them: their query scopes bound the records that a write may choose.
    pub(crate) fn related_resources(&self, resource: &dyn Resource<U>) -> Vec<(&'static str, &dyn Resource<U>)> {
        let items: Vec<(&'static str, ModelType)> = item_form_fields(resource.schema().form_fields())
            .into_iter()
            .flat_map(|(_, field)| field.related_models())
            .collect();
        resource
            .schema()
            .relationships()
            .into_iter()
            .chain(morph_models(resource))
            .chain(items)
            .filter_map(|(field, model)| Some((field, &**self.resource_of(model)?)))
            .collect()
    }

    pub(crate) fn entry_resources(&self, resource: &dyn Resource<U>) -> Vec<(&'static str, &dyn Resource<U>)> {
        resource
            .schema()
            .entry_relations()
            .into_iter()
            .filter_map(|(relation, model)| {
                let related = self.resources.iter().find(|r| model == r.identity().model())?;
                Some((relation, &**related))
            })
            .collect()
    }

    pub(crate) async fn related(
        &self,
        user: Option<&U>,
        resource: &dyn Resource<U>,
        field: &str,
    ) -> laravel::Result<Option<&dyn Resource<U>>> {
        let related = self
            .related_resources(resource)
            .into_iter()
            .find(|(name, _)| *name == field);
        match related {
            Some((_, related)) if related.authorization().can_view_any(user).await? => Ok(Some(related)),
            _ => Ok(None),
        }
    }
}

// The panel of `shared` for its builder to change, copied when others hold it too, as `Arc::make_mut` does. The panel
// isn't `Clone`, so that a request can only share it.
pub(super) fn changed<U>(shared: &mut Arc<AnyPanel<U>>) -> &mut AnyPanel<U> {
    if Arc::get_mut(shared).is_none() {
        *shared = Arc::new(shared.copied());
    }
    Arc::get_mut(shared).expect("nobody else holds the copy")
}

impl<U> AnyPanel<U> {
    fn copied(&self) -> Self {
        Self {
            id: self.id,
            root: self.root,
            bound: self.bound.clone(),
            domain: self.domain.clone(),
            path: self.path.clone(),
            shares_path: Arc::default(),
            renderer: self.renderer,
            has_ui: self.has_ui,
            resources: self.resources.clone(),
            resources_with: self.resources_with.clone(),
            resource_slugs: self.resource_slugs.clone(),
            pages: self.pages.clone(),
            page_actions: self.page_actions.clone(),
            actions: self.actions.clone(),
            dashboard: self.dashboard.clone(),
            widgets: self.widgets.clone(),
            home_url: self.home_url.clone(),
            installed_plugins: self.installed_plugins.clone(),
            checks: self.checks.clone(),
            access: self.access.clone(),
            auth: self.auth.clone(),
            branding: self.branding.clone(),
            layout: self.layout.clone(),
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

/// The models that the polymorphic relations of `resource`'s form may hold, by key field.
pub(crate) fn morph_models<U>(resource: &dyn Resource<U>) -> Vec<(&'static str, ModelType)> {
    let fields = resource.schema().form_fields();
    fields
        .into_iter()
        .filter(|field| field.morph().is_some())
        .flat_map(Field::related_models)
        .collect()
}

fn fold_hashes(hashes: impl IntoIterator<Item = Option<String>>) -> String {
    content_hash(hashes.into_iter().collect::<Value>().to_string())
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
