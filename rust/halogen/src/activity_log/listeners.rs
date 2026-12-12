//! The listeners that write a panel's activity log.
//!
//! A panel registers its own, rather than `#[listener(at_dispatch)]` functions that discovery would
//! register once for every panel, since each writes to its own panel's store and leaves out its own
//! resources: `listen_at_dispatch` takes the same listener as the attribute does (laravel-rust's
//! events guide, "Listeners that run at dispatch").

use std::collections::BTreeSet;
use std::sync::Arc;

use laravel::container::Registrar;
use laravel::context::{self, Context};
use laravel::event::Event;
use serde_json::{Value, json};

use super::BATCH;
use super::store::{NewActivity, UserActivity, key_text};
use crate::events::{
    ActionRan, AuthorizationDenied, BulkActionRan, ExportDownloaded, FieldChange, ImportStarted, LoggedIn, LoggedOut,
    Origin, PasswordReset, RecordCreated, RecordDeleted, RecordUpdated,
};
use crate::panel::AnyPanel;

/// What a listener needs of its panel: the panel's path, which its events carry, its name, which the
/// context of the request or the job that dispatched them holds, its store, and the resources that
/// `without_activity_log` leaves out, by slug.
struct Log<U> {
    path: String,
    name: String,
    store: Arc<dyn UserActivity<U>>,
    without: BTreeSet<String>,
}

impl<U> Log<U> {
    /// Whether the panel's log records an event of the panel at `panel`, about `resource` if any:
    /// one that the panel itself dispatched, rather than another panel at the same path on another
    /// host, and of a resource that the log doesn't leave out.
    fn records(&self, panel: &str, resource: Option<&str>) -> bool {
        panel == self.path
            && crate::panel::current_name().is_some_and(|current| current == self.name)
            && resource.is_none_or(|resource| !self.without.contains(resource))
    }
}

/// Registers the listeners of `panel` that write to `store`, but for the resources in `without`.
pub(crate) fn listen<U: 'static>(
    app: &mut Registrar,
    panel: &AnyPanel<U>,
    store: Arc<dyn UserActivity<U>>,
    without: BTreeSet<String>,
) {
    let log = Arc::new(Log {
        path: panel.path.to_string(),
        name: panel.name(),
        store,
        without,
    });
    let events = app.events();

    macro_rules! writes {
        ($($event:ty => |$e:ident| $name:expr, $batch:expr;)*) => {
            $({
                let log = Arc::clone(&log);
                events.listen_at_dispatch(move |$e: Event<$event>| {
                    let log = Arc::clone(&log);
                    async move {
                        if !log.records(&$e.panel, Some(&$e.resource)) {
                            return Ok(());
                        }
                        let activity = NewActivity {
                            user: $e.actor.clone(),
                            origin: $e.origin.clone(),
                            panel: $e.panel.clone(),
                            resource: Some($e.resource.clone()),
                            record_key: Some(key_text(&$e.key)),
                            event: $name,
                            batch: $batch,
                            tenant: crate::tenancy::current_key(),
                            changes: $e.changes.clone(),
                        };
                        log.store.record(activity).await
                    }
                });
            })*
        };
    }
    writes! {
        RecordCreated => |event| "created".to_owned(), None;
        RecordUpdated => |event| "updated".to_owned(), None;
        RecordDeleted => |event| "deleted".to_owned(), None;
        ActionRan => |event| event.action.clone(), None;
        BulkActionRan => |event| event.action.clone(), batch();
    }

    macro_rules! security {
        ($($event:ty => $name:literal, |$e:ident| $resource:expr, $origin:expr, [$($detail:expr),*];)*) => {
            $({
                let log = Arc::clone(&log);
                events.listen(move |$e: Event<$event>| {
                    let log = Arc::clone(&log);
                    async move {
                        let resource: Option<String> = $resource;
                        if !log.records(&$e.panel, resource.as_deref()) || $e.actor.is_null() {
                            return Ok(());
                        }
                        let activity = NewActivity {
                            user: $e.actor.clone(),
                            origin: $origin,
                            panel: $e.panel.clone(),
                            resource,
                            record_key: None,
                            event: $name.to_owned(),
                            batch: None,
                            tenant: crate::tenancy::current_key(),
                            changes: vec![$($detail),*],
                        };
                        log.store.record(activity).await
                    }
                });
            })*
        };
    }
    security! {
        LoggedIn => "logged_in", |event| None, Origin::Panel, [detail("ip", json!(event.ip))];
        LoggedOut => "logged_out", |event| None, Origin::Panel, [];
        PasswordReset => "password_reset", |event| None, Origin::Panel, [detail("ip", json!(event.ip))];
        AuthorizationDenied => "authorization_denied", |event| None, event.origin.clone(),
            [detail("method", json!(event.method)), detail("path", json!(event.path))];
        ExportDownloaded => "export_downloaded", |event| Some(event.resource.clone()), Origin::current(),
            [detail("file", json!(event.file))];
        ImportStarted => "import_started", |event| Some(event.resource.clone()), Origin::current(),
            [detail("rows", json!(event.rows))];
    }
}

/// A detail of a security event, as a change from nothing to `value`.
fn detail(field: &str, value: Value) -> FieldChange {
    FieldChange {
        field: field.to_owned(),
        old: Value::Null,
        new: value,
    }
}

/// The batch of the bulk run under way, which the request, or the queued run's job, keeps for each
/// of its entries: a new one for the run's first.
fn batch() -> Option<String> {
    Context::current()?;
    if let Some(batch) = context::get_hidden::<String>(BATCH) {
        return Some(batch);
    }
    let batch = laravel::str::ulid().to_string();
    context::add_hidden(BATCH, batch.clone());
    Some(batch)
}
