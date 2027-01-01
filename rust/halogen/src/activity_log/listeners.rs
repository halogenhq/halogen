// Registered by each panel, since `#[listener(at_dispatch)]` would register once for every panel and each writes to its
// own panel's store.

use std::collections::BTreeSet;
use std::sync::Arc;

use laravel::container::Registrar;
use laravel::event::Event;
use serde_json::{Value, json};

use super::links::LinksChanged;
use super::names::{LogNames, name_of};
use super::runs::{self, logs_its_write};
use super::store::{NewActivity, UserActivity, key_text};
use super::{PAGE_SAVED, items, restore};
use crate::PanelUser;
use crate::events::{
    AccessTokenCreated, AccessTokenRevoked, AccountDeleted, ActionChange, ActionRan, AiClientAuthorized,
    AiClientRevoked, AiScopeElevated, AuthorizationDenied, BulkActionRan, EmailChangeRequested, EmailChangeReverted,
    EmailChanged, ExportDownloaded, FieldChange, FilesNotDeleted, ImpersonationStarted, ImpersonationStopped,
    ImportEnd, ImportEnded, ImportStarted, LoggedIn, LoggedOut, LoggedOutForInactivity, LoginExpired, Origin,
    OtherDevicesLoggedOut, PageActionRan, PageSaved, PanelActionRan, PasswordChanged, PasswordReset, RecordCreated,
    RecordDeleted, RecordUpdated, RecoveryCodesRegenerated, ResourceActionRan, SecondFactorChanged, SecondFactorFailed,
};
use crate::panel::{AnyPanel, RowsPlace};
use crate::schema::BuiltinActionName;

struct Log<U> {
    path: String,
    place: RowsPlace,
    name: String,
    store: Arc<dyn UserActivity<U>>,
    names: LogNames,
    without: BTreeSet<String>,
}

impl<U: PanelUser> Log<U> {
    // The changes of a write of a record of the resource that entries name `resource`, as an entry keeps them.
    async fn changes(&self, resource: &str, changes: Vec<FieldChange>) -> laravel::Result<Vec<FieldChange>> {
        if changes.is_empty() {
            return Ok(changes);
        }
        let panel = crate::panel::current::<U>().await?;
        match panel.resources.iter().find(|of| name_of(&panel, &***of) == resource) {
            Some(resource) => items::logged(&panel, &**resource, changes).await,
            None => Ok(changes),
        }
    }

    // Another panel may answer at the same path on another host.
    fn records(&self, panel: &str, resource: Option<&str>) -> bool {
        panel == self.path
            && crate::panel::current_name().is_some_and(|current| current == self.name)
            && resource.is_none_or(|resource| !self.without.contains(resource))
    }
}

pub(crate) fn listen<U: PanelUser>(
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
        names: LogNames::of(panel),
        without,
    });
    let events = app.events();

    macro_rules! writes {
        ($($event:ty => |$e:ident, $resource:ident| $name:expr, $batch:expr, $changes:expr, $restored_from:expr;)*) => {
            $({
                let log = Arc::clone(&log);
                events.listen_at_dispatch(move |$e: Event<$event>| {
                    let log = Arc::clone(&log);
                    async move {
                        let $resource = log.names.name(&$e.resource);
                        if !log.records(&$e.panel, Some(&$resource)) {
                            return Ok(());
                        }
                        let name: Option<String> = $name;
                        let Some(name) = name else {
                            return Ok(());
                        };
                        let restored_from: Option<String> = $restored_from;
                        let activity = NewActivity {
                            user: $e.actor.clone(),
                            origin: $e.origin.clone(),
                            panel: log.place.key().to_owned(),
                            resource: Some($resource.clone()),
                            record_key: Some(key_text(&$e.key)),
                            record_title: $e.title.clone().filter(|title| !title.trim().is_empty()),
                            event: match restored_from {
                                Some(_) => restore::EVENT.to_owned(),
                                None => name,
                            },
                            batch: $batch,
                            tenant: crate::tenancy::current_key(),
                            changes: log.changes(&$resource, $changes).await?,
                            restored_from,
                        };
                        log.store.record(activity).await
                    }
                });
            })*
        };
    }
    writes! {
        RecordCreated => |event, resource| Some("created".to_owned()), None, event.changes.clone(), None;
        RecordUpdated => |event, resource| (!runs::is_unlogged()).then(|| runs::action().unwrap_or_else(|| "updated".to_owned())),
            runs::action().and_then(|_| runs::batch()), event.changes.clone(), restore::restoring(&resource, &event.key);
        LinksChanged => |event, resource| Some("updated".to_owned()), None, event.changes.clone(), None;
        RecordDeleted => |event, resource| Some(runs::action().unwrap_or_else(deleted)), runs::batch(), event.changes.clone(), None;
        FilesNotDeleted => |event, resource| Some("files_not_deleted".to_owned()), None, event.changes.clone(), None;
        ActionRan => |event, resource| action(&event.action), None, ran(&event.changes, &event.action_changes), None;
        BulkActionRan => |event, resource| action(&event.action), runs::batch(), ran(&event.changes, &event.action_changes), None;
    }

    macro_rules! recordless {
        ($($event:ty => |$e:ident| $resource:expr, $name:expr, $changes:expr;)*) => {
            $({
                let log = Arc::clone(&log);
                events.listen_at_dispatch(move |$e: Event<$event>| {
                    let log = Arc::clone(&log);
                    async move {
                        let path: Option<String> = $resource;
                        let resource = path.map(|path| log.names.name(&path));
                        if !log.records(&$e.panel, resource.as_deref()) {
                            return Ok(());
                        }
                        let activity = NewActivity {
                            user: $e.actor.clone(),
                            origin: $e.origin.clone(),
                            panel: log.place.key().to_owned(),
                            resource,
                            record_key: None,
                            record_title: None,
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
        ($($event:ty => |$e:ident| $name:expr, $resource:expr, $details:expr $(, unless $left_out:expr)?;)*) => {
            $({
                let log = Arc::clone(&log);
                events.listen(move |$e: Event<$event>| {
                    let log = Arc::clone(&log);
                    async move {
                        $(if $left_out {
                            return Ok(());
                        })?
                        let path: Option<String> = $resource;
                        let resource = path.map(|path| log.names.name(&path));
                        if !log.records(&$e.panel, resource.as_deref()) || $e.actor.is_null() {
                            return Ok(());
                        }
                        let activity = NewActivity {
                            user: $e.actor.clone(),
                            origin: Origin::current(),
                            panel: log.place.key().to_owned(),
                            resource,
                            record_key: None,
                            record_title: None,
                            event: $name.to_owned(),
                            batch: None,
                            tenant: crate::tenancy::current_key(),
                            changes: Vec::from($details),
                            restored_from: None,
                        };
                        log.store.record(activity).await
                    }
                });
            })*
        };
    }
    security! {
        LoggedIn => |event| "logged_in", None, [detail("ip", json!(event.ip))];
        LoggedOut => |event| "logged_out", None, [];
        LoggedOutForInactivity => |event| "logged_out_for_inactivity", None,
            [detail("ip", json!(event.ip))];
        LoginExpired => |event| "login_expired", None, [detail("ip", json!(event.ip))];
        PasswordReset => |event| "password_reset", None, [detail("ip", json!(event.ip))];
        PasswordChanged => |event| "password_changed", None, [detail("ip", json!(event.ip))];
        OtherDevicesLoggedOut => |event| "other_devices_logged_out", None,
            [detail("ip", json!(event.ip))];
        SecondFactorFailed => |event| "second_factor_failed", None,
            [factor(&event.factor), vec![detail("ip", json!(event.ip))]].concat(), unless event.repeated;
        SecondFactorChanged => |event| factor_changed(&event), None, factor_details(&event);
        RecoveryCodesRegenerated => |event| "recovery_codes_regenerated", None,
            [detail("ip", json!(event.ip))];
        EmailChangeRequested => |event| "email_change_requested", None, address(event.ip.as_deref());
        EmailChanged => |event| "email_changed", None, [detail("ip", json!(event.ip))];
        EmailChangeReverted => |event| "email_change_reverted", None, [detail("ip", json!(event.ip))];
        ImpersonationStarted => |event| "impersonation_started", None,
            [detail("account", json!(key_text(&event.impersonated))), detail("ip", json!(event.ip))];
        ImpersonationStopped => |event| "impersonation_stopped", None,
            [detail("account", json!(key_text(&event.impersonated))), detail("ip", json!(event.ip))];
        AccessTokenCreated => |event| "access_token_created", None,
            [vec![detail("token", json!(event.name)), detail("scopes", json!(event.grant.to_string()))], address(event.ip.as_deref())].concat();
        AccessTokenRevoked => |event| "access_token_revoked", None,
            [vec![detail("token", json!(event.name))], another(&event.actor, &event.user), address(event.ip.as_deref())].concat();
        AiClientAuthorized => |event| "ai_client_authorized", None,
            [client(&event.name, &event.client), vec![detail("scopes", json!(event.grant.to_string()))], issuer(event.issuer.as_deref()), address(event.ip.as_deref())].concat();
        AiClientRevoked => |event| "ai_client_revoked", None,
            [client(&event.name, &event.client), another(&event.actor, &event.user), address(event.ip.as_deref())].concat();
        AiScopeElevated => |event| "ai_scope_elevated", None,
            [client(&event.name, &event.client), vec![detail("scopes", json!(event.added.to_string()))], address(event.ip.as_deref())].concat();
        AuthorizationDenied => |event| "authorization_denied", None,
            [detail("method", json!(event.method)), detail("path", json!(event.path))];
        ExportDownloaded => |event| "export_downloaded", Some(event.resource.clone()),
            [detail("file", json!(event.file))];
        ImportStarted => |event| "import_started", Some(event.resource.clone()),
            [detail("rows", json!(event.rows))];
        ImportEnded => |event| ended(event.end), Some(event.resource.clone()),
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
                origin: Origin::current(),
                panel: log.place.key().to_owned(),
                resource: None,
                record_key: None,
                record_title: None,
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

fn factor_changed(event: &SecondFactorChanged) -> &'static str {
    match (event.factor.as_str(), event.enabled) {
        ("passkey", true) => "passkey_added",
        ("passkey", false) => "passkey_removed",
        (_, true) => "second_factor_enabled",
        (_, false) => "second_factor_disabled",
    }
}

fn factor_details(event: &SecondFactorChanged) -> Vec<FieldChange> {
    let factor = (event.factor != "passkey").then(|| detail("factor", json!(event.factor)));
    factor.into_iter().chain([detail("ip", json!(event.ip))]).collect()
}

// A wrong answer may be to a factor that the user hasn't turned on.
fn factor(id: &str) -> Vec<FieldChange> {
    (!id.is_empty())
        .then(|| detail("factor", json!(id)))
        .into_iter()
        .collect()
}

fn address(ip: Option<&str>) -> Vec<FieldChange> {
    ip.map(|ip| detail("ip", json!(ip))).into_iter().collect()
}

fn issuer(issuer: Option<&str>) -> Vec<FieldChange> {
    issuer
        .map(|issuer| detail("issuer", json!(issuer)))
        .into_iter()
        .collect()
}

// A client names itself, so its ID stands beside the name.
fn client(name: &str, id: &str) -> Vec<FieldChange> {
    vec![detail("client", json!(name)), detail("client_id", json!(id))]
}

fn another(actor: &Value, user: &Value) -> Vec<FieldChange> {
    (actor != user)
        .then(|| detail("account", json!(key_text(user))))
        .into_iter()
        .collect()
}

// The form's fields, then what the action reported, each under its label.
fn ran(changes: &[FieldChange], reported: &[ActionChange]) -> Vec<FieldChange> {
    let reported = reported.iter().map(|change| FieldChange {
        field: change.name.clone(),
        label: Some(change.label.clone()),
        old: change.old.clone(),
        new: change.new.clone(),
        ..FieldChange::default()
    });
    changes.iter().cloned().chain(reported).collect()
}

fn detail(field: &str, value: Value) -> FieldChange {
    FieldChange {
        label: None,
        field: field.to_owned(),
        old: Value::Null,
        new: value,
        ..FieldChange::default()
    }
}

// A bulk run's entries are the action's, whose name they group under.
fn deleted() -> String {
    match runs::batch() {
        Some(_) => BuiltinActionName::Delete.as_str().to_owned(),
        None => "deleted".to_owned(),
    }
}

// None for an action whose write is logged already.
fn action(name: &str) -> Option<String> {
    (!logs_its_write(name)).then(|| name.to_owned())
}
