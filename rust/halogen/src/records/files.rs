// The files that a record's answer names, each by its place in it as validation writes it: `cover`, `slides.0` or
// `speakers.0.headshot`. The HTTP API's answer has the address of each, which an update takes back.

use std::collections::{BTreeMap, BTreeSet};

use laravel::validation::InvalidInput;
use serde_json::{Map, Value};

use super::shape::text;
use super::{RecordValues, UserRecords};
use crate::api::routes::FILES;
use crate::entries::{EntrySpec, ShownFiles, reading_every_path};
use crate::file_details::all_file_details;
use crate::form::{Field, FileStorage, RelatedKey, ViewableFiles};
use crate::resource::decisions::ReadRecord;
use crate::resource::{Exposure, Resource, ResourceSchema, key_segment, shown_lenses};
use crate::table::option_text;
use crate::{ErasedRecord, PanelUser};

/// A file that a record holds, with the name that the record keeps of it.
#[derive(Debug)]
pub(crate) struct HeldFile {
    pub(crate) storage: FileStorage,
    pub(crate) path: String,
    pub(crate) name: Option<String>,
}

/// A field or an entry that holds files, with what an answer or a write has there.
struct FileField<'a> {
    /// Where it is, as in `speakers.0.headshot`.
    at: String,
    /// Which it is, whatever the item, as in `speakers.headshot`.
    field: String,
    files: ShownFiles<'a>,
    /// A path, or a list of them.
    value: Value,
    /// The names that stand beside it.
    names: Option<Value>,
    /// Whether an item or a related record holds it, rather than the record itself.
    is_nested: bool,
    /// Whether an item without a key of its own holds it, as a column's does.
    is_keyless: bool,
    /// Whether the policy of the related record that holds it keeps it from the user.
    is_hidden: bool,
}

/// What a visitor puts in place of a field's value.
enum Put {
    Same,
    Value(Value),
    /// Takes the member away, as one that a write leaves out.
    Nothing,
}

type Visit<'v, 'a> = dyn FnMut(FileField<'a>) -> Put + 'v;

/// The item that holds the fields, or the record itself.
#[derive(Default)]
struct Holder {
    at: String,
    field: String,
    is_nested: bool,
    is_keyless: bool,
    related: Option<RelatedKey>,
}

impl Holder {
    fn item(&self, list: &str, at: Option<usize>, block: Option<&str>, is_keyless: bool) -> Self {
        let position = at.map(|at| format!("{at}.")).unwrap_or_default();
        let block = block.map(|block| format!("{block}.")).unwrap_or_default();
        Self {
            at: format!("{}{list}.{position}", self.at),
            field: format!("{}{list}.{block}", self.field),
            is_nested: true,
            is_keyless,
            related: self.related.clone(),
        }
    }

    fn visit<'a>(
        &self,
        name: &str,
        files: ShownFiles<'a>,
        is_hidden: bool,
        values: &mut Map<String, Value>,
        visit: &mut Visit<'_, 'a>,
    ) {
        let Some(value) = values.get(name).cloned() else { return };
        let put = visit(FileField {
            at: format!("{}{name}", self.at),
            field: format!("{}{name}", self.field),
            files,
            value,
            names: files.names.and_then(|column| values.get(column)).cloned(),
            is_nested: self.is_nested,
            is_keyless: self.is_keyless,
            is_hidden,
        });
        match put {
            Put::Same => {}
            Put::Value(value) => {
                values.insert(name.to_owned(), value);
            }
            Put::Nothing => {
                values.remove(name);
            }
        }
    }
}

impl FileField<'_> {
    // The file that `place` names in the field, or none for an empty one. `None` for a place that isn't the field's.
    fn path_at(&self, place: &str) -> Option<Option<&str>> {
        let path = match place.strip_prefix(&self.at)? {
            "" => self.value.as_str(),
            rest => {
                let at = rest.strip_prefix('.')?;
                at.parse::<usize>().ok().and_then(|at| self.value.get(at)?.as_str())
            }
        };
        Some(path.filter(|path| !path.is_empty()))
    }

    // Each file with its position.
    fn paths(&self) -> Vec<(usize, &str)> {
        let paths = match &self.value {
            Value::Array(paths) => paths.as_slice(),
            path => std::slice::from_ref(path),
        };
        let paths = paths.iter().map(Value::as_str).enumerate();
        paths
            .filter_map(|(at, path)| Some((at, path.filter(|path| !path.is_empty())?)))
            .collect()
    }

    fn private_address(&self, at: usize, base: &str) -> String {
        let place = if self.value.is_array() {
            format!("{}.{at}", self.at)
        } else {
            self.at.clone()
        };
        format!("{base}/{FILES}/{}", key_segment(&place))
    }

    // A public file's own URL, or where the API serves a private one of the record at `base`.
    async fn address(&self, at: usize, path: &str, base: &str) -> laravel::Result<String> {
        if self.files.storage.is_public() {
            self.files.storage.url(path).await
        } else {
            Ok(self.private_address(at, base))
        }
    }

    // What the API answers in place of the paths.
    async fn linked(&self, names: Option<&Value>, base: &str) -> laravel::Result<Value> {
        if self.is_hidden {
            return Ok(Value::Null);
        }
        let paths = self.paths();
        if self.files.lists_details {
            let named = paths.iter().map(|(_, path)| (*path, name_of(names, path)));
            let mut details = all_file_details(self.files.storage, named).await?;
            if !self.files.storage.is_public() {
                let held = details.iter_mut().zip(&paths);
                for (file, (at, _)) in held.filter(|(file, _)| file.download_url.is_some()) {
                    let address = self.private_address(*at, base);
                    file.url = file.url.is_some().then(|| address.clone());
                    file.download_url = Some(address);
                    file.expires_at = None;
                }
            }
            return Ok(serde_json::to_value(details)?);
        }
        let mut shown = Vec::with_capacity(paths.len());
        for (at, path) in paths {
            if !self.files.checks_existence || self.files.storage.exists(path).await? {
                shown.push(Value::String(self.address(at, path, base).await?));
            }
        }
        Ok(if self.value.is_array() {
            Value::Array(shown)
        } else {
            shown.pop().unwrap_or_default()
        })
    }
}

/// The places of the files that `access` opens in a record's answer or in a list, with `*` for the position in a list of
/// items, as in `speakers.*.headshot`. A host's own representation has none, since its type says all that a program
/// reads.
pub(crate) fn file_places<U>(resource: &dyn Resource<U>, access: &Exposure) -> Vec<String> {
    if !access.reads || access.representation.is_some() {
        return Vec::new();
    }
    let schema = resource.schema();
    let mut places = own_images(resource.schema());
    for lens in resource.navigation().lenses() {
        places.extend(
            resource
                .lens(lens.name())
                .iter()
                .flat_map(|lens| own_images(lens.schema())),
        );
    }
    match schema.infolist() {
        Some(infolist) => entry_places(infolist.all_entries().map(|shown| shown.entry), "", &mut places),
        None => field_places(schema.form_fields(), "", &mut places),
    }
    places.retain(|place| {
        let field = place.split('.').next().unwrap_or(place);
        !access.excluded_fields().contains(&field)
    });
    places.sort_unstable();
    places.dedup();
    places
}

fn own_images<U>(schema: &dyn ResourceSchema<U>) -> Vec<String> {
    let images = schema.images().into_iter().filter(|images| images.is_own);
    images.map(|images| images.name.to_owned()).collect()
}

fn entry_places<'a>(entries: impl IntoIterator<Item = &'a dyn EntrySpec>, under: &str, places: &mut Vec<String>) {
    for entry in entries {
        let place = format!("{under}{}", entry.base().name());
        if entry.files().is_some() {
            places.push(place);
        } else {
            entry_places(entries_of_items(entry), &format!("{place}.*."), places);
        }
    }
}

fn field_places<'a>(fields: impl IntoIterator<Item = &'a Field>, under: &str, places: &mut Vec<String>) {
    for field in fields {
        let place = format!("{under}{}", field.name());
        if files_of(field).is_some() {
            places.push(place);
        } else if let Some(items) = field.items() {
            let under = if items.is_one() {
                format!("{place}.")
            } else {
                format!("{place}.*.")
            };
            for kind in items.kinds() {
                field_places(kind.form.fields(), &under, places);
            }
        }
    }
}

fn entries_of_items(entry: &dyn EntrySpec) -> impl Iterator<Item = &dyn EntrySpec> {
    entry
        .items()
        .iter()
        .flat_map(|component| component.entries())
        .map(|shown| shown.entry)
}

/// The files of a field that uploads them. An editor's attachments are part of its text.
pub(super) fn files_of(field: &Field) -> Option<ShownFiles<'_>> {
    let upload = field.upload().filter(|upload| upload.content().is_none())?;
    Some(ShownFiles {
        storage: upload.storage(),
        names: upload.names_field(),
        lists_details: false,
        checks_existence: false,
    })
}

// Drawn items have their values in a member of their own.
fn visit_entries<'a>(
    entries: impl IntoIterator<Item = &'a dyn EntrySpec>,
    values: &mut Map<String, Value>,
    holder: &Holder,
    is_drawn: bool,
    visit: &mut Visit<'_, 'a>,
) {
    for entry in entries {
        let name = entry.base().name();
        if let Some(files) = entry.files() {
            holder.visit(name, files, false, values, visit);
            continue;
        }
        let is_related = entry.relation().is_some();
        let is_drawn = is_drawn || is_related;
        let items = values.get_mut(name).and_then(Value::as_array_mut);
        for (at, item) in items.into_iter().flatten().enumerate() {
            let shown = if is_drawn { item.get_mut("values") } else { Some(item) };
            if let Some(shown) = shown.and_then(Value::as_object_mut) {
                let holder = holder.item(name, Some(at), None, !is_related);
                visit_entries(entries_of_items(entry), shown, &holder, is_drawn, visit);
            }
        }
    }
}

fn visit_fields<'a>(
    fields: impl IntoIterator<Item = &'a Field>,
    values: &mut Map<String, Value>,
    holder: &Holder,
    viewable: &ViewableFiles,
    visit: &mut Visit<'_, 'a>,
) {
    for field in fields {
        let name = field.name();
        if let Some(files) = files_of(field) {
            let is_hidden = !files.storage.is_public() && !viewable.holds(holder.related.as_ref());
            holder.visit(name, files, is_hidden, values, visit);
            continue;
        }
        let (Some(items), Some(value)) = (field.items(), values.get_mut(name)) else {
            continue;
        };
        for (at, item) in items.entries_mut(value).iter_mut().enumerate() {
            let Some((kind, values)) = items.kind_of_mut(item) else {
                continue;
            };
            let at = (!items.is_one()).then_some(at);
            let mut item = holder.item(name, at, kind.block, items.has_many().is_none());
            if let Some(has_many) = items.has_many() {
                let key = values.get(has_many.key()).and_then(option_text);
                item.related = Some(RelatedKey::new(holder.related.as_ref(), name, has_many, key));
            }
            visit_fields(kind.form.fields(), values, &item, viewable, visit);
        }
    }
}

fn name_of<'n>(names: Option<&'n Value>, path: &str) -> Option<&'n str> {
    let name = match names? {
        Value::Object(names) => names.get(path)?.as_str(),
        name => name.as_str(),
    };
    name.filter(|name| !name.trim().is_empty())
}

impl<U: PanelUser> UserRecords<'_, U> {
    /// The file at `place` of the record of `key`, which the user reads there as [`read`](Self::read) answers it, or in a
    /// column of the list. Any other place is the same `404`, whether the field is unknown, hidden or empty.
    pub(crate) async fn file(&self, key: &str, place: &str) -> laravel::Result<HeldFile> {
        let (read, mut values, viewable) = self.with_every_path(key).await?;
        let record = read.record();
        let mut found = None;
        self.visit_files(&mut values, &viewable, &mut |file| {
            if found.is_none()
                && let Some(path) = file.path_at(place)
            {
                let path = path.filter(|_| !file.is_hidden).map(str::to_owned);
                found = Some((file, path));
            }
            Put::Same
        });
        let Some((file, path)) = found else {
            return self
                .listed_file(record, place)
                .await?
                .ok_or_else(|| laravel::abort(404));
        };
        let path = path.ok_or_else(|| laravel::abort(404))?;
        let names = self.names_of(record, &file).await?;
        Ok(HeldFile {
            storage: file.files.storage.clone(),
            name: name_of(names.as_ref(), &path).map(str::to_owned),
            path,
        })
    }

    // The record of `key` as the user reads it, with the path of every file.
    async fn with_every_path(&self, key: &str) -> laravel::Result<(ReadRecord, Map<String, Value>, ViewableFiles)> {
        let entries = self.panel.entry_resources(self.resource());
        let seen = reading_every_path(self.resource().reads().view_record(Some(self.user), key, &entries)).await?;
        let viewable = ViewableFiles::clone(seen.files());
        let read = self.for_program(seen).await?;
        Ok((read.read().clone(), read.into_values(), viewable))
    }

    fn visit_files<'a>(&'a self, values: &mut Map<String, Value>, viewable: &ViewableFiles, visit: &mut Visit<'_, 'a>) {
        let (schema, record) = (self.resource().schema(), Holder::default());
        match schema.infolist() {
            Some(infolist) => {
                let entries = infolist.all_entries().map(|shown| shown.entry);
                // A program that is kept from some fields reads the items as the column holds them.
                let is_drawn = self.exposure().excluded_fields().is_empty();
                visit_entries(entries, values, &record, is_drawn, visit);
            }
            None => visit_fields(schema.form_fields(), values, &record, viewable, visit),
        }
    }

    async fn names_of(&self, record: &ErasedRecord<'_>, file: &FileField<'_>) -> laravel::Result<Option<Value>> {
        let Some(column) = file.files.names else {
            return Ok(None);
        };
        // The record keeps the names of its own files whether or not a field shows them.
        if file.names.is_some() || file.is_nested {
            return Ok(file.names.clone());
        }
        let mut own = self.resource().reads().record_attributes(record, &[column])?;
        self.withheld().await?.leave_out_of(&mut own);
        self.kept_out().leave_out_of(&mut own);
        Ok(own.remove(column))
    }

    // The file at `place` in an image column of the list, or of one of its lenses that the user opens, which they see.
    async fn listed_file(&self, record: &ErasedRecord<'_>, place: &str) -> laravel::Result<Option<HeldFile>> {
        let name = place.split('.').next().unwrap_or(place);
        if self.exposure().excluded_fields().contains(&name) {
            return Ok(None);
        }
        let resource = self.resource();
        let lenses = shown_lenses(resource, self.user).await?.into_iter();
        let lenses: Vec<_> = lenses.filter_map(|lens| resource.lens(lens.name())).collect();
        for list in std::iter::once(resource).chain(lenses.iter().map(|lens| &**lens)) {
            let schema = list.schema();
            let images = schema.images();
            let Some(images) = images.iter().find(|images| images.is_own && images.name == name) else {
                continue;
            };
            let shown = schema.table_schema_for(&schema.table_answer(Some(self.user)).await?);
            if !shown.columns.iter().any(|column| column.name == name) {
                continue;
            }
            let mut own = resource.reads().record_attributes(record, &[name])?;
            let file = FileField::listed(name, images.storage, own.remove(name).unwrap_or_default());
            if let Some(Some(path)) = file.path_at(place) {
                return Ok(Some(HeldFile {
                    storage: images.storage.clone(),
                    path: path.to_owned(),
                    name: None,
                }));
            }
        }
        Ok(None)
    }

    /// Puts the address of each file that `shown`, the answer of a read of `record`, holds in place of its path, when
    /// the HTTP API answers.
    pub(super) async fn link_files(
        &self,
        record: &ErasedRecord<'_>,
        viewable: &ViewableFiles,
        shown: &mut RecordValues,
    ) -> laravel::Result<()> {
        let Some(address) = self.address else { return Ok(()) };
        let base = format!("{address}/{}", key_segment(&shown.key));
        let mut files = Vec::new();
        self.visit_files(&mut shown.attributes, viewable, &mut |file| {
            files.push(file);
            Put::Same
        });
        let mut linked = BTreeMap::new();
        for file in files {
            let names = if file.files.lists_details {
                self.names_of(record, &file).await?
            } else {
                None
            };
            linked.insert(file.at.clone(), file.linked(names.as_ref(), &base).await?);
        }
        // Two entries may show the same files.
        self.visit_files(&mut shown.attributes, viewable, &mut |file| {
            linked.remove(&file.at).map_or(Put::Same, Put::Value)
        });
        Ok(())
    }

    /// Puts the address of each image that `rows` hold in place of its path, when the HTTP API answers. A row holds
    /// `null` for the private image of a record that the user may not view.
    pub(super) async fn link_images(&self, route_key: &str, rows: &mut [Map<String, Value>]) -> laravel::Result<()> {
        let images = self.resource().schema().images();
        let Some(address) = self.address.filter(|_| !images.is_empty()) else {
            return Ok(());
        };
        for row in rows {
            let key = row.get(route_key).and_then(text).unwrap_or_default();
            let base = format!("{address}/{}", key_segment(&key));
            for images in &images {
                let Some(value) = row.get_mut(images.name) else {
                    continue;
                };
                *value = if images.is_own || images.storage.is_public() {
                    let file = FileField::listed(images.name, images.storage, value.take());
                    file.linked(None, &base).await?
                } else {
                    Value::Null
                };
            }
        }
        Ok(())
    }

    /// Puts the path back in place of each address that [`link_files`](Self::link_files) gives of the record of `key`, in
    /// the lists of `values`, which a program sends. It compares whole texts within a field and reads no address, so any
    /// other text stays for the write to refuse. A file that the user may not view reads as `null`, so its `null` leaves
    /// it as it is.
    pub(super) async fn take_links(&self, key: &str, values: &mut Map<String, Value>) -> laravel::Result<()> {
        let sent = self.resource().schema().form_fields().into_iter().filter(|field| {
            let mut places = Vec::new();
            field_places(field.items().map(|_| *field), "", &mut places);
            values.contains_key(field.name()) && !places.is_empty()
        });
        let sent: Vec<&Field> = sent.collect();
        let Some(address) = self.address.filter(|_| !sent.is_empty()) else {
            return Ok(());
        };
        if self.exposure().representation.is_some() {
            return Ok(());
        }
        let (_, mut held, viewable) = match self.with_every_path(key).await {
            Ok(read) => read,
            // The write answers for itself.
            Err(error) if matches!(error.status().as_u16(), 403 | 404) => return Ok(()),
            Err(error) => return Err(error),
        };
        let route_key = held
            .get(self.resource().identity().record_route_key_name())
            .and_then(text);
        let base = format!("{address}/{}", key_segment(route_key.as_deref().unwrap_or(key)));
        let mut files = Vec::new();
        self.visit_files(&mut held, &viewable, &mut |file| {
            files.push(file);
            Put::Same
        });
        let (mut given, mut withheld) = (BTreeMap::<_, BTreeMap<String, String>>::new(), BTreeSet::new());
        for file in &files {
            for (at, path) in file.paths() {
                if file.is_hidden {
                    withheld.insert(file.field.as_str());
                } else {
                    let address = file.address(at, path, &base).await?;
                    given.entry(&*file.field).or_default().insert(address, path.to_owned());
                }
            }
        }
        let mut invalid = InvalidInput::new();
        let taken = |field: &str, value: Value| match value {
            Value::String(text) => {
                let path = given.get(field).and_then(|given| given.get(&text)).cloned();
                Value::String(path.unwrap_or(text))
            }
            other => other,
        };
        visit_fields(
            sent,
            values,
            &Holder::default(),
            &viewable,
            &mut |file| match file.value {
                _ if !file.is_nested => Put::Same,
                Value::Null if !file.is_hidden => Put::Same,
                Value::Null if !file.is_keyless => Put::Nothing,
                Value::Null => {
                    if withheld.contains(&*file.field) {
                        invalid.add(
                        file.at,
                        "A file that you may not view reads as `null`, so this write can't tell whether the item keeps its \
                         file. Leave the list out, or change it in the panel.",
                    );
                    }
                    Put::Same
                }
                Value::Array(files) => Put::Value(files.into_iter().map(|sent| taken(&file.field, sent)).collect()),
                sent => Put::Value(taken(&file.field, sent)),
            },
        );
        if invalid.is_empty() {
            Ok(())
        } else {
            Err(invalid.into())
        }
    }
}

impl<'a> FileField<'a> {
    fn listed(name: &str, storage: &'a FileStorage, value: Value) -> Self {
        Self {
            at: name.to_owned(),
            field: name.to_owned(),
            files: ShownFiles {
                storage,
                names: None,
                lists_details: false,
                checks_existence: false,
            },
            value,
            names: None,
            is_nested: false,
            is_keyless: false,
            is_hidden: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::entries::{EntryRelation, FileEntry, ImageEntry, Infolist, RepeatableEntry, TextEntry};
    use crate::form::{Fieldset, FileUpload, Form, Repeater, TextInput};
    use crate::model_column::fixtures::{Comment, Post};

    // The first field at `place`, by its path and whether an item or a related record holds it.
    fn found<'a>(place: &str, visit_all: impl FnOnce(&mut Visit<'_, 'a>)) -> Option<(String, bool)> {
        let mut found = None;
        visit_all(&mut |file| {
            if let Some(Some(path)) = file.path_at(place) {
                found.get_or_insert((path.to_owned(), file.is_nested));
            }
            Put::Same
        });
        found
    }

    fn in_form(form: &Form<Post>, values: &Value, place: &str) -> Option<(String, bool)> {
        let mut values = values.as_object().unwrap().clone();
        found(place, |visit| {
            visit_fields(
                form.fields(),
                &mut values,
                &Holder::default(),
                &ViewableFiles::all(),
                visit,
            );
        })
    }

    #[test]
    fn a_place_names_a_file_among_the_entries() {
        let relations = [EntryRelation::records(Post::comments, "comments", |_| &[])];
        let infolist = Infolist::with_relations(relations).components((
            TextEntry::new(Post::TITLE),
            ImageEntry::new(Post::BODY).alt("Cover").disk("local"),
            FileEntry::new(Post::TAGS).disk("local"),
            RepeatableEntry::relationship(Post::comments)
                .schema((ImageEntry::new(Comment::PIN).alt("Pin").disk("local"),)),
        ));
        let entries = || infolist.spec.all_entries().map(|shown| shown.entry);
        let values = json!({
            "title": "Notes",
            "body": "covers/a.png",
            "tags": ["slides/a.pdf", "slides/b.pdf"],
            "comments": [{ "values": { "pin": null } }, { "values": { "pin": "pins/a.png" } }],
        });
        for (place, path) in [
            ("body", Some("covers/a.png")),
            ("tags.1", Some("slides/b.pdf")),
            ("comments.1.pin", Some("pins/a.png")),
            ("title", None),
            ("missing", None),
            ("body.0", None),
            ("body2", None),
            ("tags", None),
            ("tags.2", None),
            ("tags.-1", None),
            ("tags.0.0", None),
            ("comments.0.pin", None),
            ("comments.2.pin", None),
            ("comments.pin", None),
            ("comments.1", None),
            ("covers/a.png", None),
            ("", None),
        ] {
            let mut values = values.as_object().unwrap().clone();
            let file = found(place, |visit| {
                visit_entries(entries(), &mut values, &Holder::default(), true, visit);
            });
            assert_eq!(file.as_ref().map(|(path, _)| path.as_str()), path, "{place}");
        }
        let mut places = Vec::new();
        entry_places(entries(), "", &mut places);
        assert_eq!(places, ["body", "tags", "comments.*.pin"]);
    }

    #[test]
    fn a_file_of_an_item_or_a_related_record_is_not_the_records_own() {
        let list = Form::<Post>::new().components((
            FileUpload::new(Post::TAGS),
            Repeater::has_many(Post::comments).schema(|item| item.components((FileUpload::new(Comment::PIN),))),
        ));
        let one = Form::<Post>::new().components((
            Fieldset::has_one(Post::comments).schema(|item| item.components((FileUpload::new(Comment::PIN),))),
        ));
        let listed = json!({ "tags": ["slides/a.pdf"], "comments": [{ "pin": "pins/a.png" }] });
        let single = json!({ "comments": { "pin": "pins/a.png" } });
        // The last has the two segments of the first.
        for (form, values, place, is_nested) in [
            (&list, &listed, "tags.0", false),
            (&list, &listed, "comments.0.pin", true),
            (&one, &single, "comments.pin", true),
        ] {
            let (_, nested) = in_form(form, values, place).unwrap();
            assert_eq!(nested, is_nested, "{place}");
        }
    }

    #[test]
    fn a_place_names_a_file_among_the_fields() {
        let form = Form::<Post>::new().components((
            TextInput::new(Post::TITLE),
            FileUpload::new(Post::TAGS),
            Repeater::has_many(Post::comments)
                .schema(|item| item.components((TextInput::new(Comment::VOTES), FileUpload::new(Comment::PIN)))),
        ));
        let values = json!({
            "title": "Notes",
            "tags": ["slides/a.pdf"],
            "comments": [{ "votes": 1, "pin": "pins/a.png" }],
        });
        for (place, path) in [
            ("tags.0", Some("slides/a.pdf")),
            ("comments.0.pin", Some("pins/a.png")),
            ("title", None),
            ("tags", None),
            ("comments.0.votes", None),
            ("comments.1.pin", None),
        ] {
            let file = in_form(&form, &values, place);
            assert_eq!(file.as_ref().map(|(path, _)| path.as_str()), path, "{place}");
        }
        let mut places = Vec::new();
        field_places(form.fields(), "", &mut places);
        assert_eq!(places, ["tags", "comments.*.pin"]);
    }
}
