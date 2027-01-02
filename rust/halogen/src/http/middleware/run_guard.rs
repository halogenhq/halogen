use std::marker::PhantomData;

use laravel::auth::{Authenticate, RequestGuard};
use laravel::http::{Middleware, Next};
use laravel::prelude::*;
use serde_json::{Map, Value};

use super::is_held;
use super::read_session::contents;
use crate::macro_support::boxed;

// Runs the host's guard, and lets a guest through to what the panel answers one. A held request never reaches it, so that
// a migration of the users' table can't fail it.
pub(crate) struct RunGuard<G>(PhantomData<fn() -> G>);

impl<G> RunGuard<G> {
    pub(crate) const fn new() -> Self {
        Self(PhantomData)
    }
}

// The session before the guard, which may write it, as one that ends a login of its own does.
#[derive(Clone)]
pub(super) struct BeforeGuard(pub(super) Map<String, Value>);

impl<G: RequestGuard> Middleware for RunGuard<G> {
    fn handle(&self, request: Request, next: Next) -> impl Future<Output = laravel::Result<Response>> + Send {
        boxed(move || async move {
            let mut request = request;
            if is_held(&request) {
                return Ok(next.run(request).await);
            }
            let before = contents(request.session()?);
            request.extensions_mut().insert(BeforeGuard(before));
            let guard = Authenticate::via::<G>().optional();
            boxed(|| guard.handle(request, next)).await
        })
    }
}
