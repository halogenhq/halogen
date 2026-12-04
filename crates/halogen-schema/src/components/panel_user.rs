use serde::{Deserialize, Serialize};
use serde_json::Value;

#[cfg(test)]
use ts_rs::TS;

/// The signed-in user that every page shares as `auth.user`. It carries only what the panel shows,
/// never the whole model, since page props live on in the browser's history.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct PanelUser {
    /// The ID that the session stores.
    #[cfg_attr(test, ts(type = "number | string"))]
    pub id: Value,
    /// The user's name.
    pub name: String,
    /// The user's email address, when they have one.
    pub email: Option<String>,
    /// The URL of the user's avatar, when they have one.
    pub avatar_url: Option<String>,
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::tests::round_trip;

    #[test]
    fn round_trips_with_every_key() {
        let user = round_trip(PanelUser {
            id: json!(7),
            name: "Tess".into(),
            email: Some("tess@example.com".into()),
            avatar_url: None,
        });
        assert_eq!(
            user,
            json!({ "id": 7, "name": "Tess", "email": "tess@example.com", "avatarUrl": null })
        );
    }
}
