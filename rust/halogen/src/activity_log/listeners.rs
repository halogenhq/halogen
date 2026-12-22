// Registered by each panel, since `#[listener(at_dispatch)]` would register once for every panel and each writes to its
// own panel's store.

use std::collections::BTreeSet;
use std::sync::Arc;

use laravel::container::Registrar;
use laravel::context::{self, Context};
use laravel::event::Event;
use serde_json::{Value, json};

use super::store::{NewActivity, UserActivity, key_text};
use super::{BATCH, PAGE_SAVED, restore};
use crate::events::{
    AccountDeleted, ActionChange, ActionRan, AuthorizationDenied, BulkActionRan, ExportDownloaded, FieldChange,
    FilesNotDeleted, ImportEnd, ImportEnded, ImportStarted, LoggedIn, LoggedOut, Origin, PageActionRan, PageSaved,
    PanelActionRan, PasswordReset, RecordCreated, RecordDeleted, RecordUpdated, ResourceActionRan,
};
use crate::panel::{AnyPanel, RowsPlace};

struct Log<U> {
    path: String,
    place: RowsPlace,
    name: String,
    store: Arc<dyn UserActivity<U>>,
    without: BTreeSet<String>,
}

impl<U> Log<U> {
    // Another panel may answer at the same path on another host.
    fn records(&self, panel: &str, resource: Option<&str>) -> bool {
        panel == self.path
            && crate::panel::current_name().is_some_and(|current| current == self.name)
            && resource.is_none_or(|resource| !self.without.contains(resource))
    }
}

pub(crate) fn listen<U: 'static>(
    app: &mut Registrar,
    panel: &AnyPanel<U>,
    store: Arc<dyn UserActivity<U>>,
    without: BTreeSet<String>,
) {
    let log = Arc::new(Log {
        path: panel.path.to_string(),
        place: panel.rows_place(),
        name: panel.name(),
        store,
        without,
    });
    let events = app.events();

    macro_rules! writes {
        ($($event:ty => |$e:ident| $name:expr, $batch:expr, $changes:expr, $restored_from:expr;)*) => {
            $({
                let log = Arc::clone(&log);
                events.listen_at_dispatch(move |$e: Event<$event>| {
                    let log = Arc::clone(&log);
                    async move {
                        if !log.records(&$e.panel, Some(&$e.resource)) {
                            return Ok(());
                        }
                        let restored_from: Option<String> = $restored_from;
                        let activity = NewActivity {
                            user: $e.actor.clone(),
                            origin: $e.origin.clone(),
                            panel: log.place.key().to_owned(),
                            resource: Some($e.resource.clone()),
                            record_key: Some(key_text(&$e.key)),
                            event: match restored_from {
                                Some(_) => restore::EVENT.to_owned(),
                                None => $name,
                            },
                            batch: $batch,
                            tenant: crate::tenancy::current_key(),
                            changes: $changes,
                            restored_from,
                        };
                        log.store.record(activity).await
                    }
                });
            })*
        };
    }
    writes! {
        RecordCreated => |event| "created".to_owned(), None, event.changes.clone(), None;
        RecordUpdated => |event| "updated".to_owned(), None, event.changes.clone(),
            restore::restoring(&event.resource, &event.key);
        RecordDeleted => |event| "deleted".to_owned(), None, event.changes.clone(), None;
        FilesNotDeleted => |event| "files_not_deleted".to_owned(), None, event.changes.clone(), None;
        ActionRan => |event| event.action.clone(), None, ran(&event.changes, &event.action_changes), None;
        BulkActionRan => |event| event.action.clone(), batch(), ran(&event.changes, &event.action_changes), None;
    }

    macro_rules! recordless {
        ($($event:ty => |$e:ident| $resource:expr, $name:expr, $changes:expr;)*) => {
            $({
                let log = Arc::clone(&log);
                events.listen_at_dispatch(move |$e: Event<$event>| {
                    let log = Arc::clone(&log);
                    async move {
                        let resource: Option<String> = $resource;
                        if !log.records(&$e.panel, resource.as_deref()) {
                            return Ok(());
                        }
                        let activity = NewActivity {
                            user: $e.actor.clone(),
                            origin: $e.origin.clone(),
                            panel: log.place.key().to_owned(),
                            resource,
                            record_key: None,
                            event: $name,
                            batch: None,
                            tenant: crate::tenancy::current_key(),
                            changes: $changes,
                            restored_from: None,
                        };
                        log.store.record(activity).await
                    }
                });
            })*
        };
    }
    recordless! {
        PageSaved => |event| Some(event.page.clone()), PAGE_SAVED.to_owned(), event.changes.clone();
        ResourceActionRan => |event| Some(event.resource.clone()), event.action.clone(), Vec::new();
        PageActionRan => |event| Some(event.page.clone()).filter(|page| !page.is_empty()), event.action.clone(), Vec::new();
        PanelActionRan => |event| None, event.action.clone(), Vec::new();
    }

    macro_rules! security {
        ($($event:ty => |$e:ident| $name:expr, $resource:expr, $origin:expr, [$($detail:expr),*];)*) => {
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
                            panel: log.place.key().to_owned(),
                            resource,
                            record_key: None,
                            event: $name.to_owned(),
                            batch: None,
                            tenant: crate::tenancy::current_key(),
                            changes: vec![$($detail),*],
                            restored_from: None,
                        };
                        log.store.record(activity).await
                    }
                });
            })*
        };
    }
    security! {
        LoggedIn => |event| "logged_in", None, Origin::Panel, [detail("ip", json!(event.ip))];
        LoggedOut => |event| "logged_out", None, Origin::Panel, [];
        PasswordReset => |event| "password_reset", None, Origin::Panel, [detail("ip", json!(event.ip))];
        AuthorizationDenied => |event| "authorization_denied", None, event.origin.clone(),
            [detail("method", json!(event.method)), detail("path", json!(event.path))];
        ExportDownloaded => |event| "export_downloaded", Some(event.resource.clone()), Origin::current(),
            [detail("file", json!(event.file))];
        ImportStarted => |event| "import_started", Some(event.resource.clone()), Origin::current(),
            [detail("rows", json!(event.rows))];
        ImportEnded => |event| ended(event.end), Some(event.resource.clone()), Origin::current(),
            [detail("written", json!(event.written)), detail("refused", json!(event.refused))];
    }

    // In the deletion's transaction, while the user's row is still there for the entry's key to point to.
    events.listen_at_dispatch(move |event: Event<AccountDeleted>| {
        let log = Arc::clone(&log);
        async move {
            if !log.records(&event.panel, None) {
                return Ok(());
            }
            let activity = NewActivity {
                user: event.actor.clone(),
                origin: Origin::Panel,
                panel: log.place.key().to_owned(),
                resource: None,
                record_key: None,
                event: "account_deleted".to_owned(),
                batch: None,
                tenant: crate::tenancy::current_key(),
                changes: vec![
                    detail("account", json!(key_text(&event.actor))),
                    detail("ip", json!(event.ip)),
                ],
                restored_from: None,
            };
            log.store.record(activity).await
        }
    });
}

fn ended(end: ImportEnd) -> &'static str {
    match end {
        ImportEnd::Finished => "import_finished",
        ImportEnd::Failed => "import_failed",
        ImportEnd::Cancelled => "import_cancelled",
    }
}

// The form's fields, then what the action reported, each under its label.
fn ran(changes: &[FieldChange], reported: &[ActionChange]) -> Vec<FieldChange> {
    let reported = reported.iter().map(|change| FieldChange {
        field: change.name.clone(),
        label: Some(change.label.clone()),
        old: change.old.clone(),
        new: change.new.clone(),
    });
    changes.iter().cloned().chain(reported).collect()
}

fn detail(field: &str, value: Value) -> FieldChange {
    FieldChange {
        label: None,
        field: field.to_owned(),
        old: Value::Null,
        new: value,
    }
}

fn batch() -> Option<String> {
    Context::current()?;
    if let Some(batch) = context::get_hidden::<String>(BATCH) {
        return Some(batch);
    }
    let batch = laravel::str::ulid().to_string();
    context::add_hidden(BATCH, batch.clone());
    Some(batch)
}
