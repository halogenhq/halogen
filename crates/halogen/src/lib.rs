//! Halogen: a type-safe admin panel framework for Laravel for Rust.

mod http;
mod resource;

use std::marker::PhantomData;
use std::sync::Arc;

use laravel::auth::Authenticatable;
use laravel::container::Registrar;
use laravel::embed::Embedded;
use laravel::foundation::ServiceProvider;

pub use resource::{Ability, BoxFuture, ClassCheck, DynResource, QuerySpec, RecordCheck, class_check, record_check};

const ASSETS: Embedded = laravel::embed!("dist");

/// An admin panel mounted at `path`, authenticating users of type `U` through the host's session guard.
pub struct Panel<U> {
    path: &'static str,
    brand: &'static str,
    resources: Vec<Arc<dyn DynResource<U>>>,
    user: PhantomData<fn() -> U>,
}

impl<U: Authenticatable + Send + Sync + 'static> Panel<U> {
    pub fn new() -> Self {
        Self { path: "/admin", brand: "Admin", resources: Vec::new(), user: PhantomData }
    }

    pub fn path(mut self, path: &'static str) -> Self {
        self.path = path;
        self
    }

    pub fn brand(mut self, brand: &'static str) -> Self {
        self.brand = brand;
        self
    }

    pub fn resource(mut self, resource: impl DynResource<U>) -> Self {
        self.resources.push(Arc::new(resource));
        self
    }
}

impl<U: Authenticatable + Send + Sync + 'static> Default for Panel<U> {
    fn default() -> Self {
        Self::new()
    }
}

impl<U: Authenticatable + Send + Sync + 'static> ServiceProvider for Panel<U> {
    fn register(&self, app: &mut Registrar) {
        app.views().namespace("halogen", laravel::embed!("resources/views"));
        app.routing().assets("halogen", ASSETS);

        let panel = Arc::new(http::State { path: self.path, brand: self.brand, resources: self.resources.clone() });
        app.instance_as(panel.clone());
        app.routing().routes(move |route| http::routes(route, panel));
    }
}
