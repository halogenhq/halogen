use laravel::http::Request;
use laravel::inertia::{self, Props, RootPage, props};
use laravel::view::Html;
use serde_json::json;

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
        Ok(props! {
            panel,
            auth => json!({ "user": user }),
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Halogen/Error")
    }
}
