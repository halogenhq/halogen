use std::any::Any;
use std::collections::HashMap;
use std::marker::PhantomData;

use serde::Serialize;
use serde_json::{Map, Value};

use super::{editable, editable_cell_state};
use crate::PanelUser;
use crate::form::field::DisabledFn;
use crate::form::{FormValue, OPTIONS_LIMIT, Offer};
use crate::i18n::{KeyLabels, Label};
use crate::model_column::{HasKey, KeyOf, ModelColumn, Searchable};
use crate::options::{EnumColumn, enum_options};
use crate::resource::{ErasedRecord, RecordFn, RecordOptions};
use crate::schema::{self, CELL_STATES, Color, Relationship, SelectOption};
use crate::table::option_text;
use crate::table::{Column, ColumnSpec, TableColumn, TableSpec, column};

/// A select in each row that writes the record's column as an option is chosen, through the
/// resource's form field of the same name: `PATCH {panel}/{resource}/{key}/columns/{name}` allows
/// only the column's options but the disabled ones, then checks the policy's `update`, the field's
/// rules and the row's version, and the cell rolls back when the write fails. A record that
/// `disabled_with` holds for shows its value in a disabled select.
///
/// ```ignore
/// SelectColumn::new(Comment::status).enum_options().disabled_options_with(|value, _| value == "spam")
/// SelectColumn::relationship(Post::category_id, Category::name).searchable_options()
/// ```
pub struct SelectColumn<M, V> {
    spec: SelectColumnSpec,
    model: PhantomData<fn() -> (M, V)>,
}

pub(crate) struct SelectColumnSpec {
    column: Column,
    builtin: schema::SelectColumn,
    option_labels: KeyLabels<String>,
    placeholder: Option<Label>,
    relationship: Option<RecordOptions>,
    disabled_options: Option<Box<DisabledFn>>,
    disabled: Option<RecordFn<bool>>,
    color: Option<RecordFn<Option<Color>>>,
}

impl<M, V> std::fmt::Debug for SelectColumn<M, V> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("SelectColumn").finish_non_exhaustive()
    }
}

impl<M, V: FormValue> SelectColumn<M, V> {
    /// A select that writes `column`, headed by the column's name unless `label` sets another. A
    /// nullable column lets the user clear the choice.
    #[track_caller]
    pub fn new<C: ModelColumn<M, Value = V>>(column: C) -> Self {
        let mut header = Column::new(column.name());
        header.set_editable();
        Self {
            spec: SelectColumnSpec {
                column: header,
                builtin: schema::SelectColumn {
                    nullable: V::NULLABLE,
                    ..schema::SelectColumn::default()
                },
                option_labels: KeyLabels::default(),
                placeholder: None,
                relationship: None,
                disabled_options: None,
                disabled: None,
                color: None,
            },
            model: PhantomData,
        }
    }

    /// Sets the options as `(value, label)` pairs, shown in this order. A value serializes to a
    /// string or a number of the column's type, as in `[(Status::Draft, "Draft")]` or
    /// `[(1, "Low"), (2, "High")]`. A label reads in the request's
    /// locale.
    ///
    /// # Panics
    ///
    /// When a value isn't one the column takes, or repeats another, so that the panel fails to boot.
    #[track_caller]
    pub fn options<O: Serialize, L: Into<Label>>(mut self, options: impl IntoIterator<Item = (O, L)>) -> Self {
        let name = self.spec.column.name();
        let mut choices: Vec<SelectOption> = Vec::new();
        self.spec.option_labels = KeyLabels::default();
        for (value, label) in options {
            let value = match serde_json::to_value(value) {
                Ok(Value::String(text)) => text,
                Ok(Value::Number(number)) => number.to_string(),
                _ => panic!("an option of the `{name}` select column must serialize to a string or a number"),
            };
            assert!(
                V::decode(Value::String(value.clone())).is_some(),
                "the option `{value}` of the `{name}` select column isn't a value of its column"
            );
            assert!(
                choices.iter().all(|known| known.value != value),
                "the `{name}` select column has two options with the value `{value}`"
            );
            let label = self.spec.option_labels.add(value.clone(), label.into());
            choices.push(SelectOption::new(value, label));
        }
        self.spec.builtin.options = choices;
        self
    }

    /// Sets the options of a column whose type implements [`HasOptions`](crate::HasOptions), such as
    /// an enum: each of its values, labelled by its [`HasLabel`](crate::HasLabel), in their order.
    #[track_caller]
    pub fn enum_options(self) -> Self
    where
        V: EnumColumn,
    {
        self.options(enum_options::<V>())
    }

    /// A select over the records of a related model, `R`: `key` is this model's foreign key column,
    /// which holds a key of `R`, and `title` the related model's text column that labels each option
    /// and that the search looks in, as in `SelectColumn::relationship(Post::category_id, Category::name)`.
    /// A column of another type than `R`'s key doesn't compile.
    ///
    /// The options are the records of the related model's resource in the panel, in its `query`
    /// scope, ordered by title, for a user whom it allows to `view_any`: the cell loads the first
    /// [`OPTIONS_LIMIT`] as it opens, and the next page as the list reaches its end, at
    /// `GET {panel}/{resource}/columns/{name}/options`. Each row carries the title of its record's
    /// choice, read for the whole page with one `in (..)` query. The write goes through the form's
    /// [`Select::relationship`](crate::form::Select::relationship) of the same column, which checks
    /// the chosen record as an edit does, so the panel fails to boot when the form's field of the
    /// column's name chooses no related record.
    #[track_caller]
    pub fn relationship<K, T, R>(key: K, title: T) -> Self
    where
        K: ModelColumn<M, Value = V>,
        T: ModelColumn<R>,
        T::Value: Searchable,
        R: HasKey,
        V: KeyOf<R::Key>,
    {
        let mut select = Self::new(key);
        select.spec.builtin.relationship = Some(Relationship {
            title_attribute: title.name().into(),
            ..Relationship::default()
        });
        select.spec.relationship = Some(RecordOptions::new(title.name(), OPTIONS_LIMIT).of_model::<R>());
        select
    }
}

impl<M, V> SelectColumn<M, V> {
    pub(in crate::table) fn relationship_mut(&mut self) -> Option<&mut RecordOptions> {
        self.spec.relationship.as_mut()
    }

    /// Lets users sort the table by this column.
    pub fn sortable(mut self) -> Self {
        self.spec.column.set_sortable();
        self
    }

    /// Lets users find records by this column's text in the table's search.
    pub fn searchable(mut self) -> Self
    where
        V: Searchable,
    {
        self.spec.column.set_searchable();
        self
    }

    /// Shows the options that `disabled` holds for, given each option's value as text and the request's
    /// [`Offer`], its user and locale, but keeps the user from choosing them, and a write from choosing
    /// them. The panel asks it on each request.
    ///
    /// # Panics
    ///
    /// On a [`relationship`](SelectColumn::relationship) column, whose options the server loads as
    /// the user searches, so that the panel fails to boot. The form's
    /// [`Select::query_with`](crate::form::Select::query_with) of the column narrows the related
    /// records that a write may choose.
    #[track_caller]
    pub fn disabled_options_with(
        mut self,
        disabled: impl Fn(&str, &Offer<'_>) -> bool + Send + Sync + 'static,
    ) -> Self {
        assert!(
            self.spec.relationship.is_none(),
            "the `{}` select column chooses related records, so it can't disable some",
            self.spec.column.name()
        );
        self.spec.disabled_options = Some(Box::new(disabled));
        self
    }

    /// Lets the user filter the options by typing, for a long list.
    pub fn searchable_options(mut self) -> Self {
        self.spec.builtin.searchable_options = true;
        self
    }

    /// Shows `placeholder` while nothing is chosen, rather than the catalog's.
    pub fn placeholder(mut self, placeholder: impl Into<Label>) -> Self {
        self.spec.placeholder = Some(placeholder.into());
        self
    }

    /// Shows a swatch of the color that `color` gives each record before its choice, as in
    /// `color_with(|post: &Post| post.category.as_ref().and_then(Category::swatch))`. The list runs it
    /// on the server, for each row, so the closure reads only what the resource's query loads.
    pub fn color_with(mut self, color: impl Fn(&M) -> Option<Color> + Send + Sync + 'static) -> Self
    where
        M: 'static,
    {
        self.spec.color = Some(RecordFn::new(color));
        self
    }

    /// Keeps the user from going back to no choice once one is made, even on a nullable column.
    pub fn without_selectable_placeholder(mut self) -> Self {
        self.spec.builtin.without_selectable_placeholder = true;
        self
    }
}

column!(SelectColumn<V>);
editable!(SelectColumn);

impl<M, V> SelectColumn<M, V> {
    pub(crate) fn into_select(self) -> SelectColumnSpec {
        self.spec
    }
}

impl SelectColumnSpec {
    pub(crate) fn select_schema(&self) -> schema::SelectColumn {
        let mut builtin = schema::SelectColumn {
            column: self.column.base(),
            placeholder: self.placeholder.as_ref().map(Label::text),
            ..self.builtin.clone()
        };
        self.option_labels.relabel_options(&mut builtin.options);
        builtin
    }
}

impl ColumnSpec for SelectColumnSpec {
    fn to_schema(&self) -> schema::Column {
        self.select_schema().into()
    }

    fn column(&self) -> &Column {
        &self.column
    }

    fn column_mut(&mut self) -> &mut Column {
        &mut self.column
    }

    fn cell_state(&self, record: &ErasedRecord<'_>) -> Option<schema::CellState> {
        let color = self.color.as_ref().and_then(|color| color.call(record));
        let state = editable_cell_state(self.disabled.as_ref(), record);
        if color.is_none() {
            return state;
        }
        Some(schema::CellState {
            color,
            ..state.unwrap_or_default()
        })
    }

    fn relationship(&self) -> Option<&RecordOptions> {
        self.relationship.as_ref()
    }

    fn disabled_options_for(&self, user: &(dyn Any + Send + Sync)) -> Vec<String> {
        let Some(disabled) = &self.disabled_options else {
            return Vec::new();
        };
        let offer = Offer {
            field: self.column.name(),
            user,
            locale: crate::i18n::locale(),
        };
        let options = self.builtin.options.iter().map(|option| &option.value);
        options.filter(|value| disabled(value, &offer)).cloned().collect()
    }
}

impl<M: 'static, V: 'static> TableColumn<M> for SelectColumn<M, V> {
    fn into_spec(self: Box<Self>) -> Box<dyn ColumnSpec> {
        Box::new(self.spec)
    }
}

/// Labels the cells of `table`'s relationship select columns in `records`, the list's paginator:
/// each cell's state takes the title of the related record that its value keys, as `user` may see
/// it through the related model's resource in the panel, which one `in (..)` query reads for the
/// whole page. A guest, a user whom the related resource doesn't allow to `view_any` and a value
/// whose record isn't among the options get no label, and the cell shows the value.
pub async fn label_related_cells<U: PanelUser>(
    table: &TableSpec,
    user: Option<&U>,
    records: &mut Value,
) -> laravel::Result<()> {
    let columns: Vec<(&str, &RecordOptions)> = table
        .shown_columns()
        .filter_map(|column| Some((column.column().name(), column.relationship()?)))
        .collect();
    let Some(user) = user.filter(|_| !columns.is_empty()) else {
        return Ok(());
    };
    let Some(rows) = records.get_mut("data").and_then(Value::as_array_mut) else {
        return Ok(());
    };
    let panel = crate::panel::current::<U>().await?;
    for (name, options) in columns {
        let Some(related) = options.model().and_then(|model| panel.resource_of(model)) else {
            continue;
        };
        if !related.authorization().can_view_any(Some(user)).await? {
            continue;
        }
        let mut values: Vec<Value> = Vec::new();
        for value in rows.iter().map(|row| &row[name]) {
            if !value.is_null() && !values.contains(value) {
                values.push(value.clone());
            }
        }
        if values.is_empty() {
            continue;
        }
        let labels: HashMap<String, String> = related
            .reads()
            .record_options_for(Some(user), options, &values)
            .await?
            .into_iter()
            .flatten()
            .map(|option| (option.value, option.label))
            .collect();
        for row in rows.iter_mut() {
            let Some(label) = option_text(&row[name]).and_then(|key| labels.get(&key)) else {
                continue;
            };
            let Some(attributes) = row.as_object_mut() else {
                continue;
            };
            let cells = attributes
                .entry(CELL_STATES)
                .or_insert_with(|| Value::Object(Map::new()));
            if let Value::Object(cells) = cells {
                let cell = cells.entry(name).or_insert_with(|| Value::Object(Map::new()));
                if let Value::Object(cell) = cell {
                    cell.insert("label".into(), Value::String(label.clone()));
                }
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::entries::tests::record;
    use crate::model_column::fixtures::{Post, User};
    use crate::options::fixtures::Status;

    struct Stage;

    impl ModelColumn<Post> for Stage {
        type Value = Status;

        fn name(&self) -> &'static str {
            "stage"
        }
    }

    fn schema<V: 'static>(column: SelectColumn<Post, V>) -> Value {
        serde_json::to_value(column.spec.to_schema()).unwrap()
    }

    #[test]
    fn an_enums_options_are_its_values_and_a_disabled_one_shows() {
        let stage = SelectColumn::new(Stage)
            .enum_options()
            .disabled_options_with(|value, _| value == "published")
            .searchable_options();
        assert!(stage.spec.column().is_editable());
        let stage = schema(stage);
        assert_eq!(stage["component"], json!("SelectColumn"));
        assert_eq!(
            stage["options"][1],
            json!({ "value": "in_review", "label": "In review" })
        );
        assert!(stage.get("disabledOptions").is_none(), "only a request disables one");
        assert_eq!(stage["searchableOptions"], json!(true));
        assert!(stage.get("nullable").is_none());
    }

    #[test]
    fn a_choice_takes_a_swatch_beside_its_disabled_state() {
        let state =
            |column: SelectColumn<Post, Status>| serde_json::to_value(column.spec.cell_state(&record(&Post))).unwrap();
        let column = || SelectColumn::new(Stage).enum_options();
        assert_eq!(
            state(column().color_with(|_: &Post| Some(Color::Info))),
            json!({ "color": "info" })
        );
        assert_eq!(
            state(
                column()
                    .color_with(|_: &Post| Some(Color::Info))
                    .disabled_with(|_: &Post| true)
            ),
            json!({ "color": "info", "disabled": true })
        );
        assert_eq!(state(column().color_with(|_: &Post| None)), Value::Null);
    }

    #[test]
    fn numbers_are_options_as_text() {
        let views = schema(SelectColumn::new(Post::VIEWS).options([(1, "One"), (2, "Two")]));
        assert_eq!(views["options"][0]["value"], json!("1"));
    }

    #[test]
    #[should_panic(expected = "two options with the value `1`")]
    fn an_option_appears_once() {
        let _ = SelectColumn::new(Post::VIEWS).options([(1, "One"), (1, "Uno")]);
    }

    #[test]
    fn a_relationship_offers_the_related_records_by_their_title() {
        let author = SelectColumn::relationship(Post::ID, User::NAME).searchable_options();
        assert!(author.spec.column().is_editable());
        let options = author.spec.relationship().expect("the related records");
        assert_eq!(options.title(), "name");
        assert_eq!(options.limit(), OPTIONS_LIMIT);
        assert!(
            options
                .model()
                .is_some_and(|model| model == std::any::TypeId::of::<User>())
        );
        let author = schema(author);
        assert_eq!(author["relationship"], json!({ "titleAttribute": "name" }));
        assert_eq!(author["searchableOptions"], json!(true));
        assert!(author.get("options").is_none());
        assert!(SelectColumn::new(Stage).enum_options().spec.relationship().is_none());
    }

    #[test]
    #[should_panic(expected = "the `id` select column chooses related records, so it can't disable some")]
    fn a_relationship_disables_no_related_record() {
        let _ = SelectColumn::relationship(Post::ID, User::NAME).disabled_options_with(|key, _| key == "1");
    }
}
