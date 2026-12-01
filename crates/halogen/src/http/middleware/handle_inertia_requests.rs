use laravel::http::Request;
use laravel::inertia::{self, Props, RootPage, props};
use laravel::view::Html;
use serde_json::json;

use crate::Panel;
use crate::http::User;

pub struct HandleInertiaRequests<U>(pub Panel<U>);

impl<U: User> inertia::Middleware for HandleInertiaRequests<U> {
    fn root_view(&self, page: &RootPage<'_>) -> laravel::Result<Html> {
        page.view("halogen::app").render()
    }

    fn version(&self) -> Option<String> {
        Some(laravel::url::vendor_asset("halogen", "app.js"))
    }

    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let panel = &self.0;
        let user = request.user::<U>().await?;
        let mut navigation = Vec::new();
        if let Some(user) = &user {
            for resource in &panel.resources {
                if resource.can_view_any(user).await? {
                    navigation.push(resource.schema());
                }
            }
        }
        Ok(props! {
            panel => json!({ "path": panel.path, "brand": panel.brand, "loginField": U::LOGIN_FIELD, "navigation": navigation }),
            auth => json!({ "user": user }),
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Halogen/Error")
    }
}
