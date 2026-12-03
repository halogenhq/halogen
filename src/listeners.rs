//! The audit log: each of the panel's writes and actions stores an `AuditEntry`. The listeners run at
//! dispatch, inside the write's transaction, so an entry commits or rolls back with the record it
//! describes.

use halogen::events::{ActionRan, BulkActionRan, FieldChange, RecordCreated, RecordDeleted, RecordUpdated};
use laravel::db::Json;
use laravel::event::{Event, listener};
use laravel::model::create;
use serde_json::Value;

use crate::models::AuditEntry;

#[listener(at_dispatch)]
pub async fn audit_created(event: Event<RecordCreated>) -> laravel::Result<()> {
    audit(
        "created",
        &event.panel,
        &event.resource,
        &event.key,
        &event.actor,
        &event.changes,
    )
    .await
}

#[listener(at_dispatch)]
pub async fn audit_updated(event: Event<RecordUpdated>) -> laravel::Result<()> {
    audit(
        "updated",
        &event.panel,
        &event.resource,
        &event.key,
        &event.actor,
        &event.changes,
    )
    .await
}

#[listener(at_dispatch)]
pub async fn audit_deleted(event: Event<RecordDeleted>) -> laravel::Result<()> {
    audit(
        "deleted",
        &event.panel,
        &event.resource,
        &event.key,
        &event.actor,
        &event.changes,
    )
    .await
}

#[listener(at_dispatch)]
pub async fn audit_action(event: Event<ActionRan>) -> laravel::Result<()> {
    audit(
        &event.action,
        &event.panel,
        &event.resource,
        &event.key,
        &event.actor,
        &event.changes,
    )
    .await
}

#[listener(at_dispatch)]
pub async fn audit_bulk_action(event: Event<BulkActionRan>) -> laravel::Result<()> {
    audit(
        &event.action,
        &event.panel,
        &event.resource,
        &event.key,
        &event.actor,
        &event.changes,
    )
    .await
}

async fn audit(
    event: &str,
    panel: &str,
    resource: &str,
    key: &Value,
    actor: &Value,
    changes: &[FieldChange],
) -> laravel::Result<()> {
    create!(AuditEntry {
        event,
        panel,
        resource,
        record_key: text(key),
        actor: text(actor),
        changes: Json(changes.to_vec()),
    })
    .await?;
    Ok(())
}

/// A key as text: `42` or `news`.
pub fn text(key: &Value) -> String {
    match key {
        Value::String(text) => text.clone(),
        key => key.to_string(),
    }
}
