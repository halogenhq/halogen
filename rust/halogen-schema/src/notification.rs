use serde::de::{self, Deserializer};
use serde::ser::Serializer;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{Action, Color, Icon, IconNodes};

/// A message shown to the user as a toast, such as "Saved", or kept in their notifications.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Notification {
    /// The notification's heading.
    pub title: String,
    /// The text under the heading.
    pub body: Option<String>,
    /// The body as HTML, which the server rendered from Markdown and sanitized, instead of `body`.
    pub body_html: Option<String>,
    /// How the notification shows: its color and icon.
    pub status: Status,
    /// The color that tints the notification's background, which has none unless set.
    pub color: Option<Color>,
    /// The icon beside the title, instead of the status's.
    pub icon: Option<Icon>,
    /// The icon's color, which defaults to the status's.
    pub icon_color: Option<Color>,
    /// How long the toast shows, which defaults to the renderer's.
    pub duration: Option<NotificationDuration>,
    /// The links under the body, such as "View" for the record that the notification is about.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub actions: Vec<Action>,
    /// The drawings of the icons that the notification names, when it arrives on its own rather than in
    /// a list, which carries its notifications'.
    #[serde(default, skip_serializing_if = "IconNodes::is_empty")]
    pub icon_nodes: IconNodes,
    /// The ID of the request that failed on the server, which each line that it wrote to the server's log has.
    pub request_id: Option<String>,
}

/// How a [`Notification`] is shown: its color and icon.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    /// Something went well.
    Success,
    /// Something needs care.
    Warning,
    /// Something failed.
    Danger,
    /// Something to know.
    Info,
}

/// Where the toasts show: on the top or the bottom edge of the page, at its start, its center or its
/// end, which follow the writing direction.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum NotificationsPosition {
    /// The top edge, at its start.
    TopStart,
    /// The top edge, in its center.
    TopCenter,
    /// The top edge, at its end.
    TopEnd,
    /// The bottom edge, at its start.
    BottomStart,
    /// The bottom edge, in its center.
    BottomCenter,
    /// The bottom edge, at its end.
    #[default]
    BottomEnd,
}

impl NotificationsPosition {
    /// Whether this is the bottom end, where the toasts show unless the panel moves them.
    pub fn is_bottom_end(&self) -> bool {
        *self == Self::BottomEnd
    }
}

/// Where the bell that opens the users' notifications sits: in the header, or in the sidebar.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DatabaseNotificationsPosition {
    /// The header above the page's content.
    #[default]
    Topbar,
    /// The sidebar, above the user menu.
    Sidebar,
}

impl DatabaseNotificationsPosition {
    /// Whether this is the header, where the bell sits unless the panel moves it.
    pub fn is_topbar(&self) -> bool {
        *self == Self::Topbar
    }
}

/// How long a toast shows: a number of milliseconds, or `"persistent"` until the user dismisses it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotificationDuration {
    /// That many milliseconds.
    Milliseconds(u64),
    /// Until the user dismisses it.
    Persistent,
}

impl Serialize for NotificationDuration {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Milliseconds(milliseconds) => serializer.serialize_u64(*milliseconds),
            Self::Persistent => serializer.serialize_str("persistent"),
        }
    }
}

impl<'de> Deserialize<'de> for NotificationDuration {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let duration = Value::deserialize(deserializer)?;
        match &duration {
            Value::String(persistent) if persistent == "persistent" => return Ok(Self::Persistent),
            Value::Number(milliseconds) => {
                if let Some(milliseconds) = milliseconds.as_u64() {
                    return Ok(Self::Milliseconds(milliseconds));
                }
            }
            _ => {}
        }
        Err(de::Error::custom(format_args!(
            "invalid duration {duration}, expected milliseconds or \"persistent\""
        )))
    }
}

/// A notification that a user keeps in their notifications until they remove it.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DatabaseNotification {
    /// The notification's key.
    pub id: String,
    /// What the notification says.
    pub notification: Notification,
    /// When the user read it, as an RFC 3339 timestamp, or none while it is unread.
    pub read_at: Option<String>,
    /// When it was sent, as an RFC 3339 timestamp.
    pub created_at: String,
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    use crate::tests::round_trip;

    #[test]
    fn a_duration_is_milliseconds_or_persistent() {
        assert_eq!(round_trip(NotificationDuration::Milliseconds(6000)), json!(6000));
        assert_eq!(round_trip(NotificationDuration::Persistent), json!("persistent"));
        for invalid in [json!("forever"), json!(-1), json!(1.5), json!(null)] {
            assert!(serde_json::from_value::<NotificationDuration>(invalid).is_err());
        }
    }
}
