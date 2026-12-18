use laravel::auth::Auth;
use laravel::cookie::Cookie;
use laravel::prelude::*;
use laravel::validation::{InvalidInput, Rule, Rules};

use crate::form::Wording;
use crate::i18n::LOCALE_COOKIE;
use crate::{Panel, PanelId, PanelUser};

#[laravel::input]
#[validate(anyone, rules = Self::rules)]
pub(crate) struct UpdateLocale {
    locale: String,
}

impl UpdateLocale {
    async fn rules(&self, _: &Request, rules: Rules) -> laravel::Result<Rules> {
        let words = Wording::current().await;
        Ok(rules.field(
            "locale",
            [
                words.rule("validation.required", Rule::required()),
                words.rule("validation.max.string", Rule::max_length(35)),
            ],
        ))
    }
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
