use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet};

use serde::Serialize;
use serde_json::{Map, Value};

use super::{Resource, TableAnswer, field_name};
use crate::PanelUser;
use crate::macro_support::table_for;
use crate::panel::AnyPanel;
use crate::schema::{ENTRY_STATES, MAX_VALUES};
use crate::table::spec::TableAccess;

/// What a reader doesn't see of a record, which every part that leaves something out of one gives: the form, the
/// tables, the infolists, an AI or API access and the policies of the related records that the form's layouts edit. A
/// field is hidden whole, or some of the fields of its items, of a builder's blocks or of its related record are.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub(crate) struct Unseen {
    // Each field whole, which is `None`, or some of the fields of its items or of its related record.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    fields: BTreeMap<String, Option<Unseen>>,
    // Of a builder's items, which are `{ "type": .., "data": .. }`, by the type.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    blocks: BTreeMap<String, Option<Unseen>>,
    // The relations whose foreign key an access keeps out, since their loaded records tell whom the key names.
    #[serde(skip_serializing_if = "BTreeSet::is_empty")]
    relations: BTreeSet<&'static str>,
    // The form's progress entries whose maximum a hidden field holds.
    #[serde(skip_serializing_if = "BTreeSet::is_empty")]
    max_values: BTreeSet<String>,
}

impl Unseen {
    /// What a `visible_for` hides from `user` in any part of the panel: the form, the table, a lens's table, a row's
    /// expansion or the View page, and the layouts whose related record the policy keeps from them. A value that no
    /// page drew for the user, such as a record that a host's type serializes whole, leaves it out by name. A part that
    /// shows the name all the same may show something else under it, such as a masked value, so it changes nothing.
    pub(crate) async fn of<U: PanelUser>(
        panel: &AnyPanel<U>,
        resource: &dyn Resource<U>,
        user: &U,
    ) -> laravel::Result<Self> {
        let schema = resource.schema();
        let declared = schema.declared();
        // The declared table lacks the columns that it shows to some users alone.
        let table = schema.table_schema_for(&TableAnswer::default());
        let form = schema.form_schema_for(&*schema.field_access(user).await?);
        let shown = schema.schema_for(&schema.schema_answer(Some(user)).await?);
        let mut hidden = Self::default();
        hidden.add(Self::between(&declared.form, &form)?);
        hidden.add(Self::between(&table.columns, &shown.table.columns)?);
        hidden.add(Self::between(&table.expansion, &shown.table.expansion)?);
        hidden.add(Self::between(&declared.infolist, &shown.infolist)?);
        for table in schema.other_tables() {
            let every = table.for_access(&TableAccess::default()).to_schema();
            let shown = table_for(table, Some(user)).await?.to_schema();
            hidden.add(Self::between(&every.columns, &shown.columns)?);
            hidden.add(Self::between(&every.expansion, &shown.expansion)?);
        }
        // A list and a timeline have no related record to ask its policy about.
        for layout in schema
            .form_fields()
            .into_iter()
            .filter(|field| field.edits_related_record())
        {
            if panel.related(Some(user), resource, layout.name()).await?.is_none() {
                hidden.add_paths(&[vec![layout.name()]]);
            }
        }
        Ok(hidden)
    }

    /// What an AI or API access keeps out of `resource`'s records: `fields`, and the relations whose foreign key is
    /// one of them.
    pub(crate) fn excluding<U>(resource: &dyn Resource<U>, fields: &[&'static str]) -> Self {
        let mut hidden = Self::default();
        if fields.is_empty() {
            return hidden;
        }
        for field in fields {
            hidden.hide(field);
        }
        hidden.relations = resource
            .schema()
            .foreign_keys()
            .into_iter()
            .filter(|(_, foreign_key)| fields.contains(foreign_key))
            .map(|(relation, _)| relation)
            .collect();
        hidden
    }

    pub(crate) fn between<T: Serialize>(declared: &T, shown: &T) -> laravel::Result<Self> {
        Ok(Names::of(declared)?.without(&Names::of(shown)?))
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.fields.is_empty() && self.blocks.is_empty() && self.relations.is_empty() && self.max_values.is_empty()
    }

    /// Hides `field` whole.
    pub(crate) fn hide(&mut self, field: &str) {
        self.fields.insert(field.to_owned(), None);
    }

    pub(crate) fn hide_max_value(&mut self, entry: &str) {
        self.max_values.insert(entry.to_owned());
    }

    /// Hides what `items` hides of the items of `key`: a list, or a list's blocks of one type, as `sections.sponsor`.
    pub(crate) fn hide_items(&mut self, key: &str, items: Self) {
        if items.is_empty() {
            return;
        }
        let held = match key.split_once('.') {
            Some((list, block)) => Self {
                blocks: BTreeMap::from([(block.to_owned(), Some(items))]),
                ..Self::default()
            }
            .within(list),
            None => items.within(key),
        };
        self.add(held);
    }

    fn within(self, field: &str) -> Self {
        Self {
            fields: BTreeMap::from([(field.to_owned(), Some(self))]),
            ..Self::default()
        }
    }

    pub(crate) fn add(&mut self, other: Self) {
        add_all(&mut self.fields, other.fields);
        add_all(&mut self.blocks, other.blocks);
        self.relations.extend(other.relations);
        self.max_values.extend(other.max_values);
    }

    /// Hides the last name of each of `paths`, from the items of the lists that the others name.
    pub(crate) fn add_paths(&mut self, paths: &[Vec<&'static str>]) {
        for path in paths {
            let held = path.iter().rev().fold(None, |held, name| {
                Some(Self {
                    fields: BTreeMap::from([((*name).to_owned(), held)]),
                    ..Self::default()
                })
            });
            self.add(held.unwrap_or_default());
        }
    }

    /// Whether `field` is hidden whole.
    pub(crate) fn hides(&self, field: &str) -> bool {
        matches!(self.fields.get(field), Some(None))
    }

    /// Whether the attribute `name` of a record or of a row leaves: a field hidden whole, a value under it, as
    /// `meta.seo`, or what a model or a table names after a relation that leaves, as `user__name` or `comments_count`.
    pub(crate) fn holds(&self, name: &str) -> bool {
        let column = name.split_once('.').map_or(name, |(column, _)| column);
        self.hides(name) || self.hides(column) || self.relations.iter().any(|relation| shows_relation(name, relation))
    }

    /// `value`, a record as JSON, without what is hidden of it, or nothing for any other value.
    pub(crate) fn left_out_of(&self, value: Value) -> Map<String, Value> {
        match value {
            Value::Object(mut attributes) => {
                self.leave_out_of(&mut attributes);
                attributes
            }
            _ => Map::new(),
        }
    }

    /// `value`, what `field` holds, without what is hidden of it.
    pub(crate) fn left_out_of_field(&self, field: &str, value: Value) -> Value {
        let mut attributes = Map::from_iter([(field.to_owned(), value)]);
        self.leave_out_of(&mut attributes);
        attributes.remove(field).unwrap_or_default()
    }

    /// Takes what is hidden out of `attributes`, a record's.
    pub(crate) fn leave_out_of(&self, attributes: &mut Map<String, Value>) {
        attributes.retain(|name, _| !self.holds(name));
        if let Some(Value::Object(max_values)) = attributes.get_mut(MAX_VALUES) {
            max_values.retain(|entry, _| !self.max_values.contains(entry));
        }
        if let Some(Value::Object(states)) = attributes.get_mut(ENTRY_STATES) {
            states.retain(|entry, _| !self.holds(entry));
        }
        self.leave_out_of_items(attributes);
    }

    /// Takes the URLs of what is hidden out of `urls`, a record's entries' by name.
    pub(crate) fn leave_out_of_urls(&self, urls: &mut BTreeMap<String, String>) {
        urls.retain(|name, _| !self.holds(name) && !matches!(self.fields.get(name), Some(None)));
    }

    fn leave_out_of_items(&self, attributes: &mut Map<String, Value>) {
        for (name, hidden) in &self.fields {
            let Some(hidden) = hidden else {
                attributes.remove(name);
                continue;
            };
            // The items of a list, or the one related record that a layout edits.
            let items = match attributes.get_mut(name) {
                Some(Value::Array(items)) => items.as_mut_slice(),
                Some(related) => std::slice::from_mut(related),
                None => continue,
            };
            for item in items.iter_mut().filter_map(Value::as_object_mut) {
                hidden.leave_out_of_items(item);
                hidden.leave_out_of_block(item);
            }
        }
    }

    fn leave_out_of_block(&self, item: &mut Map<String, Value>) {
        let block = item.get("type").and_then(Value::as_str);
        match block.and_then(|block| self.blocks.get(block)) {
            Some(Some(hidden)) => {
                if let Some(data) = item.get_mut("data").and_then(Value::as_object_mut) {
                    hidden.leave_out_of_items(data);
                }
            }
            Some(None) => {
                item.remove("data");
            }
            None => {}
        }
    }
}

#[cfg(test)]
impl Unseen {
    pub(crate) fn hiding(fields: &[&str]) -> Self {
        let mut unseen = Self::default();
        fields.iter().for_each(|field| unseen.hide(field));
        unseen
    }

    pub(crate) fn with_relation(foreign_key: &str, relation: &'static str) -> Self {
        let mut hidden = Self::default();
        hidden.hide(foreign_key);
        hidden.relations.insert(relation);
        hidden
    }
}

// Whether `name` is `relation`'s, under which a model serializes its loaded records, or what a table, an infolist or
// the model names after it: `user__name`, `comments_count` or `comments_sum_votes`.
pub(crate) fn shows_relation(name: &str, relation: &str) -> bool {
    let aggregates = ["_sum_", "_avg_", "_min_", "_max_", "_trend_"];
    name.strip_prefix(relation).is_some_and(|value| {
        matches!(value, "" | "_count" | "_exists")
            || value.starts_with('.')
            || value.starts_with("__")
            || aggregates.iter().any(|aggregate| value.starts_with(aggregate))
    })
}

fn add_all(all: &mut BTreeMap<String, Option<Unseen>>, others: BTreeMap<String, Option<Unseen>>) {
    for (name, other) in others {
        match all.entry(name) {
            Entry::Vacant(entry) => {
                entry.insert(other);
            }
            Entry::Occupied(mut entry) => match (entry.get_mut(), other) {
                (Some(hidden), Some(other)) => hidden.add(other),
                (hidden, None) => *hidden = None,
                (None, Some(_)) => {}
            },
        }
    }
}

// The names of the fields, the columns and the entries of a schema, each list's with those of its items.
#[derive(Default)]
struct Names {
    fields: BTreeMap<String, Names>,
    blocks: BTreeMap<String, Names>,
}

impl Names {
    fn of(schema: &impl Serialize) -> laravel::Result<Self> {
        let mut names = Self::default();
        names.collect(&serde_json::to_value(schema)?);
        Ok(names)
    }

    fn collect(&mut self, schema: &Value) {
        match schema {
            Value::Object(component) => match field_name(component) {
                Some(name) => self.fields.entry(name.to_owned()).or_default().collect_items(component),
                None => component.values().for_each(|value| self.collect(value)),
            },
            Value::Array(components) => components.iter().for_each(|component| self.collect(component)),
            _ => {}
        }
    }

    fn collect_items(&mut self, list: &Map<String, Value>) {
        if let Some(children) = list.get("children") {
            self.collect(children);
        }
        for block in list.get("blocks").and_then(Value::as_array).into_iter().flatten() {
            if let (Some(name), Some(children)) = (block["name"].as_str(), block.get("children")) {
                self.blocks.entry(name.to_owned()).or_default().collect(children);
            }
        }
    }

    fn without(self, shown: &Self) -> Unseen {
        Unseen {
            fields: less(self.fields, &shown.fields),
            blocks: less(self.blocks, &shown.blocks),
            ..Unseen::default()
        }
    }
}

fn less(declared: BTreeMap<String, Names>, shown: &BTreeMap<String, Names>) -> BTreeMap<String, Option<Unseen>> {
    declared
        .into_iter()
        .map(|(name, names)| {
            let items = shown.get(&name).map(|shown| names.without(shown));
            (name, items)
        })
        .filter(|(_, items)| *items != Some(Unseen::default()))
        .collect()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn between(parts: &[(Value, Value)]) -> Unseen {
        let mut hidden = Unseen::default();
        for (declared, shown) in parts {
            hidden.add(Unseen::between(declared, shown).unwrap());
        }
        hidden
    }

    fn fields(names: &[&str]) -> Value {
        names
            .iter()
            .map(|name| json!({ "component": "TextInput", "name": name }))
            .collect()
    }

    fn list(component: &str, name: &str, items: &[&str]) -> Value {
        json!([{ "component": component, "name": name, "children": fields(items) }])
    }

    #[test]
    fn a_name_that_one_part_hides_is_hidden_though_another_shows_it() {
        let section = |names: &[&str]| json!({ "components": [{ "component": "Section", "children": fields(names) }] });
        let hidden = between(&[
            (section(&["title", "fee"]), section(&["title"])),
            (fields(&["title", "fee", "reviewer_notes"]), fields(&["title", "fee"])),
        ]);
        assert!(hidden.holds("fee") && hidden.holds("reviewer_notes") && !hidden.holds("title"));
        let record = json!({ "title": "Rust", "fee": 300, "reviewer_notes": "Too long", "undeclared": "Kept" });
        assert_eq!(
            Value::Object(hidden.left_out_of(record)),
            json!({ "title": "Rust", "undeclared": "Kept" })
        );
        assert!(hidden.left_out_of(json!("a title")).is_empty());
    }

    #[test]
    fn the_hidden_fields_of_a_lists_items_are_hidden_wherever_the_list_shows() {
        let hidden = between(&[
            (
                list("Repeater", "speakers", &["name", "email"]),
                list("Repeater", "speakers", &["name"]),
            ),
            (
                list("RepeatableEntry", "speakers", &["name", "github"]),
                list("RepeatableEntry", "speakers", &["name"]),
            ),
        ]);
        assert!(!hidden.holds("speakers"));
        let record =
            json!({ "speakers": [{ "name": "Lan", "email": "lan@example.net", "github": "lan", "topic": "Go" }] });
        assert_eq!(
            Value::Object(hidden.left_out_of(record)),
            json!({ "speakers": [{ "name": "Lan", "topic": "Go" }] })
        );
    }

    #[test]
    fn a_list_that_one_part_hides_whole_is_hidden_whole() {
        let hidden = (list("Repeater", "speakers", &["name", "email"]), json!([]));
        let shown = list("RepeatableEntry", "speakers", &["name", "github"]);
        let partly = (shown.clone(), list("RepeatableEntry", "speakers", &["name"]));
        for parts in [[hidden.clone(), partly.clone()], [partly, hidden]] {
            assert!(between(&parts).holds("speakers"));
        }
    }

    #[test]
    fn a_related_records_hidden_fields_are_hidden_under_the_relations_name_alone() {
        let layout = |names: &[&str]| {
            json!([{
                "component": "Group",
                "relationship": { "name": "venue", "key": "id", "label": "Venue" },
                "children": fields(names),
            }])
        };
        let record = json!({ "name": "Kept", "phone": "Kept", "venue": { "id": 4, "name": "Hall", "phone": "024" } });
        for (shown, left) in [
            (
                layout(&["name"]),
                json!({ "name": "Kept", "phone": "Kept", "venue": { "id": 4, "name": "Hall" } }),
            ),
            (json!([]), json!({ "name": "Kept", "phone": "Kept" })),
        ] {
            let hidden = between(&[(layout(&["name", "phone"]), shown)]);
            assert_eq!(Value::Object(hidden.left_out_of(record.clone())), left);
        }
    }

    #[test]
    fn a_path_withholds_a_field_of_a_lists_items() {
        let mut hidden = between(&[(fields(&["fee"]), fields(&[]))]);
        hidden.add_paths(&[vec!["speakers", "email"], vec!["price"]]);
        let record = json!({ "title": "Rust", "fee": 300, "price": 9, "email": "Kept", "speakers": [
            { "name": "Lan", "email": "lan@example.net" },
        ] });
        assert_eq!(
            Value::Object(hidden.left_out_of(record)),
            json!({ "title": "Rust", "email": "Kept", "speakers": [{ "name": "Lan" }] })
        );
    }

    #[test]
    fn the_fields_of_items_hide_under_their_list_or_their_block_alone() {
        let mut unseen = Unseen::hiding(&["fee"]);
        unseen.hide_items("speakers", Unseen::hiding(&["email"]));
        unseen.hide_items("sections.sponsor", Unseen::hiding(&["fee"]));
        unseen.hide_items("agenda", Unseen::default());
        let record = json!({ "fee": 1, "agenda": [{ "fee": 2 }], "speakers": [{ "name": "Lan", "email": "lan@example.net" }],
            "sections": [{ "type": "sponsor", "data": { "fee": 3 } }, { "type": "quote", "data": { "fee": 4 } }] });
        assert_eq!(
            Value::Object(unseen.left_out_of(record)),
            json!({ "agenda": [{ "fee": 2 }], "speakers": [{ "name": "Lan" }],
                "sections": [{ "type": "sponsor", "data": {} }, { "type": "quote", "data": { "fee": 4 } }] })
        );
    }

    #[test]
    fn a_builders_block_withholds_the_hidden_fields_of_its_type_alone() {
        let builder = |sponsor: &[&str]| {
            json!([{ "component": "Builder", "name": "sections", "blocks": [
                { "name": "sponsor", "children": fields(sponsor) },
                { "name": "quote", "children": fields(&["text", "fee"]) },
            ] }])
        };
        let hidden = between(&[(builder(&["name", "fee"]), builder(&["name"]))]);
        let record = json!({ "sections": [
            { "type": "sponsor", "data": { "name": "Forge", "fee": 300 } },
            { "type": "quote", "data": { "text": "Ship it", "fee": 0 } },
        ] });
        assert_eq!(
            Value::Object(hidden.left_out_of(record)),
            json!({ "sections": [
                { "type": "sponsor", "data": { "name": "Forge" } },
                { "type": "quote", "data": { "text": "Ship it", "fee": 0 } },
            ] })
        );
    }
}
