use serde::{Deserialize, Serialize};

#[cfg(test)]
use ts_rs::TS;

/// A message shown to the user as a toast, such as "Saved.".
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct Notification {
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
    pub status: Status,
}

/// How a [`Notification`] is shown: its color and icon.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Success,
    Warning,
    Danger,
    Info,
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::tests::round_trip;

    #[test]
    fn statuses_are_lowercase() {
        for (status, name) in [
            (Status::Success, "success"),
            (Status::Warning, "warning"),
            (Status::Danger, "danger"),
            (Status::Info, "info"),
        ] {
            assert_eq!(round_trip(status), json!(name));
        }
    }
}
