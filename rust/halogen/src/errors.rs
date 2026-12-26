// A toast rather than an error page or Inertia's error dialog, so that the page stays.

use std::collections::BTreeMap;

use laravel::context::Context;
use laravel::http::StatusCode;

use crate::i18n::Label;
use crate::schema::{self, Status};
use crate::{Notification, PolicyAbility};

#[derive(Debug, Clone)]
pub(crate) struct ErrorNotifications {
    pub(crate) enabled: bool,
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

    // None leaves the failure to render as it would without the panel.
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

    pub(crate) fn message(&self, message: String) -> Option<Notification> {
        self.enabled.then(|| Notification::new(message).status(Status::Danger))
    }
}

// A production toast never carries it: the message may name a table, a query or a value.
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

// The abilities that a policy itself refused in the request, rather than a hook of the panel's.
fn refused(ability: PolicyAbility) -> String {
    format!("halogen.refused.{}", ability.name())
}

pub(crate) fn note_refusal(ability: PolicyAbility) {
    if Context::current().is_some() && laravel::config().app.debug {
        laravel::context::add_hidden(&refused(ability), true);
    }
}

// Never without debug.
pub(crate) fn is_refused_by_policy(ability: PolicyAbility) -> bool {
    laravel::context::get_hidden(&refused(ability)).unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn a_status_may_be_worded_by_the_application() {
        let mut notifications = ErrorNotifications::default();
        notifications
            .statuses
            .insert(404, ("Calendar".into(), "Someone deleted the meetup.".into()));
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
