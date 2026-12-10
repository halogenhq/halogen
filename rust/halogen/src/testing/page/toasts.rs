//! The assertions on what a write or an action left on the page: its toasts, its outcome, and the
//! actions of its toasts, such as undo.

use std::fmt::Display;

use serde_json::Value;

use super::AssertableHalogenPage;
use crate::Notification;
use crate::schema::{self, Outcome, Status};

impl<R> AssertableHalogenPage<R> {
    /// Assert the status and the title of a notification that the page shows as a toast, such as
    /// `assert_notified(Status::Success, "Post saved")`, whatever its body and actions, which
    /// [`assert_notification`](Self::assert_notification) checks. A write flashes its notifications
    /// for the page it redirects to.
    #[track_caller]
    pub fn assert_notified(&self, status: Status, title: &str) -> &Self {
        let toasts = self.toasts();
        let shown = toasts
            .iter()
            .any(|toast| toast["status"] == self.json(status) && toast["title"] == title);
        self.check(shown, || {
            format!(
                "expected the {status:?} toast {title:?}, but the page shows {}",
                Value::from(toasts.clone())
            )
        })
    }

    /// Assert a whole notification that the page shows as a toast: its title, body, status, color and
    /// actions.
    #[track_caller]
    pub fn assert_notification(&self, notification: impl Into<Notification>) -> &Self {
        let expected = self.json(schema::Notification::from(notification.into()));
        let toasts = self.toasts();
        self.check(toasts.contains(&expected), || {
            format!(
                "expected the toast {expected}, but the page shows {}",
                Value::from(toasts.clone())
            )
        })
    }

    /// Assert that the page shows no toast: the write it followed notified nobody.
    #[track_caller]
    pub fn assert_not_notified(&self) -> &Self {
        let toasts = self.toasts();
        self.check(toasts.is_empty(), || {
            format!("expected no toast, but the page shows {}", Value::from(toasts.clone()))
        })
    }

    /// Assert that the action that the page followed halted: it went back to the page with a danger
    /// toast, which keeps its modal open with what the user entered. Its `handle` failed with a
    /// client error, such as `laravel::abort_with(409, "..")`, which rolled its writes back, or its
    /// result is `ActionResult::danger`.
    #[track_caller]
    pub fn assert_action_halted(&self) -> &Self {
        let toasts = self.toasts();
        let halted = toasts.iter().any(|toast| toast["status"] == "danger");
        self.check(halted, || {
            format!(
                "expected the action to halt with a danger toast, but the page shows {}",
                Value::from(toasts.clone())
            )
        })
    }

    /// Assert that the run that the page followed did part of its work: its toast is a warning, as
    /// an `ActionResult::partial`'s is, or a bulk action's that ran on some of its records but not
    /// on all.
    #[track_caller]
    pub fn assert_partial(&self) -> &Self {
        let toasts = self.toasts();
        let partial = toasts.iter().any(|toast| toast["status"] == "warning");
        self.check(partial, || {
            format!(
                "expected the run to report that it did part of its work with a warning toast, but the page shows {}",
                Value::from(toasts.clone())
            )
        })
    }

    /// Assert what the bulk action's run that the page followed did with the selected record whose
    /// route key is `key`: `assert_outcome(post.id, Outcome::Rejected)`.
    #[track_caller]
    pub fn assert_outcome(&self, key: impl Display, outcome: Outcome) -> &Self {
        let key = key.to_string();
        let records = self.bulk_outcome().records;
        let actual = records
            .iter()
            .find(|record| record.key == key)
            .map(|record| record.outcome);
        self.check(actual == Some(outcome), || match actual {
            Some(actual) => format!("expected the record `{key}` to be {outcome:?}, but it's {actual:?}"),
            None => format!("expected the record `{key}` to be {outcome:?}, but the run didn't select it"),
        })
    }

    /// How the bulk action's run that the page followed went on each selected record, in the order
    /// of the selection, with its title and its reason.
    ///
    /// # Panics
    ///
    /// When the page didn't follow a bulk action's run.
    #[track_caller]
    pub fn bulk_outcome(&self) -> schema::BulkOutcome {
        let Some(outcome) = self.page.page().flash.get("bulkOutcome") else {
            panic!("expected the page to follow a bulk action's run, but its flash has no `bulkOutcome`");
        };
        serde_json::from_value(outcome.clone())
            .unwrap_or_else(|error| panic!("the flash's `bulkOutcome` doesn't read as one: {error}"))
    }

    /// The URL that the "Undo" under the toast of an [undoable](crate::ActionDefinition::undoable)
    /// run posts to, or the "Restore" under the toast of a delete of several records that a resource
    /// soft-deletes, which a test posts to as the user who ran it to undo the run:
    /// `app.post(&undo).acting_as(&moderator)`.
    ///
    /// # Panics
    ///
    /// When no toast that the page shows offers an undo.
    #[track_caller]
    pub fn undo_url(&self) -> String {
        self.toast_action_url("undo")
    }

    /// The URL that the action named `name` under one of the page's toasts posts to, such as the
    /// `restore` that a soft-deleting resource's delete offers (see
    /// [`ActionResult::undo`](crate::ActionResult::undo)).
    ///
    /// # Panics
    ///
    /// When no toast that the page shows has such an action that posts.
    #[track_caller]
    pub fn toast_action_url(&self, name: &str) -> String {
        let toasts = self.toasts();
        match self
            .toast_action(name)
            .and_then(|action| action["runUrl"].as_str().map(str::to_owned))
        {
            Some(url) => url,
            None => self.fail(format!(
                "expected a toast whose action `{name}` posts, but the page shows {}",
                Value::from(toasts.clone())
            )),
        }
    }

    /// Asserts that no toast that the page shows has an action named `name`.
    ///
    /// # Panics
    ///
    /// When one does.
    #[track_caller]
    pub fn assert_no_toast_action(&self, name: &str) -> &Self {
        if self.toast_action(name).is_some() {
            self.fail(format!(
                "expected no toast with the action `{name}`, but the page shows {}",
                Value::from(self.toasts().clone())
            ));
        }
        self
    }

    fn toast_action(&self, name: &str) -> Option<Value> {
        self.toasts()
            .iter()
            .filter_map(|toast| toast["actions"].as_array())
            .flatten()
            .find(|action| action["name"] == name)
            .cloned()
    }
}

impl<R> AssertableHalogenPage<R> {
    /// The notifications that the page shows as toasts, in the order they were sent.
    fn toasts(&self) -> Vec<Value> {
        match self.page.page().flash.get("toasts") {
            Some(Value::Array(toasts)) => toasts.clone(),
            _ => Vec::new(),
        }
    }
}
