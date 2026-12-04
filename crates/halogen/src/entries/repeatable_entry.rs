use std::any::TypeId;

use serde::Serialize;
use serde_json::{Map, Value};

use super::relation::{RelatedRecords, related_records};
use super::{Entry, EntryBase, EntryKind, EntryRelation, InfolistComponent, entry, entry_component, entry_states};
use crate::form::IntoComponents;
use crate::model_column::HasRelation;
use crate::resource::BoxFuture;
use crate::schema::{self, Breakpoints, Operation};

/// How many items a [`RepeatableEntry`] processes by default, as Filament's.
pub const MAX_ITEMS_FOR_PROCESSING: usize = 1_000;

/// Repeats entries, and layouts of them, once for each record that a relation relates, as in
/// `RepeatableEntry::relationship(Post::comments)`. `N` is the related model, whose entries the
/// [`schema`](Self::schema) holds. The View page loads the relation with the record.
///
/// ```ignore
/// RepeatableEntry::relationship(Post::comments)
///     .schema((TextEntry::new(Comment::body).column_span_full(), TextEntry::new(Comment::created_at).since()))
///     .columns(2)
/// ```
///
/// The relation is a relation method of the model that relates many records, written as a path in
/// the `infolist()` of a `#[halogen::resource]`, which names the entry after it. An entry of more
/// than [`MAX_ITEMS_FOR_PROCESSING`] related records fails the View page with a `413` before it
/// builds their items, rather than showing some of them: change the limit with
/// [`max_items_for_processing`](Self::max_items_for_processing).
pub struct RepeatableEntry<M, N> {
    entry: EntryBase<M>,
    relation: TypeId,
    records: Option<RelatedRecords<M, N>>,
    /// Serializes a related record, which its entries read their attributes from.
    serialize: fn(&N) -> serde_json::Result<Value>,
    components: Vec<Box<dyn InfolistComponent<N>>>,
    columns: Breakpoints<u8>,
    grid: Breakpoints<u8>,
    max_items: Option<usize>,
}

impl<M, N: 'static> RepeatableEntry<M, N> {
    /// Repeats the [`schema`](Self::schema) for each record that `relation` relates to the record.
    pub fn relationship<R, Q>(_relation: R) -> Self
    where
        R: Fn(&M) -> Q + 'static,
        M: HasRelation<R, Related = N>,
        N: Serialize,
    {
        Self {
            entry: EntryBase::new(""),
            relation: TypeId::of::<R>(),
            records: None,
            serialize: |related| serde_json::to_value(related),
            components: Vec::new(),
            columns: 1.into(),
            grid: Breakpoints::default(),
            max_items: Some(MAX_ITEMS_FOR_PROCESSING),
        }
    }

    /// Adds the components that each item shows after the ones the entry already has: entries of
    /// the related model, and layouts of them. Pass a tuple to mix component types, or an array or
    /// `Vec` of one type.
    pub fn schema(mut self, components: impl IntoComponents<dyn InfolistComponent<N>>) -> Self {
        self.components.extend(components.into_components());
        self
    }

    /// Sets the columns that each item lays its components out in, as
    /// [`Infolist::columns`](super::Infolist::columns) does. It defaults to one.
    pub fn columns(mut self, columns: impl Into<Breakpoints<u8>>) -> Self {
        self.columns = columns.into().map(|columns| columns.max(1));
        self
    }

    /// Lays the items out in columns: a number from the `sm` breakpoint up, or [`Breakpoints`] of
    /// them. They stack by default.
    pub fn grid(mut self, columns: impl Into<Breakpoints<u8>>) -> Self {
        self.grid = columns.into().map(|columns| columns.max(1));
        self
    }

    /// Sets how many related records the entry processes, rather than [`MAX_ITEMS_FOR_PROCESSING`].
    pub fn max_items_for_processing(mut self, items: usize) -> Self {
        self.max_items = Some(items);
        self
    }

    /// Processes every related record, however many there are.
    pub fn without_max_items_for_processing(mut self) -> Self {
        self.max_items = None;
        self
    }

    /// The entries that each item shows.
    fn item_entries(&self) -> Vec<&dyn Entry<N>> {
        self.components
            .iter()
            .flat_map(|component| component.entries())
            .map(|shown| shown.entry)
            .collect()
    }
}

impl<M: 'static, N: 'static> EntryKind<M> for RepeatableEntry<M, N> {
    fn base(&self) -> &EntryBase<M> {
        &self.entry
    }

    fn base_mut(&mut self) -> &mut EntryBase<M> {
        &mut self.entry
    }

    fn to_builtin(&self) -> schema::Component {
        schema::RepeatableEntry {
            entry: self.entry.to_schema(),
            columns: self.columns,
            grid: self.grid,
            children: self.components.iter().map(|component| component.to_schema()).collect(),
        }
        .into()
    }

    /// The states of the items' entries, one [`EntryStates`](schema::EntryStates) per related
    /// record.
    fn state(&self, record: &M, _: &Map<String, Value>) -> laravel::Result<Value> {
        let records = self.records.map_or(&[][..], |records| records(record));
        if self.max_items.is_some_and(|max| records.len() > max) {
            return Err(laravel::abort_with(
                413,
                format!(
                    "The `{}` entry processes at most {} items.",
                    self.entry.name(),
                    self.max_items.unwrap_or_default()
                ),
            ));
        }
        let entries = self.item_entries();
        let mut items = Vec::with_capacity(records.len());
        for related in records {
            let attributes = match (self.serialize)(related)? {
                Value::Object(attributes) => attributes,
                _ => Map::new(),
            };
            let states = entry_states(entries.iter().copied(), Operation::View, related, &attributes)?;
            items.push(serde_json::to_value(states)?);
        }
        Ok(Value::Array(items))
    }

    fn resolve<'a>(&'a self, state: &'a mut Value) -> BoxFuture<'a, ()> {
        Box::pin(async move {
            let entries = self.item_entries();
            let items = state.as_array_mut().into_iter().flatten();
            for values in items.filter_map(|item| item.get_mut("values")) {
                for entry in &entries {
                    if let Some(value) = values.get_mut(entry.name()) {
                        entry.resolve(value).await?;
                    }
                }
            }
            Ok(())
        })
    }

    fn relation(&self) -> Option<TypeId> {
        Some(self.relation)
    }

    fn bind(&mut self, relations: &[EntryRelation<M>]) {
        let Some((key, records)) = related_records(relations, self.relation) else {
            panic!(
                "an infolist can't name a repeatable entry: write its relation as a path, as in \
                 `RepeatableEntry::relationship(Post::comments)`, in the `infolist()` of a `#[halogen::resource]`"
            );
        };
        self.entry.set_name(key);
        self.records = Some(records);
        for component in &mut self.components {
            component.bind_relations(&[]);
        }
        assert!(
            self.components
                .iter()
                .flat_map(|component| component.entries())
                .all(|entry| entry.lazy.is_none()),
            "the `{key}` entry's items load with the record, so they hold no lazy section"
        );
    }
}

entry!([N] RepeatableEntry<M, N>);
entry_component!([N] RepeatableEntry<M, N>);

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::entries::tests::ready;
    use crate::entries::{Infolist, TextEntry};
    use crate::form::Section;
    use crate::model_column::fixtures::{Comment, Post};

    static COMMENTS: [Comment; 3] = [Comment, Comment, Comment];

    fn infolist(entry: RepeatableEntry<Post, Comment>) -> Infolist<Post> {
        Infolist::with_relations([EntryRelation::records(Post::comments, "comments", |_| &COMMENTS[..])])
            .components((entry,))
    }

    fn comments() -> RepeatableEntry<Post, Comment> {
        RepeatableEntry::relationship(Post::comments).schema((
            TextEntry::state("votes", |_: &Comment| 2).url(|_: &Comment| "/comments/1".to_owned()),
            Section::new("More").schema((TextEntry::state("hidden", |_: &Comment| 1).hidden_on(Operation::View),)),
        ))
    }

    #[test]
    fn an_item_shows_its_entries_for_each_related_record() {
        let infolist = infolist(comments().columns(2).grid(3).label("Replies"));
        let schema = serde_json::to_value(infolist.to_schema()).unwrap();
        let entry = &schema["components"][0];
        assert_eq!(
            (&entry["component"], &entry["name"], &entry["label"]),
            (&json!("RepeatableEntry"), &json!("comments"), &json!("Replies"))
        );
        assert_eq!(
            (&entry["columns"], &entry["grid"]),
            (&json!({ "sm": 2 }), &json!({ "sm": 3 }))
        );
        assert_eq!(entry["children"][0]["name"], json!("votes"));
        assert_eq!(entry["children"][1]["component"], json!("Section"));

        let states = ready(infolist.entry_states(&Post, &Map::new())).unwrap();
        let item = json!({ "values": { "votes": 2 }, "urls": { "votes": "/comments/1" } });
        assert_eq!(states.values["comments"], json!([item, item, item]));
    }

    #[test]
    fn an_entry_over_its_processing_limit_is_a_413() {
        let over = infolist(comments().max_items_for_processing(2));
        let error = ready(over.entry_states(&Post, &Map::new())).expect_err("three comments are over the limit");
        assert_eq!(error.status().as_u16(), 413);
        let unlimited = infolist(
            comments()
                .max_items_for_processing(2)
                .without_max_items_for_processing(),
        );
        assert!(ready(unlimited.entry_states(&Post, &Map::new())).is_ok());
    }

    #[test]
    #[should_panic(expected = "can't name a repeatable entry")]
    fn a_repeatable_entry_needs_its_relation_named() {
        let _ = Infolist::new().components((comments(),));
    }
}
