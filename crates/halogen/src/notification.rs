mod action;

use std::time::Duration;

use laravel::inertia;
use laravel::notification::{self, Receives};

pub use self::action::NotificationAction;
use crate::database_notifications::Database;
use crate::schema::{self, NotificationDuration, Status};
use crate::url::is_safe_url;
use crate::{Color, Icon};

/// A message for the user: a toast on the page that the response leads to, such as after a save
/// that redirects, or a notification that they keep in their notifications:
///
/// ```ignore
/// Notification::new("Saved.").status(Status::Success).send()?;
/// Ok(Redirect::back())
/// ```
///
/// ```ignore
/// Notification::new("Export ready")
///     .icon(Icon::Download)
///     .actions([NotificationAction::new("Download").url(export.url())])
///     .send_to_database(&user)
///     .await?;
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct Notification(schema::Notification);

impl Notification {
    /// A notification with the `Info` status until [`status`](Self::status) sets another.
    pub fn new(title: impl Into<String>) -> Self {
        Self(schema::Notification {
            title: title.into(),
            body: None,
            status: Status::Info,
            icon: None,
            icon_color: None,
            duration: None,
            actions: Vec::new(),
        })
    }

    /// Text shown below the title.
    pub fn body(mut self, body: impl Into<String>) -> Self {
        self.0.body = Some(body.into());
        self
    }

    /// How the notification shows: its color and icon.
    pub fn status(mut self, status: Status) -> Self {
        self.0.status = status;
        self
    }

    /// The icon beside the title, instead of the status's.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.0.icon = Some(icon);
        self
    }

    /// The icon's color, which defaults to the status's.
    pub fn icon_color(mut self, color: Color) -> Self {
        self.0.icon_color = Some(color);
        self
    }

    /// How long the toast shows before it closes on its own.
    pub fn duration(mut self, duration: Duration) -> Self {
        let milliseconds = u64::try_from(duration.as_millis()).unwrap_or(u64::MAX);
        self.0.duration = Some(NotificationDuration::Milliseconds(milliseconds));
        self
    }

    /// Shows the toast until the user dismisses it.
    pub fn persistent(mut self) -> Self {
        self.0.duration = Some(NotificationDuration::Persistent);
        self
    }

    /// The links under the body.
    pub fn actions(mut self, actions: impl IntoIterator<Item = NotificationAction>) -> Self {
        self.0.actions = actions.into_iter().map(NotificationAction::into_schema).collect();
        self
    }

    /// Flashes the notification as the `toast` of the next page.
    ///
    /// # Errors
    ///
    /// Fails, and flashes nothing, when an action's URL has a scheme other than `http`, `https`,
    /// `mailto` or `tel`.
    pub fn send(self) -> laravel::Result<()> {
        check(&self.0)?;
        inertia::flash("toast", self.0)
    }

    /// Stores the notification in the user's notifications at once, through the panel's
    /// [`Database`] channel. `notification::to(&users).queue(notification)` stores it from the
    /// queue instead, once the current database transaction commits.
    ///
    /// # Errors
    ///
    /// Fails, and stores nothing, when an action's URL has a scheme other than `http`, `https`,
    /// `mailto` or `tel`, or when the store fails.
    pub async fn send_to_database<N: Receives<Database> + Sync>(self, user: &N) -> laravel::Result<()> {
        notification::to::<N>(user).send(self).await
    }
}

/// A notification titled by the text, as `ActionResult::success("Published.")` takes it.
impl From<&str> for Notification {
    fn from(title: &str) -> Self {
        Self::new(title)
    }
}

/// A notification titled by the text, as `ActionResult::success(format!(..))` takes it.
impl From<String> for Notification {
    fn from(title: String) -> Self {
        Self::new(title)
    }
}

impl From<Notification> for schema::Notification {
    fn from(notification: Notification) -> Self {
        notification.0
    }
}

/// Fails when one of the notification's actions has a URL that a notification may not open, such as
/// `javascript:alert(1)`, which could run script in the panel.
pub(crate) fn check(notification: &schema::Notification) -> laravel::Result<()> {
    let unsafe_url = notification.actions.iter().find_map(|action| {
        action
            .url
            .as_deref()
            .filter(|url| !is_safe_url(url))
            .map(|url| (action, url))
    });
    match unsafe_url {
        Some((action, url)) => Err(laravel::Error::msg(format!(
            "the `{}` action of the notification `{}` opens `{url}`: a notification's action opens a relative \
             URL, or one whose scheme is `http`, `https`, `mailto` or `tel`",
            action.name, notification.title,
        ))),
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn builds_the_toast_of_the_next_page() {
        let notification = Notification::new("Deleted 0.")
            .body("Nothing matched.")
            .status(Status::Danger);
        assert_eq!(
            serde_json::to_value(schema::Notification::from(notification)).unwrap(),
            json!({ "title": "Deleted 0.", "body": "Nothing matched.", "status": "danger" })
        );
        assert_eq!(Notification::new("Hi").0.status, Status::Info);
    }

    #[test]
    fn carries_its_icon_duration_and_actions() {
        let notification = Notification::new("Export ready")
            .icon(Icon::Download)
            .icon_color(Color::Success)
            .duration(Duration::from_secs(10))
            .actions([NotificationAction::new("Download").url("/exports/1")]);
        let json = serde_json::to_value(schema::Notification::from(notification.clone())).unwrap();
        assert_eq!(json["icon"], json!("download"));
        assert_eq!(json["iconColor"], json!("success"));
        assert_eq!(json["duration"], json!(10_000));
        assert_eq!(json["actions"][0]["url"], json!("/exports/1"));
        assert_eq!(
            notification.persistent().0.duration,
            Some(NotificationDuration::Persistent)
        );
    }

    #[test]
    fn an_action_url_outside_the_allowed_schemes_fails_the_send() {
        let safe = Notification::new("Ready").actions([
            NotificationAction::new("Open").url("/admin/posts/1"),
            NotificationAction::new("Mail").url("mailto:ann@example.com"),
            NotificationAction::new("Close"),
        ]);
        assert!(check(&safe.0).is_ok());
        for url in ["javascript:alert(1)", "JavaScript:x", "data:text/html,x"] {
            let notification = Notification::new("Ready").actions([NotificationAction::new("Open").url(url)]);
            let error = check(&notification.0).unwrap_err().to_string();
            assert!(
                error.contains(&format!("`open` action of the notification `Ready` opens `{url}`")),
                "{error}"
            );
        }
    }
}
