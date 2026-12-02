use std::sync::Arc;

use laravel::auth::{Ability, Authenticatable};
use laravel::container::Registrar;
use laravel::embed::Embedded;
use laravel::foundation::ServiceProvider;
use serde::Serialize;

use crate::resource::{BoxAbility, Resource};

const ASSETS: Embedded = laravel::embed!("dist");

/// An admin panel, mounted at `/admin` by default, for users of the host's session guard.
pub struct Panel<U> {
    pub(crate) path: &'static str,
    pub(crate) brand_name: &'static str,
    pub(crate) login: bool,
    pub(crate) encrypt_history: bool,
    pub(crate) database_transactions: bool,
    pub(crate) access: BoxAbility<U>,
    pub(crate) resources: Vec<Arc<dyn Resource<U>>>,
}

impl<U: Authenticatable + Serialize> Panel<U> {
    /// Creates a panel that lets in the users the `access` policy method allows, such as
    /// `AdminPolicy::view_panel`. Pass [`any_user`] to let in every logged-in user.
    pub fn new<F, M>(access: F) -> Self
    where
        F: Ability<U, (), M> + 'static,
        M: 'static,
    {
        Self {
            path: "/admin",
            brand_name: "Admin",
            login: true,
            encrypt_history: true,
            database_transactions: false,
            access: BoxAbility::new(access),
            resources: Vec::new(),
        }
    }

    pub fn path(mut self, path: &'static str) -> Self {
        self.path = path;
        self
    }

    /// Names the panel in the sidebar and the page titles. It defaults to "Admin".
    pub fn brand_name(mut self, brand_name: &'static str) -> Self {
        self.brand_name = brand_name;
        self
    }

    /// Sends guests to the application's own login page, marked `#[laravel::auth::page(login)]`,
    /// instead of the panel's.
    pub fn without_login(mut self) -> Self {
        self.login = false;
        self
    }

    /// Keeps the panel's pages unencrypted in the browser's history. By default they are encrypted,
    /// so that the records a page showed can't be restored from the history after logging out. The
    /// browser encrypts only in a secure context, over HTTPS or on `localhost`, so turn encryption
    /// off for a panel served over plain HTTP.
    pub fn without_history_encryption(mut self) -> Self {
        self.encrypt_history = false;
        self
    }

    /// Wraps each write in a database transaction on the model's connection: the policy check,
    /// the validation, the resource's `before_*` and `after_*` hooks, and the write with the
    /// model's hooks, so that an error in any of them, such as a failing `after_save`, rolls the
    /// write back. A resource overrides it with `#[halogen::resource(.., database_transactions = false)]`.
    ///
    /// A model event's listeners still run after the commit, unless marked `#[listener(at_dispatch)]`.
    pub fn database_transactions(mut self) -> Self {
        self.database_transactions = true;
        self
    }

    pub fn resource(mut self, resource: impl Resource<U>) -> Self {
        self.resources.push(Arc::new(resource));
        self
    }

    pub(crate) fn url(&self, path: &str) -> String {
        laravel::url::to(&format!("{}{path}", self.path))
    }

    pub(crate) fn find(&self, slug: &str) -> laravel::Result<&Arc<dyn Resource<U>>> {
        self.resources
            .iter()
            .find(|r| r.slug() == slug)
            .ok_or_else(|| laravel::abort(404))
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
        let Some((_, model)) = resource.relationships().into_iter().find(|(name, _)| *name == field) else {
            return Ok(None);
        };
        match self.resources.iter().find(|r| r.model() == model) {
            Some(related) if related.can_view_any(user).await? => Ok(Some(&**related)),
            _ => Ok(None),
        }
    }
}

impl<U: Authenticatable + Serialize> ServiceProvider for Panel<U> {
    fn register(&self, app: &mut Registrar) {
        app.discover(env!("CARGO_CRATE_NAME"));
        app.views().namespace("halogen", laravel::embed!("resources/views"));
        app.routing().assets("halogen", ASSETS);
        app.instance(self.clone());

        let panel = self.clone();
        app.routing().routes(move |route| crate::routes::routes(route, &panel));
    }
}

/// Registers Halogen's commands, `halogen:install` and `make:halogen-resource`, without a panel. Add
/// it to a new application's providers to run `halogen:install`, which scaffolds the panel. The
/// panel registers the same commands, so this provider is optional once the panel is registered.
pub struct HalogenServiceProvider;

impl ServiceProvider for HalogenServiceProvider {
    fn register(&self, app: &mut Registrar) {
        app.discover(env!("CARGO_CRATE_NAME"));
    }
}

impl<U> Clone for Panel<U> {
    fn clone(&self) -> Self {
        Self {
            path: self.path,
            brand_name: self.brand_name,
            login: self.login,
            encrypt_history: self.encrypt_history,
            database_transactions: self.database_transactions,
            access: self.access.clone(),
            resources: self.resources.clone(),
        }
    }
}

/// A panel access rule that lets in every logged-in user, for development only.
///
/// Every account that can log in reaches the panel, including one that anybody can register.
/// Before you deploy, pass a policy method that decides who may use the panel instead, such as
/// `AdminPolicy::view_panel` checking an `is_admin` column.
pub fn any_user<U>(_user: &U) -> bool {
    true
}
