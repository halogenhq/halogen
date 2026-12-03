use std::sync::Arc;

use laravel::http::Request;
use laravel::inertia::{self, Config, Props, RootPage, props};
use laravel::view::Html;
use serde_json::{Value, json};

use crate::http::PanelUser;
use crate::http::middleware::is_dark;
use crate::{Panel, i18n, navigation, schema};

pub struct HandleInertiaRequests<U>(pub Panel<U>);

impl<U: PanelUser> inertia::Middleware for HandleInertiaRequests<U> {
    fn root_view(&self, page: &RootPage<'_>) -> laravel::Result<Html> {
        // The theme's class, which `HandleAppearance` picks, so that a dark page paints dark.
        let class = if is_dark() { "h-full dark" } else { "h-full" };
        page.view("halogen::app")
            .with_html("class", Html::raw(class))
            .with_html("branding", self.0.branding.head())
            .with_html("asset_modules", crate::custom::head(&self.0.asset_modules))
            .render()
    }

    fn version(&self) -> Option<String> {
        Some(laravel::url::vendor_asset("halogen", "app.js"))
    }

    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user = request.user::<U>().await?;
        let (navigation, user_menu_items) = match &user {
            Some(user) => (
                navigation::navigation(&self.0, user).await?,
                navigation::user_menu(&self.0, user).await?,
            ),
            None => (Vec::new(), Vec::new()),
        };
        let locale = i18n::locale();
        // The browser keeps the catalog until the locale or a message changes.
        let catalog_key = format!("halogen.translations.{locale}.{:016x}", self.0.translator.version());
        let (translator, catalog_locale) = (Arc::clone(&self.0.translator), locale.clone());
        let has_badges = user.as_ref().is_some_and(|user| navigation::has_badges(&self.0, user));
        let panel = schema::Panel {
            path: self.0.path.into(),
            brand_name: self.0.brand_name.into(),
            brand_logo: self.0.branding.logo.map(Into::into),
            dark_mode_brand_logo: self.0.branding.dark_mode_logo.map(Into::into),
            brand_logo_height: self.0.branding.logo_height.map(Into::into),
            login_field: U::LOGIN_FIELD.into(),
            locale,
            navigation,
            user_menu_items,
            unsaved_changes_alerts: self.0.unsaved_changes_alerts,
            has_navigation_badges: has_badges,
            asset_modules: self.0.asset_modules.iter().map(|&url| url.into()).collect(),
        };
        // The sidebar asks for the badges once the page shows and no save is in flight, which a deferred
        // prop's request would race for the save's flashed toast.
        let badges = user.clone().filter(|_| has_badges).map(|user| {
            let panel = self.0.clone();
            inertia::optional(async move || navigation::badges(&panel, &user).await)
        });
        let user = user.as_ref().map(|user| self.panel_user(user)).transpose()?;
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

impl<U: PanelUser> HandleInertiaRequests<U> {
    /// The user's name and avatar as the panel's `user_name` and `user_avatar` give them, or else
    /// their `name` attribute, or else their login, and their `avatar_url` attribute; and their
    /// `email` attribute when the model has one.
    fn panel_user(&self, user: &U) -> laravel::Result<schema::PanelUser> {
        let attributes = serde_json::to_value(user)?;
        let text = |key: &str| attributes.get(key).and_then(Value::as_str).map(str::to_owned);
        let id = serde_json::to_value(user.auth_id())?;
        let name = match &self.0.user_name {
            Some(name) => name(user),
            None => text("name")
                .or_else(|| text(U::LOGIN_FIELD))
                .unwrap_or_else(|| id.to_string()),
        };
        let avatar_url = match &self.0.user_avatar {
            Some(avatar) => avatar(user),
            None => text("avatar_url"),
        };
        Ok(schema::PanelUser {
            id,
            name,
            email: text("email"),
            avatar_url,
        })
    }
}
