//! The query builder: a filter of rules on the table's columns, which the user combines with "and"
//! and "or" blocks, as Filament's `QueryBuilder` does.

use std::marker::PhantomData;
use std::sync::Arc;

use laravel::time::civil::Date;
use serde::Serialize;
use serde_json::{Number, Value};

use super::date_filter::{End, Moments};
use super::select_filter::{decode, option_text};
use crate::form::{FormValue, relation_name};
use crate::i18n::Label;
use crate::model_column::{Boolean, DateTime as DateTimeValue, HasRelation, ModelColumn, Numeric, Searchable, Text};
use crate::schema::{self, QueryConstraintKind, QueryOperator, SelectOption};
use crate::table::{Constraint, Filter, FilterValue, MAX_SEARCH_LENGTH, TableFilter, filter};

/// The most rules that a query builder takes by default, Filament's limit, counting each
/// constraint's rule but not the "or" blocks.
pub const MAX_RULES: u32 = 100;

/// How deep a query builder's rules nest by default, Filament's limit: its own rules are at depth 1,
/// and each "or" block's groups one deeper.
pub const MAX_DEPTH: u32 = 5;

/// The suffix of an operator's name that keeps the records the operator doesn't, as in
/// `contains.inverse`.
const INVERSE: &str = ".inverse";

/// A filter of rules that the user builds from the table's constraints, joined by "and", with "or"
/// blocks whose groups are rules of their own:
///
/// ```ignore
/// QueryBuilder::new().constraints((
///     TextConstraint::new(Subscriber::email),
///     SelectConstraint::new(Subscriber::status).options(SubscriberStatus::options()),
///     DateConstraint::new(Subscriber::created_at).label("Subscribed"),
/// ))
/// ```
///
/// Each constraint takes a column of the table's model whose type its operators compare, so that a
/// `NumberConstraint` on a `String` column fails to compile. The query string carries the rules as
/// `filter[builder][..]`, keyed by position:
///
/// ```text
/// filter[builder][0][constraint]=email&filter[builder][0][operator]=ends_with&filter[builder][0][value]=@example.com
/// filter[builder][1][or][0][0][constraint]=status&filter[builder][1][or][0][0][operator]=is&filter[builder][1][or][0][0][value][]=pending
/// ```
///
/// A tree that names a constraint or an operator the builder doesn't offer, that holds a value its
/// operator can't read, more than [`MAX_RULES`] rules or nests deeper than [`MAX_DEPTH`], is
/// rejected as a whole: the list isn't filtered by it.
pub struct QueryBuilder<M> {
    filter: Filter,
    constraints: Vec<Arc<dyn BuilderConstraint<M>>>,
    max_rules: u32,
    max_depth: u32,
    model: PhantomData<fn() -> M>,
}

impl<M> std::fmt::Debug for QueryBuilder<M> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("QueryBuilder")
            .field("max_rules", &self.max_rules)
            .field("max_depth", &self.max_depth)
            .finish_non_exhaustive()
    }
}

impl<M: 'static> QueryBuilder<M> {
    /// A query builder without constraints, which reads `filter[builder]`.
    pub fn new() -> Self {
        Self {
            filter: Filter::columns("builder"),
            constraints: Vec::new(),
            max_rules: MAX_RULES,
            max_depth: MAX_DEPTH,
            model: PhantomData,
        }
    }

    /// Adds constraints after the ones the builder already has, which its rules may apply. Pass a
    /// tuple of up to 16 to mix constraint types, or an array or `Vec` of one type.
    ///
    /// # Panics
    ///
    /// When two constraints share a name.
    #[track_caller]
    pub fn constraints(mut self, constraints: impl IntoConstraints<M>) -> Self {
        for constraint in constraints.into_constraints() {
            let name = constraint.name();
            assert!(
                self.constraints.iter().all(|other| other.name() != name),
                "QueryBuilder `{}` has two constraints named `{name}`",
                self.filter.name()
            );
            self.constraints.push(Arc::from(constraint));
        }
        self
    }

    /// Lowers the most rules that the builder takes, [`MAX_RULES`] without it.
    ///
    /// # Panics
    ///
    /// When `rules` is 0 or more than [`MAX_RULES`].
    #[track_caller]
    pub fn max_rules(mut self, rules: u32) -> Self {
        assert!(
            (1..=MAX_RULES).contains(&rules),
            "a query builder takes from 1 to {MAX_RULES} rules"
        );
        self.max_rules = rules;
        self
    }

    /// Lowers how deep the builder's rules nest, [`MAX_DEPTH`] without it. A depth of 1 offers no
    /// "or" block.
    ///
    /// # Panics
    ///
    /// When `depth` is 0 or more than [`MAX_DEPTH`].
    #[track_caller]
    pub fn max_depth(mut self, depth: u32) -> Self {
        assert!(
            (1..=MAX_DEPTH).contains(&depth),
            "a query builder nests from 1 to {MAX_DEPTH} levels"
        );
        self.max_depth = depth;
        self
    }

    fn props(&self) -> schema::QueryBuilderProps {
        schema::QueryBuilderProps {
            constraints: self
                .constraints
                .iter()
                .map(|constraint| constraint.to_schema())
                .collect(),
            max_rules: self.max_rules,
            max_depth: self.max_depth,
        }
    }

    /// The rules of a group at `depth`, all of which must hold, counting each constraint's rule
    /// in `rules`. `None` rejects the tree.
    fn group(&self, value: &FilterValue, depth: u32, rules: &mut u32) -> Option<Vec<Constraint>> {
        if depth > self.max_depth {
            return None;
        }
        let mut constraints = Vec::new();
        for rule in positions(value)? {
            let fields = rule.fields()?;
            if let Some(or) = fields.get("or") {
                let groups = positions(or)?
                    .into_iter()
                    .map(|group| self.group(group, depth + 1, rules).map(Constraint::All))
                    .collect::<Option<Vec<_>>>()?;
                if !groups.is_empty() {
                    constraints.push(Constraint::Any(groups));
                }
                continue;
            }
            *rules += 1;
            if *rules > self.max_rules {
                return None;
            }
            let name = fields.get("constraint")?.as_str()?;
            let constraint = self.constraints.iter().find(|constraint| constraint.name() == name)?;
            let operator = fields.get("operator")?.as_str()?;
            let (operator, inverse) = match operator.strip_suffix(INVERSE) {
                Some(operator) => (operator, true),
                None => (operator, false),
            };
            let operator = constraint
                .operators()
                .iter()
                .copied()
                .find(|offered| offered.as_str() == operator)?;
            let applied = constraint.constraint(operator, fields.get("value"))?;
            constraints.push(match inverse {
                false => applied,
                true => inverted(applied),
            });
        }
        Some(constraints)
    }
}

/// The values of `value`'s fields, by their positions, which must all be whole numbers.
fn positions(value: &FilterValue) -> Option<Vec<&FilterValue>> {
    let mut entries = value
        .fields()?
        .iter()
        .map(|(key, value)| Some((key.parse::<u32>().ok()?, value)))
        .collect::<Option<Vec<_>>>()?;
    entries.sort_by_key(|(position, _)| *position);
    Some(entries.into_iter().map(|(_, value)| value).collect())
}

/// The constraint that keeps the records `constraint` doesn't: a column with a value inverts to one
/// without, a boolean's `true` to `false`, and anything else is negated.
fn inverted(constraint: Constraint) -> Constraint {
    match constraint {
        Constraint::IsNotNull(column) => Constraint::IsNull(column),
        Constraint::Not(constraint) => *constraint,
        Constraint::Equals(column, Value::Bool(value)) => Constraint::Equals(column, Value::Bool(!value)),
        constraint => Constraint::Not(Box::new(constraint)),
    }
}

impl<M> Clone for QueryBuilder<M> {
    fn clone(&self) -> Self {
        Self {
            filter: self.filter.clone(),
            constraints: self.constraints.clone(),
            max_rules: self.max_rules,
            max_depth: self.max_depth,
            model: PhantomData,
        }
    }
}

impl<M: 'static> Default for QueryBuilder<M> {
    fn default() -> Self {
        Self::new()
    }
}

filter!(QueryBuilder);

impl<M: 'static> TableFilter<M> for QueryBuilder<M> {
    fn to_schema(&self) -> schema::Filter {
        let mut schema = self.filter.to_schema("QueryBuilder");
        if let Ok(Value::Object(props)) = serde_json::to_value(self.props()) {
            schema.props.extend(props);
        }
        schema
    }

    fn filter(&self) -> &Filter {
        &self.filter
    }

    /// `false`: a tree of rules is the builder's own, which JSON Schema doesn't describe.
    fn json_schema(&self) -> schemars::Schema {
        schemars::Schema::from(false)
    }

    /// The rules' constraints, all of which must hold, or `None` for a tree that the builder
    /// rejects, or that holds no rule.
    fn constraint(&self, value: &FilterValue) -> Option<Constraint> {
        let constraints = self.group(value, 1, &mut 0)?;
        (!constraints.is_empty()).then_some(Constraint::All(constraints))
    }

    fn without_columns(&self, withheld: &dyn Fn(&str) -> bool) -> Option<Arc<dyn TableFilter<M>>> {
        self.constraints
            .iter()
            .any(|constraint| withheld(constraint.name()))
            .then(|| {
                let mut builder = self.clone();
                builder.constraints.retain(|constraint| !withheld(constraint.name()));
                Arc::new(builder) as Arc<dyn TableFilter<M>>
            })
    }
}

/// A constraint of a [`QueryBuilder`] on a `Table<M>`.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a query builder's constraint for `{M}`",
    label = "this constraint isn't bound to a column of `{M}`",
    note = "a query builder's constraints take its table's model's columns, as in `TextConstraint::new(Post::title)` in a `Table<Post>`"
)]
pub trait BuilderConstraint<M>: Send + Sync + 'static {
    /// The constraint's name in a rule's `constraint`.
    fn name(&self) -> &'static str;

    /// The operators that a rule may apply.
    fn operators(&self) -> &[QueryOperator];

    /// The constraint's schema.
    fn to_schema(&self) -> schema::QueryConstraint;

    /// What a rule of `operator`, one of the constraint's [`operators`](Self::operators), with
    /// `value` asks of the list query, or `None` for a value the operator can't read.
    fn constraint(&self, operator: QueryOperator, value: Option<&FilterValue>) -> Option<Constraint>;
}

/// What every constraint shares: the column or relation it constrains, its label and operators.
struct Base {
    column: &'static str,
    label: Option<Label>,
    kind: QueryConstraintKind,
    operators: Vec<QueryOperator>,
}

impl Base {
    fn new(column: &'static str, kind: QueryConstraintKind, operators: &[QueryOperator]) -> Self {
        Self {
            column,
            label: None,
            kind,
            operators: operators.to_vec(),
        }
    }

    fn to_schema(&self, options: Vec<SelectOption>) -> schema::QueryConstraint {
        schema::QueryConstraint {
            name: self.column.into(),
            label: self
                .label
                .as_ref()
                .map_or_else(|| crate::model_column::label_for(self.column), Label::text),
            kind: self.kind,
            operators: self.operators.clone(),
            options,
        }
    }

    /// Restricts the operators to `operators`, in their order.
    #[track_caller]
    fn restrict(&mut self, constraint: &str, operators: impl IntoIterator<Item = QueryOperator>) {
        let offered = std::mem::take(&mut self.operators);
        for operator in operators {
            assert!(
                offered.contains(&operator),
                "{constraint} `{}` can't offer `{}`: its column holds no null",
                self.column,
                operator.as_str()
            );
            if !self.operators.contains(&operator) {
                self.operators.push(operator);
            }
        }
        assert!(
            !self.operators.is_empty(),
            "{constraint} `{}` needs an operator",
            self.column
        );
    }

    fn nullable(&mut self) {
        if !self.operators.contains(&QueryOperator::IsFilled) {
            self.operators.push(QueryOperator::IsFilled);
        }
    }
}

/// Gives a constraint type the modifiers every constraint has, and its `BuilderConstraint`'s name
/// and operators. The type must be `$ty<M>` with a `base: Base` member.
macro_rules! constraint {
    ($ty:ident, $operator:ty) => {
        impl<M> $ty<M> {
            /// Sets what the builder calls the constraint, as words or a key of the application's
            /// [`Catalog`](crate::i18n::Catalog). It defaults to the column's name, as in "Created at".
            pub fn label(mut self, label: impl Into<Label>) -> Self {
                self.base.label = Some(label.into());
                self
            }

            /// Offers only `operators`, in their order, rather than every operator of the column.
            ///
            /// # Panics
            ///
            /// With no operator, or one that the column can't take, such as `IsFilled` on a column
            /// that holds no null.
            #[track_caller]
            pub fn operators(mut self, operators: impl IntoIterator<Item = $operator>) -> Self {
                self.base
                    .restrict(stringify!($ty), operators.into_iter().map(QueryOperator::from));
                self
            }
        }
    };
}

/// Defines a constraint's operators as a typed enum, which converts into the schema's.
macro_rules! operators {
    ($(#[$doc:meta])* $name:ident { $($(#[$variant_doc:meta])* $variant:ident),* $(,)? }) => {
        $(#[$doc])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum $name {
            $($(#[$variant_doc])* $variant,)*
        }

        impl From<$name> for QueryOperator {
            fn from(operator: $name) -> Self {
                match operator {
                    $($name::$variant => QueryOperator::$variant,)*
                }
            }
        }
    };
}

operators!(
    /// An operator of a [`TextConstraint`].
    TextOperator {
        /// The text contains the rule's text, ignoring case.
        Contains,
        /// The text starts with the rule's text, ignoring case.
        StartsWith,
        /// The text ends with the rule's text, ignoring case.
        EndsWith,
        /// The text equals the rule's.
        Equals,
        /// The column holds text, on a nullable column.
        IsFilled,
    }
);

operators!(
    /// An operator of a [`NumberConstraint`].
    NumberOperator {
        /// The number is at least the rule's.
        IsMin,
        /// The number is at most the rule's.
        IsMax,
        /// The number equals the rule's.
        Equals,
        /// The column holds a number, once the constraint is `nullable`.
        IsFilled,
    }
);

operators!(
    /// An operator of a [`DateConstraint`]. Its days are those of the panel's time zone on a
    /// timestamp column, and the column's own on a date or a date and time.
    DateOperator {
        /// The date is after the rule's day, `YYYY-MM-DD`.
        IsAfter,
        /// The date is before the rule's day.
        IsBefore,
        /// The date is on the rule's day.
        IsDate,
        /// The date is in the rule's month, `YYYY-MM`.
        IsMonth,
        /// The date is in the rule's year, `YYYY`.
        IsYear,
        /// The column holds a date, on a nullable column.
        IsFilled,
    }
);

/// A rule's text: its value, trimmed, unless empty or longer than a search.
fn text(value: Option<&FilterValue>) -> Option<String> {
    let text = value?.as_str()?.trim();
    (!text.is_empty() && text.chars().count() <= MAX_SEARCH_LENGTH).then(|| text.to_owned())
}

/// Text constraints on a `String` or `Option<String>` column: contains, starts with, ends with and
/// equals, ignoring case as the database's `like` does, and on a nullable column, is filled.
pub struct TextConstraint<M> {
    base: Base,
    model: PhantomData<fn() -> M>,
}

impl<M> std::fmt::Debug for TextConstraint<M> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("TextConstraint").finish_non_exhaustive()
    }
}

impl<M> TextConstraint<M> {
    /// The constraint on `column`.
    pub fn new<C>(column: C) -> Self
    where
        C: ModelColumn<M>,
        C::Value: Searchable + Text,
    {
        use QueryOperator::{Contains, EndsWith, Equals, StartsWith};
        let mut base = Base::new(
            column.name(),
            QueryConstraintKind::Text,
            &[Contains, StartsWith, EndsWith, Equals],
        );
        if <C::Value as Text>::NULLABLE {
            base.nullable();
        }
        Self {
            base,
            model: PhantomData,
        }
    }
}

constraint!(TextConstraint, TextOperator);

impl<M: 'static> BuilderConstraint<M> for TextConstraint<M> {
    fn name(&self) -> &'static str {
        self.base.column
    }

    fn operators(&self) -> &[QueryOperator] {
        &self.base.operators
    }

    fn to_schema(&self) -> schema::QueryConstraint {
        self.base.to_schema(Vec::new())
    }

    fn constraint(&self, operator: QueryOperator, value: Option<&FilterValue>) -> Option<Constraint> {
        let column = self.base.column;
        Some(match operator {
            QueryOperator::Contains => Constraint::Contains(column, text(value)?),
            QueryOperator::StartsWith => Constraint::StartsWith(column, text(value)?),
            QueryOperator::EndsWith => Constraint::EndsWith(column, text(value)?),
            QueryOperator::Equals => Constraint::Equals(column, Value::String(text(value)?)),
            QueryOperator::IsFilled => Constraint::IsNotNull(column),
            _ => return None,
        })
    }
}

/// Number constraints on an integer, float or `Decimal` column: at least, at most and equals, and
/// once [`nullable`](Self::nullable), is filled.
pub struct NumberConstraint<M> {
    base: Base,
    model: PhantomData<fn() -> M>,
}

impl<M> std::fmt::Debug for NumberConstraint<M> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("NumberConstraint").finish_non_exhaustive()
    }
}

impl<M> NumberConstraint<M> {
    /// The constraint on `column`.
    pub fn new<C>(column: C) -> Self
    where
        C: ModelColumn<M>,
        C::Value: Numeric,
    {
        use QueryOperator::{Equals, IsMax, IsMin};
        Self {
            base: Base::new(column.name(), QueryConstraintKind::Number, &[IsMin, IsMax, Equals]),
            model: PhantomData,
        }
    }

    /// Offers `IsFilled`, for a column that takes null.
    pub fn nullable(mut self) -> Self {
        self.base.nullable();
        self
    }
}

constraint!(NumberConstraint, NumberOperator);

/// A rule's number, whole when it has no fraction.
fn number(value: Option<&FilterValue>) -> Option<Value> {
    let number: f64 = value?
        .as_str()?
        .trim()
        .parse()
        .ok()
        .filter(|number: &f64| number.is_finite())?;
    let whole = (number.fract() == 0.0 && number.abs() < 2f64.powi(53)).then_some(number as i64);
    Some(match whole {
        Some(whole) => Value::Number(whole.into()),
        None => Value::Number(Number::from_f64(number)?),
    })
}

impl<M: 'static> BuilderConstraint<M> for NumberConstraint<M> {
    fn name(&self) -> &'static str {
        self.base.column
    }

    fn operators(&self) -> &[QueryOperator] {
        &self.base.operators
    }

    fn to_schema(&self) -> schema::QueryConstraint {
        self.base.to_schema(Vec::new())
    }

    fn constraint(&self, operator: QueryOperator, value: Option<&FilterValue>) -> Option<Constraint> {
        let column = self.base.column;
        Some(match operator {
            QueryOperator::IsMin => Constraint::Gte(column, number(value)?),
            QueryOperator::IsMax => Constraint::Lte(column, number(value)?),
            QueryOperator::Equals => Constraint::Equals(column, number(value)?),
            QueryOperator::IsFilled => Constraint::IsNotNull(column),
            _ => return None,
        })
    }
}

/// Date constraints on a timestamp, date, or date and time column, by days: after, before, on a
/// day, in a month and in a year, and on a nullable column, is filled.
pub struct DateConstraint<M> {
    base: Base,
    moments: Moments,
    model: PhantomData<fn() -> M>,
}

impl<M> std::fmt::Debug for DateConstraint<M> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("DateConstraint").finish_non_exhaustive()
    }
}

impl<M> DateConstraint<M> {
    /// The constraint on `column`.
    pub fn new<C>(column: C) -> Self
    where
        C: ModelColumn<M>,
        C::Value: DateTimeValue,
    {
        use QueryOperator::{IsAfter, IsBefore, IsDate, IsMonth, IsYear};
        let mut base = Base::new(
            column.name(),
            QueryConstraintKind::Date,
            &[IsAfter, IsBefore, IsDate, IsMonth, IsYear],
        );
        if <C::Value as DateTimeValue>::NULLABLE {
            base.nullable();
        }
        Self {
            base,
            moments: Moments::of::<C::Value>(),
            model: PhantomData,
        }
    }

    /// The constraint that the column lies within the days from `from` to `until`.
    fn days(&self, from: Date, until: Date) -> Option<Constraint> {
        Some(Constraint::Between(
            self.base.column,
            self.moments.first(End::Day(from))?,
            self.moments.last(End::Day(until))?,
        ))
    }
}

constraint!(DateConstraint, DateOperator);

/// A rule's day, `YYYY-MM-DD`.
fn day(value: Option<&FilterValue>) -> Option<Date> {
    value?.as_str()?.trim().parse().ok()
}

impl<M: 'static> BuilderConstraint<M> for DateConstraint<M> {
    fn name(&self) -> &'static str {
        self.base.column
    }

    fn operators(&self) -> &[QueryOperator] {
        &self.base.operators
    }

    fn to_schema(&self) -> schema::QueryConstraint {
        self.base.to_schema(Vec::new())
    }

    fn constraint(&self, operator: QueryOperator, value: Option<&FilterValue>) -> Option<Constraint> {
        let column = self.base.column;
        match operator {
            QueryOperator::IsAfter => Some(Constraint::Gt(column, self.moments.last(End::Day(day(value)?))?)),
            QueryOperator::IsBefore => Some(Constraint::Lt(column, self.moments.first(End::Day(day(value)?))?)),
            QueryOperator::IsDate => {
                let day = day(value)?;
                self.days(day, day)
            }
            QueryOperator::IsMonth => {
                let (year, month) = value?.as_str()?.trim().split_once('-')?;
                let first = Date::new(year.parse().ok()?, month.parse().ok()?, 1).ok()?;
                self.days(first, first.last_of_month())
            }
            QueryOperator::IsYear => {
                let year = value?.as_str()?.trim().parse().ok()?;
                self.days(Date::new(year, 1, 1).ok()?, Date::new(year, 12, 31).ok()?)
            }
            QueryOperator::IsFilled => Some(Constraint::IsNotNull(column)),
            _ => None,
        }
    }
}

/// A constraint on a `bool` column, which is true, or with its inverse, false.
pub struct BooleanConstraint<M> {
    base: Base,
    model: PhantomData<fn() -> M>,
}

impl<M> std::fmt::Debug for BooleanConstraint<M> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("BooleanConstraint").finish_non_exhaustive()
    }
}

impl<M> BooleanConstraint<M> {
    /// The constraint on `column`.
    pub fn new<C>(column: C) -> Self
    where
        C: ModelColumn<M>,
        C::Value: Boolean,
    {
        Self {
            base: Base::new(column.name(), QueryConstraintKind::Boolean, &[QueryOperator::IsTrue]),
            model: PhantomData,
        }
    }

    /// Sets what the builder calls the constraint, as words or a key of the application's
    /// [`Catalog`](crate::i18n::Catalog). It defaults to the column's name, as in "Published".
    pub fn label(mut self, label: impl Into<Label>) -> Self {
        self.base.label = Some(label.into());
        self
    }
}

impl<M: 'static> BuilderConstraint<M> for BooleanConstraint<M> {
    fn name(&self) -> &'static str {
        self.base.column
    }

    fn operators(&self) -> &[QueryOperator] {
        &self.base.operators
    }

    fn to_schema(&self) -> schema::QueryConstraint {
        self.base.to_schema(Vec::new())
    }

    fn constraint(&self, operator: QueryOperator, _value: Option<&FilterValue>) -> Option<Constraint> {
        (operator == QueryOperator::IsTrue).then(|| Constraint::Equals(self.base.column, Value::Bool(true)))
    }
}

/// A constraint that the column holds one of the rule's choices, on the columns that a
/// [`SelectFilter`](crate::table::SelectFilter) takes, and once [`nullable`](Self::nullable), that
/// it holds any.
pub struct SelectConstraint<M> {
    base: Base,
    decode: fn(&str) -> Option<Value>,
    options: Vec<SelectOption>,
    model: PhantomData<fn() -> M>,
}

impl<M> std::fmt::Debug for SelectConstraint<M> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("SelectConstraint").finish_non_exhaustive()
    }
}

impl<M> SelectConstraint<M> {
    /// The constraint on `column`, which [`options`](Self::options) gives its choices.
    pub fn new<C>(column: C) -> Self
    where
        C: ModelColumn<M>,
        C::Value: FormValue,
        <C::Value as FormValue>::Input: Serialize,
    {
        Self {
            base: Base::new(column.name(), QueryConstraintKind::Select, &[QueryOperator::Is]),
            decode: decode::<C::Value>,
            options: Vec::new(),
            model: PhantomData,
        }
    }

    /// Sets the choices, as `(value, label)` pairs in the order they are shown. Only these values
    /// constrain the list.
    ///
    /// # Panics
    ///
    /// When a value isn't text, a number or a boolean.
    #[track_caller]
    pub fn options<V: Serialize, L: Into<String>>(mut self, options: impl IntoIterator<Item = (V, L)>) -> Self {
        self.options = options
            .into_iter()
            .map(|(value, label)| {
                let value = serde_json::to_value(value)
                    .ok()
                    .and_then(|value| option_text(&value))
                    .unwrap_or_else(|| panic!("SelectConstraint `{}`'s options are text or numbers", self.base.column));
                SelectOption {
                    value,
                    label: label.into(),
                    ..SelectOption::default()
                }
            })
            .collect();
        self
    }

    /// Sets what the builder calls the constraint, as words or a key of the application's
    /// [`Catalog`](crate::i18n::Catalog). It defaults to the column's name, as in "Status".
    pub fn label(mut self, label: impl Into<Label>) -> Self {
        self.base.label = Some(label.into());
        self
    }

    /// Offers `IsFilled`, for a column that takes null.
    pub fn nullable(mut self) -> Self {
        self.base.nullable();
        self
    }
}

impl<M: 'static> BuilderConstraint<M> for SelectConstraint<M> {
    fn name(&self) -> &'static str {
        self.base.column
    }

    fn operators(&self) -> &[QueryOperator] {
        &self.base.operators
    }

    fn to_schema(&self) -> schema::QueryConstraint {
        self.base.to_schema(self.options.clone())
    }

    /// A rule of `Is` keeps the records equal to one of its values, each of which must be one of the
    /// options and decode as the column's type.
    fn constraint(&self, operator: QueryOperator, value: Option<&FilterValue>) -> Option<Constraint> {
        let column = self.base.column;
        match operator {
            QueryOperator::Is => {
                let values = value?
                    .values()
                    .iter()
                    .map(|value| {
                        self.options
                            .iter()
                            .any(|option| option.value == *value)
                            .then(|| (self.decode)(value))
                            .flatten()
                    })
                    .collect::<Option<Vec<_>>>()?;
                (!values.is_empty()).then_some(Constraint::In(column, values))
            }
            QueryOperator::IsFilled => Some(Constraint::IsNotNull(column)),
            _ => None,
        }
    }
}

/// A constraint on a relation of the table's model, such as `Post::comments`, which relates a
/// record, or with its inverse, none.
pub struct RelationshipConstraint<M> {
    base: Base,
    model: PhantomData<fn() -> M>,
}

impl<M> std::fmt::Debug for RelationshipConstraint<M> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("RelationshipConstraint").finish_non_exhaustive()
    }
}

impl<M> RelationshipConstraint<M> {
    /// The constraint on `relation`, written as a path, from which `#[halogen::resource]` reads the
    /// relation's name.
    pub fn new<R, Q>(_relation: R) -> Self
    where
        R: Fn(&M) -> Q + 'static,
        M: HasRelation<R>,
    {
        Self {
            base: Base::new(
                relation_name::<R>(),
                QueryConstraintKind::Relationship,
                &[QueryOperator::IsFilled],
            ),
            model: PhantomData,
        }
    }

    /// Sets what the builder calls the constraint, as words or a key of the application's
    /// [`Catalog`](crate::i18n::Catalog). It defaults to the relation's name, as in "Comments".
    pub fn label(mut self, label: impl Into<Label>) -> Self {
        self.base.label = Some(label.into());
        self
    }
}

impl<M: 'static> BuilderConstraint<M> for RelationshipConstraint<M> {
    fn name(&self) -> &'static str {
        self.base.column
    }

    fn operators(&self) -> &[QueryOperator] {
        &self.base.operators
    }

    fn to_schema(&self) -> schema::QueryConstraint {
        self.base.to_schema(Vec::new())
    }

    fn constraint(&self, operator: QueryOperator, _value: Option<&FilterValue>) -> Option<Constraint> {
        (operator == QueryOperator::IsFilled)
            .then(|| Constraint::Not(Box::new(Constraint::Unrelated(self.base.column))))
    }
}

/// Constraints that [`QueryBuilder::constraints`] accepts: a tuple of up to 16 constraints, or an
/// array or `Vec` of one constraint type.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a list of query builder constraints for this model",
    label = "expected a tuple, array or `Vec` of constraints bound to this table's model",
    note = "write the constraints as a tuple to mix types: `(TextConstraint::new(Post::title), DateConstraint::new(Post::created_at))`",
    note = "a tuple holds up to 16 constraints: call `.constraints(..)` again with the rest"
)]
pub trait IntoConstraints<M> {
    /// The constraints, boxed.
    fn into_constraints(self) -> Vec<Box<dyn BuilderConstraint<M>>>;
}

impl<M: 'static, C: BuilderConstraint<M>, const N: usize> IntoConstraints<M> for [C; N] {
    fn into_constraints(self) -> Vec<Box<dyn BuilderConstraint<M>>> {
        Vec::from(self).into_constraints()
    }
}

impl<M: 'static, C: BuilderConstraint<M>> IntoConstraints<M> for Vec<C> {
    fn into_constraints(self) -> Vec<Box<dyn BuilderConstraint<M>>> {
        self.into_iter()
            .map(|constraint| Box::new(constraint) as Box<dyn BuilderConstraint<M>>)
            .collect()
    }
}

macro_rules! tuple_constraints {
    ($($c:ident),+) => {
        impl<M: 'static, $($c: BuilderConstraint<M>),+> IntoConstraints<M> for ($($c,)+) {
            #[allow(non_snake_case)]
            fn into_constraints(self) -> Vec<Box<dyn BuilderConstraint<M>>> {
                let ($($c,)+) = self;
                vec![$(Box::new($c) as Box<dyn BuilderConstraint<M>>),+]
            }
        }
    };
}

tuple_constraints!(C1);
tuple_constraints!(C1, C2);
tuple_constraints!(C1, C2, C3);
tuple_constraints!(C1, C2, C3, C4);
tuple_constraints!(C1, C2, C3, C4, C5);
tuple_constraints!(C1, C2, C3, C4, C5, C6);
tuple_constraints!(C1, C2, C3, C4, C5, C6, C7);
tuple_constraints!(C1, C2, C3, C4, C5, C6, C7, C8);
tuple_constraints!(C1, C2, C3, C4, C5, C6, C7, C8, C9);
tuple_constraints!(C1, C2, C3, C4, C5, C6, C7, C8, C9, C10);
tuple_constraints!(C1, C2, C3, C4, C5, C6, C7, C8, C9, C10, C11);
tuple_constraints!(C1, C2, C3, C4, C5, C6, C7, C8, C9, C10, C11, C12);
tuple_constraints!(C1, C2, C3, C4, C5, C6, C7, C8, C9, C10, C11, C12, C13);
tuple_constraints!(C1, C2, C3, C4, C5, C6, C7, C8, C9, C10, C11, C12, C13, C14);
tuple_constraints!(C1, C2, C3, C4, C5, C6, C7, C8, C9, C10, C11, C12, C13, C14, C15);
tuple_constraints!(C1, C2, C3, C4, C5, C6, C7, C8, C9, C10, C11, C12, C13, C14, C15, C16);

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use serde_json::json;

    use super::*;
    use crate::model_column::fixtures::Post;
    use crate::table::read_filter_key;

    fn builder() -> QueryBuilder<Post> {
        QueryBuilder::new().constraints((
            TextConstraint::new(Post::TITLE),
            TextConstraint::new(Post::BODY).operators([TextOperator::Contains, TextOperator::IsFilled]),
            NumberConstraint::new(Post::VIEWS),
            DateConstraint::new(Post::EXPIRES_ON),
            BooleanConstraint::new(Post::PUBLISHED),
            SelectConstraint::new(Post::ID)
                .options([(1, "One"), (2, "Two")])
                .label("Post"),
            RelationshipConstraint::new(Post::comments),
        ))
    }

    /// The builder's value that `query`, a query string of `filter[builder][..]` keys, sets.
    fn rules(query: &str) -> FilterValue {
        let mut filters = BTreeMap::new();
        for (key, value) in form_urlencoded::parse(query.as_bytes()) {
            read_filter_key(&mut filters, key.strip_prefix("filter").unwrap(), &value);
        }
        filters.remove("builder").unwrap_or(FilterValue::Many(Vec::new()))
    }

    #[test]
    #[should_panic(expected = "QueryBuilder `builder` has two constraints named `views`")]
    fn constraint_names_are_unique() {
        let _ = QueryBuilder::<Post>::new()
            .constraints((NumberConstraint::new(Post::VIEWS), SelectConstraint::new(Post::VIEWS)));
    }

    #[test]
    fn the_schema_lists_the_constraints_and_their_operators() {
        let schema = serde_json::to_value(builder().label("Segment").to_schema()).unwrap();
        assert_eq!(schema["component"], json!("QueryBuilder"));
        assert_eq!(schema["name"], json!("builder"));
        assert_eq!((&schema["maxRules"], &schema["maxDepth"]), (&json!(100), &json!(5)));
        let constraints = &schema["constraints"];
        assert_eq!(
            constraints[0],
            json!({
                "name": "title",
                "label": "Title",
                "kind": "text",
                "operators": ["contains", "starts_with", "ends_with", "equals"],
            })
        );
        assert_eq!(constraints[1]["operators"], json!(["contains", "is_filled"]));
        assert_eq!(
            constraints[3]["operators"],
            json!(["is_after", "is_before", "is_date", "is_month", "is_year", "is_filled"])
        );
        assert_eq!(
            constraints[5]["options"],
            json!([{ "value": "1", "label": "One" }, { "value": "2", "label": "Two" }])
        );
        assert_eq!(constraints[6]["kind"], json!("relationship"));
    }

    #[test]
    #[should_panic(expected = "TextConstraint `title` can't offer `is_filled`: its column holds no null")]
    fn a_column_without_null_isnt_filled() {
        let _ = TextConstraint::<Post>::new(Post::TITLE).operators([TextOperator::IsFilled]);
    }

    #[test]
    fn rules_compile_to_condition_groups() {
        let value = rules(
            "filter[builder][1][constraint]=views&filter[builder][1][operator]=is_min&filter[builder][1][value]=10\
             &filter[builder][0][constraint]=title&filter[builder][0][operator]=contains.inverse&filter[builder][0][value]=%20draft%20\
             &filter[builder][2][or][0][0][constraint]=published&filter[builder][2][or][0][0][operator]=is_true\
             &filter[builder][2][or][1][0][constraint]=expires_on&filter[builder][2][or][1][0][operator]=is_month&filter[builder][2][or][1][0][value]=2026-02\
             &filter[builder][2][or][1][1][constraint]=comments&filter[builder][2][or][1][1][operator]=is_filled.inverse",
        );
        assert_eq!(
            builder().constraint(&value),
            Some(Constraint::All(vec![
                Constraint::Not(Box::new(Constraint::Contains("title", "draft".into()))),
                Constraint::Gte("views", json!(10)),
                Constraint::Any(vec![
                    Constraint::All(vec![Constraint::Equals("published", json!(true))]),
                    Constraint::All(vec![
                        Constraint::Between("expires_on", json!("2026-02-01"), json!("2026-02-28")),
                        Constraint::Unrelated("comments"),
                    ]),
                ]),
            ]))
        );
    }

    #[test]
    fn each_operator_reads_its_value() {
        let one = |constraint: &str, operator: &str, value: &str| {
            builder().constraint(&rules(&format!(
                "filter[builder][0][constraint]={constraint}&filter[builder][0][operator]={operator}&filter[builder][0][value]={value}"
            )))
        };
        let only = |constraint: Constraint| Some(Constraint::All(vec![constraint]));
        assert_eq!(
            one("views", "equals", "2.5"),
            only(Constraint::Equals("views", json!(2.5)))
        );
        assert_eq!(one("views", "is_max", "x"), None);
        assert_eq!(
            one("published", "is_true.inverse", ""),
            only(Constraint::Equals("published", json!(false)))
        );
        assert_eq!(one("body", "is_filled", ""), only(Constraint::IsNotNull("body")));
        assert_eq!(one("body", "is_filled.inverse", ""), only(Constraint::IsNull("body")));
        assert_eq!(one("body", "equals", "x"), None, "the body offers no equals");
        assert_eq!(one("title", "contains", "%20"), None, "a rule needs text");
        assert_eq!(
            one("expires_on", "is_after", "2026-01-31"),
            only(Constraint::Gt("expires_on", json!("2026-01-31")))
        );
        assert_eq!(
            one("expires_on", "is_year", "2026"),
            only(Constraint::Between(
                "expires_on",
                json!("2026-01-01"),
                json!("2026-12-31")
            ))
        );
        assert_eq!(one("expires_on", "is_month", "2026-13"), None);
        assert_eq!(
            builder().constraint(&rules(
                "filter[builder][0][constraint]=id&filter[builder][0][operator]=is&filter[builder][0][value][]=1&filter[builder][0][value][]=2"
            )),
            only(Constraint::In("id", vec![json!(1), json!(2)]))
        );
    }

    #[test]
    fn a_select_rule_takes_only_its_options() {
        let builder = QueryBuilder::<Post>::new()
            .constraints((SelectConstraint::new(Post::VIEWS).options([(1, "One"), (2, "Two")]),));
        let rule = |values: &str| {
            builder.constraint(&rules(&format!(
                "filter[builder][0][constraint]=views&filter[builder][0][operator]=is{values}"
            )))
        };
        assert_eq!(
            rule("&filter[builder][0][value][]=1&filter[builder][0][value][]=2"),
            Some(Constraint::All(vec![Constraint::In("views", vec![json!(1), json!(2)])]))
        );
        assert_eq!(
            rule("&filter[builder][0][value][]=1&filter[builder][0][value][]=3"),
            None
        );
        assert_eq!(rule(""), None);
    }

    #[test]
    fn a_tree_with_an_unlisted_constraint_or_operator_is_rejected_whole() {
        for query in [
            "filter[builder][0][constraint]=secret&filter[builder][0][operator]=contains&filter[builder][0][value]=x",
            "filter[builder][0][constraint]=title&filter[builder][0][operator]=is_min&filter[builder][0][value]=1",
            "filter[builder][0][constraint]=title&filter[builder][0][operator]=contains&filter[builder][0][value]=x&filter[builder][x][constraint]=title",
            "filter[builder]=x",
        ] {
            assert_eq!(builder().constraint(&rules(query)), None, "{query}");
        }
    }

    #[test]
    fn a_tree_past_the_limits_is_rejected() {
        let rule = |prefix: &str, index: u32| {
            format!("{prefix}[{index}][constraint]=published&{prefix}[{index}][operator]=is_true&")
        };
        let hundred: String = (0..100).map(|index| rule("filter[builder]", index)).collect();
        assert!(builder().constraint(&rules(&hundred)).is_some());
        let more: String = (0..101).map(|index| rule("filter[builder]", index)).collect();
        assert_eq!(builder().constraint(&rules(&more)), None);
        assert_eq!(builder().max_rules(2).constraint(&rules(&hundred)), None);

        let nested = |depth: u32| {
            let prefix = (1..depth).fold("filter[builder]".to_owned(), |prefix, _| format!("{prefix}[0][or][0]"));
            rules(&rule(&prefix, 0))
        };
        assert!(builder().constraint(&nested(5)).is_some());
        assert_eq!(builder().constraint(&nested(6)), None);
        assert_eq!(builder().max_depth(1).constraint(&nested(2)), None);
    }

    #[test]
    fn a_withheld_column_loses_its_constraint() {
        let title = rules(
            "filter[builder][0][constraint]=title&filter[builder][0][operator]=contains&filter[builder][0][value]=x",
        );
        assert!(builder().without_columns(&|_| false).is_none());
        let narrowed = builder().without_columns(&|name| name == "title").unwrap();
        let schema = serde_json::to_value(narrowed.to_schema()).unwrap();
        assert_eq!(schema["constraints"][0]["name"], json!("body"));
        assert_eq!(narrowed.constraint(&title), None);
        assert!(builder().constraint(&title).is_some());
    }
}
