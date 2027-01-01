mod action;

use laravel::auth::Authenticatable;
use laravel::broadcast;
use laravel::notification::{self, Receives};
use laravel::str::Str;
use laravel::time::ExactDuration;
use laravel::{context, inertia};
use pulldown_cmark::{Options, Parser};

pub use self::action::NotificationAction;
use crate::database_notifications::Database;
use crate::form::sanitize_html;
use crate::i18n::{self, Label};
use crate::icon_nodes;
use crate::schema::{self, NotificationDuration, Status};
use crate::url::{is_safe_url, is_web_url};
use crate::{Color, Icon, PanelUser};

const TOASTS: &str = "halogen.toasts";

/// A message for the user: a toast on the page that the response leads to, such as after a save
/// that redirects, or a notification that they keep in their notifications:
///
/// ```ignore
/// Notification::new("Saved").status(Status::Success).send()?;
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
#[derive(Debug, Clone)]
pub struct Notification {
    toast: schema::Notification,
    // The words, which wait until the notification is sent, for the locale that it is sent in.
    title: Label,
    body: Option<Label>,
    actions: Vec<WordedAction>,
}

type WordedAction = (schema::Action, Option<Label>, Option<Label>);

impl Notification {
    /// A notification with the `Info` status until [`status`](Self::status) sets another, whose title reads in
    /// the locale that the notification is sent in.
    pub fn new(title: impl Into<Label>) -> Self {
        Self {
            toast: schema::Notification {
                title: String::new(),
                body: None,
                body_html: None,
                status: Status::Info,
                color: None,
                icon: None,
                icon_color: None,
                duration: None,
                actions: Vec::new(),
                icon_nodes: schema::IconNodes::new(),
                request_id: None,
            },
            title: title.into(),
            body: None,
            actions: Vec::new(),
        }
    }

    // The toast of what a write did to a record: `message`, which starts a sentence, over the record's title.
    pub(crate) fn about(message: String, title: Option<String>) -> Self {
        let toast = Self::new(message.upper_first()).status(Status::Success);
        match title.filter(|title| !title.is_empty()) {
            Some(title) => toast.body(title),
            None => toast,
        }
    }

    /// Text shown below the title, as it is written, and reads in the locale that the
    /// notification is sent in.
    pub fn body(mut self, body: impl Into<Label>) -> Self {
        self.body = Some(body.into());
        self.toast.body_html = None;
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
        self.toast.body_html = Some(sanitize_html(&html));
        self.body = None;
        self
    }

    /// How the notification shows: its color and icon.
    pub fn status(mut self, status: Status) -> Self {
        self.toast.status = status;
        self
    }

    /// Tints the notification's background with `color`, which it has none of by default.
    pub fn color(mut self, color: Color) -> Self {
        self.toast.color = Some(color);
        self
    }

    /// The icon beside the title, instead of the status's.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.toast.icon = Some(icon);
        self
    }

    /// The icon's color, which defaults to the status's.
    pub fn icon_color(mut self, color: Color) -> Self {
        self.toast.icon_color = Some(color);
        self
    }

    /// How long the toast shows before it closes on its own.
    pub fn duration(mut self, duration: impl Into<ExactDuration>) -> Self {
        let duration = *duration.into();
        let milliseconds = u64::try_from(duration.as_millis()).unwrap_or(u64::MAX);
        self.toast.duration = Some(NotificationDuration::Milliseconds(milliseconds));
        self
    }

    /// Shows the toast until the user dismisses it.
    pub fn persistent(mut self) -> Self {
        self.toast.duration = Some(NotificationDuration::Persistent);
        self
    }

    /// The actions under the body: links, and runs of record actions.
    pub fn actions(mut self, actions: impl IntoIterator<Item = NotificationAction>) -> Self {
        self.actions = actions.into_iter().map(NotificationAction::into_parts).collect();
        self
    }

    pub(crate) fn request_id(mut self, id: Option<String>) -> Self {
        self.toast.request_id = id;
        self
    }

    pub(crate) fn action(mut self, action: NotificationAction) -> Self {
        self.actions.push(action.into_parts());
        self
    }

    pub(crate) fn is_danger(&self) -> bool {
        self.toast.status == Status::Danger
    }

    /// The notification as `locale` words it.
    pub(crate) fn in_locale(&self, locale: &str) -> schema::Notification {
        schema::Notification {
            title: self.title.text_in(locale),
            body: self.body.as_ref().map(|body| body.text_in(locale)),
            actions: self.actions.iter().map(|action| worded(action, locale)).collect(),
            ..self.toast.clone()
        }
    }

    // The notification with its labels' words in `locale`, which any locale then reads.
    fn worded_in(self, locale: &str) -> Self {
        let words = |label: Label| label.translated_in(locale);
        Self {
            title: words(self.title),
            body: self.body.map(words),
            actions: self
                .actions
                .into_iter()
                .map(|(action, label, tooltip)| (action, label.map(words), tooltip.map(words)))
                .collect(),
            toast: self.toast,
        }
    }

    /// Shows the notification as a toast on the next page, in the request's locale, beside the toasts that the
    /// request sent before it, such as a hook's toast beside the save's "Created". The request's toasts are flashed
    /// together as `toasts`, in the order they were sent.
    ///
    /// Outside a request that leads to a page, such as in an import's job, which runs the resource's
    /// write hooks for each row, no page shows the toast, and it does nothing.
    ///
    /// # Errors
    ///
    /// Fails, and flashes nothing, when an action's URL has a scheme other than `http`, `https`,
    /// `mailto` or `tel`.
    pub fn send(self) -> laravel::Result<()> {
        let toast = self.in_locale(&i18n::locale());
        check(&toast)?;
        let mut toasts: Vec<schema::Notification> = context::get_hidden(TOASTS).unwrap_or_default();
        toasts.push(toast);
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
    /// [`Database`] channel, in the user's locale: the one that the current panel's
    /// [`preferred_locale_with`](crate::Panel::preferred_locale_with) gives them, or else the one that their
    /// [`Receives::preferred_locale`] does, or else the current request's.
    /// [`queue_to_database`](Self::queue_to_database) stores it from the queue instead.
    ///
    /// # Errors
    ///
    /// Fails, and stores nothing, when an action's URL has a scheme other than `http`, `https`,
    /// `mailto` or `tel`, or when the store fails.
    pub async fn send_to_database<N: Receives<Database> + PanelUser + Sync>(self, user: &N) -> laravel::Result<()> {
        let locale = recipient_locale(user, user.preferred_locale()).await;
        notification::to::<N>(user).send(self.worded_in(&locale)).await
    }

    /// Queues the notification for each of `users`, as `notification::to(&users).queue(..)` does, in each one's
    /// locale as [`send_to_database`](Self::send_to_database) picks it, and stores it from the queue once the
    /// current database transaction commits.
    ///
    /// # Errors
    ///
    /// Fails when an action's URL has a scheme other than `http`, `https`, `mailto` or `tel`, or when the queue fails.
    pub async fn queue_to_database<N: Receives<Database> + PanelUser + Sync>(self, users: &[N]) -> laravel::Result<()> {
        check(&self.in_locale(&i18n::locale()))?;
        for user in users {
            let locale = recipient_locale(user, user.preferred_locale()).await;
            notification::to::<N>(user)
                .queue(self.clone().worded_in(&locale))
                .await?;
        }
        Ok(())
    }

    /// Shows the notification as a toast in each page of a panel that `user` has open, in every
    /// panel that [broadcasts](crate::Panel::broadcasting), and refreshes the count of their unread
    /// notifications, as Filament's `broadcast`, in the locale that the current panel's
    /// [`preferred_locale_with`](crate::Panel::preferred_locale_with) gives them, or else the current
    /// request's. It goes on the user's private channel, `halogen-user.{key}`, or
    /// `halogen-user.{type}.{key}` when the application's panels have two user types, through the
    /// application's default broadcast connection and its queue,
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
    pub async fn broadcast<N: PanelUser>(self, user: &N) -> laravel::Result<()> {
        let mut toast = self.in_locale(&recipient_locale(user, None).await);
        check(&toast)?;
        toast.icon_nodes = icon_nodes::of(&toast);
        let channel = crate::broadcast::user_channel::<N>(&serde_json::to_value(user.auth_id())?).await;
        broadcast::private(channel)
            .send(crate::broadcast::NOTIFICATION_EVENT, toast)
            .await
    }
}

// What the panel that the request or the job is in gives `user`, as PHP's `HasLocalePreference` does, or else
// `preferred`, the user's own, or else the current locale.
pub(crate) async fn recipient_locale<N: Authenticatable>(user: &N, preferred: Option<String>) -> String {
    let Ok(panel) = crate::panel::current::<N>().await else {
        return preferred.unwrap_or_else(i18n::locale);
    };
    panel
        .localization
        .preferred_locale(user, preferred)
        .unwrap_or_else(i18n::locale)
}

fn worded((action, label, tooltip): &WordedAction, locale: &str) -> schema::Action {
    schema::Action {
        label: label.as_ref().map(|label| label.text_in(locale)).unwrap_or_default(),
        tooltip: tooltip.as_ref().map(|tooltip| tooltip.text_in(locale)),
        ..action.clone()
    }
}

impl PartialEq for Notification {
    fn eq(&self, other: &Self) -> bool {
        let locale = i18n::locale();
        self.in_locale(&locale) == other.in_locale(&locale)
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

/// A notification titled by a label, as `ActionResult::success(Label::count(..))` takes it.
impl From<Label> for Notification {
    fn from(title: Label) -> Self {
        Self::new(title)
    }
}

/// The notification in the current request's locale.
impl From<Notification> for schema::Notification {
    fn from(notification: Notification) -> Self {
        notification.in_locale(&i18n::locale())
    }
}

// A URL such as `javascript:alert(1)` could run script in the panel.
pub(crate) fn check(notification: &schema::Notification) -> laravel::Result<()> {
    for action in &notification.actions {
        if let Some(url) = action.url.as_deref().filter(|url| !is_safe_url(url)) {
            return Err(laravel::Error::msg(format!(
                "the `{}` action of the notification `{}` opens `{url}`: a notification's action opens a relative \
                 URL, or one whose scheme is `http`, `https`, `mailto` or `tel`",
                action.name, notification.title,
            )));
        }
        if let Some(url) = action.run_url.as_deref().filter(|url| !is_web_url(url)) {
            return Err(laravel::Error::msg(format!(
                "the `{}` action of the notification `{}` runs at `{url}`: a notification's action runs at a relative \
                 URL, or one whose scheme is `http` or `https`",
                action.name, notification.title,
            )));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use serde_json::json;

    use super::*;
    use crate::i18n::tests::localized;

    #[test]
    fn builds_the_toast_of_the_next_page() {
        let notification = Notification::new("Deleted 0")
            .body("Nothing matched.")
            .status(Status::Danger)
            .color(Color::Danger);
        assert_eq!(
            serde_json::to_value(schema::Notification::from(notification)).unwrap(),
            json!({ "title": "Deleted 0", "body": "Nothing matched.", "status": "danger", "color": "danger" })
        );
        assert_eq!(Notification::new("Hi").toast.status, Status::Info);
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
            notification.persistent().toast.duration,
            Some(NotificationDuration::Persistent)
        );
    }

    #[test]
    fn a_markdown_body_renders_on_the_server_and_keeps_only_safe_html() {
        let notification = Notification::new("Rescheduled").markdown_body(
            "**Rust 2027** moves to *Friday*. [Calendar](/admin/calendar) \
             [x](javascript:alert(1)) <script>alert(1)</script><img src=x onerror=alert(1)>",
        );
        let html = notification.toast.body_html.as_deref().unwrap();
        assert!(
            html.starts_with("<p><strong>Rust 2027</strong> moves to <em>Friday</em>."),
            "{html}"
        );
        assert!(
            html.contains(r#"<a href="/admin/calendar" rel="noopener noreferrer">Calendar</a>"#),
            "{html}"
        );
        for unsafe_part in ["javascript:", "<script", "onerror"] {
            assert!(!html.contains(unsafe_part), "{html}");
        }
        assert_eq!(notification.body.as_ref().map(Label::text), None);
        // A plain body replaces the Markdown one, as the last call wins.
        assert_eq!(notification.body("Plain").toast.body_html, None);
    }

    #[laravel::test(app = localized)]
    fn a_notification_reads_in_the_locale_that_it_is_sent_in(_app: laravel::Application) {
        let notification = Notification::new("Calendar")
            .body(Label::count(
                2,
                ":count meetup at :venue",
                ":count meetups at :venue",
                &[("venue", &"Hanoi")],
            ))
            .actions([
                NotificationAction::new("Open").label("Calendar").url("/admin/calendar"),
                NotificationAction::new("Calendar").url("/admin/calendar"),
            ]);
        let english = notification.in_locale("en");
        assert_eq!(
            (
                english.title.as_str(),
                english.body.as_deref(),
                english.actions[0].label.as_str()
            ),
            ("Calendar", Some("2 meetups at Hanoi"), "Calendar")
        );
        // An action is named by its English words.
        let vietnamese = notification.in_locale("vi");
        assert_eq!(vietnamese.actions[1].name, "calendar");
        assert_eq!(vietnamese.actions[1].label, vietnamese.title);
        let worded = notification.clone().worded_in("vi");
        assert_eq!(worded.in_locale("en"), worded.in_locale("vi"));
        assert_eq!(worded.in_locale("en"), notification.in_locale("vi"));
        assert_ne!(notification.in_locale("vi").title, "Calendar");
    }

    #[laravel::test(app = localized)]
    async fn a_user_reads_a_notification_in_the_locale_that_they_prefer(_app: laravel::Application) {
        let user = crate::testing::FixtureUser::new(1, "Lan");
        assert_eq!(recipient_locale(&user, Some("vi".to_owned())).await, "vi");
        assert_eq!(recipient_locale(&user, None).await, "en");
    }

    #[test]
    fn an_action_url_outside_the_allowed_schemes_fails_the_send() {
        let safe = Notification::new("Ready").actions([
            NotificationAction::new("Open").url("/admin/posts/1"),
            NotificationAction::new("Mail").url("mailto:ann@example.com"),
            NotificationAction::new("Close").close(),
        ]);
        assert!(check(&safe.in_locale("en")).is_ok());
        for url in ["javascript:alert(1)", "JavaScript:x", "data:text/html,x"] {
            let notification = Notification::new("Ready").actions([NotificationAction::new("Open").url(url)]);
            let error = check(&notification.in_locale("en")).unwrap_err().to_string();
            assert!(
                error.contains(&format!("`open` action of the notification `Ready` opens `{url}`")),
                "{error}"
            );
        }
    }

    #[test]
    fn an_action_that_runs_at_another_scheme_than_http_fails_the_send() {
        let running = |url: &str| {
            let mut notification = Notification::new("Ready")
                .actions([NotificationAction::new("Undo")])
                .in_locale("en");
            notification.actions[0].run_url = Some(url.to_owned());
            check(&notification)
        };
        for url in ["/admin/posts/actions/undo", "https://example.com/undo"] {
            assert!(running(url).is_ok(), "{url}");
        }
        for url in ["mailto:ann@example.com", "javascript:x"] {
            let error = running(url).unwrap_err().to_string();
            assert!(
                error.contains(&format!("`undo` action of the notification `Ready` runs at `{url}`")),
                "{error}"
            );
        }
    }
}
