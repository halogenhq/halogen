use laravel::http::Request;
use laravel::inertia::{self, Config, Props, RootPage, props};
use laravel::view::Html;
use serde_json::{Value, json};

use crate::http::PanelUser;
use crate::{Panel, schema};

pub struct HandleInertiaRequests<U>(pub Panel<U>);

impl<U: PanelUser> inertia::Middleware for HandleInertiaRequests<U> {
    fn root_view(&self, page: &RootPage<'_>) -> laravel::Result<Html> {
        page.view("halogen::app").render()
    }

    fn version(&self) -> Option<String> {
        Some(laravel::url::vendor_asset("halogen", "app.js"))
    }

    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user = request.user::<U>().await?;
        let mut navigation = Vec::new();
        if let Some(user) = &user {
            for resource in &self.0.resources {
                if resource.can_view_any(user).await? {
                    navigation.push(resource.schema());
                }
            }
        }
        let panel = schema::Panel {
            path: self.0.path.into(),
            brand: self.0.brand.into(),
            login_field: U::LOGIN_FIELD.into(),
            navigation,
        };
        let user = user.as_ref().map(panel_user).transpose()?;
        Ok(props! {
            panel,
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
