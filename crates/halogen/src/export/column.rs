use std::borrow::Cow;
use std::marker::PhantomData;
use std::sync::Arc;

use laravel::time::Timestamp;
use laravel::time::tz::TimeZone;
use serde_json::{Number, Value};

use super::csv;
use super::queued::QueuedColumn;
use crate::ModelColumn;
use crate::i18n;
use crate::i18n::Label;
use crate::model_column::label_for;
use crate::schema::{self, BuiltinColumn};
use crate::table::{Table, TableColumn};

/// Changes how an export writes a column of the model `M`, as in
/// `ExportColumn::new(Post::canonical_url).label("Original URL")`.
///
/// An export writes the table's columns as the user sees them. An `ExportColumn` of one of them
/// changes its header or its protection; one of a column the table doesn't show adds that column,
/// with the record's value as it is. A column that the table withholds from the user, because it is
/// hidden or its `visible_when` denies them, stays out of their export.
pub struct ExportColumn<M> {
    name: &'static str,
    label: Option<Label>,
    is_protected: bool,
    model: PhantomData<fn() -> M>,
}

impl<M> ExportColumn<M> {
    /// An export column that writes `column`, headed by the table column's label unless `label` sets another.
    pub fn new<C: ModelColumn<M>>(column: C) -> Self {
        Self {
            name: column.name(),
            label: None,
            is_protected: true,
            model: PhantomData,
        }
    }

    /// Sets the header, as words or a key of the application's [`Catalog`](crate::i18n::Catalog),
    /// which defaults to the table column's label, or to the column's name, as in "Canonical url".
    pub fn label(mut self, label: impl Into<Label>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Writes the column's cells as they are, even those that a spreadsheet would run as a formula,
    /// such as `=1+1`, or that start with `+`, as a phone number does. Every other cell starts with a
    /// single quote then (D12). Opt out only for a column that holds trusted values.
    pub fn without_formula_injection_protection(mut self) -> Self {
        self.is_protected = false;
        self
    }

    /// The name of the model column that this export column writes.
    pub fn name(&self) -> &'static str {
        self.name
    }
}

/// The columns that an export writes for one user, with what each needs to write its cells.
pub struct Sheet<M> {
    columns: Vec<SheetColumn<M>>,
}

struct SheetColumn<M> {
    name: &'static str,
    label: String,
    format: Format,
    is_protected: bool,
    /// The table's column, when its value is what it computes from the record.
    computed: Option<Arc<dyn TableColumn<M>>>,
}

impl<M: 'static> Sheet<M> {
    /// The columns of `table`, as `user` sees them, with `overrides` applied. An image column has no
    /// text to write, so it is left out.
    pub(crate) fn new(table: &Table<M>, overrides: &[ExportColumn<M>]) -> Self {
        let mut columns: Vec<SheetColumn<M>> = table
            .shown_columns()
            .filter_map(|column| {
                let schema = column.to_schema();
                let format = Format::of(&schema)?;
                Some(SheetColumn {
                    name: column.column().name(),
                    label: format.label(schema.label),
                    format,
                    is_protected: true,
                    computed: column.column().is_computed().then(|| Arc::clone(column)),
                })
            })
            .collect();
        for column in overrides {
            match columns.iter_mut().find(|shown| shown.name == column.name) {
                Some(shown) => {
                    if let Some(label) = &column.label {
                        shown.label = label.text();
                    }
                    shown.is_protected = column.is_protected;
                }
                None if table.is_withheld(column.name) => {}
                None => columns.push(SheetColumn {
                    name: column.name,
                    label: column
                        .label
                        .as_ref()
                        .map_or_else(|| label_for(column.name), Label::text),
                    format: Format::Raw,
                    is_protected: column.is_protected,
                    computed: None,
                }),
            }
        }
        Self { columns }
    }

    /// The names of the columns, which name the relations whose values a row needs loaded.
    pub fn names(&self) -> Vec<&'static str> {
        self.columns.iter().map(|column| column.name).collect()
    }

    /// The first line of the file: the byte order mark and the headers.
    pub(crate) fn header(&self) -> String {
        let headers = self
            .columns
            .iter()
            .map(|column| (Cow::Borrowed(column.label.as_str()), column.is_protected));
        format!("{}{}", csv::BOM, csv::line(headers))
    }

    /// The line of `model`, whose JSON, with the values of its relation columns, is `record`.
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
                let computed = column.computed.as_ref().and_then(|computed| computed.state(model));
                let value = computed.as_ref().unwrap_or(&record[column.name]);
                let text = column.format.text(value, &zone);
                match value {
                    Value::Number(number) if number.to_string() == text => Value::Number(number.clone()),
                    _ => Value::String(text),
                }
            })
            .collect()
    }

    /// The columns as a queued export keeps them until it writes its file.
    pub(crate) fn queued_columns(&self) -> Vec<QueuedColumn> {
        self.columns
            .iter()
            .map(|column| QueuedColumn {
                name: column.name.to_owned(),
                label: column.label.clone(),
                is_protected: column.is_protected,
            })
            .collect()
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
    /// The value as it is, as an icon column's or a host's own column's.
    Raw,
}

impl Format {
    /// The format of a table column, or `None` for an image column, which has no text to write.
    fn of(column: &schema::Column) -> Option<Self> {
        match serde_json::to_value(column).and_then(serde_json::from_value::<BuiltinColumn>) {
            Ok(BuiltinColumn::TextColumn(text)) => Some(Self::Text(Box::new(text))),
            Ok(BuiltinColumn::ImageColumn(_)) => None,
            Ok(BuiltinColumn::IconColumn(_) | BuiltinColumn::ColorColumn(_)) | Err(_) => Some(Self::Raw),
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

    fn text(&self, value: &Value, zone: &TimeZone) -> String {
        let Self::Text(column) = self else {
            return raw(value);
        };
        let value = match (value, &column.default) {
            (Value::Null, Some(default)) => default,
            (value, _) => value,
        };
        match value {
            Value::Null => String::new(),
            Value::Array(items) => {
                let items: Vec<String> = items.iter().map(|item| Self::item(column, item, zone)).collect();
                items.join(", ")
            }
            value => Self::item(column, value, zone),
        }
    }

    fn item(column: &schema::TextColumn, value: &Value, zone: &TimeZone) -> String {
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
                    None => raw(value),
                },
            },
        };
        let (prefix, suffix) = (column.prefix.as_deref(), column.suffix.as_deref());
        format!("{}{text}{}", prefix.unwrap_or_default(), suffix.unwrap_or_default())
    }
}

/// A value as text: a string as it is, and anything else as JSON. A list's items are separated by
/// commas.
fn raw(value: &Value) -> String {
    match value {
        Value::Null => String::new(),
        Value::String(text) => text.clone(),
        Value::Array(items) => items.iter().map(raw).collect::<Vec<_>>().join(", "),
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
    use crate::model_column::fixtures::Post;
    use crate::table::{IconColumn, ImageColumn, TextColumn};

    fn sheet(table: Table<Post>, overrides: &[ExportColumn<Post>]) -> Sheet<Post> {
        Sheet::new(&table, overrides)
    }

    #[test]
    fn an_export_writes_the_table_columns_but_its_images() {
        let table = Table::<Post>::new().columns((
            TextColumn::new(Post::TITLE).label("Headline"),
            IconColumn::new(Post::PUBLISHED).boolean(),
            ImageColumn::new(Post::BODY).decorative(),
            TextColumn::computed("shout", |_: &Post| "HELLO"),
        ));
        let sheet = sheet(table, &[]);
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
        let sheet = sheet(table, &[]);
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
        let sheet = sheet(table, &[]);
        let hanoi = TimeZone::get("Asia/Ho_Chi_Minh").unwrap();
        let cells = |record: Value| -> Vec<String> {
            sheet
                .columns
                .iter()
                .map(|column| column.format.text(&record[column.name], &hanoi))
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
            &[ExportColumn::new(Post::BODY).without_formula_injection_protection()],
        );
        assert_eq!(sheet.header(), "\u{feff}'=Title,Body\r\n");
        let record = json!({ "title": "=1+1", "body": "=1+1" });
        assert_eq!(sheet.row(&Post, &record), "'=1+1,=1+1\r\n");
    }

    #[test]
    fn an_override_relabels_a_column_or_adds_one_the_table_does_not_withhold() {
        let table =
            Table::<Post>::new().columns((TextColumn::new(Post::TITLE), TextColumn::new(Post::SECRET).hidden()));
        let overrides = [
            ExportColumn::new(Post::TITLE).label("Headline"),
            ExportColumn::new(Post::BODY),
            ExportColumn::new(Post::SECRET),
        ];
        let sheet = sheet(table, &overrides);
        assert_eq!(sheet.names(), ["title", "body"]);
        assert_eq!(sheet.header(), "\u{feff}Headline,Body\r\n");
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
