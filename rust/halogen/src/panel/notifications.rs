use std::sync::Arc;
use std::time::Duration;

use laravel::http::StatusCode;
use laravel::time::ExactDuration;

use super::{AnyPanel, Panel};
use crate::PanelUser;
use crate::database_notifications::store::{self, UserNotifications};
use crate::errors::ErrorNotifications;
use crate::i18n::Label;
use crate::panel_id::PanelId;
use crate::resource::Resource;
use crate::schema::{Action, DatabaseNotificationsPosition, NotificationsPosition};
use crate::store::DatabaseNotificationStore;

const DATABASE_POLLING_INTERVAL: Duration = Duration::from_secs(30);

pub(crate) struct Notifications<U> {
    pub(crate) position: NotificationsPosition,
    pub(crate) errors: ErrorNotifications,
    pub(crate) database: Option<Arc<dyn UserNotifications<U>>>,
    pub(crate) database_polling_interval: Option<Duration>,
    pub(crate) database_position: DatabaseNotificationsPosition,
}

impl<U> Default for Notifications<U> {
    fn default() -> Self {
        Self {
            position: NotificationsPosition::BottomEnd,
            errors: ErrorNotifications::default(),
            database: None,
            database_polling_interval: Some(DATABASE_POLLING_INTERVAL),
            database_position: DatabaseNotificationsPosition::Topbar,
        }
    }
}

impl<U> Clone for Notifications<U> {
    fn clone(&self) -> Self {
        Self {
            position: self.position,
            errors: self.errors.clone(),
            database: self.database.clone(),
            database_polling_interval: self.database_polling_interval,
            database_position: self.database_position,
        }
    }
}

impl<U: PanelUser, I: PanelId> Panel<U, I> {
    /// Where the toasts show: the top or bottom edge of the page, at its start, center or end, which
    /// follow the writing direction. They show at the bottom end unless set.
    pub fn notifications_position(mut self, position: NotificationsPosition) -> Self {
        self.checks.sets("notifications_position");
        self.notifications.position = position;
        self
    }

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
    pub fn error_notification(mut self, status: StatusCode, title: impl Into<Label>, body: impl Into<Label>) -> Self {
        if !(status.is_client_error() || status.is_server_error()) || status == StatusCode::UNPROCESSABLE_ENTITY {
            self.checks.problem(format!(
                "`error_notification({status}, ..)` words no toast: a toast tells of a failed request, other \
                 than `422`, whose fields show their errors"
            ));
        }
        self.notifications
            .errors
            .statuses
            .insert(status.as_u16(), (title.into(), body.into()));
        self
    }

    /// Lets a failed request render as it would without the panel's toasts: a failed save as the
    /// error page, an expired page as the framework's `403` with its `X-CSRF-Error: token-mismatch`
    /// header, and a request that the server refused before the panel saw it as Inertia's error dialog.
    pub fn without_error_notifications(mut self) -> Self {
        self.notifications.errors.enabled = false;
        self
    }

    /// Keeps each user's notifications in the table of the model `S`, which
    /// `#[derive(halogen::DatabaseNotificationStore)]` declares and `halogen:install --notifications` writes,
    /// and shows them in a drawer that a bell in the header opens, with the unread count:
    ///
    /// ```ignore
    /// Panel::new(AdminPolicy::view_panel).database_notifications::<DatabaseNotification>()
    /// ```
    ///
    /// `Notification::new("Export ready").send_to_database(&user)` then stores a notification, and
    /// the user marks it as read or unread, removes it, or marks all as read and clears them from the
    /// drawer. The bell reloads the count every 30 seconds unless
    /// [`database_notifications_polling_interval`](Self::database_notifications_polling_interval)
    /// sets another interval.
    pub fn database_notifications<S: DatabaseNotificationStore<U> + laravel::model::Model>(mut self) -> Self {
        self.checks.sets("database_notifications");
        self.notifications.database = Some(store::of::<S, U>());
        self
    }

    /// How often the bell reloads the unread count of the users'
    /// [`database_notifications`](Self::database_notifications). It defaults to 30 seconds. The panel
    /// fails to boot when `interval` is shorter than a millisecond.
    pub fn database_notifications_polling_interval(mut self, interval: impl Into<ExactDuration>) -> Self {
        let interval = *interval.into();
        self.checks.sets("database_notifications_polling_interval");
        if interval.as_millis() == 0 {
            self.checks.problem(
                "the database notifications can't poll more often than every millisecond: choose a longer \
                 interval"
                    .to_owned(),
            );
        }
        self.notifications.database_polling_interval = Some(interval);
        self
    }

    /// Reloads the unread count of the users' [`database_notifications`](Self::database_notifications)
    /// only with each page, never on a timer.
    pub fn without_database_notifications_polling(mut self) -> Self {
        self.checks.sets("database_notifications_polling_interval");
        self.notifications.database_polling_interval = None;
        self
    }

    /// Where the bell of the users' [`database_notifications`](Self::database_notifications) sits:
    /// in the header above the page, its place unless set, or in the sidebar, above the user menu.
    pub fn database_notifications_position(mut self, position: DatabaseNotificationsPosition) -> Self {
        self.checks.sets("database_notifications_position");
        self.notifications.database_position = position;
        self
    }
}

pub(crate) fn problems<U: 'static>(panel: &AnyPanel<U>) -> Vec<String> {
    let mut problems = Vec::new();
    if panel.notifications.database.is_none() {
        for page in &panel.pages {
            for action in queued(page.declared_actions()) {
                problems.push(format!(
                    "the `{}` page's `{action}` runs on the queue and tells its user how it went in a database \
                     notification: add `database_notifications` to the panel",
                    page.slug(),
                ));
            }
        }
    }
    for resource in &panel.resources {
        if panel.notifications.database.is_none() {
            if resource.imports().and_then(|imports| imports.importer()).is_some() {
                problems.push(format!(
                    "the `{}` resource's import tells its user how it went in a database notification: add \
                         `database_notifications` to the panel",
                    resource.identity().slug(),
                ));
            }
            if resource.exports().is_some_and(|exports| exports.has_queued_export()) {
                problems.push(format!(
                    "the `{}` resource's export is queued, or writes an XLSX file, whose link a database \
                         notification sends: add `database_notifications` to the panel",
                    resource.identity().slug(),
                ));
            }
            let slug = resource.identity().slug();
            for action in queued(declared_actions(&**resource)) {
                problems.push(format!(
                    "the `{slug}` resource's `{action}` runs on the queue and tells its user how it went in a \
                         database notification: add `database_notifications` to the panel",
                ));
            }
            for manager in resource.schema().relation_managers() {
                let relation = manager.manager().relationship();
                if manager.manager().importer().is_some() {
                    problems.push(format!(
                        "the `{slug}` resource's relation manager of `{relation}` imports, which tells its user \
                             how it went in a database notification: add `database_notifications` to the panel",
                    ));
                }
                if manager.manager().has_queued_export() {
                    problems.push(format!(
                        "the `{slug}` resource's relation manager of `{relation}` queues its export, or writes \
                             an XLSX file, whose link a database notification sends: add `database_notifications` \
                             to the panel",
                    ));
                }
                for action in queued(manager.manager().declared_actions()) {
                    problems.push(format!(
                        "the `{slug}` resource's relation manager of `{relation}` runs `{action}` on the queue, \
                             which tells its user how it went in a database notification: add \
                             `database_notifications` to the panel",
                    ));
                }
            }
        }
    }
    problems
}

fn queued(actions: Vec<Action>) -> impl Iterator<Item = String> {
    actions
        .into_iter()
        .filter(|action| action.queued)
        .map(|action| action.name)
}

pub(super) fn declared_actions<U: 'static>(resource: &dyn Resource<U>) -> Vec<Action> {
    let table = resource.schema().declared().table;
    let headers = resource.schema().page_headers();
    let mut places = vec![
        table.record_actions,
        table.toolbar_actions,
        headers.index,
        headers.create,
        headers.edit,
        headers.view,
    ];
    places.extend(headers.others.into_iter().map(|(_, actions)| actions));
    crate::action::queued::declared_actions(&places)
}
