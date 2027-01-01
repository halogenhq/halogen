use std::borrow::Cow;
use std::marker::PhantomData;
use std::sync::Arc;

use laravel::model::Ordered;
use laravel::time::Timestamp;
use laravel::time::tz::TimeZone;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Number, Value};

use super::ExportedColumn;
use crate::action::Input;
use crate::dialog_options::{FromOptions, Options, OptionsForm, Setting};
use crate::form::translatable;
use crate::i18n::Label;
use crate::list_cell;
use crate::model_column::{HasRelation, Numeric, RelationKey, RelationSource, RelationValue};
use crate::resource::{ErasedRecord, RecordFn};
use crate::schema::{self, BuiltinColumn, ContentLocale};
use crate::table::{ColumnSpec, TableSpec};
use crate::{ModelColumn, i18n};

/// What a list's items are separated by in a cell, unless [`ExportColumn::separator`] sets another.
pub const SEPARATOR: &str = ", ";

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
    pub(super) column: Column,
    value: PhantomData<fn() -> (M, V)>,
}

impl<M, V> std::fmt::Debug for ExportColumn<M, V> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("ExportColumn").finish_non_exhaustive()
    }
}

pub(super) struct Column {
    pub(super) name: &'static str,
    relation: Option<RelationSource>,
    label: Option<Label>,
    is_protected: bool,
    state: Option<Setting<RecordFn<Value>>>,
    format: Option<Setting<FormatFn>>,
    prefix: Option<Label>,
    suffix: Option<Label>,
    limit: Option<usize>,
    separator: Option<String>,
}

impl Column {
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

    pub(super) fn options_problem(&self, form: Option<&OptionsForm>) -> Option<String> {
        let problem = self.state.as_ref().and_then(|state| state.problem(form));
        problem.or_else(|| self.format.as_ref()?.problem(form))
    }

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

    /// An export column that writes the largest value of `column` over the records that `relation` relates to each
    /// record, as in `ExportColumn::max(Customer::orders, Order::placed_at)`, or nothing when none has a
    /// value.
    pub fn max<R, Q, C>(_relation: R, column: C) -> ExportColumn<M, Option<<C::Value as Ordered>::Value>>
    where
        R: Fn(&M) -> Q + 'static,
        M: HasRelation<R>,
        C: ModelColumn<<M as HasRelation<R>>::Related>,
        C::Value: Ordered,
    {
        ExportColumn::of_relation::<R>(RelationValue::Max(column.name()))
    }

    /// An export column that writes the smallest value of `column` over the records that `relation` relates to each
    /// record, as in `ExportColumn::min(Customer::orders, Order::placed_at)`, or nothing when none has a
    /// value.
    pub fn min<R, Q, C>(_relation: R, column: C) -> ExportColumn<M, Option<<C::Value as Ordered>::Value>>
    where
        R: Fn(&M) -> Q + 'static,
        M: HasRelation<R>,
        C: ModelColumn<<M as HasRelation<R>>::Related>,
        C::Value: Ordered,
    {
        ExportColumn::of_relation::<R>(RelationValue::Min(column.name()))
    }
}

impl<M, V> ExportColumn<M, V> {
    fn of(column: Column) -> Self {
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
            RelationValue::Column(name)
            | RelationValue::Sum(name)
            | RelationValue::Avg(name)
            | RelationValue::Max(name)
            | RelationValue::Min(name)
            | RelationValue::Trend(name) => name,
            RelationValue::Count => "count",
            RelationValue::Exists => "exists",
        };
        Self::of(Column::new(name, Some(RelationSource::of::<R>(value))))
    }

    /// Sets the header, which defaults to the table column's label, or to the column's name, as in "Canonical url".
    pub fn label(mut self, label: impl Into<Label>) -> Self {
        self.column.label = Some(label.into());
        self
    }

    /// Writes what `state_with` computes from the record, rather than the column's value, as in
    /// `.state_with(|post: &Post| post.word_count())`.
    pub fn state_with<S: Serialize>(self, state: impl Fn(&M) -> S + Send + Sync + 'static) -> ExportColumn<M, S>
    where
        M: 'static,
    {
        let mut column = self.column;
        // A state that doesn't serialize, such as a map with non-string keys, writes nothing.
        column.state = Some(Setting::Fixed(RecordFn::new(move |record: &M| {
            serde_json::to_value(state(record)).unwrap_or(Value::Null)
        })));
        ExportColumn::of(column)
    }

    /// Writes what `state` computes from the record and the options that the user chose in the
    /// export's dialog (see [`ExportAction::options`](super::ExportAction::options)), as in
    /// `.state_with_options(|reader: &Subscriber, options: &ReportOptions| reader.address(options.masked))`.
    /// The panel fails to boot when the export collects other options.
    pub fn state_with_options<I: Input + Sync, S: Serialize>(
        self,
        state: impl Fn(&M, &I) -> S + Send + Sync + 'static,
    ) -> ExportColumn<M, S>
    where
        M: 'static,
    {
        let (mut column, state) = (self.column, Arc::new(state));
        column.state = Some(Setting::FromOptions(FromOptions::new(move |options: Arc<I>| {
            let state = Arc::clone(&state);
            RecordFn::new(move |record: &M| serde_json::to_value(state(record, &options)).unwrap_or(Value::Null))
        })));
        ExportColumn::of(column)
    }

    /// Writes each value as `format_with` gives it, rather than as the table shows it, as in
    /// `.format_with(|stage: Stage| stage.to_string())`. A list's items are formatted one by one.
    pub fn format_with(mut self, format: impl Fn(V) -> String + Send + Sync + 'static) -> Self
    where
        V: DeserializeOwned + 'static,
    {
        self.column.format = Some(Setting::Fixed(Arc::new(move |value| {
            serde_json::from_value::<V>(value.clone()).ok().map(&format)
        })));
        self
    }

    /// Writes each value as `format` gives it with the options that the user chose in the export's
    /// dialog (see [`ExportAction::options`](super::ExportAction::options)), as in
    /// `.format_with_options(|price: Decimal, options: &PriceListOptions| options.price(price))`. The
    /// panel fails to boot when the export collects other options.
    pub fn format_with_options<I: Input + Sync>(
        mut self,
        format: impl Fn(V, &I) -> String + Send + Sync + 'static,
    ) -> Self
    where
        V: DeserializeOwned + 'static,
    {
        let format = Arc::new(format);
        self.column.format = Some(Setting::FromOptions(FromOptions::new(move |options: Arc<I>| {
            let format = Arc::clone(&format);
            let format: FormatFn = Arc::new(move |value| {
                let value = serde_json::from_value::<V>(value.clone()).ok()?;
                Some(format(value, &options))
            });
            format
        })));
        self
    }

    /// Writes `prefix`, which reads in the export's locale, before each cell's
    /// text that isn't empty.
    pub fn prefix(mut self, prefix: impl Into<Label>) -> Self {
        self.column.prefix = Some(prefix.into());
        self
    }

    /// Writes `suffix`, which reads in the export's locale, after each cell's
    /// text that isn't empty.
    pub fn suffix(mut self, suffix: impl Into<Label>) -> Self {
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
pub struct Sheet {
    columns: Vec<SheetColumn>,
}

impl std::fmt::Debug for Sheet {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("Sheet").finish_non_exhaustive()
    }
}

struct SheetColumn {
    name: &'static str,
    // A translatable column's content locale, whose value the column writes under `{name}_{locale}`.
    locale: Option<String>,
    label: String,
    table: Format,
    is_protected: bool,
    selected: bool,
    computed: Option<Arc<dyn ColumnSpec>>,
    shown: Option<Arc<dyn ColumnSpec>>,
    state: Option<RecordFn<Value>>,
    format: Option<FormatFn>,
    prefix: Option<String>,
    suffix: Option<String>,
    limit: Option<usize>,
    separator: Option<String>,
}

impl Sheet {
    // An image and a sparkline column have no text to write, and a translatable column writes a column for each of the
    // panel's content locales.
    pub(super) fn new(table: &TableSpec, overrides: &[Column], selected: bool, options: Option<&Options>) -> Self {
        let locales = translatable::current()
            .map(|locales| locales.available)
            .unwrap_or_default();
        let mut columns: Vec<SheetColumn> = Vec::new();
        for column in table.shown_columns() {
            let schema = column.to_schema();
            let shown = |locale: Option<&ContentLocale>| {
                let table = Format::of(&schema)?;
                let label = table.label(schema.label.clone());
                Some(SheetColumn {
                    name: column.column().name(),
                    locale: locale.map(|locale| locale.code.clone()),
                    label: match locale {
                        Some(locale) => format!("{label} ({})", locale.label),
                        None => label,
                    },
                    table,
                    is_protected: true,
                    selected: selected && !schema.toggled_hidden_by_default,
                    computed: column.column().is_computed().then(|| Arc::clone(column)),
                    shown: Some(Arc::clone(column)),
                    state: None,
                    format: None,
                    prefix: None,
                    suffix: None,
                    limit: None,
                    separator: None,
                })
            };
            if column.column().is_translatable() {
                columns.extend(locales.iter().filter_map(|locale| shown(Some(locale))));
            } else {
                columns.extend(shown(None));
            }
        }
        for column in overrides {
            let overridden: Vec<&mut SheetColumn> =
                columns.iter_mut().filter(|shown| shown.name == column.name).collect();
            let overridden = match overridden {
                shown if !shown.is_empty() => shown,
                _ if table.is_withheld(column.name) => continue,
                _ => {
                    columns.push(SheetColumn {
                        name: column.name,
                        locale: None,
                        label: Label::attribute(column.name).text(),
                        table: Format::Raw,
                        is_protected: true,
                        selected,
                        computed: None,
                        shown: None,
                        state: None,
                        format: None,
                        prefix: None,
                        suffix: None,
                        limit: None,
                        separator: None,
                    });
                    vec![columns.last_mut().expect("a column was pushed")]
                }
            };
            for shown in overridden {
                if let Some(label) = &column.label {
                    let label = label.text();
                    shown.label = match locales
                        .iter()
                        .find(|locale| Some(&locale.code) == shown.locale.as_ref())
                    {
                        Some(locale) => format!("{label} ({})", locale.label),
                        None => label,
                    };
                }
                shown.is_protected = column.is_protected;
                shown.state = column.state.as_ref().and_then(|state| state.of(options));
                shown.format = column.format.as_ref().and_then(|format| format.of(options));
                shown.prefix = column.prefix.as_ref().map(Label::text);
                shown.suffix = column.suffix.as_ref().map(Label::text);
                shown.limit = column.limit;
                shown.separator.clone_from(&column.separator);
            }
        }
        Self { columns }
    }

    pub(crate) fn select(mut self, names: Option<&[String]>) -> Result<Self, Option<String>> {
        match names {
            Some(names) => {
                if let Some(unknown) = names
                    .iter()
                    .find(|name| !self.columns.iter().any(|column| column.key() == **name))
                {
                    return Err(Some(unknown.clone()));
                }
                self.columns
                    .retain(|column| names.iter().any(|name| *name == column.key()));
            }
            None => self.columns.retain(|column| column.selected),
        }
        if self.columns.is_empty() { Err(None) } else { Ok(self) }
    }

    /// The names of the columns that the sheet reads, which name the relations whose values a row
    /// needs loaded: a translatable column's once, for all of its locales.
    pub fn names(&self) -> Vec<&'static str> {
        let mut names: Vec<&'static str> = Vec::new();
        for column in &self.columns {
            if !names.contains(&column.name) {
                names.push(column.name);
            }
        }
        names
    }

    /// Each translatable column's name with the locale whose value it writes.
    pub(crate) fn localized_columns(&self) -> Vec<(&'static str, String)> {
        self.columns
            .iter()
            .filter_map(|column| Some((column.name, column.locale.clone()?)))
            .collect()
    }

    pub(crate) fn to_schema(&self) -> Vec<schema::ExportColumn> {
        self.columns
            .iter()
            .map(|column| schema::ExportColumn {
                name: column.key().into_owned(),
                label: column.label.clone(),
                selected: column.selected,
            })
            .collect()
    }

    /// The cells of `record`, whose attributes and relation columns are in `attributes`.
    pub(crate) fn cells(&self, record: &ErasedRecord<'_>, attributes: &Value) -> Vec<Value> {
        let zone = i18n::timezone();
        self.columns
            .iter()
            .map(|column| {
                let computed = match (&column.state, &column.computed) {
                    (Some(state), _) => Some(state.call(record)),
                    (None, Some(computed)) => computed.state(record),
                    (None, None) => None,
                };
                let stored = &attributes[column.name];
                let value = match (&computed, &column.locale) {
                    (Some(computed), _) => computed,
                    (None, Some(locale)) => stored.get(locale).unwrap_or(&Value::Null),
                    (None, None) => stored,
                };
                let currency = column.shown.as_ref().and_then(|shown| shown.currency_of(record));
                let text = column.text(value, &zone, currency.as_deref());
                match value {
                    Value::Number(number) if number.to_string() == text => Value::Number(number.clone()),
                    _ => Value::String(text),
                }
            })
            .collect()
    }

    pub(crate) fn exported_columns(&self) -> Vec<ExportedColumn> {
        self.columns
            .iter()
            .map(|column| ExportedColumn {
                name: column.key().into_owned(),
                label: column.label.clone(),
                is_protected: column.is_protected,
                is_numeric: matches!(&column.table, Format::Text(text) if text.numeric.is_some()),
            })
            .collect()
    }
}

impl SheetColumn {
    // The name that the export's dialog and request give the column: a translatable column's locale follows its name,
    // as `summary_vi`.
    fn key(&self) -> Cow<'static, str> {
        match &self.locale {
            Some(locale) => Cow::Owned(format!("{}_{locale}", self.name)),
            None => Cow::Borrowed(self.name),
        }
    }

    fn text(&self, value: &Value, zone: &TimeZone, currency: Option<&str>) -> String {
        let separator = self.separator.as_deref().unwrap_or(SEPARATOR);
        let text = match &self.format {
            Some(format) => match (format(value), value) {
                (Some(text), _) => text,
                (None, Value::Array(items)) => {
                    let items = items
                        .iter()
                        .map(|item| format(item).unwrap_or_else(|| raw(item, separator)));
                    list_cell::join(items, separator)
                }
                (None, value) => raw(value, separator),
            },
            None => self.table.text(value, zone, separator, currency),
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

pub(crate) fn cell_text(cell: &Value) -> String {
    match cell {
        Value::String(text) => text.clone(),
        Value::Null => String::new(),
        cell => cell.to_string(),
    }
}

enum Format {
    Text(Box<schema::TextColumn>),
    Raw,
}

impl Format {
    fn of(column: &schema::Column) -> Option<Self> {
        match serde_json::to_value(column).and_then(serde_json::from_value::<BuiltinColumn>) {
            Ok(BuiltinColumn::TextColumn(text)) => Some(Self::Text(Box::new(text))),
            Ok(BuiltinColumn::ImageColumn(_) | BuiltinColumn::SparklineColumn(_)) => None,
            Ok(
                BuiltinColumn::IconColumn(_)
                | BuiltinColumn::ColorColumn(_)
                | BuiltinColumn::ToggleColumn(_)
                | BuiltinColumn::CheckboxColumn(_)
                | BuiltinColumn::SelectColumn(_)
                | BuiltinColumn::TextInputColumn(_)
                | BuiltinColumn::ProgressColumn(_),
            )
            | Err(_) => Some(Self::Raw),
        }
    }

    // An amount's currency is in the header, so that its cells stay numbers, unless each record has its own.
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

    fn text(&self, value: &Value, zone: &TimeZone, separator: &str, currency: Option<&str>) -> String {
        let Self::Text(column) = self else {
            return raw(value, separator);
        };
        let value = match (value, &column.default) {
            (Value::Null, Some(default)) => default,
            (value, _) => value,
        };
        match value {
            Value::Null => String::new(),
            Value::Array(items) if !list_cell::is_nested(items) => {
                let items = items
                    .iter()
                    .map(|item| Self::item(column, item, zone, separator, currency));
                list_cell::join(items, separator)
            }
            value => Self::item(column, value, zone, separator, currency),
        }
    }

    fn item(
        column: &schema::TextColumn,
        value: &Value,
        zone: &TimeZone,
        separator: &str,
        currency: Option<&str>,
    ) -> String {
        let numeric = column.numeric.as_ref();
        let minor = numeric.filter(|numeric| numeric.minor_units).and_then(|numeric| {
            let code = currency.or(numeric.currency.as_deref())?;
            Some(crate::codes::minor_units(code))
        });
        let divisor = match minor {
            Some(digits) => Some(10_f64.powi(digits.into())),
            None => numeric.and_then(|numeric| numeric.divide_by).map(f64::from),
        };
        let places = numeric.and_then(|numeric| numeric.decimal_places).or(minor);
        let divided = divisor.and_then(|by| {
            let amount = match value {
                Value::Number(number) => number.as_f64(),
                Value::String(text) => text.parse::<f64>().ok(),
                _ => None,
            }?;
            serde_json::Number::from_f64(amount / by).map(Value::Number)
        });
        let value = divided.as_ref().unwrap_or(value);
        let instant = || match value {
            Value::String(text) if column.format.is_some() => text.parse::<Timestamp>().ok(),
            _ => None,
        };
        let label = column.labels.iter().find(|label| label.value == *value);
        let text = match label {
            Some(label) => label.label.clone(),
            None => match (value, places) {
                (Value::Number(number), Some(places)) => fixed(number, places),
                (value, _) => match instant() {
                    Some(at) => at.display_with_offset(zone.to_offset(at)).to_string(),
                    None => raw(value, separator),
                },
            },
        };
        let text = match currency {
            Some(currency) if label.is_none() => format!("{text} {currency}"),
            _ => text,
        };
        let (prefix, suffix) = (column.prefix.as_deref(), column.suffix.as_deref());
        format!("{}{text}{}", prefix.unwrap_or_default(), suffix.unwrap_or_default())
    }
}

fn raw(value: &Value, separator: &str) -> String {
    match value {
        Value::Null => String::new(),
        Value::String(text) => text.clone(),
        Value::Array(items) if !list_cell::is_nested(items) => {
            list_cell::join(items.iter().map(|item| raw(item, separator)), separator)
        }
        value => value.to_string(),
    }
}

// Without a locale's separators, so that a spreadsheet reads it as a number.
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
    use std::borrow::Cow;

    use serde_json::json;

    use super::*;
    use crate::dialog_options::fixtures::{Loudness, chosen, loudness};
    use crate::entries::tests::record as erased;
    use crate::export::csv;
    use crate::model_column::fixtures::{Comment, Post, Tag};
    use crate::table::{IconColumn, ImageColumn, Table, TextColumn};

    fn sheet(table: Table<Post>, overrides: impl IntoExportColumns<Post>) -> Sheet {
        let overrides: Vec<Column> = overrides
            .into_export_columns()
            .into_iter()
            .map(|column| column.column)
            .collect();
        Sheet::new(&table.into(), &overrides, true, None)
    }

    fn header(sheet: &Sheet) -> String {
        let headers = sheet
            .columns
            .iter()
            .map(|column| (Cow::Borrowed(column.label.as_str()), column.is_protected));
        format!("{}{}", csv::BOM, csv::line(headers))
    }

    fn row(sheet: &Sheet, record: &Value) -> String {
        let cells = sheet.cells(&erased(&Post), record);
        csv::line(
            cells
                .iter()
                .zip(&sheet.columns)
                .map(|(cell, column)| (Cow::Owned(cell_text(cell)), column.is_protected)),
        )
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
        assert_eq!(header(&sheet), "\u{feff}Headline,Published,Shout\r\n");
        let record = json!({ "title": "Hello, world", "published": true, "body": "covers/a.png" });
        assert_eq!(row(&sheet, &record), "\"Hello, world\",true,HELLO\r\n");
    }

    #[test]
    fn an_amount_in_its_records_currency_is_followed_by_its_code() {
        let table =
            Table::<Post>::new().columns([TextColumn::new(Post::RATING).money_with(|_: &Post| "jpy".to_owned())]);
        let sheet = sheet(table, Vec::<ExportColumn<Post>>::new());
        assert_eq!(header(&sheet), "\u{feff}Rating\r\n");
        assert_eq!(row(&sheet, &json!({ "rating": 500 })), "500 JPY\r\n");
        assert_eq!(row(&sheet, &json!({ "rating": null })), "\r\n");
    }

    #[test]
    fn an_amount_in_minor_units_is_divided_by_its_own_currencys() {
        let cell = |currency: Option<&'static str>| {
            let own = move |_: &Post| currency.map(str::to_owned);
            let table = Table::<Post>::new().columns([TextColumn::new(Post::RATING).money_with(own).minor_units()]);
            row(
                &sheet(table, Vec::<ExportColumn<Post>>::new()),
                &json!({ "rating": 500 }),
            )
        };
        assert_eq!(cell(Some("USD")), "5.00 USD\r\n");
        assert_eq!(cell(Some("JPY")), "500 JPY\r\n");
        assert_eq!(cell(Some("KWD")), "0.500 KWD\r\n");
        assert_eq!(cell(None), "500\r\n");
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
        assert_eq!(header(&sheet), "\u{feff}Title,Views,Rating (VND),Tags,Created at\r\n");
        let record = json!({
            "title": "draft",
            "views": 1234,
            "rating": null,
            "tags": ["rust", "web"],
            "created_at": "2026-12-04T10:00:00Z",
        });
        assert_eq!(
            row(&sheet, &record),
            "Draft,~1234.00 views,0.5,\"rust, web\",2026-12-04T10:00:00+00:00\r\n"
        );
        let record = json!({ "title": "gone", "views": 2.5, "rating": 1500, "tags": [], "created_at": null });
        assert_eq!(row(&sheet, &record), "gone,~2.50 views,1500,,\r\n");
    }

    #[test]
    fn a_list_of_lists_is_json_in_every_language() {
        let cases: Value =
            serde_json::from_str(include_str!("../../../../conformance/vectors/list-cells.json")).unwrap();
        let cases = cases["nested"].as_array().unwrap();
        assert!(!cases.is_empty());
        let table =
            Table::<Post>::new().columns((TextColumn::new(Post::TAGS), IconColumn::new(Post::PUBLISHED).boolean()));
        let sheet = sheet(table, Vec::<ExportColumn<Post>>::new());
        for case in cases {
            for column in &sheet.columns {
                assert_eq!(column.text(&case["list"], &TimeZone::UTC, None), case["cell"]);
            }
        }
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
                .map(|column| column.text(&record[column.name], &hanoi, None))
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
        assert_eq!(header(&sheet), "\u{feff}'=Title,Body\r\n");
        let record = json!({ "title": "=1+1", "body": "=1+1" });
        assert_eq!(row(&sheet, &record), "'=1+1,=1+1\r\n");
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
        assert_eq!(header(&sheet), "\u{feff}Headline,Body\r\n");
    }

    #[test]
    fn a_column_writes_its_state_format_affixes_limit_and_separator() {
        let columns = (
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
        let mut columns: Vec<Column> = columns.into_iter().map(|column| column.column).collect();
        for column in &mut columns {
            column.name_relation(&keys());
        }
        let sheet = Sheet::new(&Table::<Post>::new().into(), &columns, true, None);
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
            sheet.cells(&erased(&Post), &record),
            [
                json!("A long..."),
                json!("12 k"),
                json!("#rust; web"),
                json!("2 comments"),
                json!(0)
            ]
        );
        assert_eq!(
            sheet.cells(&erased(&Post), &json!({ "comments_count": 0 }))[3],
            json!("0 comments")
        );
        assert_eq!(sheet.cells(&erased(&Post), &json!({ "tags__name": [] }))[2], json!(""));
    }

    #[test]
    fn a_column_reads_the_options_that_the_user_chose() {
        let columns = (
            ExportColumn::new(Post::TITLE).format_with_options(|title: String, options: &Loudness| options.of(&title)),
            ExportColumn::new(Post::BODY).state_with_options(|_: &Post, options: &Loudness| options.of("a body")),
        );
        let columns: Vec<Column> = columns
            .into_export_columns()
            .into_iter()
            .map(|column| column.column)
            .collect();
        let table = Table::<Post>::new().into();
        let cells = |loud| {
            let sheet = Sheet::new(&table, &columns, true, Some(&chosen(loud)));
            sheet.cells(&erased(&Post), &json!({ "title": "Hello", "body": "ignored" }))
        };
        assert_eq!(cells(true), [json!("HELLO"), json!("A BODY")]);
        assert_eq!(cells(false), [json!("Hello"), json!("a body")]);

        let [title, _] = columns.as_slice() else { unreachable!() };
        assert_eq!(title.options_problem(Some(&loudness())), None);
        assert!(title.options_problem(None).unwrap().contains("`options::<Loudness>`"));
    }

    #[test]
    fn a_choice_of_columns_keeps_them_in_the_sheets_order() {
        let table = Table::<Post>::new().columns((
            TextColumn::new(Post::TITLE),
            TextColumn::new(Post::VIEWS).toggleable_hidden_by_default(),
            TextColumn::new(Post::BODY),
        ));
        let table = TableSpec::from(table);
        let sheet = || Sheet::new(&table, &[], true, None);
        assert_eq!(sheet().select(None).unwrap().names(), ["title", "body"]);
        let chosen = ["body".to_owned(), "views".to_owned()];
        assert_eq!(sheet().select(Some(&chosen)).unwrap().names(), ["views", "body"]);
        assert_eq!(
            sheet().select(Some(&["secret".to_owned()])).err(),
            Some(Some("secret".to_owned()))
        );
        assert_eq!(sheet().select(Some(&[])).err(), Some(None));
        assert_eq!(Sheet::new(&table, &[], false, None).select(None).err(), Some(None));
        let offered: Vec<bool> = sheet().to_schema().iter().map(|column| column.selected).collect();
        assert_eq!(offered, [true, false, true]);
    }

    fn application() -> laravel::Application {
        laravel::Application::configure()
            .for_testing(env!("CARGO_MANIFEST_DIR"))
            .create()
    }

    // The content locales are the request's, which the panel's middleware gives it.
    #[laravel::test(app = application)]
    async fn a_translatable_column_writes_a_column_for_each_content_locale(_app: laravel::Application) {
        let locales = [("en", "English"), ("vi", "Vietnamese")].map(|(code, label)| translatable::ContentLocaleSpec {
            code: code.into(),
            label: label.into(),
        });
        translatable::share(&locales, None, None).await;
        let table = || {
            Table::<Post>::new().columns((
                TextColumn::new(Post::TITLE),
                TextColumn::new(Post::HEADLINE).translatable(),
            ))
        };
        let shown = sheet(table(), Vec::<ExportColumn<Post>>::new());
        assert_eq!(shown.names(), ["title", "headline"]);
        let names: Vec<String> = shown.to_schema().into_iter().map(|column| column.name).collect();
        assert_eq!(names, ["title", "headline_en", "headline_vi"]);
        assert_eq!(
            header(&shown),
            "\u{feff}Title,Headline (English),Headline (Vietnamese)\r\n"
        );
        let record = json!({ "title": "Linen", "headline": { "en": "Soft linen", "vi": null } });
        assert_eq!(row(&shown, &record), "Linen,Soft linen,\r\n");
        assert_eq!(row(&shown, &json!({ "title": "Jute", "headline": null })), "Jute,,\r\n");

        let chosen = shown.select(Some(&["headline_vi".to_owned()])).unwrap();
        assert_eq!(chosen.exported_columns()[0].name, "headline_vi");
        let relabelled = sheet(table(), [ExportColumn::new(Post::HEADLINE).label("Summary")]);
        assert_eq!(
            header(&relabelled),
            "\u{feff}Title,Summary (English),Summary (Vietnamese)\r\n"
        );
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
