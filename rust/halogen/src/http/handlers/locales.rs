use laravel::auth::Auth;
use laravel::cookie::Cookie;
use laravel::prelude::*;
use laravel::validation::InvalidInput;

use crate::i18n::LOCALE_COOKIE;
use crate::{Panel, PanelId, PanelUser};

#[laravel::input]
#[validate(anyone)]
pub(crate) struct UpdateLocale {
    #[validate(required, max_length(35))]
    locale: String,
}

pub(crate) async fn update<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    auth: Auth<U>,
    Valid(input): Valid<UpdateLocale>,
) -> laravel::Result<Redirect> {
    let Some(locale) = panel.localization.translator.offered_locale(&input.locale) else {
        return Err(InvalidInput::new()
            .with("locale", panel.trans("layout.user_menu.unknown_locale", &[]))
            .into());
    };
    if let (Some(save), Some(user)) = (&panel.localization.locale_changed, auth.user().await?) {
        save(&user, locale).await?;
    }
    let path = match panel.path.as_ref() {
        "" => "/",
        path => path,
    };
    Ok(Redirect::back().with_cookie(Cookie::new(LOCALE_COOKIE, locale).forever().path(path)))
}
