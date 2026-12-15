//! How the panel tells of a failed request: a toast that keeps the page, as Filament's error
//! notifications do, rather than an error page or Inertia's error dialog.

use std::collections::BTreeMap;

use laravel::http::StatusCode;

use crate::Notification;
use crate::i18n::Label;
use crate::schema::{self, Status};

/// The panel's error notifications: on unless
/// [`without_error_notifications`](Panel::without_error_notifications), with the wording that
/// [`error_notification`](Panel::error_notification) gives a status.
#[derive(Debug, Clone)]
pub(crate) struct ErrorNotifications {
    pub(crate) enabled: bool,
    /// The title and the body of each status's toast.
    pub(crate) statuses: BTreeMap<u16, (Label, Label)>,
}

impl Default for ErrorNotifications {
    fn default() -> Self {
        Self {
            enabled: true,
            statuses: BTreeMap::new(),
        }
    }
}

impl ErrorNotifications {
    pub(crate) fn is_enabled(&self) -> bool {
        self.enabled
    }

    /// The panel's own wording in the request's locale, by status, which the renderer uses for the
    /// requests that fail outside a page.
    pub(crate) fn statuses(&self) -> BTreeMap<u16, schema::ErrorNotification> {
        self.statuses
            .iter()
            .map(|(status, (title, body))| {
                let worded = schema::ErrorNotification {
                    title: title.text(),
                    body: Some(body.text()),
                };
                (*status, worded)
            })
            .collect()
    }

    /// The danger toast of a request that failed with `status`: the panel's wording of the status, or
    /// else `title`. None when the panel has no error notifications, so that the failure renders as it
    /// would without the panel.
    pub(crate) fn toast(&self, status: StatusCode, title: impl FnOnce() -> String) -> Option<Notification> {
        if !self.enabled {
            return None;
        }
        let toast = match self.statuses.get(&status.as_u16()) {
            Some((title, body)) => Notification::new(title.text()).body(body.clone()),
            None => Notification::new(title()),
        };
        Some(toast.status(Status::Danger))
    }

    /// The danger toast of a request that failed with a message of its own for the user, such as a
    /// policy's denial or `laravel::abort_with(409, "..")`, which no wording of the panel replaces.
    /// None when the panel has no error notifications.
    pub(crate) fn message(&self, message: String) -> Option<Notification> {
        self.enabled.then(|| Notification::new(message).status(Status::Danger))
    }
}

/// What a developer reads of a server error under `APP_DEBUG`: its message and where it originated,
/// as `src/admin/resources/posts.rs:120:9`, in place of the toast's body, which would hide the cause
/// in the log. A production toast never carries it, since the message may name a table, a query or a
/// value.
pub(crate) fn debug_detail(error: &laravel::Error, debug: bool) -> Option<String> {
    if !debug {
        return None;
    }
    Some(match error.location() {
        Some(location) => format!(
            "{error} ({}:{}:{})",
            location.file(),
            location.line(),
            location.column()
        ),
        None => error.to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::TestCatalog;

    #[test]
    fn a_status_takes_the_panels_wording_or_else_halogens() {
        let mut notifications = ErrorNotifications::default();
        notifications
            .statuses
            .insert(413, ("Too large to save".into(), "Attach files under 16 MB.".into()));
        let worded: schema::Notification = notifications
            .toast(StatusCode::PAYLOAD_TOO_LARGE, || "unused".into())
            .unwrap()
            .into();
        assert_eq!(worded.title, "Too large to save");
        assert_eq!(worded.body.as_deref(), Some("Attach files under 16 MB."));
        assert_eq!(worded.status, Status::Danger);
        let own: schema::Notification = notifications
            .toast(StatusCode::NOT_FOUND, || "Gone".into())
            .unwrap()
            .into();
        assert_eq!((own.title.as_str(), own.body), ("Gone", None));
    }

    #[test]
    fn a_status_may_be_worded_by_a_catalogs_keys() {
        let mut notifications = ErrorNotifications::default();
        notifications.statuses.insert(
            404,
            (TestCatalog::Calendar.into(), "Someone deleted the meetup.".into()),
        );
        let worded = &notifications.statuses()[&404];
        assert_eq!(
            (worded.title.as_str(), worded.body.as_deref()),
            ("Calendar", Some("Someone deleted the meetup."))
        );
    }

    #[test]
    fn a_debug_toast_tells_the_errors_message_and_where_it_originated() {
        let error = laravel::Error::msg("relation \"products\" does not exist");
        assert_eq!(debug_detail(&error, false), None);
        let detail = debug_detail(&error, true).unwrap();
        assert!(
            detail.starts_with("relation \"products\" does not exist (") && detail.contains("errors.rs:"),
            "{detail}"
        );
    }

    #[test]
    fn without_error_notifications_nothing_is_toasted() {
        let notifications = ErrorNotifications {
            enabled: false,
            ..ErrorNotifications::default()
        };
        assert!(notifications.toast(StatusCode::NOT_FOUND, || "Gone".into()).is_none());
    }
}
