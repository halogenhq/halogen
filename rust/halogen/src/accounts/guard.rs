use std::any::type_name;

use laravel::auth::RequestGuard;
use laravel::container::Container;
use laravel::http::MiddlewareGroup;

use crate::http::middleware::RunGuard;
use crate::resource::BoxFuture;

// The host's guard, which logs the panel's users in in place of Laravel's session guard.
#[derive(Clone, Copy)]
pub(crate) struct Guard {
    pub(crate) middleware: fn() -> MiddlewareGroup,
    // Why it can't run, since a request that it can't check would answer a 500.
    pub(crate) problem: fn(&Container) -> BoxFuture<'_, Option<String>>,
}

impl Guard {
    pub(crate) fn of<G: RequestGuard>() -> Self {
        Self {
            middleware: || MiddlewareGroup::new().with(RunGuard::<G>::new()),
            problem: |app| {
                Box::pin(async move {
                    Ok(app.resolve::<G>().await.err().map(|error| {
                        format!(
                            "its guard `{}` can't be resolved: register it as a service, such as with `#[singleton]`: \
                             {error}",
                            type_name::<G>()
                        )
                    }))
                })
            },
        }
    }
}
