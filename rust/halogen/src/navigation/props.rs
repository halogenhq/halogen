use std::sync::Arc;

use laravel::inertia::{self, IntoProp as _, Prop};
use serde_json::Value;

use super::{creatable_resources, navigation, user_menu};
use crate::PanelUser;
use crate::hash::content_hash;
use crate::panel::AnyPanel;

/// The panel's props that the policies answer for the user, which the browser keeps between its visits.
#[derive(Debug, Clone, Copy)]
enum Kept {
    Navigation,
    CreatableResources,
    UserMenu,
}

impl Kept {
    fn name(self) -> &'static str {
        match self {
            Self::Navigation => "navigation",
            Self::CreatableResources => "creatableResources",
            Self::UserMenu => "userMenu",
        }
    }

    // A guest of a panel that they read has a sidebar alone.
    fn of<U>(panel: &AnyPanel<U>, user: Option<&U>) -> &'static [Self] {
        match user {
            None => &[Self::Navigation],
            Some(_) if panel.navigation.shell.without_user_menu => &[Self::Navigation, Self::CreatableResources],
            Some(_) => &[Self::Navigation, Self::CreatableResources, Self::UserMenu],
        }
    }

    async fn value<U: PanelUser>(
        self,
        panel: &AnyPanel<U>,
        user: Option<&U>,
        impersonated: bool,
    ) -> laravel::Result<Value> {
        Ok(match (self, user) {
            (Self::Navigation, _) => serde_json::to_value(navigation(panel, user, impersonated).await?)?,
            (Self::CreatableResources, Some(user)) => serde_json::to_value(creatable_resources(panel, user).await?)?,
            (Self::UserMenu, Some(user)) => serde_json::to_value(user_menu(panel, user).await?)?,
            (Self::CreatableResources | Self::UserMenu, None) => Value::Null,
        })
    }
}

/// The props by name, each computed only when a page takes it. `impersonated` is whether an admin acts as `user`.
pub(crate) fn props<U: PanelUser>(
    panel: &Arc<AnyPanel<U>>,
    user: Option<&U>,
    impersonated: bool,
) -> impl Iterator<Item = (&'static str, Prop)> {
    Kept::of(panel, user).iter().map(move |&kept| {
        let (panel, user) = (Arc::clone(panel), user.cloned());
        let prop = inertia::lazy(async move || kept.value(&panel, user.as_ref(), impersonated).await);
        (kept.name(), prop)
    })
}

/// Shares the props that the user sees on this request, each under a key of its contents. The policies answer for
/// every visit, so that a role or a permission that changed shows at once wherever the host keeps it, and every
/// process of a deploy gives what they answer one key.
pub(crate) async fn share_once<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: Option<&U>,
    impersonated: bool,
) -> laravel::Result<()> {
    for &kept in Kept::of(panel, user) {
        let (name, value) = (kept.name(), kept.value(panel, user, impersonated).await?);
        let key = once_key(name, &value);
        inertia::share(format!("panel.{name}"), value.into_prop().once_as(key))?;
    }
    Ok(())
}

fn once_key(name: &str, value: &Value) -> String {
    format!("halogen.{name}.{}", content_hash(value.to_string()))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    // The digits are SHA-256's of the JSON, worked out outside this process, since a key that another process of the
    // deploy wouldn't give sends the navigation again.
    #[test]
    fn a_key_is_the_same_in_every_process() {
        assert_eq!(
            once_key("navigation", &json!([{ "items": [{ "label": "Posts" }] }])),
            "halogen.navigation.1728fa9b718d9c4b"
        );
    }
}
