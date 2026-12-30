// The files that a record's answer names, each by its place in it as validation writes it: `cover`, `slides.0` or
// `speakers.0.headshot`.

use serde_json::{Map, Value};

use super::UserRecords;
use crate::PanelUser;
use crate::entries::{EntrySpec, reading_every_path};
use crate::form::{Field, FileStorage};
use crate::resource::{Exposure, ResourceSchema};

/// A file that a record holds, with the name that the record keeps of it.
#[derive(Debug)]
pub(crate) struct HeldFile {
    pub(crate) storage: FileStorage,
    pub(crate) path: String,
    pub(crate) name: Option<String>,
}

struct Found<'a> {
    storage: &'a FileStorage,
    path: &'a str,
    names: Option<&'static str>,
    // The values among which the file's are.
    beside: &'a Map<String, Value>,
    // Whether an item or a related record holds it, rather than the record itself.
    is_nested: bool,
}

/// The places of the files that `access` opens in a record's answer, with `*` for the position in a list of items, as in
/// `speakers.*.headshot`. A host's own representation has none, since its type says all that a program reads.
pub(crate) fn file_places<U>(schema: &dyn ResourceSchema<U>, access: &Exposure) -> Vec<String> {
    if !access.reads || access.representation.is_some() {
        return Vec::new();
    }
    let mut places = Vec::new();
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
        if holds_files(field) {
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

// An editor's attachments are part of its text.
fn holds_files(field: &Field) -> bool {
    field.upload().is_some_and(|upload| upload.content().is_none())
}

impl<U: PanelUser> UserRecords<'_, U> {
    /// The file at `place` of the record of `key`, which the user reads there as [`read`](Self::read) answers it. Any
    /// other place is the same `404`, whether the field is unknown, hidden or empty.
    pub(crate) async fn file(&self, key: &str, place: &str) -> laravel::Result<HeldFile> {
        let entries = self.panel.entry_resources(self.resource());
        let seen = reading_every_path(self.resource().reads().view_record(Some(self.user), key, &entries)).await?;
        let read = self.for_program(seen).await?;
        let schema = self.resource().schema();
        let place: Vec<&str> = place.split('.').collect();
        let found = read.values().as_object().and_then(|values| match schema.infolist() {
            Some(infolist) => {
                let entries = infolist.all_entries().map(|shown| shown.entry);
                // A program that is kept from some fields reads the items as the column holds them.
                of_entries(entries, values, &place, self.exposure().excluded_fields().is_empty())
            }
            None => of_fields(schema.form_fields(), values, &place),
        });
        let found = found.ok_or_else(|| laravel::abort(404))?;
        let mut names = found.names.and_then(|column| found.beside.get(column)).cloned();
        // The record keeps the names of its own files whether or not a field shows them.
        if let (None, Some(column), false) = (&names, found.names, found.is_nested) {
            let mut own = self.resource().reads().record_attributes(read.record(), &[column])?;
            self.withheld().await?.leave_out_of(&mut own);
            self.kept_out().leave_out_of(&mut own);
            names = own.remove(column);
        }
        let name = match &names {
            Some(Value::Object(names)) => names.get(found.path).and_then(Value::as_str),
            Some(Value::String(name)) => Some(name.as_str()),
            _ => None,
        };
        Ok(HeldFile {
            storage: found.storage.clone(),
            path: found.path.to_owned(),
            name: name.filter(|name| !name.trim().is_empty()).map(str::to_owned),
        })
    }
}

fn of_entries<'a>(
    entries: impl IntoIterator<Item = &'a dyn EntrySpec>,
    values: &'a Map<String, Value>,
    place: &[&str],
    is_drawn: bool,
) -> Option<Found<'a>> {
    let (name, rest) = place.split_first()?;
    let value = values.get(*name)?;
    let mut named = entries.into_iter().filter(|entry| entry.base().name() == *name);
    named.find_map(|entry| {
        if let Some((storage, names)) = entry.files() {
            return Some(Found {
                storage,
                path: path_at(value, rest)?,
                names,
                beside: values,
                is_nested: false,
            });
        }
        let (at, rest) = rest.split_first()?;
        let item = value.get(at.parse::<usize>().ok()?)?;
        let is_drawn = is_drawn || entry.relation().is_some();
        let values = if is_drawn { item.get("values")? } else { item };
        let found = of_entries(entries_of_items(entry), values.as_object()?, rest, is_drawn)?;
        Some(Found {
            is_nested: true,
            ..found
        })
    })
}

fn of_fields<'a>(
    fields: impl IntoIterator<Item = &'a Field>,
    values: &'a Map<String, Value>,
    place: &[&str],
) -> Option<Found<'a>> {
    let (name, rest) = place.split_first()?;
    let value = values.get(*name)?;
    let mut named = fields.into_iter().filter(|field| field.name() == *name);
    named.find_map(|field| {
        if let Some(upload) = field.upload().filter(|_| holds_files(field)) {
            return Some(Found {
                storage: upload.storage(),
                path: path_at(value, rest)?,
                names: upload.names_field(),
                beside: values,
                is_nested: false,
            });
        }
        let items = field.items()?;
        let (item, rest) = if items.is_one() {
            (value, rest)
        } else {
            let (at, rest) = rest.split_first()?;
            (value.get(at.parse::<usize>().ok()?)?, rest)
        };
        let (kind, values) = items.kind_of(item)?;
        let found = of_fields(kind.form.fields(), values, rest)?;
        Some(Found {
            is_nested: true,
            ..found
        })
    })
}

fn path_at<'a>(value: &'a Value, rest: &[&str]) -> Option<&'a str> {
    let path = match rest {
        [] => value,
        [at] if value.is_array() => value.get(at.parse::<usize>().ok()?)?,
        _ => return None,
    };
    path.as_str().filter(|path| !path.is_empty())
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::entries::{FileEntry, ImageEntry, Infolist, RepeatableEntry, TextEntry};
    use crate::form::{Fieldset, FileUpload, Form, Repeater, TextInput};
    use crate::model_column::fixtures::{Comment, Post};

    fn found(file: Option<Found<'_>>) -> Option<&str> {
        file.map(|file| file.path)
    }

    #[test]
    fn a_place_names_a_file_among_the_entries() {
        let infolist = Infolist::<Post>::new().components((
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
            let place_of: Vec<&str> = place.split('.').collect();
            let file = of_entries(entries(), values.as_object().unwrap(), &place_of, true);
            assert_eq!(found(file), path, "{place}");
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
            (&list, &listed, ["tags", "0"].as_slice(), false),
            (&list, &listed, &["comments", "0", "pin"], true),
            (&one, &single, &["comments", "pin"], true),
        ] {
            let found = of_fields(form.fields(), values.as_object().unwrap(), place).unwrap();
            assert_eq!(found.is_nested, is_nested, "{place:?}");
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
            let place_of: Vec<&str> = place.split('.').collect();
            let file = of_fields(form.fields(), values.as_object().unwrap(), &place_of);
            assert_eq!(found(file), path, "{place}");
        }
        let mut places = Vec::new();
        field_places(form.fields(), "", &mut places);
        assert_eq!(places, ["tags", "comments.*.pin"]);
    }
}
