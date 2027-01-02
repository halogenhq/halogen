use laravel::crypt::Encrypted;
use laravel::db::{self, Direction};
use laravel::hash::PasswordHash;
use laravel::model::Column;
use laravel::validation::{InvalidInput, Rule};
use serde_json::{Map, Value};

use super::ResourceEngine;
use super::children::{ChildFact, Untrashed};
use super::deletes::Trash;
use super::facts::RecordFacts;
use super::finders::{find, find_locked};
use super::join_rows::JoinRowValue;
use super::links::LinkFact;
use super::model::ModelFacts;
use super::query::ModelQuery;
use super::related_values::{Copied, PrecedingWrite, RelatedFiles, RelatedValue, RelatedWrite, TakenValues, replicate};
use super::source::{ModelSource, RecordSource};
use super::writer::Writer;
use crate::events::{FieldChange, MASKED, RecordCreated, RecordUpdated};
use crate::form::input::FormInput;
use crate::form::item_passwords::ItemPasswords;
use crate::form::left_empty::remove_at;
use crate::form::passwords::Passwords;
use crate::form::spec::FormSpec;
use crate::form::translatable::{Translating, is_blank};
use crate::form::{FieldAccess, ItemKeys, Operation, StoredFiles, fields_of_page, with_attribute, word};
use crate::http::precognition::Precognition;
use crate::macro_support::{boxed, dispatch_write, pinned};
use crate::model_database::{is_null, is_too_long, lost_race, transaction_on};
use crate::resource::writes::{SaveTransactions, takes_files};
use crate::resource::{
    BoxFuture, Conflict, ErasedRecord, Preview, SavedRecord, Update, Write, WriteKind, version_token,
};
use crate::table::{ReorderColumn, is_backwards, option_text};
use crate::trace::Trace;
use crate::version::{ExpectedVersion, VersionMissing, etag};
use crate::{Notification, RecordAbility, schema, tenancy};

/// What the engine knows of a resource's writes, which `#[halogen::resource]` gathers once per
/// resource.
#[derive(Debug, Default)]
pub struct WriteFacts {
    /// The resource's own `database_transactions`, if it sets it.
    pub database_transactions: Option<bool>,
    /// Whether a save checks that the record doesn't nest under itself, which locks rows.
    pub has_tree: bool,
    /// Whether the resource's `form_locked` may lock a record's form.
    pub has_form_locked: bool,
    /// Whether the resource's `mutate_before_fill` may change what the form shows of a record.
    pub has_fill: bool,
    /// Whether the resource's `create_record` inserts its records.
    pub creates_itself: bool,
    /// Whether an update checks the version that it names (D24).
    pub version_check: bool,
    /// The column whose value is a record's version token: the resource's `version`, or else the
    /// model's `updated_at`.
    pub version_column: Option<&'static str>,
    /// The columns of the form's fields, whose changes a write's event carries, each with whether
    /// its type keeps its value secret (D25).
    pub changed: Vec<(&'static str, bool)>,
    /// The form's `#[belongs_to_many]` fields.
    pub links: Vec<LinkFact>,
    /// The form's has-many repeaters and its layouts over related records.
    pub children: Vec<ChildFact>,
    /// The writes of the resource's trash, when it soft-deletes its records.
    pub trash: Option<Trash>,
    /// The representation of a resource without pages, whose fields' changes a write's event carries, as the
    /// clients that read them see them.
    pub representation: Option<fn(&ErasedRecord<'_>) -> laravel::Result<Value>>,
}

/// A resource's form as its pages show a record and its saves write one.
#[derive(Clone, Copy)]
pub struct EditForm<'a> {
    /// The form.
    pub form: &'a FormSpec,
    /// The attributes that the edit and View pages show, or `None` for a resource that shows them
    /// all.
    pub attributes: Option<&'a [&'static str]>,
    /// How the records read.
    pub record: &'a RecordFacts,
    /// What the engine knows of the model, or `None` for records that a store holds.
    pub model: Option<&'static ModelFacts>,
    /// What the engine knows of the writes.
    pub writes: &'static WriteFacts,
    /// The join row of a relation manager's record, which the manager's form edits beside it.
    pub join_row: Option<&'a JoinRowValue>,
    /// The versions that the records keep themselves, as a store's may.
    pub versions: Option<&'a dyn RecordVersions>,
    /// What keeps the related records that the form edits out of the trash of their resource.
    pub untrashed: Untrashed,
}

impl std::fmt::Debug for EditForm<'_> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("EditForm")
            .field("record", &self.record)
            .finish_non_exhaustive()
    }
}

/// The versions that a resource's records keep themselves (D24), such as a file's modification time in a store.
pub trait RecordVersions: Send + Sync {
    /// The version of `record`, or `None` when it keeps none, and the engine hashes its edit record.
    fn version<'a>(&'a self, record: &'a ErasedRecord<'a>) -> BoxFuture<'a, Option<String>>;
}

impl<'f> EditForm<'f> {
    /// `record`, projected to the attributes that the edit and View pages show.
    ///
    /// # Errors
    ///
    /// Fails when the record isn't one of the model's, or doesn't serialize.
    pub fn edit_record(&self, record: &ErasedRecord<'_>) -> laravel::Result<Value> {
        let values = match self.attributes {
            Some(names) => Value::Object(self.record.attributes(record, names, Map::new())?),
            None => self.record.json(record)?,
        };
        self.form.format_states(values)
    }

    /// The record of the edit page: `record`'s edit record with the items of the has-many
    /// repeaters, its version and the keys that the `#[belongs_to_many]` fields link.
    pub fn page_record<'a>(&'a self, record: &'a ErasedRecord<'a>) -> BoxFuture<'a, Value> {
        Box::pin(async move {
            let mut values = self.edit_values(record, false).await?;
            if self.writes.version_check {
                let version = match self.own_version(record).await? {
                    Some(version) => version,
                    None => self.version_of(record, &values)?,
                };
                if let Value::Object(values) = &mut values {
                    let tag = self.tag_of(record, &version)?;
                    values.insert(schema::RECORD_VERSION.to_owned(), Value::String(tag));
                }
            }
            if let Value::Object(values) = &mut values {
                self.hide_item_passwords(record, values).await?;
            }
            Ok(values)
        })
    }

    // Leaves the passwords in the lists of `shown`, the values of `record`, out, once its version covers them.
    async fn hide_item_passwords(
        &self,
        record: &ErasedRecord<'_>,
        shown: &mut Map<String, Value>,
    ) -> laravel::Result<()> {
        if let Some(passwords) = ItemPasswords::of(self.form.fields())? {
            let stored = record_object(self.record, self.stored_values(record).await?)?;
            passwords.hide(shown, &stored);
        }
        Ok(())
    }

    /// The values that plugins' fields keep in rows of their own for `record`, by field, but those of the fields
    /// that `hidden` says the user doesn't see, which an infolist's entries show.
    pub fn plugin_values<'a>(
        &'a self,
        record: &'a ErasedRecord<'a>,
        hidden: &'a (dyn Fn(&str) -> bool + Send + Sync),
    ) -> BoxFuture<'a, Map<String, Value>> {
        Box::pin(async move {
            let mut values = Map::new();
            for field in self.form.fields().filter(|field| !hidden(field.name())) {
                if let Some(value) = field.related_value()
                    && let Some(loaded) = value.load(self, record, false).await?
                {
                    values.insert(value.name().to_owned(), loaded);
                }
            }
            Ok(values)
        })
    }

    // The edit record with its related values, as the edit page shows them, locked when `lock`.
    async fn edit_values(&self, record: &ErasedRecord<'_>, lock: bool) -> laravel::Result<Value> {
        let mut values = self.edit_record(record)?;
        self.add_related(record, &mut values, lock, true).await?;
        Ok(values)
    }

    // The record as it is stored, with its related values, which an edit's conditions read for the fields that its
    // input leaves out.
    async fn stored_values(&self, record: &ErasedRecord<'_>) -> laravel::Result<Value> {
        let mut values = self.record.json(record)?;
        self.add_related(record, &mut values, false, false).await?;
        Ok(values)
    }

    // Adds `record`'s related values to `json`, as the edit page shows them when `format`, else as they are stored.
    async fn add_related(
        &self,
        record: &ErasedRecord<'_>,
        json: &mut Value,
        lock: bool,
        format: bool,
    ) -> laravel::Result<()> {
        let mut related = Map::new();
        for value in self.related_values() {
            if let Some(loaded) = value.load(self, record, lock).await? {
                related.insert(value.name().to_owned(), loaded);
            }
        }
        let related = if format {
            self.form.format_states(Value::Object(related))?
        } else {
            Value::Object(related)
        };
        if let (Value::Object(json), Value::Object(related)) = (&mut *json, related) {
            json.extend(related);
        }
        Ok(())
    }

    /// The record's own version token (D24), which a list's row carries, or `None` for a resource
    /// without its version check. It covers neither the records of the form's has-many repeaters nor, in
    /// a hash, the links of its `#[belongs_to_many]` fields, which [`page_version`](Self::page_version)
    /// does.
    ///
    /// # Errors
    ///
    /// Fails as [`edit_record`](Self::edit_record) does.
    pub async fn current_version(&self, record: &ErasedRecord<'_>) -> laravel::Result<Option<Value>> {
        if !self.writes.version_check {
            return Ok(None);
        }
        if let Some(version) = self.own_version(record).await? {
            return Ok(Some(version));
        }
        if !self.hashes_unversioned()
            && let Some(version) = self.version_column(record)?
        {
            return Ok(Some(version));
        }
        Ok(Some(self.version_of(record, &self.edit_record(record)?)?))
    }

    /// The version token that the edit page and the API give `record`, which covers what the form
    /// writes beside its columns, or `None` for a resource without its version check.
    ///
    /// # Errors
    ///
    /// Fails as [`edit_record`](Self::edit_record) does, or when the related records don't load.
    pub async fn page_version(&self, record: &ErasedRecord<'_>) -> laravel::Result<Option<Value>> {
        if !self.writes.version_check || !self.pages_version_covers_more() {
            return self.current_version(record).await;
        }
        let values = self.edit_values(record, false).await?;
        self.version_of(record, &values).map(Some)
    }

    /// The entity tag of the record's own version, as a row's or a header's action receives it.
    ///
    /// # Errors
    ///
    /// Fails as [`current_version`](Self::current_version) does.
    pub async fn version_tag(&self, record: &ErasedRecord<'_>) -> laravel::Result<Option<String>> {
        self.current_version(record)
            .await?
            .map(|version| self.tag_of(record, &version))
            .transpose()
    }

    pub(crate) fn tag_of(&self, record: &ErasedRecord<'_>, version: &Value) -> laravel::Result<String> {
        Ok(etag(&self.record.route_key_of(record)?, version))
    }

    /// The version token that an action's run compares with `expected`: the record's own, which a row
    /// carries, or else the one that the edit page or an API client read.
    pub(crate) async fn version_beside(
        &self,
        record: &ErasedRecord<'_>,
        expected: &ExpectedVersion,
    ) -> laravel::Result<Option<Value>> {
        let own = self.current_version(record).await?;
        match &own {
            Some(version)
                if self.pages_version_covers_more() && expected.is_compared() && !expected.allows(version) =>
            {
                self.page_version(record).await
            }
            _ => Ok(own),
        }
    }

    /// The values of the form that rows outside the record's own hold.
    pub(crate) fn related_values(&self) -> impl Iterator<Item = &'f dyn RelatedValue> + use<'f> {
        let writes: &'static WriteFacts = self.writes;
        let links = writes.links.iter().map(|link| link as &dyn RelatedValue);
        let children = writes.children.iter().map(|fact| fact as &dyn RelatedValue);
        let join_row = self.join_row.map(|join_row| join_row as &dyn RelatedValue);
        let plugins = self.form.fields().filter_map(|field| field.related_value());
        links.chain(children).chain(join_row).chain(plugins)
    }

    /// What the writer may do with the fields of the related values of `record`, or of a create without one, as each
    /// value narrows it, such as a layout by the policy of its record's resource.
    pub(crate) async fn related_access(
        &self,
        writer: &dyn Writer,
        record: Option<&ErasedRecord<'_>>,
    ) -> laravel::Result<FieldAccess> {
        let mut access = FieldAccess::default();
        for value in self.related_values() {
            value.access(self, writer, record, &mut access).await?;
        }
        Ok(access)
    }

    // The keys of the related records that the items of `input` carry, which a value that pairs items with their
    // records reads, before the validation drops them.
    fn item_keys(&self, input: &Map<String, Value>) -> Option<ItemKeys> {
        self.related_values()
            .any(|value| value.pairs_items())
            .then(|| ItemKeys::of(self.form, input))
    }

    // Whether `form` was entered over other rows than a related value of `stored` holds.
    fn is_overtaken(&self, form: &FormInput, keys: &ItemKeys, stored: &Value) -> bool {
        self.related_values()
            .any(|value| value.is_overtaken(self, form, keys, stored))
    }

    // Whether a save changes a related value without moving the record's version column, as it does a has-many
    // repeater's items, so that the page's version hashes the value beside the column.
    fn hashes_unversioned(&self) -> bool {
        self.related_values().any(|value| !value.moves_version())
    }

    // Whether a change of the related value `name` moved the record's version column.
    fn moves_version(&self, name: &str) -> bool {
        self.related_values()
            .any(|value| value.name() == name && value.moves_version())
    }

    // A save that changes a related value alone moves the version's column, which nothing moves for a model without one.
    fn hashes_related_values(&self) -> bool {
        self.writes.version_column.is_none() && self.related_values().next().is_some()
    }

    fn pages_version_covers_more(&self) -> bool {
        self.hashes_unversioned() || self.hashes_related_values()
    }

    // Whether `input`, a save at `expected`, writes nothing that only the page's version covers and `expected` is still
    // `record`'s own, as an editable cell sends its row's and an undo the one that its run left.
    async fn is_own_version(
        &self,
        record: &ErasedRecord<'_>,
        expected: &ExpectedVersion,
        input: &Map<String, Value>,
    ) -> laravel::Result<bool> {
        let hashes_all = self.hashes_related_values();
        let writes_more = self
            .related_values()
            .filter(|value| hashes_all || !value.moves_version())
            .any(|value| input.contains_key(value.name()));
        let own = self.current_version(record).await?;
        Ok(!writes_more && own.is_some_and(|own| expected.allows(&own)))
    }

    // A has-many repeater's related records and a join row change without the record, whose version column stays as it
    // was, so the token is a hash of the column's value and of `projected`, the edit record, which holds them.
    fn version_of(&self, record: &ErasedRecord<'_>, projected: &Value) -> laravel::Result<Value> {
        let projected = self.versioned(projected);
        let mut column = self.version_column(record)?;
        if self.hashes_unversioned() {
            column = column
                .map(|column| version_token(None, &Value::Array(vec![column, projected.clone()])))
                .transpose()?;
        }
        version_token(column, &projected)
    }

    // `projected` with what each related value versions, in place of what it loaded to show.
    fn versioned(&self, projected: &Value) -> Value {
        let mut projected = projected.clone();
        if let Value::Object(values) = &mut projected {
            for value in self.related_values() {
                if let Some(held) = values.get_mut(value.name()) {
                    *held = value.versioned(std::mem::take(held));
                }
            }
        }
        projected
    }

    fn version_column(&self, record: &ErasedRecord<'_>) -> laravel::Result<Option<Value>> {
        let (Some(name), Some(model)) = (self.writes.version_column, self.model) else {
            return Ok(None);
        };
        Ok(model.column_value(record, name)?.and_then(token))
    }

    // The version that `record` keeps itself, as a store's may.
    async fn own_version(&self, record: &ErasedRecord<'_>) -> laravel::Result<Option<Value>> {
        let Some(versions) = self.versions else {
            return Ok(None);
        };
        Ok(versions.version(record).await?.map(Value::String))
    }

    /// What a write changed in the fields of the form from `before` to `after`, as [`changes`] tells it of a model's
    /// columns. A store's record compares the values that it serializes.
    ///
    /// # Errors
    ///
    /// Fails when a record isn't one of the resource's, or doesn't serialize.
    pub fn changes(
        &self,
        before: Option<&ErasedRecord<'_>>,
        after: Option<&ErasedRecord<'_>>,
    ) -> laravel::Result<Vec<FieldChange>> {
        match (self.writes.representation, self.model) {
            (Some(represent), _) => represented_changes(represent, before, after),
            (None, Some(model)) => changes(model, self.writes, &Passwords::of_form(self.form), before, after),
            (None, None) => field_changes(self.record, self.form, before, after),
        }
    }

    fn transactions(&self, declared: &FormSpec, kind: &WriteKind) -> SaveTransactions {
        SaveTransactions {
            has_tree: self.writes.has_tree,
            has_related_values: self.related_values().next().is_some(),
            has_form_locked: self.writes.has_form_locked,
            has_files: takes_files(declared, kind),
        }
    }
}

// A version column's value as a token: an integer, or a time as text.
fn token(value: db::Value<'_>) -> Option<Value> {
    Some(match value {
        db::Value::SmallInteger(Some(value)) => value.into(),
        db::Value::Integer(Some(value)) => value.into(),
        db::Value::BigInteger(Some(value)) => value.into(),
        db::Value::UnsignedInteger(Some(value)) => value.into(),
        db::Value::Timestamp(Some(value)) => Value::String(value.to_string()),
        db::Value::DateTime(Some(value)) => Value::String(value.to_string()),
        _ => return None,
    })
}

/// A save of one record as the resource's typed code makes it: its hooks, with the extra input that
/// it took from the form, and the model's writes. A hook that the resource doesn't declare is `None`.
pub trait RecordSave: Send + Sync {
    /// The resource's `mutate_before_create`.
    fn mutate_before_create<'a>(&'a self, form: &'a mut FormInput) -> Option<BoxFuture<'a, ()>>;

    /// The resource's `before_create`.
    fn before_create(&self) -> Option<BoxFuture<'_, ()>>;

    /// Inserts the record that `form` describes through the model's setters, or through the
    /// action's or the resource's replaced create. With `translations`, `form` holds each
    /// translatable column's empty map, and the insert then writes the maps that `translations`
    /// sets on the record it created, as an update.
    fn insert<'a>(
        &'a self,
        form: FormInput,
        translations: Option<CreatedTranslations<'a>>,
    ) -> BoxFuture<'a, ErasedRecord<'static>>;

    /// The resource's `after_create`.
    fn after_create<'a>(&'a self, record: &'a ErasedRecord<'a>) -> Option<BoxFuture<'a, ()>>;

    /// The resource's `mutate_before_save`.
    fn mutate_before_save<'a>(
        &'a self,
        form: &'a mut FormInput,
        record: &'a ErasedRecord<'a>,
    ) -> Option<BoxFuture<'a, ()>>;

    /// The resource's `before_save`.
    fn before_save<'a>(&'a self, record: &'a ErasedRecord<'a>) -> Option<BoxFuture<'a, ()>>;

    /// Writes `form` to `record`, as [`insert`](Self::insert) inserts one, or leaves it when a store finds that another
    /// save changed it since `version`, the one that the save carries.
    fn update<'a>(
        &'a self,
        record: &'a mut ErasedRecord<'static>,
        form: FormInput,
        version: Option<&'a Value>,
    ) -> BoxFuture<'a, Saved>;

    /// The resource's `after_save`.
    fn after_save<'a>(&'a self, record: &'a ErasedRecord<'a>) -> Option<BoxFuture<'a, ()>>;
}

/// What an update of a record did.
#[derive(Debug)]
pub enum Saved {
    /// It wrote the record.
    Written,
    /// It wrote nothing, since another save changed the record, which it holds as that save left it.
    Stale(ErasedRecord<'static>),
}

/// The translations of a create, which its insert sets on the record that it created through the
/// panel's translation driver.
pub struct CreatedTranslations<'a> {
    translating: &'a Translating,
    model: &'a ModelFacts,
}

impl std::fmt::Debug for CreatedTranslations<'_> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("CreatedTranslations").finish_non_exhaustive()
    }
}

impl CreatedTranslations<'_> {
    /// The input that writes each translatable column as the driver leaves it, once it has set the
    /// create's translations on a copy of `record`.
    ///
    /// # Errors
    ///
    /// When the driver, the model's mutator or a listener of the package's event fails.
    pub async fn input(&self, record: &ErasedRecord<'_>) -> laravel::Result<FormInput> {
        Ok(FormInput::of(self.translating.values(self.model, record).await?))
    }
}

/// The page and the toast that a resource's hooks choose for a record that a save wrote.
#[derive(Debug, Default)]
pub struct SavedPage {
    /// The URL that the resource's `create_page_redirect` or `edit_page_redirect` gives.
    pub redirect: Option<String>,
    /// The toast that the resource's `created_notification` or `saved_notification` gives, if it
    /// has one.
    pub notification: Option<Option<Notification>>,
}

/// Creates a record from `write` through `declared`, the resource's form or a create option form's.
pub fn store<'a>(
    engine: Box<dyn ResourceEngine + 'a>,
    writer: Box<dyn Writer + 'a>,
    declared: &'a FormSpec,
    write: Write,
) -> BoxFuture<'a, SavedRecord> {
    Box::pin(async move { store_record(&*engine, &*writer, declared, write).await })
}

pub(crate) async fn store_record(
    engine: &dyn ResourceEngine,
    writer: &dyn Writer,
    declared: &FormSpec,
    write: Write,
) -> laravel::Result<SavedRecord> {
    store_copy(engine, writer, declared, write, None).await
}

/// Creates a record from `write`, as [`store_record`] does, as the copy of `source` that a replicate makes.
pub(crate) async fn store_copy(
    engine: &dyn ResourceEngine,
    writer: &dyn Writer,
    declared: &FormSpec,
    write: Write,
    source: Option<Copied<'_>>,
) -> laravel::Result<SavedRecord> {
    store_or_preview(engine, writer, declared, write, source, None).await
}

/// What a create from `write` would write, as its event would carry it: it fails where the create would, and runs
/// the model's insert in a transaction that it rolls back, with the resource's `mutate_before_create` alone of its
/// hooks, the model's own, and no event.
pub fn preview_store<'a>(
    engine: Box<dyn ResourceEngine + 'a>,
    writer: Box<dyn Writer + 'a>,
    declared: &'a FormSpec,
    write: Write,
) -> BoxFuture<'a, Preview> {
    Box::pin(async move {
        refuse_untransacted(&*engine)?;
        let mut previewed = None;
        let created = store_or_preview(&*engine, &*writer, declared, write, None, Some(&mut previewed)).await;
        previewed.map(Preview::Changes).ok_or_else(|| {
            created
                .err()
                .unwrap_or_else(|| laravel::Error::msg("the preview wrote"))
        })
    })
}

// A preview leaves what it would write in `previewed`, and rolls it back.
async fn store_or_preview(
    engine: &dyn ResourceEngine,
    writer: &dyn Writer,
    declared: &FormSpec,
    write: Write,
    source: Option<Copied<'_>>,
    previewed: Option<&mut Option<Vec<FieldChange>>>,
) -> laravel::Result<SavedRecord> {
    let mut write = write;
    let action = write.kind.traced("store");
    let trace = Trace::new(engine.slug(), action);
    let replaceable = write.kind.is_replaceable() && previewed.is_none();
    engine.authorize_create(trace).await?;
    let edit = engine.edit_form();
    let related = edit.related_access(writer, None).await?;
    write.values.retain(|field, _| !related.is_locked(field));
    let item_keys = edit.item_keys(&write.values).unwrap_or_default();
    let enabled = writer.database_transactions(edit.writes.database_transactions).await?;
    let transactions = edit.transactions(declared, &write.kind).create(enabled)
        || previewed.is_some()
        || is_in_transaction(engine.source())?;
    let mut files = StoredFiles::default();
    let related_files = RelatedFiles::of(engine.slug());
    let again = write.clone();
    let created = transaction(engine.source(), transactions, async || {
        let validated = validate(engine, writer, declared, Operation::Create, None, write, &related_files);
        let mut form = trace.validate(validated).await?;
        let save = engine.save(&mut form, replaceable)?;
        if previewed.is_none() {
            files = boxed(|| form.store_files(declared, engine.slug(), None, None, &item_keys)).await?;
        }
        let mut related_values = TakenValues::take(&edit, &mut form, &item_keys);
        if let Some(mutate) = save.mutate_before_create(&mut form) {
            mutate.await?;
        }
        if let Some(order) = order_of(engine).filter(|order| is_unset(&form, order.column)) {
            let above = engine
                .table()
                .declared_tree()
                .and_then(|parent| form.value(parent))
                .cloned();
            form.extend(last_place(engine, order, above.as_ref()).await?);
        }
        if let Some(hook) = save.before_create().filter(|_| previewed.is_none()) {
            hook.await?;
        }
        let preceding = PrecedingWrite {
            edit: &edit,
            writer,
            record: None,
            checked: None,
        };
        let related = related_values.write_preceding(preceding, &mut form).await?;
        // laravel-rust has no unsaved model for the driver to set translations on, so they go on the created one.
        let translating = Translating::take(declared, &mut form).await?;
        if let Some(translating) = &translating {
            form.extend(translating.empty());
        }
        let translations = match &translating {
            Some(translating) => Some(CreatedTranslations {
                translating,
                model: edit.model.ok_or_else(|| untranslated(engine.slug()))?,
            }),
            None => None,
        };
        let record = trace.write(save.insert(form, translations)).await?;
        let mut changes = edit.changes(None, Some(&record))?;
        changes.extend(related);
        let write = RelatedWrite {
            edit: &edit,
            writer,
            record: &record,
            created: true,
            checked: None,
            files: &related_files,
        };
        changes.extend(related_values.write(write).await?);
        if let Some(source) = &source {
            replicate(write, source).await?;
        }
        if let Some(previewed) = previewed {
            *previewed = Some(changes);
            return Err(rolled_back());
        }
        if let Some(hook) = save.after_create(&record) {
            hook.await?;
        }
        let (panel, actor, origin) = writer.written_by()?;
        writer
            .written()
            .of(edit.record.json(&record)?)
            .during(dispatch_write(RecordCreated {
                panel,
                resource: engine.slug().to_owned(),
                key: edit.record.key_of(&record)?,
                title: engine.reported_title(&record)?,
                actor,
                origin,
                changes,
            }))
            .await?;
        saved(engine, &record, true).await
    })
    .await;
    related_files.settle_with(&mut files);
    files.settle(&created).await;
    match created {
        Err(error) if asks_again(engine.source(), &error)? => {
            let files = RelatedFiles::of(engine.slug());
            let again = validate(engine, writer, declared, Operation::Create, None, again, &files);
            Err(refused(error, again).await)
        }
        created => created,
    }
}

/// Updates the record whose route key is `key` from `write`, as [`store`] creates one.
pub fn update<'a>(
    engine: Box<dyn ResourceEngine + 'a>,
    writer: Box<dyn Writer + 'a>,
    key: &'a str,
    write: Write,
) -> BoxFuture<'a, Update> {
    Box::pin(async move { update_record(&*engine, &*writer, key, write).await })
}

pub(crate) async fn update_record(
    engine: &dyn ResourceEngine,
    writer: &dyn Writer,
    key: &str,
    write: Write,
) -> laravel::Result<Update> {
    update_or_preview(engine, writer, key, write, None).await
}

/// What an update from `write` would write, as [`preview_store`] tells a create's, or the conflict with the save that
/// overtook its version.
pub fn preview_update<'a>(
    engine: Box<dyn ResourceEngine + 'a>,
    writer: Box<dyn Writer + 'a>,
    key: &'a str,
    write: Write,
) -> BoxFuture<'a, Preview> {
    Box::pin(async move {
        refuse_untransacted(&*engine)?;
        let mut previewed = None;
        let updated = update_or_preview(&*engine, &*writer, key, write, Some(&mut previewed)).await;
        if let Some(changes) = previewed {
            return Ok(Preview::Changes(changes));
        }
        match updated? {
            Update::Conflict(conflict) => Ok(Preview::Conflict(conflict)),
            Update::Saved(_) => Err(laravel::Error::msg("the preview wrote")),
        }
    })
}

// Takes out of a page's form the fields that the user left as empty as the page showed them, though `record` has a value
// that it doesn't serialize. A program that sends one empty clears it.
async fn keep_left_empty(
    engine: &dyn ResourceEngine,
    edit: &EditForm<'_>,
    record: &ErasedRecord<'_>,
    stored: &Value,
    keys: &ItemKeys,
    write: &mut Write,
) -> laravel::Result<()> {
    let (WriteKind::Form | WriteKind::Section, Value::Object(stored)) = (&write.kind, stored) else {
        return Ok(());
    };
    let mut names = Vec::new();
    for name in edit.form.left_empty(&write.values, stored) {
        let has_value = match edit.model {
            Some(model) => model.column_value(record, name)?.is_some_and(|value| {
                !is_null(&value) && !matches!(&value, db::Value::Text(Some(text)) if text.is_empty())
            }),
            None => true,
        };
        if has_value {
            names.push(name);
        }
    }
    if edit.writes.has_fill
        && !names.is_empty()
        && let Value::Object(mut shown) = edit.edit_values(record, false).await?
    {
        engine.fill_form(record, &mut shown).await?;
        names.retain(|name| shown.get(*name).is_none_or(Value::is_null));
    }
    write.kept = edit.form.left_empty_in_items(&write.values, stored, keys);
    for name in names {
        match write.values.get_mut(name) {
            // The locales that the user filled in are written, and the others keep their values.
            Some(Value::Object(locales)) if !locales.values().all(is_blank) => {
                locales.retain(|_, value| !is_blank(value));
            }
            _ => write.kept.push(name.to_owned()),
        }
    }
    for path in &write.kept {
        remove_at(&mut write.values, path);
    }
    Ok(())
}

async fn update_or_preview(
    engine: &dyn ResourceEngine,
    writer: &dyn Writer,
    key: &str,
    write: Write,
    previewed: Option<&mut Option<Vec<FieldChange>>>,
) -> laravel::Result<Update> {
    let edit = engine.edit_form();
    let mut write = write;
    // Validating isn't saving, so a save since the page opened is no conflict yet.
    let expected = if edit.writes.version_check && write.check.is_none() {
        write.version.clone()
    } else {
        ExpectedVersion::Any
    };
    let trace = Trace::new(engine.slug(), write.kind.traced("update"));
    let replaceable = write.kind.is_replaceable() && previewed.is_none();
    let mut record = trace.query(find(engine, key)).await?;
    authorize_update(engine, &record, trace).await?;
    if expected == ExpectedVersion::Missing {
        authorize_cell(engine, &edit, &record, &write)?;
        return Err(VersionMissing::error());
    }
    let related = edit.related_access(writer, Some(&record)).await?;
    write.values.retain(|field, _| !related.is_locked(field));
    let item_keys = edit.item_keys(&write.values).unwrap_or_default();
    let enabled = writer.database_transactions(edit.writes.database_transactions).await?;
    let transactions = edit
        .transactions(edit.form, &write.kind)
        .update(enabled, expected.is_compared())
        || previewed.is_some()
        || is_in_transaction(engine.source())?;
    // An import's row has just found its record under the import's own lock.
    let reads_again = edit.writes.has_form_locked
        || expected.is_compared()
        || transactions && !matches!(write.kind, WriteKind::Import) && engine.source().connection()?.is_some();
    let mut files = StoredFiles::default();
    let related_files = RelatedFiles::of(engine.slug());
    // The tree's own move says where the record goes.
    let takes_place = !matches!(write.kind, WriteKind::Cell(_));
    let again = write.clone();
    let updated = transaction(engine.source(), transactions, async || {
        // Inside the write's transaction, the row stays locked until it ends, so that no other save comes between
        // the checks and the write. The locked row is authorized again, since a save that came first may have taken
        // it out of the user's reach.
        if reads_again {
            record = find_locked(engine, key).await?.ok_or_else(|| laravel::abort(404))?;
            authorize_update(engine, &record, trace).await?;
        }
        authorize_cell(engine, &edit, &record, &write)?;
        let mut checked = None;
        if expected.is_compared() && !edit.is_own_version(&record, &expected, &write.values).await? {
            let theirs = edit.edit_values(&record, true).await?;
            if let Value::Object(theirs) = &theirs {
                checked = edit.item_keys(theirs);
            }
            if edit.own_version(&record).await?.is_some() || !expected.allows(&edit.version_of(&record, &theirs)?) {
                return conflict(engine, writer, &record, theirs).await;
            }
        }
        if let Some((field, message)) = write.refusal.take()
            && !is_own_choice(&edit, &record, write.values.get(&field), &field)?
        {
            let mut errors = InvalidInput::new();
            errors.add(&field, message);
            return Err(errors.into());
        }
        if let WriteKind::Cell(column) = &write.kind
            && let Some((start, end)) = engine.table().calendar.and_then(|calendar| calendar.span_of(column))
        {
            // The form's own rules read the values of the request alone, and a resize sends no start.
            let moment = |name: &str| match write.values.get(name) {
                Some(value) => Ok(value.clone()),
                None => edit.record.attribute(&record, name),
            };
            if let (Some(from), Some(until)) = (moment(start)?.as_str(), moment(end)?.as_str())
                && is_backwards(from, until)
            {
                let label = |name: &str| {
                    let field = edit.form.fields().find(|field| field.name() == name);
                    field.map_or_else(|| name.to_owned(), |field| field.label().to_lowercase())
                };
                let message = with_attribute(&word("validation.after_or_equal").await, &label(end));
                let mut errors = InvalidInput::new();
                errors.add(end, message.replace(":date", &label(start)));
                return Err(errors.into());
            }
        }
        let stored = edit.stored_values(&record).await?;
        keep_left_empty(engine, &edit, &record, &stored, &item_keys, &mut write).await?;
        let validated = validate(
            engine,
            writer,
            edit.form,
            Operation::Edit,
            Some((&record, &stored)),
            write,
            &related_files,
        );
        let mut form = trace.validate(validated).await?;
        // A list shows no form, so a cell or a move tells when an expression hides or disables a field that it writes.
        if matches!(again.kind, WriteKind::Cell(_)) && !again.values.keys().all(|field| form.takes(field)) {
            return Err(laravel::abort(403));
        }
        if edit.is_overtaken(&form, &item_keys, &stored) {
            let theirs = edit.edit_values(&record, false).await?;
            return conflict(engine, writer, &record, theirs).await;
        }
        let save = engine.save(&mut form, replaceable)?;
        let key = edit.record.key_of(&record)?;
        if previewed.is_none() {
            files = boxed(|| form.store_files(edit.form, engine.slug(), Some(&stored), Some(&key), &item_keys)).await?;
            if let Some(holders) = writer.file_holders(edit).await? {
                files.keep_held(holders);
            }
        }
        form.keep_untouched(edit.form, &stored, &item_keys);
        let mut related_values = TakenValues::take(&edit, &mut form, &item_keys);
        if let Some(mutate) = save.mutate_before_save(&mut form, &record) {
            mutate.await?;
        }
        if takes_place
            && let Some(order) = order_of(engine).filter(|order| is_unset(&form, order.column))
            && let Some(parent) = engine.table().declared_tree()
            && let Some(above) = form.value(parent).cloned()
            && option_text(&above) != option_text(&edit.record.attribute(&record, parent)?)
        {
            form.extend(last_place(engine, order, Some(&above)).await?);
        }
        if let Some(hook) = save.before_save(&record).filter(|_| previewed.is_none()) {
            hook.await?;
        }
        let before = edit.record.copy(&record)?;
        if let Some(translating) = Translating::take(edit.form, &mut form).await? {
            let model = edit.model.ok_or_else(|| untranslated(engine.slug()))?;
            form.extend(translating.values(model, &record).await?);
        }
        let preceding = PrecedingWrite {
            edit: &edit,
            writer,
            record: Some(&record),
            checked: checked.as_ref(),
        };
        let related = related_values.write_preceding(preceding, &mut form).await?;
        if let Saved::Stale(theirs) = trace.write(save.update(&mut record, form, expected.read())).await? {
            // A store that found the record changed since `version` wrote nothing, so the files go with the save.
            std::mem::take(&mut files).discard().await;
            let values = edit.edit_values(&theirs, false).await?;
            return conflict(engine, writer, &theirs, values).await;
        }
        let mut changes = edit.changes(Some(&before), Some(&record))?;
        changes.extend(related);
        let write = RelatedWrite {
            edit: &edit,
            writer,
            record: &record,
            created: false,
            checked: checked.as_ref(),
            files: &related_files,
        };
        let related = related_values.write(write).await?;
        // A save that changes links alone wrote no column, and the next save from the same version has to find that it's
        // old.
        if let Some(model) = edit.model
            && related.iter().any(|change| edit.moves_version(&change.field))
        {
            model.touch(&mut record, &before).await?;
        }
        changes.extend(related);
        if let Some(previewed) = previewed {
            *previewed = Some(changes);
            return Err(rolled_back());
        }
        if let Some(hook) = save.after_save(&record) {
            hook.await?;
        }
        if !changes.is_empty() {
            let (panel, actor, origin) = writer.written_by()?;
            writer
                .written()
                .of(edit.record.json(&record)?)
                .during(dispatch_write(RecordUpdated {
                    panel,
                    resource: engine.slug().to_owned(),
                    key: edit.record.key_of(&record)?,
                    title: engine.reported_title(&record)?,
                    actor,
                    origin,
                    changes,
                }))
                .await?;
        }
        Ok(Update::Saved(saved(engine, &record, false).await?))
    })
    .await;
    related_files.settle_with(&mut files);
    files.settle(&updated).await;
    match updated {
        Err(error) if asks_again(engine.source(), &error)? => {
            let stored = edit.stored_values(&record).await?;
            let (record, files) = (Some((&record, &stored)), RelatedFiles::of(engine.slug()));
            let again = validate(engine, writer, edit.form, Operation::Edit, record, again, &files);
            Err(refused(error, again).await)
        }
        updated => updated,
    }
}

// Whether `sent` is what the record holds already, which it keeps though the cell offers it no more.
fn is_own_choice(
    edit: &EditForm<'_>,
    record: &ErasedRecord<'_>,
    sent: Option<&Value>,
    column: &str,
) -> laravel::Result<bool> {
    let sent = sent.and_then(option_text);
    Ok(sent.is_some() && sent == option_text(&edit.record.attribute(record, column)?))
}

// Refuses the write of a cell that is disabled on `record`, and a move of a card that the board's rule does.
fn authorize_cell(
    engine: &dyn ResourceEngine,
    edit: &EditForm<'_>,
    record: &ErasedRecord<'_>,
    write: &Write,
) -> laravel::Result<()> {
    let WriteKind::Cell(column) = &write.kind else {
        return Ok(());
    };
    if engine.table().is_cell_disabled(column, record) {
        return Err(laravel::abort(403));
    }
    if write.refusal.is_none()
        && let Some(board) = engine.table().board.as_deref().filter(|board| board.column() == column)
        && let Some(to) = write.values.get(column)
    {
        let from = edit.record.attribute(record, column)?;
        board.access(record, from, to, engine.viewer().user())?.authorize()?;
    }
    Ok(())
}

// What the database refused of a write, in the catalog's words.
fn refusal(error: &laravel::Error) -> Option<&'static str> {
    if db::is_unique_violation(error) {
        // The values may be of another tenant's record, which the user knows nothing of.
        Some(match tenancy::current() {
            Some(_) => "resources.refused",
            None => "resources.taken",
        })
    } else {
        is_too_long(error).then_some("resources.too_long")
    }
}

// Whether the form's rules may name the field of what the database refused. MariaDB's error 1020 may be of a value that
// another save took, or of the record itself. It ends the caller's transaction too, where no rule can run and an import
// tries the row again.
fn asks_again(source: &dyn RecordSource, error: &laravel::Error) -> laravel::Result<bool> {
    Ok(refusal(error).is_some() || lost_race(error) && !is_in_transaction(source)?)
}

// The answer to a write that the database refused, once it has rolled back. The form's rules run `again`, since they name
// the field of a value that another record took after they ran.
async fn refused(error: laravel::Error, again: BoxFuture<'_, FormInput>) -> laravel::Error {
    match again.await {
        Err(invalid) => invalid,
        Ok(_) => refused_as_a_whole(error).await,
    }
}

// A `409` that says what the database refused, or `error` as it is otherwise.
pub(super) async fn refused_as_a_whole(error: laravel::Error) -> laravel::Error {
    match refusal(&error) {
        Some(message) => laravel::abort_with(409, word(message).await),
        None => error,
    }
}

// A write in its caller's transaction runs in one of its own there, so that a write that the database refuses leaves the
// caller's usable.
fn is_in_transaction(source: &dyn RecordSource) -> laravel::Result<bool> {
    Ok(source
        .connection()?
        .is_some_and(|connection| connection.in_transaction()))
}

// The column in which the user keeps the list's order, of a model's records.
fn order_of(engine: &dyn ResourceEngine) -> Option<ReorderColumn> {
    engine.edit_form().model.and(engine.table().reorder_column())
}

fn is_unset(form: &FormInput, column: &str) -> bool {
    form.value(column).is_none_or(Value::is_null)
}

// The records of the list or, in a tree, those whose column `parent` holds the key `above`, or none at its root.
pub(crate) fn beside(source: &ModelSource<'_>, parent: Option<&str>, above: &Value) -> ModelQuery {
    let model = source.model();
    let under = parent.map(|parent| {
        let parent = model.column(parent);
        match model.decode_key(above) {
            Some(key) => parent.eq(key),
            None => parent.is_null(),
        }
    });
    source
        .scoped()
        .filter_some(model.deletion_time().map(|deleted_at| deleted_at.is_null()))
        .filter_some(under)
        .unordered()
}

// The position after every record of the list or, in a tree, after those under the parent whose key is `above`. The last
// of a list that counts down has the lowest, and the others go up where that would be less than 1.
async fn last_place(
    engine: &dyn ResourceEngine,
    order: ReorderColumn,
    above: Option<&Value>,
) -> laravel::Result<Map<String, Value>> {
    let source = engine.query()?;
    let model = source.model();
    let beside = beside(source, engine.table().declared_tree(), above.unwrap_or(&Value::Null));
    let (direction, next) = match order.direction.is_descending() {
        true => (Direction::Asc, -1),
        false => (Direction::Desc, 1),
    };
    let column = model.column(order.column);
    let last = beside
        .clone()
        .filter(column.clone().is_not_null())
        .order_by(column.order(direction))
        .first(engine.slug())
        .await?;
    let place = match &last {
        Some(last) => {
            model
                .record()
                .attribute(last, order.column)?
                .as_i64()
                .unwrap_or_default()
                + next
        }
        None => 1,
    };
    if place < 1 {
        beside.move_up(order.column, 1 - place).await?;
    }
    Ok(Map::from_iter([(order.column.to_owned(), place.max(1).into())]))
}

// What ends a preview's transaction, which rolls back what it wrote.
fn rolled_back() -> laravel::Error {
    laravel::Error::msg("a preview rolls back what it wrote")
}

// A preview rolls back what it wrote, which records outside a transaction, as a store's, can't.
fn refuse_untransacted(engine: &dyn ResourceEngine) -> laravel::Result<()> {
    match engine.source().connection()? {
        Some(_) => Ok(()),
        None => Err(laravel::abort(404)),
    }
}

// A store's form writes no translations, which only a model's driver keeps.
fn untranslated(slug: &str) -> laravel::Error {
    laravel::Error::msg(format!(
        "the resource `{slug}` translates no field: its records come from no model"
    ))
}

// What a write changed in the fields of `form` of a record that no model reads, by the values that it serializes.
pub(crate) fn field_changes(
    facts: &RecordFacts,
    form: &FormSpec,
    before: Option<&ErasedRecord<'_>>,
    after: Option<&ErasedRecord<'_>>,
) -> laravel::Result<Vec<FieldChange>> {
    let json = |record: Option<&ErasedRecord<'_>>| record.map_or(Ok(Value::Null), |record| facts.json(record));
    let (old, new) = (json(before)?, json(after)?);
    let mut changes = Vec::new();
    for field in form.fields().filter(|field| !field.is_extra_input()) {
        let name = field.name();
        let (old, new) = (old.get(name), new.get(name));
        if (old.is_none() && new.is_none()) || (before.is_some() && after.is_some() && old == new) {
            continue;
        }
        if changes.iter().any(|change: &FieldChange| change.field == name) {
            continue;
        }
        changes.push(FieldChange {
            field: name.into(),
            label: None,
            old: old.cloned().unwrap_or(Value::Null),
            new: new.cloned().unwrap_or(Value::Null),
            ..FieldChange::default()
        });
    }
    Ok(Passwords::of(form.fields()).mask(changes))
}

// The save over `theirs`, the edit values of the record as another save left it, without what the user may not see.
async fn conflict(
    engine: &dyn ResourceEngine,
    writer: &dyn Writer,
    record: &ErasedRecord<'_>,
    theirs: Value,
) -> laravel::Result<Update> {
    let edit = engine.edit_form();
    let version = match edit.own_version(record).await? {
        Some(version) => version,
        None => edit.version_of(record, &theirs)?,
    };
    let mut theirs = record_object(edit.record, theirs)?;
    // The form takes these values, so they are what the edit page fills it with.
    edit.hide_item_passwords(record, &mut theirs).await?;
    engine.fill_form(record, &mut theirs).await?;
    let related = edit.related_access(writer, Some(record)).await?;
    related.unseen().leave_out_of(&mut theirs);
    Ok(Update::Conflict(Conflict::new(theirs, version)))
}

// Fails unless the viewer may update `record`, whose form the resource's `form_locked` leaves open.
async fn authorize_update(
    engine: &dyn ResourceEngine,
    record: &ErasedRecord<'_>,
    trace: Trace<'_>,
) -> laravel::Result<()> {
    trace
        .authorize(engine.allows(record, RecordAbility::Update))
        .await?
        .authorize()?;
    refuse_locked(engine, record).await
}

// Fails with the reason that the resource's `form_locked` gives for `record`.
pub(super) async fn refuse_locked(engine: &dyn ResourceEngine, record: &ErasedRecord<'_>) -> laravel::Result<()> {
    match lock_reason(engine, record).await? {
        Some(reason) => Err(laravel::abort_with(409, reason)),
        None => Ok(()),
    }
}

pub(super) async fn lock_reason(
    engine: &dyn ResourceEngine,
    record: &ErasedRecord<'_>,
) -> laravel::Result<Option<String>> {
    if engine.edit_form().writes.has_form_locked {
        engine.form_locked(record).await
    } else {
        Ok(None)
    }
}

// Boxed, since on the `sync` queue an import's whole run nests inside the request that starts it.
pub(crate) async fn transaction<T>(
    source: &dyn RecordSource,
    enabled: bool,
    write: impl AsyncFnOnce() -> laravel::Result<T>,
) -> laravel::Result<T> {
    let write = pinned(|| write());
    if !enabled {
        return write.await;
    }
    match source.connection()? {
        Some(connection) => transaction_on(&connection, write).await,
        None => write.await,
    }
}

// An update's record comes with its JSON, which holds the items of its has-many repeaters.
fn validate<'a>(
    engine: &'a dyn ResourceEngine,
    writer: &'a dyn Writer,
    form: &'a FormSpec,
    operation: Operation,
    record: Option<(&'a ErasedRecord<'a>, &'a Value)>,
    write: Write,
    files: &'a RelatedFiles,
) -> BoxFuture<'a, FormInput> {
    Box::pin(async move {
        // A resource without pages has no form: its input checks itself, and the resource's rules check it too.
        let checked = match engine.check_input(&write.values, record.map(|(record, _)| record)) {
            Some(checked) => Some(checked.await?),
            None => None,
        };
        if checked.is_some() {
            let input = FormInput::whole_input(write);
            writer.stop_precognition(&input, form, operation, &mut |_| {}).await?;
            return Ok(input);
        }
        let edit = engine.edit_form();
        let facts = edit.record;
        let (record, stored) = record.unzip();
        let rules = engine.rules(record)?;
        let key = match (record, edit.model) {
            (Some(record), Some(model)) => Some(model.key_value(record)?),
            _ => None,
        };
        let page_fields = fields_of_page(form.fields(), operation);
        // The rule ignores the edited record, then the field's `unique_where` changes it. A field's `unique_in` names
        // another column, whose rule ignores the record when the column is its model's.
        let mut unique = |column: &'static str| -> Rule {
            let field = page_fields.iter().find(|field| field.name() == column);
            if let Some(rule) = field.and_then(|field| field.unique_in_rule(record.map(ErasedRecord::as_any))) {
                return rule;
            }
            let rule = engine
                .unique_rule(column)
                .expect("`new` checks that every unique field has a rule");
            let rule = match &key {
                Some(key) => rule.ignore(key.clone()).ignore_column(facts.key),
                None => rule,
            };
            match field {
                Some(field) => field.modify_unique(rule).into(),
                None => rule.into(),
            }
        };
        // An edit's conditions read the record's values, its related values among them, for the fields its input leaves
        // out.
        let stored = stored.map(|stored| record_object(facts, stored.clone())).transpose()?;
        // A relationship that ignores the record being edited may not choose it.
        let except = record.map(|record| facts.route_key_of(record)).transpose()?;
        let required = match edit.model {
            Some(model) if !edit.writes.creates_itself => {
                let gives = edit.related_values().filter(|value| value.is_required_by(model));
                let gives: Vec<_> = gives.map(|value| value.name()).collect();
                [model.required_columns(), gives].concat()
            }
            _ => Vec::new(),
        };
        let input = writer
            .validate(form, operation, write, stored.as_ref(), rules, &required, &mut unique)
            .await?;
        // Each value's errors join the others', and a check gets those of the fields that it asks about alone, as of the
        // fields' rules.
        let mut errors = InvalidInput::new();
        for value in edit.related_values() {
            let checked = value.check(form, writer, &input, record, stored.as_ref(), files).await;
            let Err(error) = Precognition::asked(input.check(), checked) else {
                continue;
            };
            let Some(invalid) = error.downcast_ref::<InvalidInput>() else {
                return Err(error);
            };
            for (field, messages) in invalid.errors() {
                for message in messages {
                    errors.add(field, message);
                }
            }
        }
        if !errors.is_empty() {
            return Err(errors.into());
        }
        writer
            .check_relationships(&input, form, stored.as_ref(), except.as_deref(), operation)
            .await?;
        // A Precognition request decodes the values as the write takes them, and stops before it.
        let mut decode = |form: &mut FormInput| {
            engine.decode(form);
            for value in edit.related_values() {
                let _ = value.take(&edit, form, &ItemKeys::default());
            }
        };
        writer.stop_precognition(&input, form, operation, &mut decode).await?;
        Ok(input)
    })
}

pub(super) fn record_object(facts: &RecordFacts, json: Value) -> laravel::Result<Map<String, Value>> {
    match json {
        Value::Object(attributes) => Ok(attributes),
        _ => Err(laravel::Error::msg(format!(
            "a record of `{}` serializes as something other than an object of its attributes",
            facts.name
        ))),
    }
}

// The record that a create, when `created`, or an update saved: its route key, which the page redirects to, what the
// user may now do to it, its title, the one that the resource's `record_title` gives the record as saved or else its
// title attribute's value, and the page and the toast that the resource's hooks choose.
async fn saved(engine: &dyn ResourceEngine, record: &ErasedRecord<'_>, created: bool) -> laravel::Result<SavedRecord> {
    let facts = engine.source().record();
    let attributes = facts.json(record)?;
    let SavedPage { redirect, notification } = engine.saved_page(record, created)?;
    let title = match engine.own_title(record)? {
        Some(title) => Some(title),
        None => match engine.title_attribute() {
            Some(title) => match engine.translated(record, title)? {
                Some(translated) => Some(translated).filter(|title| !title.is_empty()),
                None => option_text(&attributes[title]),
            },
            None => None,
        },
    };
    Ok(SavedRecord {
        key: facts.route_key_in(&attributes)?,
        model_key: attributes[facts.key].clone(),
        can: engine.abilities(record).await?,
        title,
        redirect,
        notification,
    })
}

/// What a write changed in the columns of the form's fields, from the record `before` to the
/// record `after`: every column on a create or a delete, and those whose value changed on an
/// update. A secret column's value is masked, as is the value of a column that the model doesn't
/// serialize, of a password and of a list whose items hold one.
///
/// # Errors
///
/// Fails when a record isn't one of the model's, or doesn't serialize.
pub fn changes(
    model: &ModelFacts,
    facts: &WriteFacts,
    passwords: &Passwords,
    before: Option<&ErasedRecord<'_>>,
    after: Option<&ErasedRecord<'_>>,
) -> laravel::Result<Vec<FieldChange>> {
    let json = |record: Option<&ErasedRecord<'_>>| record.map_or(Ok(Value::Null), |record| model.record().json(record));
    let (old, new) = (json(before)?, json(after)?);
    let mut changes = Vec::new();
    for &(name, masked) in &facts.changed {
        if !model.has_column(name) {
            continue;
        }
        let old_value = before
            .map(|record| model.column_value(record, name))
            .transpose()?
            .flatten();
        let new_value = after
            .map(|record| model.column_value(record, name))
            .transpose()?
            .flatten();
        if before.is_some() && after.is_some() && old_value == new_value {
            continue;
        }
        let shown = |json: &Value, value: Option<db::Value<'_>>| match value {
            Some(value) if !is_null(&value) => match json.get(name) {
                Some(json) if !masked => json.clone(),
                _ => Value::String(MASKED.into()),
            },
            _ => Value::Null,
        };
        changes.push(FieldChange {
            field: name.into(),
            label: None,
            old: shown(&old, old_value),
            new: shown(&new, new_value),
            ..FieldChange::default()
        });
    }
    Ok(passwords.mask(changes))
}

// What a write changed in the fields of a record's representation, which hold nothing that a client may not read.
fn represented_changes(
    represent: fn(&ErasedRecord<'_>) -> laravel::Result<Value>,
    before: Option<&ErasedRecord<'_>>,
    after: Option<&ErasedRecord<'_>>,
) -> laravel::Result<Vec<FieldChange>> {
    let fields = |record: Option<&ErasedRecord<'_>>| -> laravel::Result<Map<String, Value>> {
        match record.map(represent).transpose()? {
            Some(Value::Object(fields)) => Ok(fields),
            _ => Ok(Map::new()),
        }
    };
    let (old, new) = (fields(before)?, fields(after)?);
    let names = new.keys().chain(old.keys().filter(|name| !new.contains_key(*name)));
    let mut changes = Vec::new();
    for name in names {
        let (old_value, new_value) = (old.get(name), new.get(name));
        if before.is_some() && after.is_some() && old_value == new_value {
            continue;
        }
        changes.push(FieldChange {
            field: name.clone(),
            label: None,
            old: old_value.cloned().unwrap_or(Value::Null),
            new: new_value.cloned().unwrap_or(Value::Null),
            ..FieldChange::default()
        });
    }
    Ok(changes)
}

/// A column of a write's event (D25), whose type tells whether its value is secret: through
/// autoref, [`SecretColumn`] answers for a password hash or an encrypted value, and [`PlainColumn`]
/// for any other.
#[derive(Debug)]
pub struct Mask<M, T>(pub Column<M, T>);

/// See [`Mask`].
pub trait SecretColumn {
    /// Whether the column's value is secret.
    fn is_masked(&self) -> bool;
}

/// See [`Mask`].
pub trait PlainColumn {
    /// Whether the column's value is secret.
    fn is_masked(&self) -> bool;
}

impl<M> SecretColumn for Mask<M, PasswordHash> {
    fn is_masked(&self) -> bool {
        true
    }
}

impl<M> SecretColumn for Mask<M, Option<PasswordHash>> {
    fn is_masked(&self) -> bool {
        true
    }
}

impl<M, T> SecretColumn for Mask<M, Encrypted<T>> {
    fn is_masked(&self) -> bool {
        true
    }
}

impl<M, T> SecretColumn for Mask<M, Option<Encrypted<T>>> {
    fn is_masked(&self) -> bool {
        true
    }
}

impl<M, T> PlainColumn for &Mask<M, T> {
    fn is_masked(&self) -> bool {
        false
    }
}
