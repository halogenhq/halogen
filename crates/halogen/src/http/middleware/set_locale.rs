use laravel::http::{Middleware, Next};
use laravel::prelude::*;

use crate::Panel;
use crate::http::PanelUser;
use crate::i18n;

/// Resolves the request's locale, in which the handlers' messages, the shared catalog and
/// `<html lang dir>` are written, and its time zone, in which the panel shows and reads dates, and
/// keeps both in the request's context, where the jobs that the request dispatches find them too.
pub struct SetLocale<U>(pub Panel<U>);

impl<U: PanelUser> Middleware for SetLocale<U> {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        i18n::set_locale(self.0.resolve_locale(&request).await?);
        i18n::set_timezone(&self.0.resolve_timezone(&request).await?);
        Ok(next.run(request).await)
    }
}
