use std::sync::Arc;

use laravel::http::Request;
use laravel::inertia::{self, Config, Props, RootPage, props};
use laravel::view::Html;
use serde_json::{Value, json};

use crate::http::PanelUser;
use crate::{Panel, i18n, navigation, schema};

pub struct HandleInertiaRequests<U>(pub Panel<U>);

impl<U: PanelUser> inertia::Middleware for HandleInertiaRequests<U> {
    fn root_view(&self, page: &RootPage<'_>) -> laravel::Result<Html> {
        page.view("halogen::app")
            .with_html("branding", self.0.branding.head())
            .render()
    }

    fn version(&self) -> Option<String> {
        Some(laravel::url::vendor_asset("halogen", "app.js"))
    }

    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user = request.user::<U>().await?;
        let navigation = match &user {
            Some(user) => navigation::navigation(&self.0, user).await?,
            None => Vec::new(),
        };
        let locale = i18n::locale();
        // The browser keeps the catalog until the locale or a message changes.
        let catalog_key = format!("halogen.translations.{locale}.{:016x}", self.0.translator.version());
        let (translator, catalog_locale) = (Arc::clone(&self.0.translator), locale.clone());
        let panel = schema::Panel {
            path: self.0.path.into(),
            brand_name: self.0.brand_name.into(),
            brand_logo: self.0.branding.logo.map(Into::into),
            dark_mode_brand_logo: self.0.branding.dark_mode_logo.map(Into::into),
            brand_logo_height: self.0.branding.logo_height.map(Into::into),
            login_field: U::LOGIN_FIELD.into(),
            locale,
            navigation,
        };
        let badges = user
            .clone()
            .filter(|user| navigation::has_badges(&self.0, user))
            .map(|user| {
                let panel = self.0.clone();
                inertia::defer(async move || navigation::badges(&panel, &user).await).group("navigation")
            });
        let user = user.as_ref().map(panel_user).transpose()?;
        let props = props! {
            panel,
            translations => inertia::lazy(async move || translator.catalog(&catalog_locale)).once_as(catalog_key),
            auth => json!({ "user": user }),
        };
        Ok(match badges {
            Some(badges) => props.with("navigationBadges", badges),
            None => props,
        })
    }

    fn configure(&self, config: Config) -> Config {
        config.encrypt_history(self.0.encrypt_history)
    }

    fn error_page(&self) -> Option<&str> {
        Some("Halogen/Error")
    }
}

/// The user's `name`, or else their login, and their `email` and `avatar_url` attributes when the
/// model has them.
fn panel_user<U: PanelUser>(user: &U) -> laravel::Result<schema::PanelUser> {
    let attributes = serde_json::to_value(user)?;
    let text = |key: &str| attributes.get(key).and_then(Value::as_str).map(str::to_owned);
    let id = serde_json::to_value(user.auth_id())?;
    Ok(schema::PanelUser {
        name: text("name")
            .or_else(|| text(U::LOGIN_FIELD))
            .unwrap_or_else(|| id.to_string()),
        id,
        email: text("email"),
        avatar_url: text("avatar_url"),
    })
}
