//! The language switcher of the user menu, `PUT {panel}/locale` with `{ locale }`, which a guest
//! reaches too. The browser keeps the choice in a cookie of the panel's path, and a logged-in user's
//! goes to the panel's [`on_locale_changed`](crate::Panel::on_locale_changed) as well. The visit
//! goes back to the page it came from, whose unsaved input the renderer keeps.

use laravel::auth::Auth;
use laravel::cookie::Cookie;
use laravel::prelude::*;
use laravel::validation::InvalidInput;

use crate::http::PanelUser;
use crate::i18n::LOCALE_COOKIE;
use crate::{Panel, PanelId};

#[laravel::input]
#[validate(anyone)]
pub(crate) struct UpdateLocale {
    /// The BCP 47 tag of one of the locales that the user menu offers.
    #[validate(required, max_length(35))]
    locale: String,
}

/// Switches the panel to one of the locales that its user menu offers, then goes back. Another is
/// invalid input on `locale`.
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
