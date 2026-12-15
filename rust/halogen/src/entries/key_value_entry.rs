use super::{EntryBase, EntryKind, entry, entry_component, form_entry};
use crate::i18n::Label;
use crate::model_column::{ModelColumn, TextMap};
use crate::schema;

/// Shows the record's JSON object of text as a table, one row per key, as a
/// [`KeyValue`](crate::form::KeyValue) field edits it.
///
/// ```ignore
/// KeyValueEntry::new(Meetup::details).key_label("Detail").value_label("Value")
/// ```
pub struct KeyValueEntry<M> {
    entry: EntryBase<M>,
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
    pub fn new<C>(column: C) -> Self
    where
        C: ModelColumn<M>,
        C::Value: TextMap,
    {
        Self {
            entry: EntryBase::new(column.name()),
            key_label: None,
            value_label: None,
        }
    }

    /// Sets the heading of the keys' column, which defaults to "Key".
    pub fn key_label(mut self, label: impl Into<Label>) -> Self {
        self.key_label = Some(label.into());
        self
    }

    /// Sets the heading of the values' column, which defaults to "Value".
    pub fn value_label(mut self, label: impl Into<Label>) -> Self {
        self.value_label = Some(label.into());
        self
    }
}

impl<M: 'static> EntryKind<M> for KeyValueEntry<M> {
    fn base(&self) -> &EntryBase<M> {
        &self.entry
    }

    fn base_mut(&mut self) -> &mut EntryBase<M> {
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
    use crate::entries::{Entry, InfolistComponent};
    use crate::model_column::fixtures::Post;

    #[test]
    fn an_entry_shows_its_object_with_its_headings() {
        let details = KeyValueEntry::new(Post::DETAILS)
            .key_label("Detail")
            .value_label("Value");
        assert_eq!(
            serde_json::to_value(InfolistComponent::to_schema(&details)).unwrap(),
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
            Entry::state(&details, &Post, &attributes).unwrap(),
            json!({ "venue": "Hall A" })
        );
        assert_eq!(Entry::state(&details, &Post, &Map::new()).unwrap(), Value::Null);
    }
}
