use laravel::http::{Middleware, Next};
use laravel::prelude::*;

use crate::http::PanelUser;
use crate::i18n;
use crate::{Admin, Panel, PanelId};

/// Resolves the request's locale, in which the handlers' messages, the shared catalog and
/// `<html lang dir>` are written, and its time zone, in which the panel shows and reads dates, and
/// keeps both in the request's context, with the panel's ID, where the jobs that the request
/// dispatches find them too.
pub struct SetLocale<U, P: PanelId = Admin>(pub Panel<U, P>);

impl<U: PanelUser, P: PanelId> Middleware for SetLocale<U, P> {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        laravel::context::add_hidden(crate::panel::CURRENT, std::any::type_name::<P>());
        if let Ok(url) = (self.0.root)() {
            laravel::context::add_hidden(crate::panel::CURRENT_URL, url);
        }
        i18n::set_locale(self.0.resolve_locale(&request).await?);
        i18n::set_timezone(&self.0.resolve_timezone(&request).await?);
        Ok(next.run(request).await)
    }
}
