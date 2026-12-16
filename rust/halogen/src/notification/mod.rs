mod action;

use laravel::auth::Authenticatable;
use laravel::broadcast;
use laravel::notification::{self, Receives};
use laravel::time::ZonedDateTimeArithmetic;
use laravel::{context, inertia};
use pulldown_cmark::{Options, Parser};

pub use self::action::NotificationAction;
use crate::database_notifications::Database;
use crate::form::sanitize_html;
use crate::i18n::Label;
use crate::icon_nodes;
use crate::schema::{self, NotificationDuration, Status};
use crate::url::is_safe_url;
use crate::{Color, Icon};

const TOASTS: &str = "halogen.toasts";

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
            body_html: None,
            status: Status::Info,
            color: None,
            icon: None,
            icon_color: None,
            duration: None,
            actions: Vec::new(),
            icon_nodes: schema::IconNodes::new(),
        })
    }

    /// Text shown below the title, as it is written: words, or a catalog's key in the locale of the
    /// request that builds the notification.
    pub fn body(mut self, body: impl Into<Label>) -> Self {
        self.0.body = Some(body.into().text());
        self.0.body_html = None;
        self
    }

    /// Markdown shown below the title, with GitHub's tables and strikethrough, such as
    /// `"**Hello** moves to Friday."`. It renders into HTML on the server, which keeps only the
    /// elements and the link schemes that a rich editor's content keeps, so a body built from what
    /// users wrote can't run script in the panel.
    pub fn markdown_body(mut self, markdown: &str) -> Self {
        let mut html = String::new();
        let options = Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH;
        pulldown_cmark::html::push_html(&mut html, Parser::new_ext(markdown, options));
        self.0.body_html = Some(sanitize_html(&html));
        self.0.body = None;
        self
    }

    /// How the notification shows: its color and icon.
    pub fn status(mut self, status: Status) -> Self {
        self.0.status = status;
        self
    }

    /// Tints the notification's background with `color`, which it has none of by default.
    pub fn color(mut self, color: Color) -> Self {
        self.0.color = Some(color);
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
    pub fn duration(mut self, duration: impl Into<ZonedDateTimeArithmetic>) -> Self {
        let duration = crate::time::exact(duration);
        let milliseconds = u64::try_from(duration.as_millis()).unwrap_or(u64::MAX);
        self.0.duration = Some(NotificationDuration::Milliseconds(milliseconds));
        self
    }

    /// Shows the toast until the user dismisses it.
    pub fn persistent(mut self) -> Self {
        self.0.duration = Some(NotificationDuration::Persistent);
        self
    }

    /// The actions under the body: links, and runs of record actions.
    pub fn actions(mut self, actions: impl IntoIterator<Item = NotificationAction>) -> Self {
        self.0.actions = actions.into_iter().map(NotificationAction::into_schema).collect();
        self
    }

    pub(crate) fn action(mut self, action: NotificationAction) -> Self {
        self.0.actions.push(action.into_schema());
        self
    }

    /// Shows the notification as a toast on the next page, beside the toasts that the request sent
    /// before it, such as a hook's toast beside the save's "Created.". The request's toasts are
    /// flashed together as `toasts`, in the order they were sent.
    ///
    /// Outside a request that leads to a page, such as in an import's job, which runs the resource's
    /// write hooks for each row, no page shows the toast, and it does nothing.
    ///
    /// # Errors
    ///
    /// Fails, and flashes nothing, when an action's URL has a scheme other than `http`, `https`,
    /// `mailto` or `tel`.
    pub fn send(self) -> laravel::Result<()> {
        check(&self.0)?;
        let mut toasts: Vec<schema::Notification> = context::get_hidden(TOASTS).unwrap_or_default();
        toasts.push(self.0);
        // Flashing fails only without Inertia's middleware, where no page follows.
        if inertia::flash("toasts", &toasts).is_ok() {
            let icon_nodes = icon_nodes::of(&toasts);
            if !icon_nodes.is_empty() {
                inertia::flash("iconNodes", icon_nodes)?;
            }
            context::add_hidden(TOASTS, toasts);
        }
        Ok(())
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

    /// Shows the notification as a toast in each page of a panel that `user` has open, in every
    /// panel that [broadcasts](crate::Panel::broadcasting), and refreshes the count of their unread
    /// notifications, as Filament's `broadcast`. It goes on the user's private channel,
    /// `halogen-user.{key}`, through the application's default broadcast connection and its queue,
    /// so a page that is closed misses it: [`send_to_database`](Self::send_to_database) keeps it for
    /// them too.
    ///
    /// ```ignore
    /// let published = Notification::new("Published").status(Status::Success);
    /// published.clone().send_to_database(&author).await?;
    /// published.broadcast(&author).await?;
    /// ```
    ///
    /// # Errors
    ///
    /// Fails, and broadcasts nothing, when an action's URL has a scheme other than `http`, `https`,
    /// `mailto` or `tel`, or when the broadcast connection isn't configured or the queue fails.
    pub async fn broadcast<N: Authenticatable>(mut self, user: &N) -> laravel::Result<()> {
        check(&self.0)?;
        self.0.icon_nodes = icon_nodes::of(&self.0);
        let channel = crate::broadcast::user_channel(&serde_json::to_value(user.auth_id())?);
        broadcast::private(channel)
            .send(crate::broadcast::NOTIFICATION_EVENT, self.0)
            .await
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

// A URL such as `javascript:alert(1)` could run script in the panel.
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
    use std::time::Duration;

    use serde_json::json;

    use super::*;

    #[test]
    fn builds_the_toast_of_the_next_page() {
        let notification = Notification::new("Deleted 0.")
            .body("Nothing matched.")
            .status(Status::Danger)
            .color(Color::Danger);
        assert_eq!(
            serde_json::to_value(schema::Notification::from(notification)).unwrap(),
            json!({ "title": "Deleted 0.", "body": "Nothing matched.", "status": "danger", "color": "danger" })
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
    fn a_markdown_body_renders_on_the_server_and_keeps_only_safe_html() {
        let notification = Notification::new("Rescheduled").markdown_body(
            "**Rust 2027** moves to *Friday*. [Calendar](/admin/calendar) \
             [x](javascript:alert(1)) <script>alert(1)</script><img src=x onerror=alert(1)>",
        );
        let html = notification.0.body_html.as_deref().unwrap();
        assert!(
            html.starts_with("<p><strong>Rust 2027</strong> moves to <em>Friday</em>."),
            "{html}"
        );
        assert!(
            html.contains(r#"<a href="/admin/calendar" rel="noopener noreferrer nofollow">Calendar</a>"#),
            "{html}"
        );
        for unsafe_part in ["javascript:", "<script", "onerror"] {
            assert!(!html.contains(unsafe_part), "{html}");
        }
        assert_eq!(notification.0.body, None);
        // A plain body replaces the Markdown one, as the last call wins.
        assert_eq!(notification.body("Plain").0.body_html, None);
    }

    #[test]
    fn an_action_url_outside_the_allowed_schemes_fails_the_send() {
        let safe = Notification::new("Ready").actions([
            NotificationAction::new("Open").url("/admin/posts/1"),
            NotificationAction::new("Mail").url("mailto:ann@example.com"),
            NotificationAction::new("Close").close(),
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
