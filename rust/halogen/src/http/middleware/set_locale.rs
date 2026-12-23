use laravel::prelude::*;

use crate::http::user_decisions;
use crate::i18n;
use crate::{Panel, PanelId, PanelUser};

pub(super) async fn set_locale<U: PanelUser, P: PanelId>(
    panel: &Panel<U, P>,
    request: &Request,
) -> laravel::Result<()> {
    user_decisions::enter(request.method()).await;
    laravel::context::add_hidden(crate::panel::CURRENT, panel.name());
    crate::events::enter_ip(request);
    if let Ok(url) = (panel.root)() {
        laravel::context::add_hidden(crate::panel::CURRENT_URL, url);
    }
    let locale = panel.resolve_locale(request).await?;
    i18n::set_locale(locale);
    i18n::share_attributes(&panel.localization.translator, locale);
    i18n::set_formatting_locale(&panel.resolve_formatting_locale(request, locale).await?);
    i18n::set_timezone(&panel.resolve_timezone(request).await?);
    Ok(())
}
