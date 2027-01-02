use std::marker::PhantomData;

use serde_json::Value;

use super::{editable, editable_cell_state};
use crate::i18n::Label;
use crate::model_column::{ModelColumn, Numeric, Searchable, Text, TextInputValue};
use crate::resource::{ErasedRecord, RecordFn};
use crate::schema::{self, Color, Icon, InputMode, TextInputType};
use crate::table::summaries::{Summary, add_summaries};
use crate::table::{Column, ColumnSpec, IntoSummarizers, TableColumn, column};

/// A single-line input in each row that writes the record's column as the input is left or Enter
/// is pressed, through the resource's form field of the same name, whose rules check the value:
/// `PATCH {panel}/{resource}/{key}/columns/{name}` checks the policy's `update`, those rules and the
/// row's version, and the cell rolls back and shows the error when the write fails. A number column
/// asks for a number, and a record that `disabled_with` holds for shows its value in a disabled input.
///
/// ```ignore
/// TextInputColumn::new(Product::price).step(0.01).prefix("$")
/// ```
pub struct TextInputColumn<M, V> {
    spec: TextInputColumnSpec,
    model: PhantomData<fn() -> (M, V)>,
}

struct TextInputColumnSpec {
    column: Column,
    builtin: schema::TextInputColumn,
    placeholder: Option<Label>,
    prefix: Option<Label>,
    suffix: Option<Label>,
    summaries: Vec<Summary>,
    disabled: Option<RecordFn<bool>>,
}

impl<M, V> std::fmt::Debug for TextInputColumn<M, V> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("TextInputColumn").finish_non_exhaustive()
    }
}

impl<M, V: TextInputValue> TextInputColumn<M, V> {
    /// An input that writes `column`, headed by the column's name unless `label` sets another.
    #[track_caller]
    pub fn new<C: ModelColumn<M, Value = V>>(column: C) -> Self {
        let mut header = Column::new(column.name());
        header.set_editable();
        Self {
            spec: TextInputColumnSpec {
                column: header,
                builtin: schema::TextInputColumn {
                    input_type: (V::NUMBER && !V::DECIMAL).then_some(TextInputType::Number),
                    input_mode: V::DECIMAL.then_some(InputMode::Decimal),
                    nullable: V::NULLABLE,
                    ..schema::TextInputColumn::default()
                },
                placeholder: None,
                prefix: None,
                suffix: None,
                summaries: Vec::new(),
                disabled: None,
            },
            model: PhantomData,
        }
    }
}

impl<M, V> TextInputColumn<M, V> {
    /// Summarizes the column's values in the table's footer and in each group's row, as
    /// [`TextColumn::summarize`](crate::table::TextColumn::summarize) does, such as the
    /// `Sum` of a stock that each row's input corrects. A write refreshes them.
    ///
    /// # Panics
    ///
    /// When the column summarizes its values twice the same way, or counts its icons, which only an
    /// [`IconColumn`](crate::table::IconColumn) draws, so that the panel fails to boot.
    #[track_caller]
    pub fn summarize(mut self, summaries: impl IntoSummarizers<V>) -> Self {
        add_summaries(&mut self.spec.summaries, summaries, self.spec.column.name());
        self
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

    /// Asks the browser for an email address. The form field's `email` rule checks it.
    pub fn email(mut self) -> Self
    where
        V: Text,
    {
        self.spec.builtin.input_type = Some(TextInputType::Email);
        self
    }

    /// Shows the keyboard of `mode`, such as `InputMode::Tel` for a phone number.
    pub fn input_mode(mut self, mode: InputMode) -> Self {
        self.spec.builtin.input_mode = Some(mode);
        self
    }

    /// Sets the interval that a number input's arrows step by, such as `0.01` for money.
    pub fn step(mut self, step: V::Number) -> Self
    where
        V: Numeric,
    {
        self.spec.builtin.step = match step.into() {
            Value::Number(number) => Some(number),
            _ => None,
        };
        self
    }

    /// Shows `placeholder` while the input is empty.
    pub fn placeholder(mut self, placeholder: impl Into<Label>) -> Self {
        self.spec.placeholder = Some(placeholder.into());
        self
    }

    /// Shows text before the input, such as a currency's sign. It isn't part of the value.
    pub fn prefix(mut self, prefix: impl Into<Label>) -> Self {
        self.spec.prefix = Some(prefix.into());
        self
    }

    /// Shows text after the input, such as a unit. It isn't part of the value.
    pub fn suffix(mut self, suffix: impl Into<Label>) -> Self {
        self.spec.suffix = Some(suffix.into());
        self
    }

    /// Shows `icon` before the input, after the prefix.
    pub fn prefix_icon(mut self, icon: Icon) -> Self {
        self.spec.builtin.prefix_icon = Some(icon);
        self
    }

    /// Shows `icon` after the input, before the suffix.
    pub fn suffix_icon(mut self, icon: Icon) -> Self {
        self.spec.builtin.suffix_icon = Some(icon);
        self
    }

    /// Colors the prefix icon.
    pub fn prefix_icon_color(mut self, color: Color) -> Self {
        self.spec.builtin.prefix_icon_color = Some(color);
        self
    }

    /// Colors the suffix icon.
    pub fn suffix_icon_color(mut self, color: Color) -> Self {
        self.spec.builtin.suffix_icon_color = Some(color);
        self
    }
}

column!(TextInputColumn<V>);
editable!(TextInputColumn);

impl ColumnSpec for TextInputColumnSpec {
    fn to_schema(&self) -> schema::Column {
        schema::TextInputColumn {
            column: self.column.base(),
            placeholder: self.placeholder.as_ref().map(Label::text),
            prefix: self.prefix.as_ref().map(Label::text),
            suffix: self.suffix.as_ref().map(Label::text),
            summarizers: self.summaries.iter().map(Summary::to_schema).collect(),
            ..self.builtin.clone()
        }
        .into()
    }

    fn column(&self) -> &Column {
        &self.column
    }

    fn column_mut(&mut self) -> &mut Column {
        &mut self.column
    }

    fn cell_state(&self, record: &ErasedRecord<'_>) -> Option<schema::CellState> {
        editable_cell_state(self.disabled.as_ref(), record)
    }

    fn summaries(&self) -> &[Summary] {
        &self.summaries
    }
}

impl<M: 'static, V: 'static> TableColumn<M> for TextInputColumn<M, V> {
    fn into_spec(self: Box<Self>) -> Box<dyn ColumnSpec> {
        Box::new(self.spec)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::model_column::fixtures::Post;
    use crate::table::Sum;

    fn schema<V: 'static>(column: TextInputColumn<Post, V>) -> Value {
        serde_json::to_value(column.spec.to_schema()).unwrap()
    }

    #[test]
    fn a_number_column_asks_for_a_number_with_its_step_and_affixes() {
        let views = TextInputColumn::new(Post::VIEWS)
            .step(5)
            .prefix("#")
            .suffix_icon(Icon::Eye)
            .suffix_icon_color(Color::Gray);
        assert!(views.spec.column().is_editable());
        let views = schema(views);
        assert_eq!(views["component"], json!("TextInputColumn"));
        assert_eq!(views["type"], json!("number"));
        assert_eq!(views["step"], json!(5));
        assert_eq!(views["prefix"], json!("#"));
        assert_eq!(views["suffixIconColor"], json!("gray"));
    }

    #[test]
    fn an_input_sums_up_its_column() {
        let price = TextInputColumn::new(Post::PRICE).summarize(Sum::new());
        assert_eq!(price.spec.summaries().len(), 1);
        assert_eq!(schema(price)["summarizers"], json!([{ "kind": "sum" }]));
    }

    #[test]
    fn a_decimal_stays_text_with_a_decimal_keyboard() {
        let price = schema(TextInputColumn::new(Post::PRICE));
        assert!(price.get("type").is_none());
        assert_eq!(price["inputMode"], json!("decimal"));
    }

    #[test]
    fn text_takes_an_email_and_a_nullable_column_takes_null() {
        let body = schema(TextInputColumn::new(Post::BODY).email().placeholder("None"));
        assert_eq!(body["type"], json!("email"));
        assert_eq!(body["nullable"], json!(true));
        assert_eq!(body["placeholder"], json!("None"));
    }
}
