use laravel::http::{Middleware, Next};
use laravel::prelude::*;

use crate::http::user_decisions;
use crate::i18n;
use crate::{Admin, Panel, PanelId, PanelUser};

pub(crate) struct SetLocale<U, P: PanelId = Admin>(pub Panel<U, P>);

impl<U: PanelUser, P: PanelId> Middleware for SetLocale<U, P> {
    fn handle(&self, request: Request, next: Next) -> impl Future<Output = laravel::Result<Response>> + Send {
        crate::macro_support::boxed(move || async move {
            user_decisions::enter(request.method()).await;
            laravel::context::add_hidden(crate::panel::CURRENT, self.0.name());
            if let Ok(url) = (self.0.root)() {
                laravel::context::add_hidden(crate::panel::CURRENT_URL, url);
            }
            let locale = self.0.resolve_locale(&request).await?;
            i18n::set_locale(locale);
            i18n::share_attributes(&self.0.localization.translator, locale);
            i18n::set_formatting_locale(&self.0.resolve_formatting_locale(&request, locale).await?);
            i18n::set_timezone(&self.0.resolve_timezone(&request).await?);
            Ok(next.run(request).await)
        })
    }
}
