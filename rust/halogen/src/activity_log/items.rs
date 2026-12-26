// The items that a change holds and the records that it names. The log keeps the items of a list whole, and a related
// record that the write left as it was as its key alone. A reader gets an item's key and the fields of their form.

use std::collections::{BTreeMap, HashMap, HashSet};

use serde_json::{Map, Value};

use super::runs;
use crate::events::{FieldChange, MASKED};
use crate::form::Field;
use crate::page::SubPage;
use crate::panel::AnyPanel;
use crate::resource::RecordOptions;
use crate::schema::props::OptionLabel;
use crate::schema::{self, SelectOption};
use crate::table::option_text;
use crate::{PanelUser, Resource, tenancy};

/// The components of `component`, a list or a layout over a related record in the reader's form, that show a field of
/// its items, by block, "" for a repeater's and a layout's.
fn item_components(component: &schema::Component) -> BTreeMap<String, Vec<schema::Component>> {
    let mut components = BTreeMap::new();
    if let Some(children) = component.props.get("children") {
        components.insert(String::new(), named_components(children));
    }
    for block in component
        .props
        .get("blocks")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        if let (Some(name), Some(children)) = (block["name"].as_str(), block.get("children")) {
            components.insert(name.to_owned(), named_components(children));
        }
    }
    components
}

fn named_components(children: &Value) -> Vec<schema::Component> {
    let mut named = Vec::new();
    for child in children.as_array().into_iter().flatten() {
        if let Some(children) = child.get("children").filter(|_| child.get("name").is_none()) {
            named.extend(named_components(children));
        } else if let Ok(component) = serde_json::from_value::<schema::Component>(child.clone())
            && name_of(&component).is_some()
        {
            named.push(component);
        }
    }
    named
}

fn name_of(component: &schema::Component) -> Option<&str> {
    component.props.get("name")?.as_str()
}

fn item_path(path: &str, block: Option<&str>) -> String {
    match block {
        Some(block) => format!("{path}.{block}."),
        None => format!("{path}."),
    }
}

/// `value`, which `field` holds, as `component`, the field in the reader's form, shows it: of an item, its record's key
/// and the fields of its form.
pub(super) fn in_form(component: &schema::Component, field: &Field, value: &Value) -> Value {
    let Some(items) = field.items().filter(|_| value.is_array() || value.is_object()) else {
        return value.clone();
    };
    let shown = item_components(component);
    let seen = |item: &Value| {
        let (kind, values) = items.kind_of(item)?;
        let mut kept = Map::new();
        if let Some(key) = items.key()
            && let Some(value) = values.get(key)
        {
            kept.insert(key.to_owned(), value.clone());
        }
        for component in shown.get(kind.block.unwrap_or_default()).into_iter().flatten() {
            let Some(own) = kind.form.fields().find(|own| Some(own.name()) == name_of(component)) else {
                continue;
            };
            if let Some(value) = values.get(own.name())
                && (items.is_one() || !own.is_password())
            {
                kept.insert(own.name().to_owned(), in_form(component, own, value));
            }
        }
        Some(items.item_of(kind.block, kept))
    };
    if items.is_one() {
        return seen(value).unwrap_or_else(|| MASKED.into());
    }
    items.entries(value).iter().filter_map(seen).collect()
}

/// Whether the reader sees nothing of what the write changed in `field`, a list.
pub(super) fn holds_same_items(field: &Field, old: &Value, new: &Value) -> bool {
    let is_list = field.items().is_some_and(|items| !items.is_one());
    let is_empty = |value: &Value| value.is_null() || value.as_array().is_some_and(Vec::is_empty);
    is_list && (old == new || is_empty(old) && is_empty(new))
}

/// What the items of `field` at `path`, and of the lists in them that the reader sees, hold their record's key under,
/// by the list's path.
pub(super) fn item_keys(component: &schema::Component, field: &Field, path: &str) -> BTreeMap<String, String> {
    let mut keys = BTreeMap::new();
    let Some(items) = field.items() else {
        return keys;
    };
    if let Some(key) = items.key() {
        keys.insert(path.to_owned(), key.to_owned());
    }
    let shown = item_components(component);
    for kind in items.kinds() {
        for component in shown.get(kind.block.unwrap_or_default()).into_iter().flatten() {
            if let Some(own) = kind.form.fields().find(|own| Some(own.name()) == name_of(component)) {
                let place = format!("{}{}", item_path(path, kind.block), own.name());
                keys.extend(item_keys(component, own, &place));
            }
        }
    }
    keys
}

/// Keeps each related record that `old` and `new`, two values of `field`, both hold as it was as its key alone.
fn keep_as_keys(field: &Field, old: &mut Value, new: &mut Value) {
    let Some(items) = field
        .items()
        .filter(|items| items.has_many().is_some() || items.key().is_some())
    else {
        return;
    };
    if items.is_one() {
        return keep_lists_of(field, old, new);
    }
    let (Some(key), Value::Array(old), Value::Array(new)) = (items.key(), old, new) else {
        return;
    };
    for before in old {
        let Some(kept) = before.get(key).cloned() else {
            continue;
        };
        let Some(after) = new.iter_mut().find(|after| after.get(key) == Some(&kept)) else {
            continue;
        };
        if before == after {
            *before = Value::Object(Map::from_iter([(key.to_owned(), kept)]));
            *after = before.clone();
        } else {
            keep_lists_of(field, before, after);
        }
    }
}

fn keep_lists_of(field: &Field, before: &mut Value, after: &mut Value) {
    let kinds = field.items().map(|items| items.kinds()).unwrap_or_default();
    for own in kinds.iter().flat_map(|kind| kind.form.fields()) {
        if let (Some(old), Some(new)) = (before.get_mut(own.name()), after.get_mut(own.name())) {
            keep_as_keys(own, old, new);
        }
    }
}

// The keys of the records that a change names in one field, whose path is the field's in the form. `kind` is the type of
// a polymorphic relationship's records.
#[derive(Clone)]
struct Choice {
    path: String,
    kind: Option<String>,
    options: RecordOptions,
    keys: Vec<Value>,
}

#[derive(Default)]
struct Choices(Vec<Choice>);

impl Choices {
    fn add(&mut self, path: &str, kind: Option<String>, options: &RecordOptions, keys: &[Value]) {
        let keys = keys.iter().filter(|key| option_text(key).is_some());
        for key in keys {
            let at = self.0.iter().position(|of| of.path == path && of.kind == kind);
            let at = at.unwrap_or_else(|| {
                self.0.push(Choice {
                    path: path.to_owned(),
                    kind: kind.clone(),
                    options: options.clone(),
                    keys: Vec::new(),
                });
                self.0.len() - 1
            });
            let held = &mut self.0[at].keys;
            if !held.iter().any(|other| option_text(other) == option_text(key)) {
                held.push(key.clone());
            }
        }
    }

    // Adds the records that `field` at `path` names in `record`.
    fn read(&mut self, path: &str, field: &Field, record: &Map<String, Value>) {
        let Some(value) = record.get(field.name()) else {
            return;
        };
        if field.record_options().next().is_some() {
            let Some(options) = field.record_options_in(record) else {
                return;
            };
            let kind = field.morph().and_then(|morph| option_text(record.get(morph.kind)?));
            let keys = match value {
                Value::Array(keys) => keys.as_slice(),
                key => std::slice::from_ref(key),
            };
            return self.add(path, kind, options, keys);
        }
        let Some(items) = field.items() else {
            return;
        };
        for (kind, values) in items.entries(value).iter().filter_map(|item| items.kind_of(item)) {
            for own in kind.form.fields() {
                self.read(&format!("{}{}", item_path(path, kind.block), own.name()), own, values);
            }
        }
    }

    // The records that a change of `field` at `path` from `old` to `new` names, those of `old` first. What both hold
    // needs no name. `beside` are the values beside the field's, which hold the type of a polymorphic relationship.
    fn of(path: &str, field: &Field, [old, new]: [&Value; 2], beside: &[Map<String, Value>; 2]) -> Self {
        let mut choices = Self::default();
        let sides = match (old, new) {
            (Value::Array(was), Value::Array(is)) => [without(was, is), without(is, was)],
            _ => [old.clone(), new.clone()],
        };
        for (value, beside) in sides.into_iter().zip(beside) {
            let mut record = beside.clone();
            record.insert(field.name().to_owned(), value);
            choices.read(path, field, &record);
        }
        choices
    }
}

// The items that `others` doesn't hold, each as often as it holds it.
fn without(items: &[Value], others: &[Value]) -> Value {
    let mut left: Vec<&Value> = others.iter().collect();
    let is_added = |item: &&Value| match left.iter().position(|other| other == item) {
        Some(at) => {
            left.swap_remove(at);
            false
        }
        None => true,
    };
    items.iter().filter(is_added).cloned().collect()
}

/// The fields of the form of `resource`, then those of its record pages.
pub(super) fn fields_of<U: PanelUser>(resource: &dyn Resource<U>) -> Vec<&Field> {
    let mut fields = resource.schema().form_fields();
    for page in resource.navigation().sub_navigation() {
        if let SubPage::Page(page) = page.kind() {
            fields.extend(page.form().fields());
        }
    }
    fields
}

/// `changes`, those of a write of a record of `resource`, as the log keeps them: with the titles of the records that
/// they name, as the writer's form shows them.
pub(super) async fn logged<U: PanelUser>(
    panel: &AnyPanel<U>,
    resource: &dyn Resource<U>,
    mut changes: Vec<FieldChange>,
) -> laravel::Result<Vec<FieldChange>> {
    let fields = fields_of(resource);
    let written = runs::written::<U>();
    let mut beside = [Map::new(), Map::new()];
    if let Some((_, record)) = &written {
        for kind in fields.iter().filter_map(|field| Some(field.morph()?.kind)) {
            for side in &mut beside {
                side.insert(kind.to_owned(), record.get(kind).cloned().unwrap_or_default());
            }
        }
    }
    for change in changes.iter().filter(|change| change.label.is_none()) {
        beside[0].insert(change.field.clone(), change.old.clone());
        beside[1].insert(change.field.clone(), change.new.clone());
    }
    for change in changes.iter_mut().filter(|change| change.label.is_none()) {
        let Some(field) = fields.iter().find(|field| field.name() == change.field) else {
            continue;
        };
        keep_as_keys(field, &mut change.old, &mut change.new);
        let Some((user, _)) = &written else {
            continue;
        };
        for of in Choices::of(&change.field, field, [&change.old, &change.new], &beside).0 {
            let titles = titles_of(panel, user, &of).await?;
            if !titles.is_empty() {
                change.labels.entry(of.path).or_default().extend(titles);
            }
        }
    }
    Ok(changes)
}

// The titles of the records of `of` that `user` may list, as the field's options show them.
async fn titles_of<U: PanelUser>(panel: &AnyPanel<U>, user: &U, of: &Choice) -> laravel::Result<Vec<SelectOption>> {
    let Some(related) = of.options.model().and_then(|model| panel.resource_of(model)) else {
        return Ok(Vec::new());
    };
    if !related.authorization().can_view_any(Some(user)).await? {
        return Ok(Vec::new());
    }
    let options = related
        .reads()
        .record_options_for(Some(user), &of.options, &of.keys)
        .await?;
    Ok(options
        .into_iter()
        .flatten()
        .map(|option| SelectOption {
            parent: of.kind.clone(),
            ..SelectOption::new(option.value, option.label)
        })
        .collect())
}

// The keys of `of` whose record is gone, when `user` may list the related resource. Of one that narrows its query,
// nobody can tell whether the user could see the record.
async fn deleted_of<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    of: &Choice,
    untitled: &[Value],
) -> laravel::Result<Vec<String>> {
    let Some(related) = of.options.model().and_then(|model| panel.resource_of(model)) else {
        return Ok(Vec::new());
    };
    if untitled.is_empty()
        || of.options.modifies_query()
        || related.identity().narrows_query()
        || !related.authorization().can_view_any(Some(user)).await?
    {
        return Ok(Vec::new());
    }
    related.reads().missing_keys(untitled).await
}

/// The changes that a reader sees of an entry, with what the entry holds.
pub(crate) struct Shown<'a> {
    pub(crate) stored: &'a [FieldChange],
    pub(crate) tenant: Option<&'a str>,
    pub(crate) changes: &'a mut [schema::ActivityChange],
}

type TitleKey = (String, Option<String>, String);

/// Gives the changes of `entries`, of the form of `fields`, the titles of the records that they name, in a query or two
/// for each field that names some. The title of a record that `user` may not list stays out, so its key shows.
pub(super) async fn name<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    fields: &[&Field],
    entries: &mut [Shown<'_>],
) -> laravel::Result<()> {
    let mut all = Choices::default();
    let mut named = Vec::new();
    for (entry, shown) in entries.iter().enumerate() {
        for (at, change) in shown.changes.iter().enumerate() {
            let Some(field) = field_at(fields, &change.field).filter(|_| change.component.is_some()) else {
                continue;
            };
            let beside = shown.beside(&change.field, field);
            let choices = Choices::of(&change.field, field, [&change.old, &change.new], &beside);
            for of in &choices.0 {
                all.add(&of.path, of.kind.clone(), &of.options, &of.keys);
            }
            named.push((entry, at, choices));
        }
    }
    let (mut titles, mut deleted) = (HashMap::<TitleKey, String>::new(), HashSet::<TitleKey>::new());
    for of in &all.0 {
        let place = |key: String| (of.path.clone(), of.kind.clone(), key);
        for option in titles_of(panel, user, of).await? {
            titles.insert(place(option.value), option.label);
        }
        let is_untitled = |key: &&Value| option_text(key).is_some_and(|key| !titles.contains_key(&place(key)));
        let untitled: Vec<Value> = of.keys.iter().filter(is_untitled).cloned().collect();
        deleted.extend(deleted_of(panel, user, of, &untitled).await?.into_iter().map(place));
    }
    let tenant = tenancy::current_key();
    for (entry, at, choices) in named {
        let shown = &mut entries[entry];
        let is_of_tenant = shown.tenant == tenant.as_deref();
        for of in choices.0 {
            let options: Vec<SelectOption> = of
                .keys
                .iter()
                .filter_map(|key| {
                    let key = option_text(key)?;
                    let place = (of.path.clone(), of.kind.clone(), key.clone());
                    let title = match titles.get(&place) {
                        Some(title) => title.clone(),
                        None if is_of_tenant && deleted.contains(&place) => shown.kept(&of, &key)?,
                        None => return None,
                    };
                    Some(SelectOption {
                        parent: of.kind.clone(),
                        ..SelectOption::new(key, title)
                    })
                })
                .collect();
            if options.is_empty() {
                continue;
            }
            let labels = &mut shown.changes[at].option_labels.0;
            match labels.get_mut(&of.path) {
                Some(OptionLabel::Options(held)) => held.extend(options),
                _ => {
                    labels.insert(of.path, OptionLabel::Options(options));
                }
            }
        }
    }
    Ok(())
}

// The field that a change is named after: a form's, or one of the related record that a layout edits.
fn field_at<'a>(fields: &[&'a Field], name: &str) -> Option<&'a Field> {
    let find = |name: &str| fields.iter().find(|field| field.name() == name).copied();
    let Some((layout, name)) = name.split_once('.') else {
        return find(name);
    };
    let items = find(layout)?.items().filter(|items| items.is_one())?;
    let kinds = items.kinds();
    kinds
        .into_iter()
        .flat_map(|kind| kind.form.fields())
        .find(|field| field.name() == name)
}

impl Shown<'_> {
    // The title that the entry keeps of the record of `key`.
    fn kept(&self, of: &Choice, key: &str) -> Option<String> {
        self.stored
            .iter()
            .filter_map(|change| change.labels.get(&of.path))
            .flatten()
            .find(|option| option.value == key && option.parent == of.kind)
            .map(|option| option.label.clone())
    }

    // The values that the entry holds beside the change `name` of `field`, before and after the write, with the type of
    // a polymorphic relationship that the write kept, which the entry's titles name.
    fn beside(&self, name: &str, field: &Field) -> [Map<String, Value>; 2] {
        let mut sides = [Map::new(), Map::new()];
        if let Some(morph) = field.morph() {
            let titles = self
                .stored
                .iter()
                .filter_map(|change| change.labels.get(name))
                .flatten();
            if let Some(kind) = titles.filter_map(|title| title.parent.clone()).next_back() {
                for side in &mut sides {
                    side.insert(morph.kind.to_owned(), Value::String(kind.clone()));
                }
            }
        }
        let layout = name.split_once('.').map(|(layout, _)| layout);
        for change in self.stored.iter().filter(|change| change.label.is_none()) {
            for (side, value) in sides.iter_mut().zip([&change.old, &change.new]) {
                match layout {
                    None => {
                        side.insert(change.field.clone(), value.clone());
                    }
                    Some(layout) if layout == change.field => {
                        side.extend(value.as_object().cloned().unwrap_or_default());
                    }
                    Some(_) => {}
                }
            }
        }
        sides
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn an_added_item_that_equals_another_is_added_all_the_same() {
        let (one, two) = (json!({ "product_id": 7 }), json!({ "product_id": 8 }));
        let (was, is) = ([one.clone(), two.clone()], [one.clone(), one.clone()]);
        assert_eq!(without(&is, &was), json!([one]));
        assert_eq!(without(&was, &is), json!([two]));
    }
}
