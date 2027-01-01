use std::marker::PhantomData;
use std::sync::Arc;

use serde_json::Value;

use super::cell::{Cells, Refusal, boolean, pairs};
use crate::ModelColumn;
use crate::action::Input;
use crate::dialog_options::{FromOptions, Options, Setting};
use crate::form::FormValue;
use crate::form::fields::relation::{RelatedKeys, relation_name};
use crate::i18n::Label;
use crate::list_cell::split_list;
use crate::model_column::HasRelation;

/// A column of the model `M` that an import writes from a column of the file, as in
/// `ImportColumn::new(Subscriber::email).required_mapping()`.
///
/// Each cell becomes the value that the form's field sends for the column, and a blank cell `null`:
/// `"yes"`, `"on"`, `"true"` or `"1"` is a true boolean, an amount is in its currency's own unit, as
/// `"19.99"`, a time without an offset is in the reader's zone, and an option goes by its value or its
/// label. A list column, such as `Json<Vec<String>>`, takes its items separated by commas, or by its
/// [`separator`](Self::separator). [`cast_with`](Self::cast_with) rewrites a cell first, as a date in another
/// order. The import then writes the value through the form, whose field validates it with its typed
/// rules, so a column needs a field in the resource's form.
pub struct ImportColumn<M> {
    pub(super) column: Column,
    model: PhantomData<fn() -> M>,
}

impl<M> std::fmt::Debug for ImportColumn<M> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("ImportColumn").finish_non_exhaustive()
    }
}

type BoxCast = Arc<dyn Fn(&str) -> Option<String> + Send + Sync>;

#[derive(Clone)]
pub(super) struct Column {
    pub(super) name: &'static str,
    pub(super) label: Option<Label>,
    pub(super) required_mapping: bool,
    pub(super) is_list: bool,
    pub(super) decode: fn(Value) -> Value,
    pub(super) cast: Option<Setting<BoxCast>>,
    pub(super) separator: &'static str,
    pub(super) ignores_blank_state: bool,
    pub(super) guesses: Vec<String>,
    pub(super) is_sensitive: bool,
    pub(super) example: Option<String>,
    pub(super) related: Option<&'static str>,
    pub(super) fallback: Option<String>,
}

impl std::fmt::Debug for Column {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Column")
            .field("name", &self.name)
            .finish_non_exhaustive()
    }
}

impl<M> ImportColumn<M> {
    /// An import column that writes `column`, labelled as its form field unless `label` sets another.
    pub fn new<C>(column: C) -> Self
    where
        C: ModelColumn<M>,
        C::Value: FormValue,
    {
        Self::of::<C::Value>(column.name(), None)
    }

    /// An import column that writes `key`, a foreign key column, with the key of the related record
    /// whose `title` holds the cell's text, as a category by its name in
    /// `ImportColumn::relationship(Post::category_id, Category::name)`. The record is looked up among
    /// those of the related model's resource's query scope, and the form's relationship select checks
    /// that the user may choose it. A cell that matches no record fails its row, unless the column
    /// has a [`fallback`](Self::fallback).
    pub fn relationship<K, T, R>(key: K, title: T) -> Self
    where
        K: ModelColumn<M>,
        K::Value: FormValue,
        T: ModelColumn<R>,
    {
        Self::of::<K::Value>(key.name(), Some(title.name()))
    }

    /// An import column that links the records of `relation`, a `#[belongs_to_many]` relation such as `Post::tags`,
    /// whose `title`s the cell holds, as tags by their names in
    /// `ImportColumn::belongs_to_many(Post::tags, Tag::name)`. Commas separate them, or the
    /// [`separator`](Self::separator). Each is found as [`relationship`](Self::relationship) finds its one record, and
    /// the form's `belongs_to_many` select or checkbox list, which the column needs, checks and links them. A record
    /// that the import updates keeps no other link, and a blank cell leaves it none, unless the column has
    /// [`ignore_blank_state`](Self::ignore_blank_state).
    pub fn belongs_to_many<Rel, Q, T>(_relation: Rel, title: T) -> Self
    where
        Rel: Fn(&M) -> Q + 'static,
        M: HasRelation<Rel>,
        T: ModelColumn<<M as HasRelation<Rel>>::Related>,
    {
        Self::of::<RelatedKeys>(relation_name::<Rel>(), Some(title.name()))
    }

    /// An import column that writes the related value of the form's field `name`, which no column of `M` holds, as
    /// tags by their names in `ImportColumn::related_value("topics")`. The value reads the cell itself, through its
    /// [`import`](crate::form::RelatedValue::import), and the boot refuses a value that reads none.
    pub fn related_value(name: &'static str) -> Self {
        Self::of::<String>(name, None)
    }

    fn of<V: FormValue>(name: &'static str, related: Option<&'static str>) -> Self {
        Self {
            column: Column {
                name,
                label: None,
                required_mapping: false,
                is_list: V::LIST,
                decode: V::from_query,
                cast: None,
                separator: ",",
                ignores_blank_state: false,
                guesses: Vec::new(),
                is_sensitive: false,
                example: None,
                related,
                fallback: None,
            },
            model: PhantomData,
        }
    }

    /// Sets the label that the import's dialog shows, and that it matches the file's headers with, which defaults to the form field's.
    pub fn label(mut self, label: impl Into<Label>) -> Self {
        self.column.label = Some(label.into());
        self
    }

    /// Requires the user to choose the file's column for this one before the import starts. A column
    /// that the form requires on create needs it, unless the import only updates.
    pub fn required_mapping(mut self) -> Self {
        self.column.required_mapping = true;
        self
    }

    /// Rewrites each cell's text before the column reads it, as a partner's `07/12/2026` into the
    /// `2026-12-07` that a date field reads. `None` leaves the cell blank, which the field's rules
    /// then judge, as a required field refuses it.
    pub fn cast_with(mut self, cast: impl Fn(&str) -> Option<String> + Send + Sync + 'static) -> Self {
        self.column.cast = Some(Setting::Fixed(Arc::new(cast)));
        self
    }

    /// Rewrites each cell's text as [`cast_with`](Self::cast_with) does, with the options that the
    /// user chose in the import's dialog (see [`ImportAction::options`](super::ImportAction::options)),
    /// as the order that a partner writes its dates in. The panel fails to boot when the import
    /// collects other options.
    pub fn cast_with_options<I: Input + Sync>(
        mut self,
        cast: impl Fn(&str, &I) -> Option<String> + Send + Sync + 'static,
    ) -> Self {
        let cast = Arc::new(cast);
        self.column.cast = Some(Setting::FromOptions(FromOptions::new(move |options: Arc<I>| {
            let cast = Arc::clone(&cast);
            let cast: BoxCast = Arc::new(move |cell| cast(cell, &options));
            cast
        })));
        self
    }

    /// Splits a list column's cell into its items at `separator` rather than at commas. An item that holds the
    /// separator goes in quotes.
    pub fn separator(mut self, separator: &'static str) -> Self {
        self.column.separator = separator;
        self
    }

    /// Leaves the record's value as it is when the cell is blank, rather than clearing it, so that a
    /// file that lacks a value never erases one.
    pub fn ignore_blank_state(mut self) -> Self {
        self.column.ignores_blank_state = true;
        self
    }

    /// Adds headers that the dialog maps to this column unless the user chooses another, beside its
    /// label and name, as `["E-mail", "Email address"]`, ignoring case.
    pub fn guess<'g>(mut self, headers: impl IntoIterator<Item = &'g str>) -> Self {
        self.column.guesses.extend(headers.into_iter().map(str::to_owned));
        self
    }

    /// Leaves the column out of the file of the rows that failed, which the import's user downloads,
    /// as a password's.
    pub fn sensitive(mut self) -> Self {
        self.column.is_sensitive = true;
        self
    }

    /// Takes the related record whose title is `title` when a relationship column's cell matches no
    /// record, rather than failing the row, as a partner's section that the magazine lacks files the
    /// article under `"News"`. The panel fails to boot when the column isn't a
    /// [`relationship`](Self::relationship) or a [`belongs_to_many`](Self::belongs_to_many).
    pub fn fallback(mut self, title: impl Into<String>) -> Self {
        self.column.fallback = Some(title.into());
        self
    }

    /// Sets the value that the example CSV file, which the import's dialog offers, shows for the
    /// column.
    pub fn example(mut self, example: impl Into<String>) -> Self {
        self.column.example = Some(example.into());
        self
    }
}

impl Column {
    // The cell's text once cast and trimmed, which a translatable field's locale takes as it is, and `null` for a
    // blank cell.
    pub(super) fn text(&self, cell: &str, options: Option<&Options>) -> Value {
        let cast = self.cast.as_ref().and_then(|cast| cast.of(options));
        let cast = cast.map(|cast| cast(cell.trim()).unwrap_or_default());
        match cast.as_deref().unwrap_or(cell).trim() {
            "" => Value::Null,
            cell => Value::String(cell.to_owned()),
        }
    }

    pub(super) fn value(&self, cell: &str, options: Option<&Options>, cells: &Cells) -> Result<Value, Refusal> {
        let Value::String(cell) = self.text(cell, options) else {
            return Ok(Value::Null);
        };
        if self.related.is_some() {
            return Ok(if self.is_list {
                split_list(&cell, self.separator).into()
            } else {
                Value::String(cell)
            });
        }
        if cells.holds_pairs(self.name) {
            return Ok(pairs(&cell));
        }
        if (self.decode)(Value::String("true".to_owned())).is_boolean() {
            return cells.read(self.name, &cell).map(|text| boolean(&text));
        }
        if !self.is_list {
            return Ok((self.decode)(Value::String(cells.read(self.name, &cell)?)));
        }
        let items: Result<Vec<Value>, Refusal> = split_list(&cell, self.separator)
            .iter()
            .map(|item| cells.read(self.name, item).map(Value::String))
            .collect();
        Ok((self.decode)(Value::Array(items?)))
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::model_column::fixtures::{Post, Tag, User};
    use crate::schema::Form;

    fn value(column: ImportColumn<Post>, cell: &str) -> Value {
        column.column.value(cell, None, &Cells::of(Form::default())).unwrap()
    }

    #[test]
    fn a_cell_becomes_the_value_that_its_field_sends() {
        assert_eq!(value(ImportColumn::new(Post::TITLE), " Hello "), json!("Hello"));
        assert_eq!(value(ImportColumn::new(Post::VIEWS), "42"), json!(42));
        assert_eq!(value(ImportColumn::new(Post::PUBLISHED), "Yes"), json!(true));
        assert_eq!(value(ImportColumn::new(Post::PUBLISHED), "maybe"), json!("maybe"));
        assert_eq!(
            value(ImportColumn::new(Post::TAGS), "rust, web,"),
            json!(["rust", "web"])
        );
        assert_eq!(value(ImportColumn::new(Post::TITLE), "  "), Value::Null);
    }

    #[test]
    fn a_boolean_reads_by_the_labels_of_its_field() {
        let radio = json!({
            "component": "Radio", "name": "published", "label": "Status", "required": true, "boolean": true,
            "options": [{ "value": "true", "label": "Live" }, { "value": "false", "label": "Draft" }],
        });
        let cells = Cells::of(Form {
            components: vec![serde_json::from_value(radio).unwrap()],
            ..Form::default()
        });
        let column = ImportColumn::<Post>::new(Post::PUBLISHED).column;
        for (cell, expected) in [("live", json!(true)), ("Draft", json!(false)), ("no", json!(false))] {
            assert_eq!(column.value(cell, None, &cells), Ok(expected));
        }
    }

    #[test]
    fn a_key_value_field_reads_the_pairs_that_every_language_reads() {
        let vectors = include_str!("../../../../conformance/vectors/imports.json");
        let vectors: Value = serde_json::from_str(vectors).unwrap();
        for case in vectors["pairs"].as_array().unwrap() {
            let column = if case["field"]["reorderable"] == true {
                ImportColumn::<Post>::new(Post::LINKS).column
            } else {
                ImportColumn::<Post>::new(Post::DETAILS).column
            };
            let mut field = case["field"].clone();
            field["name"] = json!(column.name);
            let cells = Cells::of(Form {
                components: vec![serde_json::from_value(field).unwrap()],
                ..Form::default()
            });
            let read = column.value(case["cell"].as_str().unwrap(), None, &cells);
            assert_eq!(read, Ok(case["reads"].clone()), "{}", case["name"]);
        }
    }

    #[test]
    fn a_cast_rewrites_the_cell_and_a_list_splits_at_its_separator() {
        let reversed = ImportColumn::new(Post::TITLE).cast_with(|cell| Some(cell.chars().rev().collect()));
        assert_eq!(value(reversed, " olleH "), json!("Hello"));
        let refused = ImportColumn::new(Post::TITLE).cast_with(|_| None);
        assert_eq!(value(refused, "anything"), Value::Null);
        let tags = ImportColumn::new(Post::TAGS).separator("|");
        assert_eq!(value(tags, "rust| web, async"), json!(["rust", "web, async"]));
        let guessed = ImportColumn::<Post>::new(Post::TITLE).guess(["Headline"]).column;
        assert_eq!(guessed.guesses, ["Headline"]);
    }

    #[test]
    fn a_relationship_cell_is_the_text_that_finds_the_record() {
        let column = ImportColumn::relationship(Post::VIEWS, User::NAME);
        assert_eq!(column.column.related, Some("name"));
        assert_eq!(value(column, "42"), json!("42"));
    }

    #[test]
    fn a_column_of_several_records_reads_their_titles() {
        let tags = || ImportColumn::<Post>::belongs_to_many(Post::tags, Tag::NAME);
        assert_eq!((tags().column.name, tags().column.related), ("tags", Some("name")));
        assert_eq!(value(tags(), "rust, \"tea, coffee\""), json!(["rust", "tea, coffee"]));
        assert_eq!(
            value(tags().separator(";"), "rust; web, async"),
            json!(["rust", "web, async"])
        );
    }
}
