use laravel::http::{Middleware, Next};
use laravel::prelude::*;

use super::handle_appearance::{ask_for_scheme, share_appearance};
use super::set_locale::set_locale;
use super::{is_held, request_auth};
use crate::accounts::logins;
use crate::http::request_id;
use crate::{Admin, Panel, PanelId, PanelUser};

// After the session, in this order: the request's ID, the locale and the time zone that the request reads, the event of a
// login that the panel's pages didn't make and the appearance that the page paints in. One middleware, since each of a
// debug build's middlewares takes 30 KiB or more of the request's stack.
pub(crate) struct RequestContext<U, P: PanelId = Admin>(pub Panel<U, P>);

impl<U: PanelUser, P: PanelId> Middleware for RequestContext<U, P> {
    fn handle(&self, request: Request, next: Next) -> impl Future<Output = laravel::Result<Response>> + Send {
        crate::macro_support::boxed(move || async move {
            request_id::keep(&request);
            set_locale(&self.0, &request).await?;
            let request = self.tell_login(request).await?;
            share_appearance(self.0.branding.theme, &request);
            let mut response = next.run(request).await;
            ask_for_scheme(&mut response);
            Ok(response)
        })
    }
}

impl<U: PanelUser, P: PanelId> RequestContext<U, P> {
    // Before Inertia's middleware and the CSRF check, which may answer the one request that a remember cookie logs its
    // user in on.
    async fn tell_login(&self, request: Request) -> laravel::Result<Request> {
        if is_held(&request) {
            return Ok(request);
        }
        let (request, auth) = request_auth::<U>(request).await?;
        // A user who can't be read fails the request further in, where the panel draws the error.
        let _ = logins::tell_elsewhere(&self.0, &request, &auth).await;
        Ok(request)
    }
}
