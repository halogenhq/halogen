#[cfg(test)]
use std::borrow::Cow;
use std::marker::PhantomData;
use std::sync::Arc;

use laravel::time::Timestamp;
use laravel::time::tz::TimeZone;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Number, Value};

use super::ExportedColumn;
#[cfg(test)]
use super::csv;
use crate::i18n::Label;
use crate::model_column::{HasRelation, Numeric, RelationKey, RelationSource, RelationValue, label_for};
use crate::schema::{self, BuiltinColumn};
use crate::table::{Table, TableColumn};
use crate::{ModelColumn, i18n};

/// What a list's items are separated by in a cell, unless [`ExportColumn::separator`] sets another.
pub const SEPARATOR: &str = ", ";

type StateFn<M> = Arc<dyn Fn(&M) -> Value + Send + Sync>;
type FormatFn = Arc<dyn Fn(&Value) -> Option<String> + Send + Sync>;

/// A column of the model `M` that an export writes, whose value is a `V`, as in
/// `ExportColumn::new(Post::canonical_url).label("Original URL")` or
/// `ExportColumn::relationship(Post::tags, Tag::name).separator("; ")`.
///
/// An export writes the table's columns as the user sees them. An `ExportColumn` of one of them
/// changes how it writes it; one of a column the table doesn't show adds that column. A column that
/// the table withholds from the user, because it is hidden or its `visible_when` denies them, stays
/// out of their export.
pub struct ExportColumn<M, V = Value> {
    pub(super) column: Column<M>,
    value: PhantomData<fn() -> V>,
}

impl<M, V> std::fmt::Debug for ExportColumn<M, V> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("ExportColumn").finish_non_exhaustive()
    }
}

/// An export column without the type of its value.
pub(super) struct Column<M> {
    pub(super) name: &'static str,
    relation: Option<RelationSource>,
    label: Option<Label>,
    is_protected: bool,
    state: Option<StateFn<M>>,
    format: Option<FormatFn>,
    prefix: Option<String>,
    suffix: Option<String>,
    limit: Option<usize>,
    separator: Option<String>,
}

impl<M> Column<M> {
    fn new(name: &'static str, relation: Option<RelationSource>) -> Self {
        Self {
            name,
            relation,
            label: None,
            is_protected: true,
            state: None,
            format: None,
            prefix: None,
            suffix: None,
            limit: None,
            separator: None,
        }
    }

    /// Names a relation column as `keys` name its relation and value, such as `tags__name`.
    ///
    /// # Panics
    ///
    /// When `keys` don't name the relation, which `#[halogen::resource]` reads from its path.
    #[track_caller]
    pub(super) fn name_relation(&mut self, keys: &[RelationKey]) {
        let Some(source) = self.relation else {
            return;
        };
        self.name = source.key(keys).unwrap_or_else(|| {
            panic!(
                "an export can't name the relation column of `{}`: write its relation as a path, as in \
                 `ExportColumn::count(Post::comments)`, in the `export()` of a `#[halogen::resource]`",
                self.name
            )
        });
    }
}

impl<M> ExportColumn<M> {
    /// An export column that writes `column`, headed by the table column's label unless `label` sets
    /// another.
    pub fn new<C: ModelColumn<M>>(column: C) -> ExportColumn<M, C::Value> {
        ExportColumn::of(Column::new(column.name(), None))
    }

    /// An export column that writes `column` of the record, or the records, that `relation` relates
    /// to each record, as in `ExportColumn::relationship(Post::user, User::name)`: a list's values are
    /// separated as [`separator`](ExportColumn::separator) says.
    pub fn relationship<R, Q, C>(_relation: R, column: C) -> ExportColumn<M, C::Value>
    where
        R: Fn(&M) -> Q + 'static,
        M: HasRelation<R>,
        C: ModelColumn<<M as HasRelation<R>>::Related>,
    {
        ExportColumn::of_relation::<R>(RelationValue::Column(column.name()))
    }

    /// An export column that writes how many records `relation` relates to each record, as in
    /// `ExportColumn::count(Post::comments)`.
    pub fn count<R, Q>(_relation: R) -> ExportColumn<M, i64>
    where
        R: Fn(&M) -> Q + 'static,
        M: HasRelation<R>,
    {
        ExportColumn::of_relation::<R>(RelationValue::Count)
    }

    /// An export column that writes the sum of `column` over the records that `relation` relates to
    /// each record, as in `ExportColumn::sum(Post::comments, Comment::votes)`.
    pub fn sum<R, Q, C>(_relation: R, column: C) -> ExportColumn<M, <C::Value as Numeric>::Number>
    where
        R: Fn(&M) -> Q + 'static,
        M: HasRelation<R>,
        C: ModelColumn<<M as HasRelation<R>>::Related>,
        C::Value: Numeric,
    {
        ExportColumn::of_relation::<R>(RelationValue::Sum(column.name()))
    }

    /// An export column that writes the average of `column` over the records that `relation` relates
    /// to each record, as in `ExportColumn::avg(Post::comments, Comment::rating)`, or nothing when
    /// none has a value.
    pub fn avg<R, Q, C>(_relation: R, column: C) -> ExportColumn<M, Option<f64>>
    where
        R: Fn(&M) -> Q + 'static,
        M: HasRelation<R>,
        C: ModelColumn<<M as HasRelation<R>>::Related>,
        C::Value: Numeric,
    {
        ExportColumn::of_relation::<R>(RelationValue::Avg(column.name()))
    }
}

impl<M, V> ExportColumn<M, V> {
    fn of(column: Column<M>) -> Self {
        Self {
            column,
            value: PhantomData,
        }
    }

    fn erase(self) -> ExportColumn<M> {
        ExportColumn::of(self.column)
    }

    fn of_relation<R: 'static>(value: RelationValue) -> Self {
        let name = match value {
            RelationValue::Column(name) | RelationValue::Sum(name) | RelationValue::Avg(name) => name,
            RelationValue::Count => "count",
            RelationValue::Exists => "exists",
        };
        Self::of(Column::new(name, Some(RelationSource::of::<R>(value))))
    }

    /// Sets the header, as words or a key of the application's [`Catalog`](crate::i18n::Catalog),
    /// which defaults to the table column's label, or to the column's name, as in "Canonical url".
    pub fn label(mut self, label: impl Into<Label>) -> Self {
        self.column.label = Some(label.into());
        self
    }

    /// Writes what `state_with` computes from the record, rather than the column's value, as in
    /// `.state_with(|post: &Post| post.word_count())`.
    pub fn state_with<S: Serialize>(self, state: impl Fn(&M) -> S + Send + Sync + 'static) -> ExportColumn<M, S> {
        let mut column = self.column;
        // A state that doesn't serialize, such as a map with non-string keys, writes nothing.
        column.state = Some(Arc::new(move |record| {
            serde_json::to_value(state(record)).unwrap_or(Value::Null)
        }));
        ExportColumn::of(column)
    }

    /// Writes each value as `format_with` gives it, rather than as the table shows it, as in
    /// `.format_with(|stage: Stage| stage.to_string())`. A list's items are formatted one by one.
    pub fn format_with(mut self, format: impl Fn(V) -> String + Send + Sync + 'static) -> Self
    where
        V: DeserializeOwned + 'static,
    {
        self.column.format = Some(Arc::new(move |value| {
            serde_json::from_value::<V>(value.clone()).ok().map(&format)
        }));
        self
    }

    /// Writes `prefix` before each cell's text that isn't empty.
    pub fn prefix(mut self, prefix: impl Into<String>) -> Self {
        self.column.prefix = Some(prefix.into());
        self
    }

    /// Writes `suffix` after each cell's text that isn't empty.
    pub fn suffix(mut self, suffix: impl Into<String>) -> Self {
        self.column.suffix = Some(suffix.into());
        self
    }

    /// Cuts each cell's text to `characters` characters, ending it with `...`.
    pub fn limit(mut self, characters: usize) -> Self {
        self.column.limit = Some(characters);
        self
    }

    /// Separates a list's values with `separator`, [`SEPARATOR`] by default.
    pub fn separator(mut self, separator: impl Into<String>) -> Self {
        self.column.separator = Some(separator.into());
        self
    }

    /// Writes the column's cells as they are, even those that a spreadsheet would run as a formula,
    /// such as `=1+1`, or that start with `+`, as a phone number does. Every other cell starts with a
    /// single quote then (D12). Opt out only for a column that holds trusted values.
    pub fn without_formula_injection_protection(mut self) -> Self {
        self.column.is_protected = false;
        self
    }

    /// The name of the column that this export column writes.
    pub fn name(&self) -> &'static str {
        self.column.name
    }
}

/// Export columns that [`ExportAction::columns`](super::ExportAction::columns) accepts: a tuple of up
/// to 32 columns, or an array or `Vec` of columns of one value type.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a list of export columns for this model",
    label = "expected a tuple, array or `Vec` of export columns of this model",
    note = "write the columns as a tuple to mix their value types: \
            `(ExportColumn::new(Post::title), ExportColumn::count(Post::comments))`"
)]
pub trait IntoExportColumns<M> {
    /// The columns, without the types of their values.
    fn into_export_columns(self) -> Vec<ExportColumn<M>>;
}

impl<M, V, const N: usize> IntoExportColumns<M> for [ExportColumn<M, V>; N] {
    fn into_export_columns(self) -> Vec<ExportColumn<M>> {
        self.into_iter().map(ExportColumn::erase).collect()
    }
}

impl<M, V> IntoExportColumns<M> for Vec<ExportColumn<M, V>> {
    fn into_export_columns(self) -> Vec<ExportColumn<M>> {
        self.into_iter().map(ExportColumn::erase).collect()
    }
}

macro_rules! tuple_export_columns {
    ($($c:ident),+) => {
        impl<M, $($c),+> IntoExportColumns<M> for ($(ExportColumn<M, $c>,)+) {
            fn into_export_columns(self) -> Vec<ExportColumn<M>> {
                #[expect(non_snake_case, reason = "the bindings reuse the type parameters' names")]
                let ($($c,)+) = self;
                vec![$($c.erase()),+]
            }
        }
    };
}

crate::form::tuples!(tuple_export_columns);

/// The columns that an export writes for one user, with what each needs to write its cells.
pub struct Sheet<M> {
    columns: Vec<SheetColumn<M>>,
}

impl<M> std::fmt::Debug for Sheet<M> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("Sheet").finish_non_exhaustive()
    }
}

struct SheetColumn<M> {
    name: &'static str,
    label: String,
    table: Format,
    is_protected: bool,
    /// Whether the dialog checks the column before the user changes anything.
    is_selected: bool,
    /// The table's column, when its value is what it computes from the record.
    computed: Option<Arc<dyn TableColumn<M>>>,
    state: Option<StateFn<M>>,
    format: Option<FormatFn>,
    prefix: Option<String>,
    suffix: Option<String>,
    limit: Option<usize>,
    separator: Option<String>,
}

impl<M: 'static> Sheet<M> {
    /// The columns of `table`, as `user` sees them, with `overrides` applied. An image column has no
    /// text to write, so it is left out. `is_selected` says whether the dialog starts with the columns
    /// checked: a column that the table hides until the user shows it starts unchecked either way.
    pub(crate) fn new(table: &Table<M>, overrides: &[ExportColumn<M>], is_selected: bool) -> Self {
        let mut columns: Vec<SheetColumn<M>> = table
            .shown_columns()
            .filter_map(|column| {
                let schema = column.to_schema();
                let table = Format::of(&schema)?;
                Some(SheetColumn {
                    name: column.column().name(),
                    label: table.label(schema.label),
                    table,
                    is_protected: true,
                    is_selected: is_selected && !schema.toggled_hidden_by_default,
                    computed: column.column().is_computed().then(|| Arc::clone(column)),
                    state: None,
                    format: None,
                    prefix: None,
                    suffix: None,
                    limit: None,
                    separator: None,
                })
            })
            .collect();
        for ExportColumn { column, .. } in overrides {
            let shown = match columns.iter_mut().find(|shown| shown.name == column.name) {
                Some(shown) => shown,
                None if table.is_withheld(column.name) => continue,
                None => {
                    columns.push(SheetColumn {
                        name: column.name,
                        label: label_for(column.name),
                        table: Format::Raw,
                        is_protected: true,
                        is_selected,
                        computed: None,
                        state: None,
                        format: None,
                        prefix: None,
                        suffix: None,
                        limit: None,
                        separator: None,
                    });
                    columns.last_mut().expect("a column was pushed")
                }
            };
            if let Some(label) = &column.label {
                shown.label = label.text();
            }
            shown.is_protected = column.is_protected;
            shown.state.clone_from(&column.state);
            shown.format.clone_from(&column.format);
            shown.prefix.clone_from(&column.prefix);
            shown.suffix.clone_from(&column.suffix);
            shown.limit = column.limit;
            shown.separator.clone_from(&column.separator);
        }
        Self { columns }
    }

    /// The sheet of the columns that `names` choose, in the sheet's order, or of those that the
    /// dialog starts with checked when it chooses none. Fails with the first name that isn't a
    /// column of the sheet, or with `None` when the choice holds no column at all.
    pub(crate) fn select(mut self, names: Option<&[String]>) -> Result<Self, Option<String>> {
        match names {
            Some(names) => {
                if let Some(unknown) = names
                    .iter()
                    .find(|name| !self.columns.iter().any(|column| column.name == *name))
                {
                    return Err(Some(unknown.clone()));
                }
                self.columns
                    .retain(|column| names.iter().any(|name| name == column.name));
            }
            None => self.columns.retain(|column| column.is_selected),
        }
        match self.columns.is_empty() {
            true => Err(None),
            false => Ok(self),
        }
    }

    /// The names of the columns, which name the relations whose values a row needs loaded.
    pub fn names(&self) -> Vec<&'static str> {
        self.columns.iter().map(|column| column.name).collect()
    }

    /// The columns as the export's dialog offers them.
    pub(crate) fn to_schema(&self) -> Vec<schema::ExportColumn> {
        self.columns
            .iter()
            .map(|column| schema::ExportColumn {
                name: column.name.to_owned(),
                label: column.label.clone(),
                is_selected: column.is_selected,
            })
            .collect()
    }

    /// The first line of the sheet's CSV file: the byte order mark and the headers.
    #[cfg(test)]
    pub(crate) fn header(&self) -> String {
        let headers = self
            .columns
            .iter()
            .map(|column| (Cow::Borrowed(column.label.as_str()), column.is_protected));
        format!("{}{}", csv::BOM, csv::line(headers))
    }

    /// The CSV line of `model`, whose JSON, with the values of its relation columns, is `record`.
    #[cfg(test)]
    pub(crate) fn row(&self, model: &M, record: &Value) -> String {
        let cells = self.cells(model, record);
        csv::line(
            cells
                .iter()
                .zip(&self.columns)
                .map(|(cell, column)| (Cow::Owned(cell_text(cell)), column.is_protected)),
        )
    }

    /// The cells of `model`'s row, whose JSON, with the values of its relation columns, is `record`:
    /// a number that its column writes as it is stays a number, which a workbook keeps as one, and
    /// any other cell is its text.
    pub(crate) fn cells(&self, model: &M, record: &Value) -> Vec<Value> {
        let zone = i18n::timezone();
        self.columns
            .iter()
            .map(|column| {
                let computed = match (&column.state, &column.computed) {
                    (Some(state), _) => Some(state(model)),
                    (None, Some(computed)) => computed.state(model),
                    (None, None) => None,
                };
                let value = computed.as_ref().unwrap_or(&record[column.name]);
                let text = column.text(value, &zone);
                match value {
                    Value::Number(number) if number.to_string() == text => Value::Number(number.clone()),
                    _ => Value::String(text),
                }
            })
            .collect()
    }

    /// The columns as a queued export keeps them until it writes its file.
    pub(crate) fn queued_columns(&self) -> Vec<ExportedColumn> {
        self.columns
            .iter()
            .map(|column| ExportedColumn {
                name: column.name.to_owned(),
                label: column.label.clone(),
                is_protected: column.is_protected,
            })
            .collect()
    }
}

impl<M> SheetColumn<M> {
    /// The cell's text of `value`: as `format_with` gives it, or else as the table shows it, cut to the
    /// column's limit, between its prefix and suffix.
    fn text(&self, value: &Value, zone: &TimeZone) -> String {
        let separator = self.separator.as_deref().unwrap_or(SEPARATOR);
        let text = match &self.format {
            Some(format) => match (format(value), value) {
                (Some(text), _) => text,
                (None, Value::Array(items)) => {
                    let items: Vec<String> = items
                        .iter()
                        .map(|item| format(item).unwrap_or_else(|| raw(item, separator)))
                        .collect();
                    items.join(separator)
                }
                (None, value) => raw(value, separator),
            },
            None => self.table.text(value, zone, separator),
        };
        if text.is_empty() {
            return text;
        }
        let text = match self.limit {
            Some(limit) => match text.char_indices().nth(limit) {
                Some((end, _)) => format!("{}...", &text[..end]),
                None => text,
            },
            None => text,
        };
        let (prefix, suffix) = (self.prefix.as_deref(), self.suffix.as_deref());
        format!("{}{text}{}", prefix.unwrap_or_default(), suffix.unwrap_or_default())
    }
}

/// A cell's text, as a CSV file writes it.
pub(crate) fn cell_text(cell: &Value) -> String {
    match cell {
        Value::String(text) => text.clone(),
        Value::Null => String::new(),
        cell => cell.to_string(),
    }
}

/// How a column writes its values: as its table column shows them, without what only a screen
/// shows, such as colors, icons, cut text and the viewer's locale.
enum Format {
    /// A text column's labels, default, prefix, suffix and decimal places. A date stays in ISO 8601,
    /// which spreadsheets read as a date, and an instant is written in the panel's time zone, with
    /// its offset.
    Text(Box<schema::TextColumn>),
    /// The value as it is, as an icon column's, a host's own column's or an export column's that the
    /// table doesn't show.
    Raw,
}

impl Format {
    /// The format of a table column, or `None` for an image column, which has no text to write.
    fn of(column: &schema::Column) -> Option<Self> {
        match serde_json::to_value(column).and_then(serde_json::from_value::<BuiltinColumn>) {
            Ok(BuiltinColumn::TextColumn(text)) => Some(Self::Text(Box::new(text))),
            Ok(BuiltinColumn::ImageColumn(_)) => None,
            Ok(
                BuiltinColumn::IconColumn(_)
                | BuiltinColumn::ColorColumn(_)
                | BuiltinColumn::ToggleColumn(_)
                | BuiltinColumn::CheckboxColumn(_)
                | BuiltinColumn::SelectColumn(_)
                | BuiltinColumn::TextInputColumn(_),
            )
            | Err(_) => Some(Self::Raw),
        }
    }

    /// The header of the column whose label is `label`: an amount of money names its currency, which
    /// its cells leave out so that they stay numbers.
    fn label(&self, label: String) -> String {
        let currency = match self {
            Self::Text(text) => text.numeric.as_ref().and_then(|numeric| numeric.currency.as_deref()),
            Self::Raw => None,
        };
        match currency {
            Some(currency) => format!("{label} ({currency})"),
            None => label,
        }
    }

    fn text(&self, value: &Value, zone: &TimeZone, separator: &str) -> String {
        let Self::Text(column) = self else {
            return raw(value, separator);
        };
        let value = match (value, &column.default) {
            (Value::Null, Some(default)) => default,
            (value, _) => value,
        };
        match value {
            Value::Null => String::new(),
            Value::Array(items) => {
                let items: Vec<String> = items
                    .iter()
                    .map(|item| Self::item(column, item, zone, separator))
                    .collect();
                items.join(separator)
            }
            value => Self::item(column, value, zone, separator),
        }
    }

    fn item(column: &schema::TextColumn, value: &Value, zone: &TimeZone, separator: &str) -> String {
        let divided = column
            .numeric
            .as_ref()
            .and_then(|numeric| numeric.divide_by)
            .and_then(|by| {
                let amount = match value {
                    Value::Number(number) => number.as_f64(),
                    Value::String(text) => text.parse::<f64>().ok(),
                    _ => None,
                }?;
                serde_json::Number::from_f64(amount / f64::from(by)).map(Value::Number)
            });
        let value = divided.as_ref().unwrap_or(value);
        let instant = || match value {
            Value::String(text) if column.format.is_some() => text.parse::<Timestamp>().ok(),
            _ => None,
        };
        let text = match column.labels.iter().find(|label| label.value == *value) {
            Some(label) => label.label.clone(),
            None => match (
                value,
                column.numeric.as_ref().and_then(|numeric| numeric.decimal_places),
            ) {
                (Value::Number(number), Some(places)) => fixed(number, places),
                (value, _) => match instant() {
                    Some(at) => at.display_with_offset(zone.to_offset(at)).to_string(),
                    None => raw(value, separator),
                },
            },
        };
        let (prefix, suffix) = (column.prefix.as_deref(), column.suffix.as_deref());
        format!("{}{text}{}", prefix.unwrap_or_default(), suffix.unwrap_or_default())
    }
}

/// A value as text: a string as it is, a list's items separated by `separator`, and anything else as
/// JSON.
fn raw(value: &Value, separator: &str) -> String {
    match value {
        Value::Null => String::new(),
        Value::String(text) => text.clone(),
        Value::Array(items) => items
            .iter()
            .map(|item| raw(item, separator))
            .collect::<Vec<_>>()
            .join(separator),
        value => value.to_string(),
    }
}

/// `number` with `places` digits after the decimal point, without the separators of a locale, so
/// that a spreadsheet reads it as a number. A whole number keeps every digit.
fn fixed(number: &Number, places: u8) -> String {
    let places = usize::from(places);
    match (number.as_i64(), number.as_u64(), number.as_f64()) {
        (Some(whole), _, _) if places == 0 => whole.to_string(),
        (_, Some(whole), _) if places == 0 => whole.to_string(),
        (Some(whole), _, _) => format!("{whole}.{}", "0".repeat(places)),
        (_, Some(whole), _) => format!("{whole}.{}", "0".repeat(places)),
        (_, _, Some(float)) => format!("{float:.places$}"),
        _ => number.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::model_column::fixtures::{Comment, Post, Tag};
    use crate::table::{IconColumn, ImageColumn, TextColumn};

    fn sheet(table: Table<Post>, overrides: impl IntoExportColumns<Post>) -> Sheet<Post> {
        Sheet::new(&table, &overrides.into_export_columns(), true)
    }

    fn keys() -> [RelationKey; 3] {
        [
            RelationKey::new(Post::tags, RelationValue::Column("name"), "tags__name"),
            RelationKey::new(Post::comments, RelationValue::Count, "comments_count"),
            RelationKey::new(Post::comments, RelationValue::Sum("votes"), "comments_sum_votes"),
        ]
    }

    #[test]
    fn an_export_writes_the_table_columns_but_its_images() {
        let table = Table::<Post>::new().columns((
            TextColumn::new(Post::TITLE).label("Headline"),
            IconColumn::new(Post::PUBLISHED).boolean(),
            ImageColumn::new(Post::BODY).decorative(),
            TextColumn::computed("shout", |_: &Post| "HELLO"),
        ));
        let sheet = sheet(table, Vec::<ExportColumn<Post>>::new());
        assert_eq!(sheet.names(), ["title", "published", "shout"]);
        assert_eq!(sheet.header(), "\u{feff}Headline,Published,Shout\r\n");
        let record = json!({ "title": "Hello, world", "published": true, "body": "covers/a.png" });
        assert_eq!(sheet.row(&Post, &record), "\"Hello, world\",true,HELLO\r\n");
    }

    #[test]
    fn a_text_column_writes_its_labels_default_affixes_and_decimal_places() {
        let table = Table::<Post>::new().columns((
            TextColumn::new(Post::TITLE).labels([("draft", "Draft")]),
            TextColumn::new(Post::VIEWS).numeric(2).prefix("~").suffix(" views"),
            TextColumn::new(Post::RATING).money("VND").default(0.5),
            TextColumn::new(Post::TAGS).limit_list(1),
            TextColumn::new(Post::CREATED_AT).date_time(),
        ));
        let sheet = sheet(table, Vec::<ExportColumn<Post>>::new());
        assert_eq!(sheet.header(), "\u{feff}Title,Views,Rating (VND),Tags,Created at\r\n");
        let record = json!({
            "title": "draft",
            "views": 1234,
            "rating": null,
            "tags": ["rust", "web"],
            "created_at": "2026-12-04T10:00:00Z",
        });
        assert_eq!(
            sheet.row(&Post, &record),
            "Draft,~1234.00 views,0.5,\"rust, web\",2026-12-04T10:00:00+00:00\r\n"
        );
        let record = json!({ "title": "gone", "views": 2.5, "rating": 1500, "tags": [], "created_at": null });
        assert_eq!(sheet.row(&Post, &record), "gone,~2.50 views,1500,,\r\n");
    }

    #[test]
    fn a_date_column_writes_its_instants_in_the_zone_and_its_dates_as_they_are() {
        let table = Table::<Post>::new().columns((
            TextColumn::new(Post::CREATED_AT).date_time(),
            TextColumn::new(Post::EXPIRES_ON).date(),
        ));
        let sheet = sheet(table, Vec::<ExportColumn<Post>>::new());
        let hanoi = TimeZone::get("Asia/Ho_Chi_Minh").unwrap();
        let cells = |record: Value| -> Vec<String> {
            sheet
                .columns
                .iter()
                .map(|column| column.text(&record[column.name], &hanoi))
                .collect()
        };
        assert_eq!(
            cells(json!({ "created_at": "2026-12-04T20:00:00.5Z", "expires_on": "2026-12-04" })),
            ["2026-12-05T03:00:00.5+07:00", "2026-12-04"]
        );
    }

    #[test]
    fn every_cell_and_header_is_protected_unless_its_column_opts_out() {
        let table = Table::<Post>::new().columns((
            TextColumn::new(Post::TITLE).label("=Title"),
            TextColumn::new(Post::BODY),
        ));
        let sheet = sheet(
            table,
            [ExportColumn::new(Post::BODY).without_formula_injection_protection()],
        );
        assert_eq!(sheet.header(), "\u{feff}'=Title,Body\r\n");
        let record = json!({ "title": "=1+1", "body": "=1+1" });
        assert_eq!(sheet.row(&Post, &record), "'=1+1,=1+1\r\n");
    }

    #[test]
    fn an_override_relabels_a_column_or_adds_one_the_table_does_not_withhold() {
        let table =
            Table::<Post>::new().columns((TextColumn::new(Post::TITLE), TextColumn::new(Post::SECRET).hidden()));
        let sheet = sheet(
            table,
            (
                ExportColumn::new(Post::TITLE).label("Headline"),
                ExportColumn::new(Post::BODY),
                ExportColumn::new(Post::SECRET),
            ),
        );
        assert_eq!(sheet.names(), ["title", "body"]);
        assert_eq!(sheet.header(), "\u{feff}Headline,Body\r\n");
    }

    #[test]
    fn a_column_writes_its_state_format_affixes_limit_and_separator() {
        let mut columns = (
            ExportColumn::new(Post::TITLE)
                .state_with(|_: &Post| "A long headline")
                .limit(6),
            ExportColumn::new(Post::VIEWS).format_with(|views: i32| format!("{} k", views / 1000)),
            ExportColumn::relationship(Post::tags, Tag::NAME)
                .separator("; ")
                .prefix("#"),
            ExportColumn::count(Post::comments).suffix(" comments"),
            ExportColumn::sum(Post::comments, Comment::VOTES),
        )
            .into_export_columns();
        for ExportColumn { column, .. } in &mut columns {
            column.name_relation(&keys());
        }
        let sheet = Sheet::new(&Table::<Post>::new(), &columns, true);
        assert_eq!(
            sheet.names(),
            ["title", "views", "tags__name", "comments_count", "comments_sum_votes"]
        );
        let record = json!({
            "title": "ignored",
            "views": 12_500,
            "tags__name": ["rust", "web"],
            "comments_count": 2,
            "comments_sum_votes": 0,
        });
        assert_eq!(
            sheet.cells(&Post, &record),
            [
                json!("A long..."),
                json!("12 k"),
                json!("#rust; web"),
                json!("2 comments"),
                json!(0)
            ]
        );
        assert_eq!(
            sheet.cells(&Post, &json!({ "comments_count": 0 }))[3],
            json!("0 comments")
        );
        assert_eq!(sheet.cells(&Post, &json!({ "tags__name": [] }))[2], json!(""));
    }

    #[test]
    fn a_choice_of_columns_keeps_them_in_the_sheets_order() {
        let table = Table::<Post>::new().columns((
            TextColumn::new(Post::TITLE),
            TextColumn::new(Post::VIEWS).toggleable_hidden_by_default(),
            TextColumn::new(Post::BODY),
        ));
        let sheet = || Sheet::new(&table, &[], true);
        assert_eq!(sheet().select(None).unwrap().names(), ["title", "body"]);
        let chosen = ["body".to_owned(), "views".to_owned()];
        assert_eq!(sheet().select(Some(&chosen)).unwrap().names(), ["views", "body"]);
        assert_eq!(
            sheet().select(Some(&["secret".to_owned()])).err(),
            Some(Some("secret".to_owned()))
        );
        assert_eq!(sheet().select(Some(&[])).err(), Some(None));
        assert_eq!(Sheet::new(&table, &[], false).select(None).err(), Some(None));
        let offered: Vec<bool> = sheet().to_schema().iter().map(|column| column.is_selected).collect();
        assert_eq!(offered, [true, false, true]);
    }

    #[test]
    fn a_fixed_number_keeps_every_digit_of_a_whole_number() {
        let number = |value: Value| value.as_number().cloned().unwrap();
        assert_eq!(fixed(&number(json!(9_007_199_254_740_993_i64)), 0), "9007199254740993");
        assert_eq!(fixed(&number(json!(u64::MAX)), 1), "18446744073709551615.0");
        assert_eq!(fixed(&number(json!(-3)), 2), "-3.00");
        assert_eq!(fixed(&number(json!(1.005)), 1), "1.0");
    }
}
