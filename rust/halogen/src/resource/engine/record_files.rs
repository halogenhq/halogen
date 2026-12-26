use std::collections::BTreeMap;
use std::collections::btree_map::Entry;
use std::fmt;

use laravel::db::{self, Condition, Driver};
use serde_json::{Map, Value};

use super::children::ChildFact;
use super::model::ModelFacts;
use super::related_values::RelatedValue;
use super::writes::EditForm;
use crate::events::{FieldChange, FilesNotDeleted, RecordDeleted};
use crate::form::{Field, Items, RecordFile, has_uploads, record_files, uploads};
use crate::macro_support::dispatch_write;
use crate::model_database::{connection_of, mentions};
use crate::resource::ErasedRecord;

/// The files that go with a record whose delete commits: those that the file fields of the panel's resources over its
/// model stored and that the record holds. One stays while a row of the panel's resources still holds it.
#[derive(Default)]
pub struct RecordFiles {
    files: Vec<RecordFile>,
    // The values that hold them, by field.
    values: Map<String, Value>,
    // The record's own row, which a soft delete keeps.
    row: Option<(Table, Condition)>,
    holders: FileHolders,
}

impl fmt::Debug for RecordFiles {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("RecordFiles")
            .field("files", &self.files)
            .finish_non_exhaustive()
    }
}

impl RecordFiles {
    /// The files of `record`, one of `model`'s, as `forms` hold them, the panel's.
    pub(super) async fn of(
        forms: impl IntoIterator<Item = EditForm<'_>>,
        model: &ModelFacts,
        record: &ErasedRecord<'_>,
    ) -> laravel::Result<Self> {
        let forms: Vec<EditForm<'_>> = forms.into_iter().collect();
        let mut files = BTreeMap::new();
        let mut values = Map::new();
        for edit in &forms {
            if !has_uploads(edit.form) || !edit.model.is_some_and(|form| form.is_of(model)) {
                continue;
            }
            let held = held_values(edit, record).await?;
            for file in record_files(edit.form, &held).await? {
                if let Some(value) = held.get(&file.field) {
                    values.insert(file.field.clone(), value.clone());
                }
                match files.entry((file.storage.disk_name(), file.path.clone())) {
                    Entry::Vacant(entry) => _ = entry.insert(file),
                    Entry::Occupied(mut entry) => entry.get_mut().stays |= file.stays,
                }
            }
        }
        let files: Vec<RecordFile> = files.into_values().filter(|file| !file.stays).collect();
        if files.is_empty() {
            return Ok(Self::default());
        }
        Ok(Self {
            files,
            values,
            row: Some((model.table(), model.is_record(record)?)),
            holders: FileHolders::of(forms),
        })
    }

    /// Deletes the files once the transaction of `deleted`, the record's delete, commits, and dispatches
    /// [`FilesNotDeleted`] with those that couldn't be.
    pub(super) async fn delete_after_commit(self, deleted: &RecordDeleted) -> laravel::Result<()> {
        if self.files.is_empty() {
            return Ok(());
        }
        let event = FilesNotDeleted {
            panel: deleted.panel.clone(),
            resource: deleted.resource.clone(),
            key: deleted.key.clone(),
            title: deleted.title.clone(),
            actor: deleted.actor.clone(),
            origin: deleted.origin.clone(),
            changes: Vec::new(),
        };
        db::after_commit(async move || self.delete(event).await).await
    }

    async fn delete(mut self, mut event: FilesNotDeleted) -> laravel::Result<()> {
        let files = std::mem::take(&mut self.files);
        let mut failed = Vec::new();
        // Without an answer from the database, another record may hold them.
        match self.unheld(&files).await {
            Ok(unheld) => {
                for file in unheld {
                    if let Err(error) = file.delete().await {
                        laravel::report(error);
                        failed.push(file);
                    }
                }
            }
            Err(error) => {
                laravel::report(error);
                failed.extend(&files);
            }
        }
        if failed.is_empty() {
            return Ok(());
        }
        event.changes = self
            .values
            .into_iter()
            .filter_map(|(field, value)| {
                let old = naming(value, &failed)?;
                Some(FieldChange {
                    field,
                    label: None,
                    old,
                    new: Value::Null,
                    ..FieldChange::default()
                })
            })
            .collect();
        dispatch_write(event).await
    }

    async fn unheld<'f>(&self, files: &'f [RecordFile]) -> laravel::Result<Vec<&'f RecordFile>> {
        if let Some((table, is_record)) = &self.row
            && table.has(is_record.clone()).await?
        {
            return Ok(Vec::new());
        }
        self.holders.unheld(files).await
    }
}

/// The tables whose rows may hold a file.
#[derive(Debug, Default)]
pub struct FileHolders(Vec<FileTable>);

impl FileHolders {
    /// Those of `forms`.
    pub(crate) fn of<'a>(forms: impl IntoIterator<Item = EditForm<'a>>) -> Self {
        let mut tables = BTreeMap::new();
        for edit in forms {
            if let Some(model) = edit.model.filter(|_| has_uploads(edit.form)) {
                add_columns(&mut tables, model.table(), edit.form.fields(), &edit.writes.children);
            }
        }
        Self(tables.into_values().collect())
    }

    /// Those of `files` that no row holds.
    pub(crate) async fn unheld<'f>(&self, files: &'f [RecordFile]) -> laravel::Result<Vec<&'f RecordFile>> {
        let mut files: Vec<&RecordFile> = files.iter().collect();
        for table in &self.0 {
            if !table.holds_any(&files).await? {
                continue;
            }
            let mut unheld = Vec::new();
            for file in files {
                if !table.holds_any(&[file]).await? {
                    unheld.push(file);
                }
            }
            files = unheld;
        }
        Ok(files)
    }
}

// The record's attributes, with the related records of the repeaters and layouts that take files.
async fn held_values(edit: &EditForm<'_>, record: &ErasedRecord<'_>) -> laravel::Result<Value> {
    let mut values = edit.record.json(record)?;
    for child in &edit.writes.children {
        let takes_files = edit
            .form
            .fields()
            .any(|field| field.name() == child.name() && uploads(field));
        if takes_files
            && let Some(related) = child.load(edit, record, false).await?
            && let Value::Object(values) = &mut values
        {
            values.insert(child.name().to_owned(), related);
        }
    }
    Ok(values)
}

// What of `value` names one of `files`: a path, the items of a list that hold one, or the text that mentions one, whose
// path stands for it.
fn naming(value: Value, files: &[&RecordFile]) -> Option<Value> {
    match value {
        Value::String(text) => {
            let file = files.iter().find(|file| text.contains(&file.name))?;
            Some(Value::String(file.path.clone()))
        }
        Value::Array(items) => {
            let items: Vec<Value> = items.into_iter().filter_map(|item| naming(item, files)).collect();
            (!items.is_empty()).then_some(Value::Array(items))
        }
        Value::Object(mut values) => {
            let kind = values.remove("type").filter(Value::is_string);
            let mut named: Map<String, Value> = values
                .into_iter()
                .filter_map(|(name, value)| Some((name, naming(value, files)?)))
                .collect();
            if named.is_empty() {
                return None;
            }
            named.extend(kind.map(|kind| ("type".to_owned(), kind)));
            Some(Value::Object(named))
        }
        _ => None,
    }
}

/// A model's table.
#[derive(Debug)]
pub(super) struct Table {
    pub(super) connection: Option<&'static str>,
    pub(super) name: &'static str,
    pub(super) columns: Vec<&'static str>,
}

impl Table {
    // Over every row, whatever a resource's query scope, its tenant or its trash.
    async fn has(&self, condition: Condition) -> laravel::Result<bool> {
        let connection = connection_of(self.connection)?;
        connection.table(self.name).filter(condition).exists().await
    }
}

#[derive(Debug)]
struct FileTable {
    table: Table,
    columns: BTreeMap<&'static str, FileColumn>,
}

impl FileTable {
    async fn holds_any(&self, files: &[&RecordFile]) -> laravel::Result<bool> {
        let driver = connection_of(self.table.connection)?.driver();
        let held: Vec<Condition> = self
            .columns
            .iter()
            .flat_map(|(name, column)| {
                let name = format!("{}.{name}", self.table.name);
                files.iter().filter_map(move |file| column.holds(driver, &name, file))
            })
            .collect();
        Ok(!held.is_empty() && self.table.has(db::any(held)).await?)
    }
}

#[derive(Debug, Default)]
struct FileColumn {
    // The disks of a column that is one path, which an index finds.
    paths: Vec<String>,
    // The disks of a column that lists paths.
    lists: Vec<String>,
    // The disks and the directories of the files that a column's content or items name.
    texts: Vec<(String, String)>,
}

impl FileColumn {
    fn add(&mut self, field: &Field, in_items: bool) {
        if let Some(upload) = field.upload() {
            let disk = upload.storage().disk_name();
            if in_items || upload.content().is_some() {
                self.texts.push((disk, upload.directory().to_owned()));
            } else if upload.is_list() {
                self.lists.push(disk);
            } else {
                self.paths.push(disk);
            }
        }
        for kind in field.items().into_iter().flat_map(Items::kinds) {
            for field in kind.form.fields() {
                self.add(field, true);
            }
        }
    }

    // The condition that the column holds `file`, unless none of its fields may: long text is read only for the files
    // that its own fields store.
    fn holds(&self, driver: Driver, column: &str, file: &RecordFile) -> Option<Condition> {
        let disk = file.storage.disk_name();
        if self.paths.contains(&disk) {
            return Some(db::col(column).eq(file.path.as_str()));
        }
        let mentions_it = self.lists.contains(&disk)
            || self
                .texts
                .iter()
                .any(|(stores, directory)| *stores == disk && *directory == file.directory);
        mentions_it.then(|| mentions(driver, column, &file.name))
    }
}

type Tables = BTreeMap<(Option<&'static str>, &'static str), FileTable>;

// The columns of `fields` that hold files, with those of the related records that the repeaters and layouts edit.
fn add_columns<'a>(tables: &mut Tables, table: Table, fields: impl Iterator<Item = &'a Field>, children: &[ChildFact]) {
    let (own, related): (Vec<&Field>, Vec<&Field>) = fields
        .filter(|field| uploads(field))
        .partition(|field| field.items().is_none_or(|items| items.has_many().is_none()));
    for field in related {
        let child = children.iter().find(|child| child.name() == field.name());
        for (child, kind) in child.into_iter().zip(field.items().into_iter().flat_map(Items::kinds)) {
            add_columns(tables, child.table(), kind.form.fields(), child.nested_children());
        }
    }
    let FileTable { table, columns } = tables
        .entry((table.connection, table.name))
        .or_insert_with(|| FileTable {
            table,
            columns: BTreeMap::new(),
        });
    for field in own {
        if let Some(name) = table.columns.iter().find(|name| **name == field.name()) {
            columns.entry(*name).or_default().add(field, false);
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::form::FileStorage;

    #[test]
    fn the_kept_files_are_named_where_the_record_held_them() {
        let file = |name: &str| RecordFile {
            storage: FileStorage::default(),
            directory: "speakers".into(),
            path: format!("speakers/{name}.png"),
            name: name.into(),
            field: "speakers".into(),
            stays: false,
        };
        let (linh, an) = (file("linh"), file("an"));
        let named = |value| naming(value, &[&linh, &an]);

        assert_eq!(named(json!("speakers/linh.png")), Some(json!("speakers/linh.png")));
        assert_eq!(
            named(json!(["speakers/gone.png", "speakers/an.png"])),
            Some(json!(["speakers/an.png"]))
        );
        assert_eq!(
            named(json!("![Linh](/storage/speakers/linh.png)")),
            Some(json!("speakers/linh.png"))
        );
        assert_eq!(
            named(json!([
                { "type": "speaker", "data": { "name": "Linh", "minutes": 30, "headshot": "speakers/linh.png" } },
                { "type": "speaker", "data": { "name": "Vy", "headshot": null } },
            ])),
            Some(json!([{ "type": "speaker", "data": { "headshot": "speakers/linh.png" } }]))
        );
        assert_eq!(named(json!({ "name": "Vy" })), None);
    }
}
