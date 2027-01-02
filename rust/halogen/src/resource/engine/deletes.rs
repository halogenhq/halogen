use serde_json::Value;

use super::ResourceEngine;
use super::actions::title_of;
use super::finders::find_locked;
use super::model::ModelFacts;
use super::record_files::RecordFiles;
use super::writer::Writer;
use super::writes::{WriteFacts, changes, refused_as_a_whole};
use crate::RecordAbility;
use crate::activity_log::runs::dispatch_as;
use crate::events::{FieldChange, Origin, RecordDeleted, RecordUpdated};
use crate::form::passwords::Passwords;
use crate::form::word;
use crate::macro_support::dispatch_write;
use crate::model_database::{is_referenced, transaction_on};
use crate::resource::{BoxFuture, ErasedRecord};
use crate::schema::BuiltinActionName;
use crate::trace::Trace;

/// A write that deletes a record in place of the model's, as `DeleteAction::delete_with` gives one.
pub type DeleteWrite<'a> = Box<dyn FnOnce(ErasedRecord<'static>) -> BoxFuture<'a, ()> + Send + Sync + 'a>;

/// What a resource runs around the delete of one of its records, which it holds until the delete
/// takes it: its hooks, and the delete itself, through the model, the resource's `delete_record` or
/// an action's `delete_with`.
pub trait RecordDelete: Send + Sync {
    /// The record, until the delete takes it.
    fn record(&self) -> Option<ErasedRecord<'_>>;

    /// The resource's `before_delete`.
    fn before_delete(&self) -> Option<BoxFuture<'_, ()>>;

    /// Deletes the record, or puts it in the trash.
    fn delete(&mut self) -> BoxFuture<'_, ()>;

    /// The resource's `after_delete`, over a copy of the record as it was.
    fn after_delete(&self) -> Option<BoxFuture<'_, ()>>;
}

/// The error of a delete of a record that a delete already took.
pub fn deleted_twice<'a>(slug: &str) -> BoxFuture<'a, ()> {
    let error = laravel::Error::msg(format!("a record of the resource `{slug}` was deleted twice"));
    Box::pin(async move { Err(error) })
}

/// What a resource with a trash runs around a record's restore and its delete for good: each of its
/// hooks, or `None` for one that it doesn't declare.
pub trait TrashHooks: Send + Sync {
    /// The resource's `before_restore`.
    fn before_restore<'a>(&'a self, record: &'a ErasedRecord<'a>) -> Option<BoxFuture<'a, ()>> {
        let _ = record;
        None
    }

    /// The resource's `after_restore`.
    fn after_restore<'a>(&'a self, record: &'a ErasedRecord<'a>) -> Option<BoxFuture<'a, ()>> {
        let _ = record;
        None
    }

    /// The resource's `before_force_delete`.
    fn before_force_delete<'a>(&'a self, record: &'a ErasedRecord<'a>) -> Option<BoxFuture<'a, ()>> {
        let _ = record;
        None
    }

    /// The resource's `after_force_delete`, over a copy of the record as it was.
    fn after_force_delete<'a>(&'a self, record: &'a ErasedRecord<'a>) -> Option<BoxFuture<'a, ()>> {
        let _ = record;
        None
    }
}

type Write<T> = Box<dyn Fn(ErasedRecord<'static>) -> BoxFuture<'static, T> + Send + Sync>;

/// The writes of a resource whose records go to the trash: putting one in, taking it out, and
/// deleting it for good.
pub struct Trash {
    put: Write<()>,
    restore: Write<ErasedRecord<'static>>,
    force_delete: Write<()>,
}

impl Trash {
    /// The writes of a model whose `put` sets its deletion time through its setter, whose `restore`
    /// clears it, and whose `force_delete` deletes the row.
    pub fn new<M: Send + Sync + 'static>(
        put: fn(M) -> BoxFuture<'static, ()>,
        restore: fn(M) -> BoxFuture<'static, M>,
        force_delete: fn(M) -> BoxFuture<'static, ()>,
    ) -> Self {
        Self {
            put: taking(put),
            force_delete: taking(force_delete),
            restore: Box::new(move |record| {
                let resource = record.resource().to_owned();
                match record.downcast::<M>() {
                    Ok(record) => {
                        let restored = restore(record);
                        Box::pin(async move { Ok(ErasedRecord::owned(resource, restored.await?)) })
                    }
                    Err(error) => Box::pin(async move { Err(error) }),
                }
            }),
        }
    }

    pub(crate) fn put(&self, record: ErasedRecord<'static>) -> BoxFuture<'static, ()> {
        (self.put)(record)
    }
}

fn taking<M: Send + Sync + 'static>(write: fn(M) -> BoxFuture<'static, ()>) -> Write<()> {
    Box::new(move |record| match record.downcast::<M>() {
        Ok(record) => write(record),
        Err(error) => Box::pin(async move { Err(error) }),
    })
}

impl std::fmt::Debug for Trash {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("Trash").finish_non_exhaustive()
    }
}

/// The resource at `slug`, whose records are `model`'s, as its deletes and restores write them.
#[derive(Debug, Clone)]
pub struct Deleting<'a> {
    /// The path of the resource's pages, which a nested resource's names under its parent record.
    pub slug: &'a str,
    /// The resource's model.
    pub model: &'a ModelFacts,
    /// The resource's writes.
    pub writes: &'a WriteFacts,
    /// The passwords of the resource's form.
    pub passwords: &'a Passwords,
    /// The title of the record, as the event carries it.
    pub title: Option<String>,
}

impl<'a> Deleting<'a> {
    pub(super) fn of(
        engine: &'a dyn ResourceEngine,
        passwords: &'a Passwords,
        record: &ErasedRecord<'_>,
    ) -> laravel::Result<Self> {
        let edit = engine.edit_form();
        Ok(Self {
            slug: engine.slug(),
            model: engine.query()?.model(),
            writes: edit.writes,
            passwords,
            title: engine.reported_title(record)?,
        })
    }
}

/// Deletes the record that `hooks` holds between the `before_delete` and `after_delete` hooks, and
/// dispatches [`RecordDeleted`] as `writer`'s. The record's files go once the delete commits.
pub async fn delete(deleting: Deleting<'_>, writer: &dyn Writer, hooks: &mut dyn RecordDelete) -> laravel::Result<()> {
    let Deleting {
        slug,
        model,
        writes,
        passwords,
        title,
    } = deleting;
    let files = match hooks.record() {
        Some(record) => writer.record_files(None, model, &record).await?,
        None => RecordFiles::default(),
    };
    let reported = |record: &ErasedRecord<'_>| {
        Ok(Reported {
            key: model.record().key_of(record)?,
            title,
            changes: changes(model, writes, passwords, Some(record), None)?,
        })
    };
    deleted(slug, reported, files, writer, hooks).await
}

/// Deletes the record that `hooks` holds, as [`delete`] does, through `engine`, whose form tells what the event carries.
pub(super) async fn delete_in(
    engine: &dyn ResourceEngine,
    writer: &dyn Writer,
    hooks: &mut dyn RecordDelete,
) -> laravel::Result<()> {
    let edit = engine.edit_form();
    // A store deletes its own.
    let files = match (edit.model, hooks.record()) {
        (Some(model), Some(record)) => writer.record_files(Some(edit), model, &record).await?,
        _ => RecordFiles::default(),
    };
    let reported = |record: &ErasedRecord<'_>| {
        Ok(Reported {
            key: edit.record.key_of(record)?,
            title: engine.reported_title(record)?,
            changes: edit.changes(Some(record), None)?,
        })
    };
    deleted(engine.slug(), reported, files, writer, hooks).await
}

/// A `409` that says so for a delete that a foreign key refused, and `deleted` as it is otherwise.
pub(crate) async fn in_use(deleted: laravel::Result<()>) -> laravel::Result<()> {
    match deleted {
        Err(error) if is_referenced(&error) => Err(laravel::abort_with(409, word("resources.in_use").await)),
        deleted => deleted,
    }
}

// What the event of a delete says of the record, read while it exists.
struct Reported {
    key: Value,
    title: Option<String>,
    changes: Vec<FieldChange>,
}

async fn deleted(
    slug: &str,
    reported: impl FnOnce(&ErasedRecord<'_>) -> laravel::Result<Reported>,
    files: RecordFiles,
    writer: &dyn Writer,
    hooks: &mut dyn RecordDelete,
) -> laravel::Result<()> {
    if let Some(hook) = hooks.before_delete() {
        hook.await?;
    }
    let Reported { key, title, changes } = {
        let record = hooks
            .record()
            .ok_or_else(|| laravel::Error::msg(format!("no record of `{slug}` to delete")))?;
        reported(&record)?
    };
    in_use(Trace::new(slug, "delete").write(hooks.delete()).await).await?;
    if let Some(hook) = hooks.after_delete() {
        hook.await?;
    }
    let (panel, actor, origin) = writer.written_by()?;
    let event = RecordDeleted {
        panel,
        resource: slug.into(),
        key,
        title,
        actor,
        origin,
        changes,
    };
    files.delete_after_commit(&event).await?;
    writer.written().during(dispatch_write(event)).await
}

/// Takes `record` out of the trash between the `before_restore` and `after_restore` of `hooks`, and dispatches
/// [`RecordUpdated`].
pub async fn restore(
    deleting: Deleting<'_>,
    hooks: &dyn TrashHooks,
    written_by: laravel::Result<(String, Value, Origin)>,
    record: ErasedRecord<'static>,
) -> laravel::Result<()> {
    let Deleting {
        slug,
        model,
        writes,
        passwords,
        title,
    } = deleting;
    let trash = writes.trash.as_ref().ok_or_else(|| no_trash(slug))?;
    let before = model.record().copy(&record)?;
    // In a transaction of its own, so that a restore that the database or a hook refuses writes nothing and leaves its
    // caller's usable.
    let connection = model.connection()?;
    let restored = transaction_on(&connection, async {
        if let Some(hook) = hooks.before_restore(&record) {
            hook.await?;
        }
        let restored = Trace::new(slug, "restore").write((trash.restore)(record)).await?;
        if let Some(hook) = hooks.after_restore(&restored) {
            hook.await?;
        }
        Ok(restored)
    });
    let restored = match restored.await {
        Ok(restored) => restored,
        Err(error) => return Err(refused_as_a_whole(error).await),
    };
    let (panel, actor, origin) = written_by?;
    let event = RecordUpdated {
        panel,
        resource: slug.into(),
        key: model.record().key_of(&restored)?,
        title,
        actor,
        origin,
        changes: changes(model, writes, passwords, Some(&before), Some(&restored))?,
    };
    dispatch_as(BuiltinActionName::Restore.as_str(), event).await
}

/// Deletes `record` from the database through the model, between the `before_force_delete` and `after_force_delete` of
/// `hooks`, and dispatches [`RecordDeleted`] as `writer`'s. The record's files go once the delete commits.
pub async fn force_delete(
    deleting: Deleting<'_>,
    hooks: &dyn TrashHooks,
    writer: &dyn Writer,
    record: ErasedRecord<'static>,
) -> laravel::Result<()> {
    let Deleting {
        slug,
        model,
        writes,
        passwords,
        title,
    } = deleting;
    let trash = writes.trash.as_ref().ok_or_else(|| no_trash(slug))?;
    let files = writer.record_files(None, model, &record).await?;
    if let Some(hook) = hooks.before_force_delete(&record) {
        hook.await?;
    }
    let changes = changes(model, writes, passwords, Some(&record), None)?;
    let key = model.record().key_of(&record)?;
    let deleted = model.record().copy(&record)?;
    in_use(
        Trace::new(slug, "force-delete")
            .write((trash.force_delete)(record))
            .await,
    )
    .await?;
    if let Some(hook) = hooks.after_force_delete(&deleted) {
        hook.await?;
    }
    let (panel, actor, origin) = writer.written_by()?;
    let event = RecordDeleted {
        panel,
        resource: slug.into(),
        key,
        title,
        actor,
        origin,
        changes,
    };
    files.delete_after_commit(&event).await?;
    let dispatch = dispatch_as(BuiltinActionName::ForceDelete.as_str(), event);
    writer.written().during(dispatch).await
}

pub(super) fn no_trash(slug: &str) -> laravel::Error {
    laravel::Error::msg(format!("the resource `{slug}` keeps no trash"))
}

/// The route keys of those of `keys` whose records of the viewer's scope are in the trash, and
/// which the policy lets the viewer restore.
pub fn restorable<'a>(engine: Box<dyn ResourceEngine + 'a>, keys: &'a [String]) -> BoxFuture<'a, Vec<String>> {
    Box::pin(async move {
        let query = engine.query()?;
        let model = query.model();
        let Some(deleted_at) = model.deletion_time() else {
            return Ok(Vec::new());
        };
        let records = query
            .scoped()
            .filter(model.route_key_column().is_in(model.parse_route_keys(keys)))
            .filter(deleted_at.is_not_null())
            .get()
            .await?;
        let mut restorable = Vec::new();
        for record in records.iter(engine.slug()) {
            if engine.allows(&record, RecordAbility::Restore).await?.allowed() {
                restorable.push(model.record().route_key_of(&record)?);
            }
        }
        Ok(restorable)
    })
}

/// Whether the policy lets the viewer restore each record of their scope among `keys` once a delete
/// puts it in the trash.
pub fn may_restore<'a>(engine: Box<dyn ResourceEngine + 'a>, keys: &'a [String]) -> BoxFuture<'a, bool> {
    Box::pin(async move {
        let query = engine.query()?;
        let model = query.model();
        let records = query
            .scoped()
            .filter(model.route_key_column().is_in(model.parse_route_keys(keys)))
            .get()
            .await?;
        for record in records.iter(engine.slug()) {
            if !engine.allows(&record, RecordAbility::Restore).await?.allowed() {
                return Ok(false);
            }
        }
        Ok(true)
    })
}

/// Takes the record of the viewer's scope whose route key is `key` out of the trash, once the
/// policy lets the viewer restore it, and answers its title.
pub fn restore_key<'a>(
    engine: Box<dyn ResourceEngine + 'a>,
    written_by: laravel::Result<(String, Value, Origin)>,
    key: &'a str,
) -> BoxFuture<'a, Option<String>> {
    Box::pin(async move {
        let engine = &*engine;
        let record = find_locked(engine, key).await?.ok_or_else(|| laravel::abort(404))?;
        if !engine.query()?.model().is_trashed(&record)? {
            return Err(laravel::abort(404));
        }
        engine.allows(&record, RecordAbility::Restore).await?.authorize()?;
        let title = title_of(engine, &record)?;
        let passwords = Passwords::of_form(engine.edit_form().form);
        let hooks = engine.trash_hooks()?;
        let deleting = Deleting::of(engine, &passwords, &record)?;
        restore(deleting, &*hooks, written_by, record).await?;
        Ok(title)
    })
}
