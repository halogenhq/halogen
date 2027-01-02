use std::any::TypeId;
use std::marker::PhantomData;

use laravel::db::Json;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};

use super::infolist::{layouts_of, leave_out_rejectable, leave_out_rejected};
use super::relation::{Items, RelatedItems, related_items};
use super::{
    EntryBase, EntryRelationSpec, EntrySpec, InfolistAccess, InfolistComponent, InfolistComponentSpec, ItemReader,
    PrivateFiles, entry, entry_component, entry_states, resolving,
};
use crate::form::IntoComponents;
use crate::i18n::Label;
use crate::model_column::{HasRelation, ModelColumn};
use crate::resource::{BoxFuture, ErasedRecord, RecordFn};
use crate::schema::{self, Alignment, Operation, Responsive};

/// How many items a [`RepeatableEntry`] processes by default, as Filament's.
pub const MAX_ITEMS_FOR_PROCESSING: usize = 1_000;

/// Repeats entries, and layouts of them, once for each item: each item of a list column, as in
/// `RepeatableEntry::new(Meetup::speakers)`, or each record that a relation relates, as in
/// `RepeatableEntry::relationship(Post::comments)`. `N` is the item's type, whose entries the
/// [`schema`](Self::schema) holds.
///
/// ```ignore
/// RepeatableEntry::relationship(Post::comments)
///     .schema((TextEntry::new(Comment::body).column_span_full(), TextEntry::new(Comment::created_at).since()))
///     .columns(2)
/// RepeatableEntry::new(Meetup::speakers)
///     .schema((TextEntry::new(Speaker::name), TextEntry::new(Speaker::minutes).suffix(" min")))
///     .table([TableColumn::new("Speaker"), TableColumn::new("Slot").alignment(Alignment::End)])
/// ```
///
/// Each item shows as a card, laid out in [`columns`](Self::columns), and the cards in a
/// [`grid`](Self::grid). [`table`](Self::table) shows the items as the rows of a table instead, and
/// [`without_container`](Self::without_container) drops the cards' borders.
///
/// A relationship's relation is a relation method of the model that relates many records, written as
/// a path in the `infolist()` of a `#[halogen::resource]`, which names the entry after it, and the
/// View page loads it with the record. An entry of more than [`MAX_ITEMS_FOR_PROCESSING`] items fails
/// the View page with a `413` before it builds them, rather than showing some of them: change the
/// limit with [`max_items_for_processing`](Self::max_items_for_processing).
pub struct RepeatableEntry<M, N> {
    spec: RepeatableEntrySpec,
    model: PhantomData<fn() -> (M, N)>,
}

struct RepeatableEntrySpec {
    entry: EntryBase,
    source: Source,
    serialize: RecordFn<serde_json::Result<Value>>,
    components: Vec<Box<dyn InfolistComponentSpec>>,
    columns: Responsive<u8>,
    grid: Responsive<u8>,
    table: Vec<TableColumn>,
    contained: bool,
    max_items: usize,
}

impl<M, N> std::fmt::Debug for RepeatableEntry<M, N> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("RepeatableEntry").finish_non_exhaustive()
    }
}

enum Source {
    Relation(TypeId, Option<RelatedItems>),
    Column(fn(Value) -> serde_json::Result<Box<dyn Items>>),
}

/// A column type whose value is a list of items, which a [`RepeatableEntry`] repeats its entries for:
/// a `Json<Vec<T>>`, or an `Option` of one.
#[diagnostic::on_unimplemented(
    message = "a repeatable entry can't repeat a column of type `{Self}`",
    label = "this column isn't a JSON list of items",
    note = "`RepeatableEntry::new` takes a `Json<Vec<T>>` column, or an `Option` of one, of a type `T` that derives `Deserialize` and `Serialize`; `RepeatableEntry::relationship` repeats a relation's records"
)]
pub trait EntryItems {
    /// The type of an item.
    type Item;
}

impl<T> EntryItems for Json<Vec<T>> {
    type Item = T;
}

impl<T> EntryItems for Option<Json<Vec<T>>> {
    type Item = T;
}

/// A column of a [`RepeatableEntry`]'s [`table`](RepeatableEntry::table), which heads the cells of the
/// entry's component in the same place.
#[derive(Debug, Clone)]
pub struct TableColumn {
    label: Label,
    builtin: schema::RepeatableEntryColumn,
}

impl TableColumn {
    /// A column headed `label`.
    #[track_caller]
    pub fn new(label: impl Into<Label>) -> Self {
        Self {
            label: label.into(),
            builtin: schema::RepeatableEntryColumn::default(),
        }
    }

    /// Hides the header, which screen readers still read out.
    pub fn hidden_header_label(mut self) -> Self {
        self.builtin.hidden_header_label = true;
        self
    }

    /// Wraps a long header onto more lines.
    pub fn wrap_header(mut self) -> Self {
        self.builtin.wrap_header = true;
        self
    }

    /// Aligns the header and its cells, as in `Alignment::End` for numbers.
    pub fn alignment(mut self, alignment: Alignment) -> Self {
        self.builtin.alignment = Some(alignment);
        self
    }

    /// Sets the column's width, as a CSS length such as `"12rem"`.
    pub fn width(mut self, width: impl Into<String>) -> Self {
        self.builtin.width = Some(width.into());
        self
    }

    fn to_schema(&self) -> schema::RepeatableEntryColumn {
        schema::RepeatableEntryColumn {
            label: self.label.text(),
            ..self.builtin.clone()
        }
    }
}

impl<M, N: Serialize + Send + Sync + 'static> RepeatableEntry<M, N> {
    #[track_caller]
    fn of(name: &'static str, source: Source) -> Self {
        Self {
            spec: RepeatableEntrySpec {
                entry: EntryBase::new(name),
                source,
                serialize: RecordFn::new(|item: &N| serde_json::to_value(item)),
                components: Vec::new(),
                columns: schema::Columns::from(1).into_responsive(),
                grid: Responsive::default(),
                table: Vec::new(),
                contained: true,
                max_items: MAX_ITEMS_FOR_PROCESSING,
            },
            model: PhantomData,
        }
    }

    /// Repeats the [`schema`](Self::schema) for each item of the list in `column`, a `Json<Vec<T>>`
    /// column whose items' fields its entries show, as in `TextEntry::new(Speaker::name)`.
    #[track_caller]
    pub fn new<C>(column: C) -> Self
    where
        C: ModelColumn<M>,
        C::Value: EntryItems<Item = N>,
        N: DeserializeOwned,
    {
        Self::of(
            column.name(),
            Source::Column(|items| {
                let items: Vec<N> = match items {
                    Value::Null => Vec::new(),
                    items => serde_json::from_value(items)?,
                };
                Ok(Box::new(items))
            }),
        )
    }

    /// Repeats the [`schema`](Self::schema) for each record that `relation` relates to the record.
    #[track_caller]
    pub fn relationship<R, Q>(_relation: R) -> Self
    where
        R: Fn(&M) -> Q + 'static,
        M: HasRelation<R, Related = N>,
    {
        Self::of("", Source::Relation(TypeId::of::<R>(), None))
    }
}

impl<M: 'static, N: 'static> RepeatableEntry<M, N> {
    /// Adds the components that each item shows after the ones the entry already has: entries of
    /// the item's type, and layouts of them. Pass a tuple to mix component types, or an array or
    /// `Vec` of one type.
    pub fn schema(mut self, components: impl IntoComponents<dyn InfolistComponent<N>>) -> Self {
        self.spec.components.extend(components.into_components());
        self
    }

    /// Sets the columns that each item lays its components out in, as
    /// [`Infolist::columns`](super::Infolist::columns) does. It defaults to one.
    pub fn columns(mut self, columns: impl Into<crate::schema::Columns>) -> Self {
        self.spec.columns = columns.into().into_responsive();
        self
    }

    /// Lays the items out in columns: a number, of which the container shows as many as keep 14rem each, or
    /// [`Responsive`] of them. They stack by default.
    pub fn grid(mut self, columns: impl Into<crate::schema::Columns>) -> Self {
        self.spec.grid = columns.into().into_responsive();
        self
    }

    /// Shows the items as the rows of a table, whose `columns` head the [`schema`](Self::schema)'s
    /// components in order, one column for each. The panel fails to boot when the schema doesn't hold
    /// one component for each column, in whichever order the two are called.
    pub fn table(mut self, columns: impl IntoIterator<Item = TableColumn>) -> Self {
        self.spec.table = columns.into_iter().collect();
        self
    }

    /// Shows the items without the card around each of them, as a plain list.
    pub fn without_container(mut self) -> Self {
        self.spec.contained = false;
        self
    }

    /// Sets how many items the entry processes, rather than [`MAX_ITEMS_FOR_PROCESSING`].
    pub fn max_items_for_processing(mut self, items: usize) -> Self {
        self.spec.max_items = items;
        self
    }
}

impl RepeatableEntrySpec {
    fn item_entries(&self) -> Vec<&dyn EntrySpec> {
        self.components
            .iter()
            .flat_map(|component| component.entries())
            .map(|shown| shown.entry)
            .collect()
    }

    fn attributes_of(&self, item: &ErasedRecord<'_>) -> laravel::Result<Map<String, Value>> {
        Ok(match self.serialize.call(item)? {
            Value::Object(attributes) => attributes,
            _ => Map::new(),
        })
    }

    // `own` says of each item whether its private files show, and `private_files` how they do without it.
    async fn resolve_items(
        &self,
        state: &mut Value,
        private_files: PrivateFiles,
        own: Option<&[bool]>,
    ) -> laravel::Result<()> {
        let entries = self.item_entries();
        let entries = resolving(&entries, &entries, Operation::View);
        for (index, item) in state.as_array_mut().into_iter().flatten().enumerate() {
            let private_files = match own {
                Some(own) => PrivateFiles::shown(own.get(index).copied().unwrap_or_default()),
                None => private_files,
            };
            let Some(values) = item.get_mut("values") else {
                continue;
            };
            for entry in &entries {
                if let Some(value) = values.get_mut(entry.base().name()) {
                    entry.resolve(value, private_files).await?;
                }
            }
        }
        Ok(())
    }

    fn states(&self, items: &dyn Items, access: &InfolistAccess) -> laravel::Result<Value> {
        if items.len() > self.max_items {
            return Err(laravel::abort_with(
                413,
                format!(
                    "The `{}` entry processes at most {} items.",
                    self.entry.name(),
                    self.max_items
                ),
            ));
        }
        let entries = self.item_entries();
        let mut states = Vec::with_capacity(items.len());
        for index in 0..items.len() {
            let item = items.item(self.entry.name(), index);
            let attributes = self.attributes_of(&item)?;
            let mut access = access.clone();
            access.reject(&self.components, &item);
            let shown = entry_states(&entries, &entries, Operation::View, &item, &attributes, &access)?;
            states.push(serde_json::to_value(shown)?);
        }
        Ok(Value::Array(states))
    }

    // A component that the user may not see takes its column's header along.
    fn draw(&self, children: Vec<Option<schema::Component>>) -> schema::Component {
        let columns = self.table.iter().zip(&children).filter(|(_, child)| child.is_some());
        let table = columns.map(|(column, _)| column.to_schema()).collect();
        schema::RepeatableEntry {
            entry: self.entry.to_schema(),
            columns: self.columns,
            grid: self.grid,
            children: children.into_iter().flatten().collect(),
            table,
            contained: (!self.contained).then_some(false),
        }
        .into()
    }
}

impl EntrySpec for RepeatableEntrySpec {
    fn base(&self) -> &EntryBase {
        &self.entry
    }

    fn base_mut(&mut self) -> &mut EntryBase {
        &mut self.entry
    }

    fn to_builtin(&self) -> schema::Component {
        self.draw(
            self.components
                .iter()
                .map(|component| Some(component.to_schema()))
                .collect(),
        )
    }

    fn items(&self) -> &[Box<dyn InfolistComponentSpec>] {
        &self.components
    }

    fn to_builtin_for(&self, access: &InfolistAccess) -> schema::Component {
        self.draw(
            self.components
                .iter()
                .map(|component| component.to_schema_for(access))
                .collect(),
        )
    }

    fn state(&self, record: &ErasedRecord<'_>, attributes: &Map<String, Value>) -> laravel::Result<Value> {
        self.state_for(record, attributes, &InfolistAccess::default())
    }

    fn state_for(
        &self,
        record: &ErasedRecord<'_>,
        attributes: &Map<String, Value>,
        access: &InfolistAccess,
    ) -> laravel::Result<Value> {
        match &self.source {
            Source::Relation(_, Some(records)) => self.states(&*records(record), access),
            Source::Relation(_, None) => Ok(Value::Array(Vec::new())),
            Source::Column(items) => {
                let value = attributes.get(self.entry.name()).cloned().unwrap_or(Value::Null);
                self.states(&*items(value)?, access)
            }
        }
    }

    fn leave_out_rejected(&self, attributes: &Map<String, Value>, value: &mut Value) -> laravel::Result<()> {
        // Another list than the record's may hold other items, or the same in another order.
        let items = match &self.source {
            Source::Column(items) if attributes.get(self.entry.name()) == Some(&*value) => Some(items(value.clone())?),
            _ => None,
        };
        for (index, values) in value.as_array_mut().into_iter().flatten().enumerate() {
            let Some(values) = values.as_object_mut() else {
                continue;
            };
            match &items {
                Some(items) => {
                    let item = items.item(self.entry.name(), index);
                    leave_out_rejected(&self.components, &item, &self.attributes_of(&item)?, values)?;
                }
                None => leave_out_rejectable(&self.components, values),
            }
        }
        Ok(())
    }

    fn resolve<'a>(&'a self, state: &'a mut Value, private_files: PrivateFiles) -> BoxFuture<'a, ()> {
        Box::pin(self.resolve_items(state, private_files, None))
    }

    fn resolve_for<'a>(&'a self, state: &'a mut Value, record: &'a ErasedRecord<'a>) -> BoxFuture<'a, ()> {
        let own = record.item_files(self.entry.name());
        Box::pin(self.resolve_items(state, PrivateFiles::of(record), own))
    }

    fn viewable_items<'a>(
        &'a self,
        record: &'a ErasedRecord<'a>,
        reader: &'a dyn ItemReader,
    ) -> BoxFuture<'a, Vec<bool>> {
        Box::pin(async move {
            let Source::Relation(_, Some(records)) = &self.source else {
                return Ok(Vec::new());
            };
            let items = records(record);
            let mut viewable = Vec::new();
            // More fail the page.
            for index in 0..items.len().min(self.max_items) {
                viewable.push(reader.can_view(&items.item(self.entry.name(), index)).await?);
            }
            Ok(viewable)
        })
    }

    fn has_private_files(&self) -> bool {
        self.item_entries().into_iter().any(EntrySpec::has_private_files)
    }

    fn relation(&self) -> Option<TypeId> {
        match self.source {
            Source::Relation(relation, _) => Some(relation),
            Source::Column(_) => None,
        }
    }

    fn opens_files(&self) -> bool {
        self.item_entries().into_iter().any(EntrySpec::opens_files)
    }

    fn problems(&self) -> Vec<String> {
        let mut problems = Vec::new();
        if !self.table.is_empty() && self.table.len() != self.components.len() {
            problems.push(format!(
                "the `{}` entry's table has {} columns for the {} components of its schema: give it a column for each",
                self.entry.name(),
                self.table.len(),
                self.components.len(),
            ));
        }
        problems.extend(self.item_entries().into_iter().flat_map(EntrySpec::placed_problems));
        if layouts_of(&self.components).any(|layout| layout.asks_record || layout.has_form_actions) {
            problems.push(format!(
                "the `{}` entry's items hold a component with `visible_with`, `visible_when`, `hidden_when` or form \
                 actions, which an item doesn't answer: put it beside the entry",
                self.entry.name(),
            ));
        }
        problems
    }

    fn bind(&mut self, relations: &[EntryRelationSpec]) {
        if let Source::Relation(relation, records) = &mut self.source {
            let Some((key, related)) = related_items(relations, *relation) else {
                panic!(
                    "an infolist can't name a repeatable entry: write its relation as a path, as in \
                     `RepeatableEntry::relationship(Post::comments)`, in the `infolist()` of a `#[halogen::resource]`"
                );
            };
            self.entry.set_name(key);
            *records = Some(related);
        }
        for component in &mut self.components {
            component.bind_relations(&[]);
        }
        assert!(
            self.components
                .iter()
                .flat_map(|component| component.entries())
                .all(|entry| entry.lazy.is_none()),
            "the `{}` entry's items load with the record, so they hold no lazy section",
            self.entry.name()
        );
    }
}

entry!([N] RepeatableEntry<M, N>);
entry_component!([N] RepeatableEntry<M, N>);

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use serde::Deserialize;
    use serde_json::json;

    use super::*;
    use crate::entries::tests::record;
    use crate::entries::{EntryRelation, Infolist, InfolistAccess, TextEntry};
    use crate::form::Section;
    use crate::model_column::fixtures::{Comment, Post};
    use crate::ready::ready;
    use crate::table::{Table, TableSpec};

    static COMMENTS: [Comment; 3] = [Comment, Comment, Comment];

    fn infolist(entry: RepeatableEntry<Post, Comment>) -> Infolist<Post> {
        Infolist::with_relations([EntryRelation::records(Post::comments, "comments", |_| &COMMENTS[..])])
            .components((entry,))
    }

    fn comments() -> RepeatableEntry<Post, Comment> {
        RepeatableEntry::relationship(Post::comments).schema((
            TextEntry::computed("votes", |_: &Comment| 2).url_with(|_: &Comment| "/comments/1".to_owned()),
            Section::new("More").schema((TextEntry::computed("hidden", |_: &Comment| 1).hidden_on(Operation::View),)),
        ))
    }

    fn states(infolist: &Infolist<Post>, attributes: &Map<String, Value>) -> laravel::Result<schema::EntryStates> {
        ready(
            infolist
                .spec
                .entry_states(&record(&Post), attributes, &InfolistAccess::default()),
        )
    }

    #[test]
    fn an_item_renders_the_text_that_its_entry_loads() {
        let care = |keys: Vec<i64>| async move {
            let text = "<p class=\"lead\">Wash cold</p>".to_owned();
            Ok(keys
                .into_iter()
                .map(|key| (key, text.clone()))
                .collect::<HashMap<_, _>>())
        };
        let entry =
            RepeatableEntry::relationship(Post::comments)
                .schema((TextEntry::loaded("care", |_: &Comment| 1, care).html(),));
        let states = states(&infolist(entry), &Map::new()).unwrap();
        assert_eq!(states.values["comments"][0]["values"]["care"], "<p>Wash cold</p>");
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
            (
                &json!({ "default": 1, "md": 2 }),
                &json!({ "default": 1, "md": 2, "2xl": 3 })
            )
        );
        assert_eq!(entry["children"][0]["name"], json!("votes"));
        assert_eq!(entry["children"][1]["component"], json!("Section"));
        assert!(entry.get("table").is_none() && entry.get("contained").is_none());

        let states = states(&infolist, &Map::new()).unwrap();
        let item = json!({ "values": { "votes": 2 }, "urls": { "votes": "/comments/1" } });
        assert_eq!(states.values["comments"], json!([item, item, item]));
    }

    #[test]
    fn an_entry_over_its_processing_limit_is_a_413() {
        let over = infolist(comments().max_items_for_processing(2));
        let error = states(&over, &Map::new()).expect_err("three comments are over the limit");
        assert_eq!(error.status().as_u16(), 413);
        let raised = infolist(comments().max_items_for_processing(3));
        assert!(states(&raised, &Map::new()).is_ok());
    }

    #[test]
    #[should_panic(expected = "can't name a repeatable entry")]
    fn a_repeatable_entry_needs_its_relation_named() {
        let _ = Infolist::new().components((comments(),));
    }

    #[derive(Serialize, Deserialize)]
    struct Speaker {
        name: String,
        minutes: u32,
    }

    struct Column<T, M>(&'static str, PhantomData<fn() -> (T, M)>);

    impl<T, M> ModelColumn<M> for Column<T, M> {
        type Value = T;

        fn name(&self) -> &'static str {
            self.0
        }
    }

    impl Speaker {
        const NAME: Column<String, Speaker> = Column("name", PhantomData);
        const MINUTES: Column<u32, Speaker> = Column("minutes", PhantomData);
    }

    const SPEAKERS: Column<Option<Json<Vec<Speaker>>>, Post> = Column("speakers", PhantomData);

    fn speakers() -> RepeatableEntry<Post, Speaker> {
        RepeatableEntry::new(SPEAKERS).schema((TextEntry::new(Speaker::NAME), TextEntry::new(Speaker::MINUTES)))
    }

    #[test]
    fn a_list_columns_items_are_the_rows_of_a_table() {
        let infolist = Infolist::new().components((speakers()
            .table([
                TableColumn::new("Speaker").width("12rem"),
                TableColumn::new("Slot").alignment(Alignment::End).hidden_header_label(),
            ])
            .without_container(),));
        let schema = serde_json::to_value(infolist.to_schema()).unwrap();
        let entry = &schema["components"][0];
        assert_eq!(entry["name"], json!("speakers"));
        assert_eq!(
            entry["table"],
            json!([
                { "label": "Speaker", "width": "12rem" },
                { "label": "Slot", "hiddenHeaderLabel": true, "alignment": "end" },
            ])
        );
        assert_eq!(entry["contained"], json!(false));

        let Value::Object(attributes) = json!({ "speakers": [{ "name": "Ann", "minutes": 20 }] }) else {
            unreachable!()
        };
        let states = states(&infolist, &attributes).unwrap();
        assert_eq!(
            states.values["speakers"],
            json!([{ "values": { "name": "Ann", "minutes": 20 }, "urls": {} }])
        );
        let none = states_of_null(&infolist);
        assert_eq!(none.values["speakers"], json!([]));
    }

    #[test]
    fn an_items_entry_keeps_from_the_user_what_its_visibility_hides() {
        struct Reader {
            is_admin: bool,
        }
        fn admins(reader: &Reader) -> bool {
            reader.is_admin
        }
        const NAME: Column<String, Speaker> = Speaker::NAME;
        let infolist = Infolist::new().components((RepeatableEntry::new(SPEAKERS)
            .schema((
                TextEntry::new(NAME),
                TextEntry::computed("email", |speaker: &Speaker| format!("{}@example.net", speaker.name))
                    .visible_for(admins),
                Section::new("Slot")
                    .visible_for(admins)
                    .schema((TextEntry::new(Speaker::MINUTES),)),
                TextEntry::computed("keynote", |_: &Speaker| true)
                    .visible_with(|speaker: &Speaker| speaker.minutes > 30),
            ))
            .table(["Speaker", "Email", "Slot", "Keynote"].map(TableColumn::new)),));
        let Value::Object(attributes) =
            json!({ "speakers": [{ "name": "ann", "minutes": 45 }, { "name": "bo", "minutes": 10 }] })
        else {
            unreachable!()
        };
        let email = |name: &str| format!("{name}@example.net");
        for (is_admin, headers, items) in [
            (
                true,
                json!(["Speaker", "Email", "Slot", "Keynote"]),
                json!([
                    { "name": "ann", "email": email("ann"), "minutes": 45, "keynote": true },
                    { "name": "bo", "email": email("bo"), "minutes": 10 },
                ]),
            ),
            (
                false,
                json!(["Speaker", "Keynote"]),
                json!([{ "name": "ann", "keynote": true }, { "name": "bo" }]),
            ),
        ] {
            let access = ready(infolist.spec.access_to(Some(&Reader { is_admin }), &record(&Post))).unwrap();
            let schema = serde_json::to_value(infolist.spec.to_schema_for(&access)).unwrap();
            let entry = &schema["components"][0];
            let labels = |column: &Value| column["label"].clone();
            let shown: Value = entry["table"].as_array().unwrap().iter().map(labels).collect();
            assert_eq!(shown, headers);
            assert_eq!(
                entry["children"].as_array().unwrap().len(),
                headers.as_array().unwrap().len(),
                "no column is left without its cells"
            );
            let states = ready(infolist.spec.entry_states(&record(&Post), &attributes, &access)).unwrap();
            let values = |item: &Value| item["values"].clone();
            let shown: Value = states.values["speakers"]
                .as_array()
                .unwrap()
                .iter()
                .map(values)
                .collect();
            assert_eq!(shown, items);
        }
    }

    #[test]
    fn two_entries_of_one_list_hide_what_either_hides() {
        struct Reader;
        fn nobody(_: &Reader) -> bool {
            false
        }
        let names = || RepeatableEntry::new(SPEAKERS).schema((TextEntry::new(Speaker::NAME).visible_for(nobody),));
        let minutes = || RepeatableEntry::new(SPEAKERS).schema((TextEntry::new(Speaker::MINUTES).visible_for(nobody),));
        for infolist in [
            Infolist::new().components((names(), minutes())),
            Infolist::new().components((minutes(), names())),
        ] {
            let access = ready(infolist.spec.access(Some(&Reader))).unwrap();
            let schema = serde_json::to_value(infolist.spec.to_schema_for(&access)).unwrap();
            for entry in schema["components"].as_array().unwrap() {
                assert_eq!(entry["children"], json!([]));
            }
        }
    }

    fn states_of_null(infolist: &Infolist<Post>) -> schema::EntryStates {
        let Value::Object(attributes) = json!({ "speakers": null }) else {
            unreachable!()
        };
        states(infolist, &attributes).unwrap()
    }

    #[test]
    fn a_second_schema_adds_to_the_items_and_a_second_table_replaces_the_columns() {
        let infolist = Infolist::new().components((RepeatableEntry::<Post, Speaker>::new(SPEAKERS)
            .schema((TextEntry::new(Speaker::NAME),))
            .table([TableColumn::new("Talk")])
            .schema((TextEntry::new(Speaker::MINUTES),))
            .table([TableColumn::new("Speaker"), TableColumn::new("Slot")]),));
        assert!(infolist.spec.problems().is_empty());
        let schema = serde_json::to_value(infolist.to_schema()).unwrap();
        let entry = &schema["components"][0];
        let names: Vec<&Value> = entry["children"]
            .as_array()
            .unwrap()
            .iter()
            .map(|child| &child["name"])
            .collect();
        assert_eq!(names, [&json!("name"), &json!("minutes")]);
        assert_eq!(entry["table"], json!([{ "label": "Speaker" }, { "label": "Slot" }]));
    }

    #[test]
    fn a_table_heads_each_component_whichever_comes_first() {
        let columns = || [TableColumn::new("Speaker"), TableColumn::new("Slot")];
        let before = RepeatableEntry::<Post, Speaker>::new(SPEAKERS)
            .table(columns())
            .schema((TextEntry::new(Speaker::NAME), TextEntry::new(Speaker::MINUTES)));
        assert!(Infolist::new().components((before,)).spec.problems().is_empty());

        let short = || Infolist::new().components((speakers().table([TableColumn::new("Speaker")]),));
        let problem = "the `speakers` entry's table has 1 columns for the 2 components of its schema: give it a \
                       column for each";
        assert_eq!(short().spec.problems(), [problem]);
        let listed = TableSpec::from(Table::<Post>::new().expand(short()));
        assert_eq!(
            listed.list_problems("Posts"),
            [format!("Posts's row expansion: {problem}")]
        );
    }
}
