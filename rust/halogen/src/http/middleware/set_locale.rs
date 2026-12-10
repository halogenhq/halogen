use laravel::http::{Middleware, Next};
use laravel::prelude::*;

use crate::http::PanelUser;
use crate::i18n;
use crate::{Admin, Panel, PanelId};

/// Resolves the request's locale, in which the handlers' messages, the shared catalog and
/// `<html lang dir>` are written, its formatting locale, in which numbers and dates are written, and
/// its time zone, in which the panel shows and reads dates, and keeps them in the request's context,
/// with the panel's name, where the jobs that the request dispatches find them too.
pub(crate) struct SetLocale<U, P: PanelId = Admin>(pub Panel<U, P>);

impl<U: PanelUser, P: PanelId> Middleware for SetLocale<U, P> {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        laravel::context::add_hidden(crate::panel::CURRENT, self.0.name());
        if let Ok(url) = (self.0.root)() {
            laravel::context::add_hidden(crate::panel::CURRENT_URL, url);
        }
        let locale = self.0.resolve_locale(&request).await?;
        i18n::set_locale(locale);
        i18n::set_formatting_locale(&self.0.resolve_formatting_locale(&request, locale).await?);
        i18n::set_timezone(&self.0.resolve_timezone(&request).await?);
        Ok(next.run(request).await)
    }
}
