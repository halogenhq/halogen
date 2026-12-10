//! How the panel tells of a failed request: a toast that keeps the page, as Filament's error
//! notifications do, rather than an error page or Inertia's error dialog.

use std::collections::BTreeMap;

use laravel::http::StatusCode;

use crate::http::PanelUser;
use crate::schema::{self, Status};
use crate::{Notification, Panel, PanelId};

/// The panel's error notifications: on unless
/// [`without_error_notifications`](Panel::without_error_notifications), with the wording that
/// [`error_notification`](Panel::error_notification) gives a status.
#[derive(Debug, Clone)]
pub(crate) struct ErrorNotifications {
    enabled: bool,
    statuses: BTreeMap<u16, schema::ErrorNotification>,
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

    /// The panel's own wording, by status, which the renderer uses for the requests that fail outside
    /// a page.
    pub(crate) fn statuses(&self) -> &BTreeMap<u16, schema::ErrorNotification> {
        &self.statuses
    }

    /// The danger toast of a request that failed with `status`: the panel's wording of the status, or
    /// else `title`. None when the panel has no error notifications, so that the failure renders as it
    /// would without the panel.
    pub(crate) fn toast(&self, status: StatusCode, title: impl FnOnce() -> String) -> Option<Notification> {
        if !self.enabled {
            return None;
        }
        let toast = match self.statuses.get(&status.as_u16()) {
            Some(schema::ErrorNotification { title, body }) => {
                let toast = Notification::new(title);
                match body {
                    Some(body) => toast.body(body),
                    None => toast,
                }
            }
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

impl<U: PanelUser, I: PanelId> Panel<U, I> {
    /// Words the toast of a request that fails with `status`, in place of Halogen's own, as
    /// Filament's `registerErrorNotification` does:
    ///
    /// ```ignore
    /// Panel::new(AdminPolicy::view_panel).error_notification(
    ///     StatusCode::PAYLOAD_TOO_LARGE,
    ///     "Too large to save",
    ///     "Attach files under 16 MB.",
    /// )
    /// ```
    ///
    /// A failed save shows the toast and keeps its form, and so does a request that the server refused
    /// before the panel saw it, such as a body over the limit (`413`), a method the route doesn't take
    /// (`405`) or a timeout (`503`). An error with a message of its own for the user, such as a
    /// policy's denial or `laravel::abort_with(409, "..")`, keeps it.
    ///
    /// The panel fails to boot when `status` isn't an error, or is `422`, whose fields show their own
    /// errors.
    pub fn error_notification(mut self, status: StatusCode, title: &str, body: &str) -> Self {
        if !(status.is_client_error() || status.is_server_error()) || status == StatusCode::UNPROCESSABLE_ENTITY {
            self.checks.problem(format!(
                "`error_notification({status}, ..)` words no toast: a toast tells of a failed request, other \
                 than `422`, whose fields show their errors"
            ));
        }
        self.error_notifications.statuses.insert(
            status.as_u16(),
            schema::ErrorNotification {
                title: title.to_owned(),
                body: Some(body.to_owned()),
            },
        );
        self
    }

    /// Lets a failed request render as it would without the panel's toasts: a failed save as the
    /// error page, an expired page as the framework's `403` with its `X-CSRF-Error: token-mismatch`
    /// header, and a request that the server refused before the panel saw it as Inertia's error dialog.
    pub fn without_error_notifications(mut self) -> Self {
        self.error_notifications.enabled = false;
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_status_takes_the_panels_wording_or_else_halogens() {
        let mut notifications = ErrorNotifications::default();
        notifications.statuses.insert(
            413,
            schema::ErrorNotification {
                title: "Too large to save".into(),
                body: Some("Attach files under 16 MB.".into()),
            },
        );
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
