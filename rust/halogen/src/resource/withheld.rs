use std::collections::BTreeMap;
use std::collections::btree_map::Entry;

use serde::Serialize;
use serde_json::{Map, Value};

use super::{Resource, TableAnswer};
use crate::PanelUser;
use crate::macro_support::table_for;
use crate::table::spec::TableAccess;

/// What a `visible_for` hides from a user in any part of the panel: the form, the table, a lens's
/// table, a row's expansion or the View page. A value that no page drew for the user, such as a record that a host's
/// type serializes whole, leaves it out by name. A part that shows the name all the same may show
/// something else under it, such as a masked value, so it changes nothing.
#[derive(Debug, Default, PartialEq)]
pub(crate) struct Withheld {
    // Each field whole, which is `None`, or some of the fields of its items.
    fields: BTreeMap<String, Option<Withheld>>,
    // Of a builder's items, which are `{ "type": .., "data": .. }`, by the type.
    blocks: BTreeMap<String, Option<Withheld>>,
}

impl Withheld {
    pub(crate) async fn of<U: PanelUser>(resource: &dyn Resource<U>, user: &U) -> laravel::Result<Self> {
        let schema = resource.schema();
        let declared = schema.declared();
        // The declared table lacks the columns that it shows to some users alone.
        let table = schema.table_schema_for(&TableAnswer::default());
        let form = schema.form_schema_for(&*schema.form_access(user).await?);
        let shown = schema.schema_for(&schema.schema_answer(Some(user)).await?);
        let mut withheld = Self::default();
        withheld.add(Self::between(&declared.form, &form)?);
        withheld.add(Self::between(&table.columns, &shown.table.columns)?);
        withheld.add(Self::between(&table.expansion, &shown.table.expansion)?);
        withheld.add(Self::between(&declared.infolist, &shown.infolist)?);
        for table in schema.other_tables() {
            let every = table.for_access(&TableAccess::default()).to_schema();
            let shown = table_for(table, Some(user)).await?.to_schema();
            withheld.add(Self::between(&every.columns, &shown.columns)?);
            withheld.add(Self::between(&every.expansion, &shown.expansion)?);
        }
        Ok(withheld)
    }

    pub(crate) fn between<T: Serialize>(declared: &T, shown: &T) -> laravel::Result<Self> {
        Ok(Names::of(declared)?.without(&Names::of(shown)?))
    }

    fn add(&mut self, other: Self) {
        add_all(&mut self.fields, other.fields);
        add_all(&mut self.blocks, other.blocks);
    }

    /// Withholds the last name of each of `paths`, from the items of the lists that the others name.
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

    pub(crate) fn holds(&self, field: &str) -> bool {
        matches!(self.fields.get(field), Some(None))
    }

    /// `value`, a record as JSON, without what is withheld of it, or nothing for any other value.
    pub(crate) fn left_out_of(&self, value: Value) -> Map<String, Value> {
        match value {
            Value::Object(mut attributes) => {
                self.leave_out_of(&mut attributes);
                attributes
            }
            _ => Map::new(),
        }
    }

    /// `value`, what `field` holds, without what is withheld of it.
    pub(crate) fn left_out_of_field(&self, field: &str, value: Value) -> Value {
        let mut attributes = Map::from_iter([(field.to_owned(), value)]);
        self.leave_out_of(&mut attributes);
        attributes.remove(field).unwrap_or_default()
    }

    fn leave_out_of(&self, attributes: &mut Map<String, Value>) {
        for (name, withheld) in &self.fields {
            let Some(withheld) = withheld else {
                attributes.remove(name);
                continue;
            };
            let items = attributes.get_mut(name).and_then(Value::as_array_mut);
            for item in items.into_iter().flatten().filter_map(Value::as_object_mut) {
                withheld.leave_out_of(item);
                withheld.leave_out_of_block(item);
            }
        }
    }

    fn leave_out_of_block(&self, item: &mut Map<String, Value>) {
        let block = item.get("type").and_then(Value::as_str);
        match block.and_then(|block| self.blocks.get(block)) {
            Some(Some(withheld)) => {
                if let Some(data) = item.get_mut("data").and_then(Value::as_object_mut) {
                    withheld.leave_out_of(data);
                }
            }
            Some(None) => {
                item.remove("data");
            }
            None => {}
        }
    }
}

fn add_all(all: &mut BTreeMap<String, Option<Withheld>>, others: BTreeMap<String, Option<Withheld>>) {
    for (name, other) in others {
        match all.entry(name) {
            Entry::Vacant(entry) => {
                entry.insert(other);
            }
            Entry::Occupied(mut entry) => match (entry.get_mut(), other) {
                (Some(withheld), Some(other)) => withheld.add(other),
                (withheld, None) => *withheld = None,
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
            Value::Object(component) => match component.get("name").and_then(Value::as_str) {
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

    fn without(self, shown: &Self) -> Withheld {
        Withheld {
            fields: less(self.fields, &shown.fields),
            blocks: less(self.blocks, &shown.blocks),
        }
    }
}

fn less(declared: BTreeMap<String, Names>, shown: &BTreeMap<String, Names>) -> BTreeMap<String, Option<Withheld>> {
    declared
        .into_iter()
        .map(|(name, names)| {
            let items = shown.get(&name).map(|shown| names.without(shown));
            (name, items)
        })
        .filter(|(_, items)| *items != Some(Withheld::default()))
        .collect()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn withheld(parts: &[(Value, Value)]) -> Withheld {
        let mut withheld = Withheld::default();
        for (declared, shown) in parts {
            withheld.add(Withheld::between(declared, shown).unwrap());
        }
        withheld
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
    fn a_name_that_one_part_hides_is_withheld_though_another_shows_it() {
        let section = |names: &[&str]| json!({ "components": [{ "component": "Section", "children": fields(names) }] });
        let withheld = withheld(&[
            (section(&["title", "fee"]), section(&["title"])),
            (fields(&["title", "fee", "reviewer_notes"]), fields(&["title", "fee"])),
        ]);
        assert!(withheld.holds("fee") && withheld.holds("reviewer_notes") && !withheld.holds("title"));
        let record = json!({ "title": "Rust", "fee": 300, "reviewer_notes": "Too long", "undeclared": "Kept" });
        assert_eq!(
            Value::Object(withheld.left_out_of(record)),
            json!({ "title": "Rust", "undeclared": "Kept" })
        );
        assert!(withheld.left_out_of(json!("a title")).is_empty());
    }

    #[test]
    fn the_hidden_fields_of_a_lists_items_are_withheld_wherever_the_list_shows() {
        let withheld = withheld(&[
            (
                list("Repeater", "speakers", &["name", "email"]),
                list("Repeater", "speakers", &["name"]),
            ),
            (
                list("RepeatableEntry", "speakers", &["name", "github"]),
                list("RepeatableEntry", "speakers", &["name"]),
            ),
        ]);
        assert!(!withheld.holds("speakers"));
        let record =
            json!({ "speakers": [{ "name": "Lan", "email": "lan@example.net", "github": "lan", "topic": "Go" }] });
        assert_eq!(
            Value::Object(withheld.left_out_of(record)),
            json!({ "speakers": [{ "name": "Lan", "topic": "Go" }] })
        );
    }

    #[test]
    fn a_list_that_one_part_hides_whole_is_withheld_whole() {
        let hidden = (list("Repeater", "speakers", &["name", "email"]), json!([]));
        let shown = list("RepeatableEntry", "speakers", &["name", "github"]);
        let partly = (shown.clone(), list("RepeatableEntry", "speakers", &["name"]));
        for parts in [[hidden.clone(), partly.clone()], [partly, hidden]] {
            assert!(withheld(&parts).holds("speakers"));
        }
    }

    #[test]
    fn a_path_withholds_a_field_of_a_lists_items() {
        let mut withheld = withheld(&[(fields(&["fee"]), fields(&[]))]);
        withheld.add_paths(&[vec!["speakers", "email"], vec!["price"]]);
        let record = json!({ "title": "Rust", "fee": 300, "price": 9, "email": "Kept", "speakers": [
            { "name": "Lan", "email": "lan@example.net" },
        ] });
        assert_eq!(
            Value::Object(withheld.left_out_of(record)),
            json!({ "title": "Rust", "email": "Kept", "speakers": [{ "name": "Lan" }] })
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
        let withheld = withheld(&[(builder(&["name", "fee"]), builder(&["name"]))]);
        let record = json!({ "sections": [
            { "type": "sponsor", "data": { "name": "Forge", "fee": 300 } },
            { "type": "quote", "data": { "text": "Ship it", "fee": 0 } },
        ] });
        assert_eq!(
            Value::Object(withheld.left_out_of(record)),
            json!({ "sections": [
                { "type": "sponsor", "data": { "name": "Forge" } },
                { "type": "quote", "data": { "text": "Ship it", "fee": 0 } },
            ] })
        );
    }
}
