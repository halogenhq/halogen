use laravel::http::{Middleware, Next};
use laravel::prelude::*;

use super::handle_appearance::{ask_for_scheme, share_appearance};
use super::record_remembered_login::record_remembered_login;
use super::set_locale::set_locale;
use crate::{Admin, Panel, PanelId, PanelUser};

// After the session, in this order: the panel, the locale and the time zone that the request reads, the catalogs'
// translations, a remembered login's event and the appearance that the page paints in. One middleware, since each of a
// debug build's middlewares takes 30 KiB or more of the request's stack.
pub(crate) struct RequestContext<U, P: PanelId = Admin>(pub Panel<U, P>);

impl<U: PanelUser, P: PanelId> Middleware for RequestContext<U, P> {
    fn handle(&self, request: Request, next: Next) -> impl Future<Output = laravel::Result<Response>> + Send {
        crate::macro_support::boxed(move || {
            self.0.translating(async move {
                set_locale(&self.0, &request).await?;
                let request = record_remembered_login(&self.0, request).await?;
                share_appearance(self.0.branding.theme, &request);
                let mut response = next.run(request).await;
                ask_for_scheme(&mut response);
                Ok(response)
            })
        })
    }
}
