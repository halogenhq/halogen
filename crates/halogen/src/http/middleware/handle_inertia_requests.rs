use std::sync::Arc;

use laravel::http::Request;
use laravel::inertia::{self, Config, Props, RootPage, props};
use laravel::view::Html;
use serde_json::{Value, json};

use crate::http::PanelUser;
use crate::{Panel, i18n, schema};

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
            Some(user) => self.navigation(user).await?,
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
        let user = user.as_ref().map(panel_user).transpose()?;
        Ok(props! {
            panel,
            translations => inertia::lazy(async move || translator.catalog(&catalog_locale)).once_as(catalog_key),
            auth => json!({ "user": user }),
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
    /// The links to the resources the user may list, in one group without a label. They are built
    /// from the resources' labels, so no form or table is built for the sidebar.
    async fn navigation(&self, user: &U) -> laravel::Result<Vec<schema::NavigationGroup>> {
        let mut items = Vec::new();
        for resource in &self.0.resources {
            if resource.can_view_any(user).await? {
                let url = format!("{}/{}", self.0.path, resource.slug());
                items.push(schema::NavigationItem {
                    label: resource.navigation_label().into(),
                    active_pattern: format!("{url}*"),
                    url,
                    icon: resource.navigation_icon(),
                    ..schema::NavigationItem::default()
                });
            }
        }
        if items.is_empty() {
            return Ok(Vec::new());
        }
        Ok(vec![schema::NavigationGroup {
            items,
            ..schema::NavigationGroup::default()
        }])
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
