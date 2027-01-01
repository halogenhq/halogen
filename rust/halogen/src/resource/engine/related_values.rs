//! The values of a form that rows outside the record's own hold, which a save takes from its input and writes beside
//! the record's row: the links of a `#[belongs_to_many]` field, the items of a has-many repeater, the record of a
//! layout over a `#[has_one]` relation, which follow the record, or over a `#[belongs_to]` relation, which precedes it,
//! a relation manager's join row and a plugin's value. The write path asks each through [`RelatedValue`] alone.

use std::any::Any;
use std::sync::{Arc, Mutex};

use laravel::db::{self, TransactionObserver};
use serde_json::{Map, Value};

use super::children::field_of;
use super::model::ModelFacts;
use super::writer::Writer;
use super::writes::{EditForm, record_object};
use crate::PolicyAbility;
use crate::action::Replica;
use crate::events::FieldChange;
use crate::form::input::FormInput;
use crate::form::item_passwords::leave_item_passwords_out;
use crate::form::passwords::Passwords;
use crate::form::spec::FormSpec;
use crate::form::{FieldAccess, FileRules, ItemKeys, KeptUpload, Rollback, StoredFiles, UploadTarget, kept_upload};
use crate::panel::Decider;
use crate::resource::{BoxFuture, ErasedRecord};
use crate::schema::CheckboxListOptions;

/// What a save takes from its input for one related value, which only that value reads.
pub(crate) type Taken = Box<dyn Any + Send>;

/// One field's value that rows outside the record's own hold. The field is the form's, so its rules, its visibility
/// and its access decide what reaches the value, as they do a column's.
pub(crate) trait RelatedValue: Send + Sync {
    /// The field's name, which keys the value in the form's state, the input and the record's attributes.
    fn name(&self) -> &'static str;

    /// The value that `record` holds, as it is stored, locked until the save's transaction ends when `lock`: `None`
    /// when `edit`'s form has no field of it.
    fn load<'a>(
        &'a self,
        edit: &'a EditForm<'a>,
        record: &'a ErasedRecord<'a>,
        lock: bool,
    ) -> BoxFuture<'a, Option<Value>>;

    /// Whether a save that changes the value alone moves the record's version column. A value that doesn't is hashed
    /// into the version of the record's page.
    fn moves_version(&self) -> bool {
        false
    }

    /// What of `value`, the field's value as the edit page holds it, the page's version hashes.
    fn versioned(&self, value: Value) -> Value {
        value
    }

    /// Narrows `access`, the writer's to the form's fields, by what they may do with the rows that the value keeps for
    /// `record`, or that a create makes without one. None by default.
    fn access<'a>(
        &'a self,
        edit: &'a EditForm<'a>,
        writer: &'a dyn Writer,
        record: Option<&'a ErasedRecord<'a>>,
        access: &'a mut FieldAccess,
    ) -> BoxFuture<'a, ()> {
        let _ = (edit, writer, record, access);
        Box::pin(async { Ok(()) })
    }

    /// Whether a create of the model can't do without the value, which the save validates as a required field.
    fn is_required_by(&self, model: &ModelFacts) -> bool {
        let _ = model;
        false
    }

    /// Whether the save pairs the items that `input` sends with the related records by the keys that they carry, which
    /// [`ItemKeys`] reads before the validation drops them.
    fn pairs_items(&self) -> bool {
        false
    }

    /// Checks what `input` writes beside the field's own rules, against `record`, the record that an edit changes,
    /// and `stored`, its values, with `files`, the uploads that the save may take.
    fn check<'a>(
        &'a self,
        form: &'a FormSpec,
        writer: &'a dyn Writer,
        input: &'a FormInput,
        record: Option<&'a ErasedRecord<'a>>,
        stored: Option<&'a Map<String, Value>>,
        files: &'a RelatedFiles,
    ) -> BoxFuture<'a, ()> {
        let _ = (form, writer, input, record, stored, files);
        Box::pin(async { Ok(()) })
    }

    /// Whether `form`, which `keys` pair with their records, was entered over other rows than `stored`, the record's
    /// values, holds: another save changed them since the user opened the record, though the save may carry no version.
    fn is_overtaken(&self, edit: &EditForm<'_>, form: &FormInput, keys: &ItemKeys, stored: &Value) -> bool {
        let _ = (edit, form, keys, stored);
        false
    }

    /// Takes what the save writes out of `form`, before the resource's hooks see the input: `None` when the input
    /// leaves the value as it is. `keys` are the keys of the related records that the input's items carry.
    fn take(&self, edit: &EditForm<'_>, form: &mut FormInput, keys: &ItemKeys) -> Option<Taken>;

    /// Writes `taken` as `write` says, inside the save's transaction, and returns the field's change when the value
    /// changed.
    fn write<'a>(&'a self, write: RelatedWrite<'a>, taken: Taken) -> BoxFuture<'a, Option<FieldChange>>;

    /// The options that the field offers `user` for `record`, the record that the page shows or `None` on create:
    /// `None` for a value that offers none for each record.
    fn options<'a>(
        &'a self,
        record: Option<&'a ErasedRecord<'a>>,
        user: &'a (dyn Any + Send + Sync),
    ) -> BoxFuture<'a, Option<CheckboxListOptions>> {
        let _ = (record, user);
        Box::pin(async { Ok(None) })
    }

    /// The abilities over the record that the value asks and that have a name, with what decides each. None by default.
    fn abilities(&self) -> Vec<(PolicyAbility, Decider)> {
        Vec::new()
    }

    /// What the value can't work with, which the boot reports. None by default.
    fn problems(&self) -> Vec<String> {
        Vec::new()
    }

    /// Whether the save writes the value before the record's own row, as `write_before` does.
    fn precedes(&self) -> bool {
        false
    }

    /// Gives `write.record`, a copy of `source` that a replicate made, the value that `source` holds. A value that
    /// doesn't leaves the copy without it.
    fn replicate<'a>(&'a self, write: RelatedWrite<'a>, source: &'a ErasedRecord<'a>) -> BoxFuture<'a, ()> {
        let _ = (write, source);
        Box::pin(async { Ok(()) })
    }

    /// Whether an import's column may write the value, which [`import`](Self::import) reads from a cell.
    fn imports(&self) -> bool {
        false
    }

    /// The value that an import's `cell` writes, as the form's input takes it, for `user`.
    fn import<'a>(&'a self, cell: &'a str, user: &'a (dyn Any + Send + Sync)) -> BoxFuture<'a, Value> {
        let _ = (cell, user);
        Box::pin(async { Err(laravel::Error::msg("a related value that no import writes")) })
    }

    /// Writes `taken` before the record's own row, which an update has, and hands `form` what the record takes from
    /// it, such as the key of a related record that it created for its foreign key.
    fn write_before<'a>(
        &'a self,
        write: PrecedingWrite<'a>,
        form: &'a mut FormInput,
        taken: Taken,
    ) -> BoxFuture<'a, Option<FieldChange>> {
        let _ = (write, form, taken);
        Box::pin(async {
            Err(laravel::Error::msg(
                "a related value that follows the record is written after it",
            ))
        })
    }
}

/// A save's write of a related value beside `record`, which the save `created` or updated.
#[derive(Clone, Copy)]
pub(crate) struct RelatedWrite<'a> {
    pub(crate) edit: &'a EditForm<'a>,
    pub(crate) writer: &'a dyn Writer,
    pub(crate) record: &'a ErasedRecord<'a>,
    pub(crate) created: bool,
    /// The keys of the related records that an update's version check read and locked.
    pub(crate) checked: Option<&'a ItemKeys>,
    pub(crate) files: &'a RelatedFiles,
}

/// The files of a save's related values: where the upload route kept the uploads of the resource's form, or of an
/// action's modal, the uploads that the values took, which go once the save commits, and the work that undoes what they
/// wrote outside the database, once it rolls back. The save's [`StoredFiles`] end them.
pub(crate) struct RelatedFiles {
    target: UploadTarget,
    left: Mutex<Left>,
}

#[derive(Default)]
struct Left {
    uploads: Vec<KeptUpload>,
    rollbacks: Vec<Rollback>,
    transaction: Option<TransactionObserver>,
}

impl RelatedFiles {
    /// The files of a save of the resource whose slug is `slug`.
    pub(crate) fn of(slug: &str) -> Self {
        Self::new(UploadTarget::Resource(slug.to_owned()))
    }

    /// The files of a write whose form uploads for `target`.
    pub(crate) fn new(target: UploadTarget) -> Self {
        Self {
            target,
            left: Mutex::default(),
        }
    }

    /// The upload that `token` names for the field `field`, which this save may take, or none.
    pub(crate) async fn find(
        &self,
        field: &str,
        token: &str,
        rules: Option<&FileRules>,
    ) -> laravel::Result<Option<KeptUpload>> {
        kept_upload(&self.target, field, token, rules).await
    }

    /// Takes the upload that `token` names for the field `field`, which goes once the save commits.
    pub(crate) async fn take(
        &self,
        field: &str,
        token: &str,
        rules: Option<&FileRules>,
    ) -> laravel::Result<Option<KeptUpload>> {
        let found = self.find(field, token, rules).await?;
        if let Some(upload) = &found {
            self.with(|left| left.uploads.push(upload.clone()));
        }
        Ok(found)
    }

    /// Keeps `rollback` for the rollback of the transaction that the write runs in.
    pub(crate) fn push(&self, rollback: Rollback) {
        self.with(|left| left.rollbacks.push(rollback));
    }

    fn with(&self, change: impl FnOnce(&mut Left)) {
        let mut left = self.left.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        if left.transaction.is_none() {
            left.transaction = db::observe_transaction();
        }
        change(&mut left);
    }

    /// Hands what the values left to `files`, which end it as the save ended.
    pub(crate) fn settle_with(&self, files: &mut StoredFiles) {
        let left = std::mem::take(&mut *self.left.lock().unwrap_or_else(std::sync::PoisonError::into_inner));
        files.add_related(left.uploads, left.rollbacks, left.transaction);
    }
}

/// A save's write of a related value before `record`, the one that an update has.
#[derive(Clone, Copy)]
pub(crate) struct PrecedingWrite<'a> {
    pub(crate) edit: &'a EditForm<'a>,
    pub(crate) writer: &'a dyn Writer,
    pub(crate) record: Option<&'a ErasedRecord<'a>>,
    /// The keys of the related records that an update's version check read and locked.
    pub(crate) checked: Option<&'a ItemKeys>,
}

/// What a save took for each related value that its input writes.
pub(crate) struct TakenValues<'a>(Vec<(&'a dyn RelatedValue, Taken)>);

impl<'a> TakenValues<'a> {
    pub(crate) fn take(edit: &EditForm<'a>, form: &mut FormInput, keys: &ItemKeys) -> Self {
        Self(
            edit.related_values()
                .filter_map(|value| Some((value, value.take(edit, form, keys)?)))
                .collect(),
        )
    }

    /// Writes each value that precedes the record as `write` says, handing `form` what the record takes from it, and
    /// returns the changes of those that changed. The others wait for [`write`](Self::write).
    pub(crate) async fn write_preceding(
        &mut self,
        write: PrecedingWrite<'_>,
        form: &mut FormInput,
    ) -> laravel::Result<Vec<FieldChange>> {
        let (preceding, following) = std::mem::take(&mut self.0)
            .into_iter()
            .partition::<Vec<_>, _>(|(value, _)| value.precedes());
        self.0 = following;
        let mut changes = Vec::new();
        for (value, taken) in preceding {
            changes.extend(value.write_before(write, form, taken).await?);
        }
        Ok(Passwords::of(write.edit.form.fields()).mask(changes))
    }

    /// Writes each value that follows the record as `write` says, and returns the changes of those that changed.
    pub(crate) async fn write(self, write: RelatedWrite<'_>) -> laravel::Result<Vec<FieldChange>> {
        let mut changes = Vec::new();
        for (value, taken) in self.0 {
            changes.extend(value.write(write, taken).await?);
        }
        Ok(Passwords::of(write.edit.form.fields()).mask(changes))
    }
}

/// What a replicate copies: `record`, without what `replica` leaves out, for a user who has `access` to the form's
/// fields.
pub(crate) struct Copied<'a> {
    pub record: &'a ErasedRecord<'a>,
    pub replica: &'a Replica,
    pub access: Arc<FieldAccess>,
}

/// The values that a copy of `record` starts from, as its edit page shows them to a user who has `access` to the form's
/// fields, with the related values that `replica` takes, and the labels of the lists that it goes without, since the user
/// may not create their items.
pub(crate) async fn copied_values(
    edit: &EditForm<'_>,
    writer: &dyn Writer,
    access: &FieldAccess,
    replica: &Replica,
    record: &ErasedRecord<'_>,
) -> laravel::Result<(Map<String, Value>, Vec<String>)> {
    let copies = |name: &str| replica.copied_items().contains(&name);
    let mut left = Vec::new();
    let mut related = Map::new();
    let mut children = Vec::new();
    for link in &edit.writes.links {
        let Some(field) = field_of(edit.form, link.name()) else {
            continue;
        };
        let is_repeater = field.items().is_some();
        let taken = if is_repeater {
            copies(link.name())
        } else {
            !replica.excludes(link.name())
        };
        if !taken || access.is_hidden(link.name()) {
            continue;
        }
        let Some(loaded) = link.load(edit, record, false).await? else {
            continue;
        };
        if !access.is_read_only(link.name()) {
            related.insert(link.name().to_owned(), loaded);
        } else if is_repeater && loaded.as_array().is_some_and(|items| !items.is_empty()) {
            left.push(field.label());
        }
    }
    for fact in edit.writes.children.iter().filter(|fact| copies(fact.name())) {
        if let Some(field) = field_of(edit.form, fact.name())
            && let Some(loaded) = fact.load(edit, record, false).await?
        {
            related.insert(fact.name().to_owned(), loaded);
            children.push((fact, field));
        }
    }
    let mut related = record_object(edit.record, edit.form.format_states(Value::Object(related))?)?;
    for (fact, field) in children {
        if let Some(items) = related.get_mut(fact.name()) {
            fact.renew(writer, field, access, items, &mut left).await?;
        }
    }
    let mut values = record_object(edit.record, edit.edit_record(record)?)?;
    values.extend(related);
    leave_item_passwords_out(edit.form.fields(), &mut values);
    Ok((values, left))
}

/// Gives `write.record`, the copy that a replicate created, the related values of `source` that copy themselves and
/// whose fields the user may write.
pub(crate) async fn replicate(write: RelatedWrite<'_>, source: &Copied<'_>) -> laravel::Result<()> {
    let excluded = source.replica.excluded_related_values();
    for value in write.edit.related_values() {
        if !excluded.contains(&value.name()) && !source.access.is_locked(value.name()) {
            value.replicate(write, source.record).await?;
        }
    }
    Ok(())
}
