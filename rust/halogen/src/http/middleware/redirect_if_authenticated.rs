use laravel::http::{Middleware, Next};
use laravel::prelude::*;

use crate::{Admin, Panel, PanelId, PanelUser};

pub(crate) struct RedirectIfAuthenticated<U, P: PanelId = Admin>(pub Panel<U, P>);

impl<U: PanelUser, P: PanelId> Middleware for RedirectIfAuthenticated<U, P> {
    fn handle(&self, request: Request, next: Next) -> impl Future<Output = laravel::Result<Response>> + Send {
        crate::macro_support::boxed(move || async move {
            if request.authenticated().await? {
                return Ok(Redirect::to(self.0.url("")).into_response());
            }
            Ok(next.run(request).await)
        })
    }
}
