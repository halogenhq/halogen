use std::marker::PhantomData;

use super::{EntryBase, EntrySpec, entry, entry_component, form_entry};
use crate::i18n::Label;
use crate::model_column::{ModelColumn, TextMap};
use crate::schema;

/// Shows the record's JSON object of text, or its list of pairs in their order, as a table, one row per
/// pair, as a [`KeyValue`](crate::form::KeyValue) field edits it.
///
/// ```ignore
/// KeyValueEntry::new(Venue::details).key_label("Detail").value_label("Value")
/// ```
pub struct KeyValueEntry<M> {
    spec: KeyValueEntrySpec,
    model: PhantomData<fn() -> M>,
}

struct KeyValueEntrySpec {
    entry: EntryBase,
    key_label: Option<Label>,
    value_label: Option<Label>,
}

impl<M> std::fmt::Debug for KeyValueEntry<M> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("KeyValueEntry").finish_non_exhaustive()
    }
}

impl<M> KeyValueEntry<M> {
    /// An entry that shows `column`, labelled from the column's name unless `label` sets another.
    #[track_caller]
    pub fn new<C>(column: C) -> Self
    where
        C: ModelColumn<M>,
        C::Value: TextMap,
    {
        Self {
            spec: KeyValueEntrySpec {
                entry: EntryBase::new(column.name()),
                key_label: None,
                value_label: None,
            },
            model: PhantomData,
        }
    }

    /// Sets the heading of the keys' column, which defaults to "Key".
    pub fn key_label(mut self, label: impl Into<Label>) -> Self {
        self.spec.key_label = Some(label.into());
        self
    }

    /// Sets the heading of the values' column, which defaults to "Value".
    pub fn value_label(mut self, label: impl Into<Label>) -> Self {
        self.spec.value_label = Some(label.into());
        self
    }
}

impl EntrySpec for KeyValueEntrySpec {
    fn base(&self) -> &EntryBase {
        &self.entry
    }

    fn base_mut(&mut self) -> &mut EntryBase {
        &mut self.entry
    }

    fn to_builtin(&self) -> schema::Component {
        schema::KeyValueEntry {
            entry: self.entry.to_schema(),
            key_label: self.key_label.as_ref().map(Label::text),
            value_label: self.value_label.as_ref().map(Label::text),
        }
        .into()
    }
}

entry!([] KeyValueEntry<M>);
entry_component!([] KeyValueEntry<M>);
form_entry!([] KeyValueEntry<M>);

#[cfg(test)]
mod tests {
    use serde_json::{Map, Value, json};

    use super::*;
    use crate::entries::tests::record;
    use crate::model_column::fixtures::Post;

    #[test]
    fn an_entry_shows_its_object_with_its_headings() {
        let details = KeyValueEntry::new(Post::DETAILS)
            .key_label("Detail")
            .value_label("Value")
            .spec;
        assert_eq!(
            serde_json::to_value(details.to_builtin()).unwrap(),
            json!({
                "component": "KeyValueEntry",
                "name": "details",
                "label": "Details",
                "keyLabel": "Detail",
                "valueLabel": "Value",
            })
        );
        let Value::Object(attributes) = json!({ "details": { "venue": "Hall A" } }) else {
            unreachable!()
        };
        assert_eq!(
            details.state(&record(&Post), &attributes).unwrap(),
            json!({ "venue": "Hall A" })
        );
        assert_eq!(details.state(&record(&Post), &Map::new()).unwrap(), Value::Null);
    }
}
