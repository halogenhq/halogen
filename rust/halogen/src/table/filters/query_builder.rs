use std::any::TypeId;
use std::marker::PhantomData;
use std::sync::Arc;

use laravel::time::civil::Date;
use serde::Serialize;
use serde_json::{Number, Value};

use super::date_filter::{End, Moments};
use super::select_filter::{decode, option_text};
use crate::form::{FormValue, relation_name};
use crate::i18n::{KeyLabels, Label};
use crate::model_column::{Boolean, DateTime as DateTimeValue, HasRelation, ModelColumn, Numeric, Searchable, Text};
use crate::schema::{self, QueryConstraintKind, QueryOperator, SelectOption};
use crate::table::{Constraint, Filter, FilterSpec, FilterValue, MAX_SEARCH_LENGTH, TableFilter, filter};

/// The most rules that a query builder takes by default, Filament's limit, counting each
/// constraint's rule but not the "or" blocks.
pub const MAX_RULES: u32 = 100;

/// How deep a query builder's rules nest by default, Filament's limit: its own rules are at depth 1,
/// and each "or" block's groups one deeper.
pub const MAX_DEPTH: u32 = 5;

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
    spec: QueryBuilderSpec,
    model: PhantomData<fn() -> M>,
}

#[derive(Clone)]
struct QueryBuilderSpec {
    filter: Filter,
    constraints: Vec<Arc<dyn ConstraintSpec>>,
    max_rules: u32,
    max_depth: u32,
}

impl<M> std::fmt::Debug for QueryBuilder<M> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("QueryBuilder")
            .field("max_rules", &self.spec.max_rules)
            .field("max_depth", &self.spec.max_depth)
            .finish_non_exhaustive()
    }
}

impl<M: 'static> QueryBuilder<M> {
    /// A query builder without constraints, which reads `filter[builder]`.
    pub fn new() -> Self {
        Self {
            spec: QueryBuilderSpec {
                filter: Filter::columns("builder"),
                constraints: Vec::new(),
                max_rules: MAX_RULES,
                max_depth: MAX_DEPTH,
            },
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
                self.spec.constraints.iter().all(|other| other.name() != name),
                "QueryBuilder `{}` has two constraints named `{name}`",
                self.spec.filter.name()
            );
            self.spec.constraints.push(Arc::from(constraint));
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
        self.spec.max_rules = rules;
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
        self.spec.max_depth = depth;
        self
    }
}

impl QueryBuilderSpec {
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
                true if keeps_null(operator) => {
                    Constraint::Any(vec![Constraint::IsNull(constraint.name()), inverted(applied)])
                }
                true => inverted(applied),
            });
        }
        Some(constraints)
    }
}

fn positions(value: &FilterValue) -> Option<Vec<&FilterValue>> {
    let mut entries = value
        .fields()?
        .iter()
        .map(|(key, value)| Some((key.parse::<u32>().ok()?, value)))
        .collect::<Option<Vec<_>>>()?;
    entries.sort_by_key(|(position, _)| *position);
    Some(entries.into_iter().map(|(_, value)| value).collect())
}

// Whether the operator's inverse keeps the records without a value: they aren't the value either, but they are neither
// below nor above a bound.
fn keeps_null(operator: QueryOperator) -> bool {
    use QueryOperator::{Contains, EndsWith, Equals, Is, StartsWith};
    matches!(operator, Contains | StartsWith | EndsWith | Equals | Is)
}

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
            spec: self.spec.clone(),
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

impl FilterSpec for QueryBuilderSpec {
    fn to_schema(&self) -> schema::Filter {
        schema::QueryBuilder {
            filter: self.filter.base(),
            props: self.props(),
        }
        .into()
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

    fn without_columns(&self, withheld: &dyn Fn(&str) -> bool) -> Option<Arc<dyn FilterSpec>> {
        self.constraints
            .iter()
            .any(|constraint| withheld(constraint.name()))
            .then(|| {
                let mut builder = self.clone();
                builder.constraints.retain(|constraint| !withheld(constraint.name()));
                Arc::new(builder) as Arc<dyn FilterSpec>
            })
    }
}

impl<M: 'static> TableFilter<M> for QueryBuilder<M> {
    fn into_spec(self: Box<Self>) -> Box<dyn FilterSpec> {
        Box::new(self.spec)
    }
}

/// A constraint of a [`QueryBuilder`] on a `Table<M>`.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a query builder's constraint for `{M}`",
    label = "this constraint isn't bound to a column of `{M}`",
    note = "a query builder's constraints take its table's model's columns, as in `TextConstraint::new(Post::title)` \
            in a `Table<Post>`"
)]
pub trait BuilderConstraint<M>: Send + Sync + 'static {
    /// The constraint without its model, as the panel reads it.
    fn into_spec(self: Box<Self>) -> Box<dyn ConstraintSpec>;
}

/// What the panel reads of a query builder's constraint.
pub trait ConstraintSpec: Send + Sync + 'static {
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
                .map_or_else(|| Label::attribute(self.column).text(), Label::text),
            kind: self.kind,
            operators: self.operators.clone(),
            options,
        }
    }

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

// The type must be `$ty<M>` whose `spec` has a `base: Base` member.
macro_rules! constraint {
    ($ty:ident, $operator:ty) => {
        impl<M> $ty<M> {
            /// Sets what the builder calls the constraint. It defaults to the column's name, as in "Created at".
            pub fn label(mut self, label: impl Into<Label>) -> Self {
                self.spec.base.label = Some(label.into());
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
                self.spec
                    .base
                    .restrict(stringify!($ty), operators.into_iter().map(QueryOperator::from));
                self
            }
        }
    };
}

macro_rules! operators {
    ($(#[$doc:meta])* $name:ident { $($(#[$variant_doc:meta])* $variant:ident),* $(,)? }) => {
        $(#[$doc])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        #[non_exhaustive]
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
        /// The date is in the days of the rule's [`DateRange`](crate::table::DateRange), such as `last_7_days`.
        IsRange,
        /// The column holds a date, on a nullable column.
        IsFilled,
    }
);

fn text(value: Option<&FilterValue>) -> Option<String> {
    let text = value?.as_str()?.trim();
    (!text.is_empty() && text.chars().count() <= MAX_SEARCH_LENGTH).then(|| text.to_owned())
}

/// Text constraints on a `String` or `Option<String>` column: contains, starts with, ends with and
/// equals, ignoring case as the database's `like` does, and on a nullable column, is filled.
pub struct TextConstraint<M> {
    spec: TextConstraintSpec,
    model: PhantomData<fn() -> M>,
}

struct TextConstraintSpec {
    base: Base,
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
            spec: TextConstraintSpec { base },
            model: PhantomData,
        }
    }
}

constraint!(TextConstraint, TextOperator);

impl ConstraintSpec for TextConstraintSpec {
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

impl<M: 'static> BuilderConstraint<M> for TextConstraint<M> {
    fn into_spec(self: Box<Self>) -> Box<dyn ConstraintSpec> {
        Box::new(self.spec)
    }
}

/// Number constraints on an integer, float or `Decimal` column: at least, at most and equals, and
/// once [`nullable`](Self::nullable), is filled.
pub struct NumberConstraint<M> {
    spec: NumberConstraintSpec,
    model: PhantomData<fn() -> M>,
}

struct NumberConstraintSpec {
    base: Base,
    // The least and the greatest of an integer column, which takes no fraction and nothing beyond them.
    range: Option<(i128, i128)>,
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
            spec: NumberConstraintSpec {
                base: Base::new(column.name(), QueryConstraintKind::Number, &[IsMin, IsMax, Equals]),
                range: integer_range(TypeId::of::<<C::Value as Numeric>::Number>()),
            },
            model: PhantomData,
        }
    }

    /// Offers `IsFilled`, for a column that takes null.
    pub fn nullable(mut self) -> Self {
        self.spec.base.nullable();
        self
    }
}

constraint!(NumberConstraint, NumberOperator);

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

fn integer_range(number: TypeId) -> Option<(i128, i128)> {
    macro_rules! range_of {
        ($($ty:ty),*) => {
            $(if number == TypeId::of::<$ty>() {
                return Some((<$ty>::MIN as i128, <$ty>::MAX as i128));
            })*
        };
    }
    range_of!(i8, i16, i32, i64, u8, u16, u32, u64, usize);
    None
}

// The whole numbers around the one that `text` writes, equal for a whole one, read from its digits: a float would round
// a large one.
fn whole_numbers(text: &str) -> Option<(i128, i128)> {
    let text = text.trim();
    if text.parse::<f64>().is_err() || !text.bytes().any(|byte| byte.is_ascii_digit()) {
        return None;
    }
    let (sign, text) = match text.strip_prefix('-') {
        Some(text) => (-1, text),
        None => (1, text.strip_prefix('+').unwrap_or(text)),
    };
    let (mantissa, exponent) = text.split_once(['e', 'E']).unwrap_or((text, "0"));
    let exponent = exponent.parse::<i64>().unwrap_or(match exponent.strip_prefix('-') {
        Some(_) => i64::MIN,
        None => i64::MAX,
    });
    let (integer, fraction) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    let digits: Vec<u8> = integer
        .bytes()
        .chain(fraction.bytes())
        .map(|digit| digit - b'0')
        .collect();
    let point = i64::try_from(integer.len()).ok()?.saturating_add(exponent);
    let is_before_point = |index: usize| i64::try_from(index).is_ok_and(|index| index < point);
    let (mut whole, mut has_fraction) = (0i128, false);
    for (index, digit) in digits.iter().enumerate() {
        if is_before_point(index) {
            whole = whole.saturating_mul(10).saturating_add(i128::from(*digit));
        } else {
            has_fraction |= *digit != 0;
        }
    }
    let zeros = point.saturating_sub(i64::try_from(digits.len()).ok()?);
    // An i128 holds 39 digits, so that more zeros change nothing.
    for _ in 0..zeros.min(40) {
        whole = whole.saturating_mul(10);
    }
    let away = whole.saturating_add(i128::from(has_fraction));
    Some(if sign < 0 { (-away, -whole) } else { (whole, away) })
}

// A comparison that nothing or everything passes stays one with the column, so that a bound and its inverse both leave
// null out.
fn compare_whole(
    column: &'static str,
    operator: QueryOperator,
    (floor, ceil): (i128, i128),
    (least, greatest): (i128, i128),
) -> Option<Constraint> {
    let value = |number: i128| match i64::try_from(number) {
        Ok(number) => Some(Value::from(number)),
        Err(_) => u64::try_from(number).ok().map(Value::from),
    };
    let nothing = Constraint::Lt(column, value(least)?);
    let anything = Constraint::Gte(column, value(least)?);
    Some(match operator {
        QueryOperator::IsMin if ceil > greatest => nothing,
        QueryOperator::IsMin if ceil <= least => anything,
        QueryOperator::IsMin => Constraint::Gte(column, value(ceil)?),
        QueryOperator::IsMax if floor < least => nothing,
        QueryOperator::IsMax if floor >= greatest => anything,
        QueryOperator::IsMax => Constraint::Lte(column, value(floor)?),
        QueryOperator::Equals if floor != ceil || floor < least || floor > greatest => nothing,
        QueryOperator::Equals => Constraint::Equals(column, value(floor)?),
        _ => return None,
    })
}

impl ConstraintSpec for NumberConstraintSpec {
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
        if let Some(range) = self.range.filter(|_| operator != QueryOperator::IsFilled) {
            return compare_whole(column, operator, whole_numbers(value?.as_str()?)?, range);
        }
        Some(match operator {
            QueryOperator::IsMin => Constraint::Gte(column, number(value)?),
            QueryOperator::IsMax => Constraint::Lte(column, number(value)?),
            QueryOperator::Equals => Constraint::Equals(column, number(value)?),
            QueryOperator::IsFilled => Constraint::IsNotNull(column),
            _ => return None,
        })
    }
}

impl<M: 'static> BuilderConstraint<M> for NumberConstraint<M> {
    fn into_spec(self: Box<Self>) -> Box<dyn ConstraintSpec> {
        Box::new(self.spec)
    }
}

/// Date constraints on a timestamp, date, or date and time column, by days: after, before, on a
/// day, in a month, in a year and in a range that moves with today, and on a nullable column, is
/// filled.
pub struct DateConstraint<M> {
    spec: DateConstraintSpec,
    model: PhantomData<fn() -> M>,
}

struct DateConstraintSpec {
    base: Base,
    moments: Moments,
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
        use QueryOperator::{IsAfter, IsBefore, IsDate, IsMonth, IsRange, IsYear};
        let mut base = Base::new(
            column.name(),
            QueryConstraintKind::Date,
            &[IsAfter, IsBefore, IsDate, IsMonth, IsYear, IsRange],
        );
        if <C::Value as DateTimeValue>::NULLABLE {
            base.nullable();
        }
        Self {
            spec: DateConstraintSpec {
                base,
                moments: Moments::of::<C::Value>(),
            },
            model: PhantomData,
        }
    }
}

impl DateConstraintSpec {
    fn days(&self, from: Date, until: Date) -> Option<Constraint> {
        self.moments
            .within(self.base.column, Some(End::Day(from)), Some(End::Day(until)))
    }
}

constraint!(DateConstraint, DateOperator);

fn day(value: Option<&FilterValue>) -> Option<Date> {
    value?.as_str()?.trim().parse().ok()
}

impl ConstraintSpec for DateConstraintSpec {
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
            QueryOperator::IsRange => self.moments.in_range(column, value?.as_str()?.trim().parse().ok()?),
            QueryOperator::IsFilled => Some(Constraint::IsNotNull(column)),
            _ => None,
        }
    }
}

impl<M: 'static> BuilderConstraint<M> for DateConstraint<M> {
    fn into_spec(self: Box<Self>) -> Box<dyn ConstraintSpec> {
        Box::new(self.spec)
    }
}

/// A constraint on a `bool` column, which is true, or with its inverse, false.
pub struct BooleanConstraint<M> {
    spec: BooleanConstraintSpec,
    model: PhantomData<fn() -> M>,
}

struct BooleanConstraintSpec {
    base: Base,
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
            spec: BooleanConstraintSpec {
                base: Base::new(column.name(), QueryConstraintKind::Boolean, &[QueryOperator::IsTrue]),
            },
            model: PhantomData,
        }
    }

    /// Sets what the builder calls the constraint. It defaults to the column's name, as in "Published".
    pub fn label(mut self, label: impl Into<Label>) -> Self {
        self.spec.base.label = Some(label.into());
        self
    }
}

impl ConstraintSpec for BooleanConstraintSpec {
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

impl<M: 'static> BuilderConstraint<M> for BooleanConstraint<M> {
    fn into_spec(self: Box<Self>) -> Box<dyn ConstraintSpec> {
        Box::new(self.spec)
    }
}

/// A constraint that the column holds one of the rule's choices, on the columns that a
/// [`SelectFilter`](crate::table::SelectFilter) takes, and once [`nullable`](Self::nullable), that
/// it holds any.
pub struct SelectConstraint<M> {
    spec: SelectConstraintSpec,
    model: PhantomData<fn() -> M>,
}

struct SelectConstraintSpec {
    base: Base,
    decode: fn(&str) -> Option<Value>,
    options: Vec<SelectOption>,
    option_labels: KeyLabels<String>,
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
            spec: SelectConstraintSpec {
                base: Base::new(column.name(), QueryConstraintKind::Select, &[QueryOperator::Is]),
                decode: decode::<C::Value>,
                options: Vec::new(),
                option_labels: KeyLabels::default(),
            },
            model: PhantomData,
        }
    }

    /// Sets the choices, as `(value, label)` pairs in the order they are shown, a label, which reads in the request's locale. Only these values constrain the list.
    ///
    /// # Panics
    ///
    /// When a value isn't text, a number or a boolean.
    #[track_caller]
    pub fn options<V: Serialize, L: Into<Label>>(mut self, options: impl IntoIterator<Item = (V, L)>) -> Self {
        let column = self.spec.base.column;
        let mut labels = KeyLabels::default();
        self.spec.options = options
            .into_iter()
            .map(|(value, label)| {
                let value = serde_json::to_value(value)
                    .ok()
                    .and_then(|value| option_text(&value))
                    .unwrap_or_else(|| panic!("SelectConstraint `{column}`'s options are text or numbers"));
                let label = labels.add(value.clone(), label.into());
                SelectOption::new(value, label)
            })
            .collect();
        self.spec.option_labels = labels;
        self
    }

    /// Sets what the builder calls the constraint. It defaults to the column's name, as in "Status".
    pub fn label(mut self, label: impl Into<Label>) -> Self {
        self.spec.base.label = Some(label.into());
        self
    }

    /// Offers `IsFilled`, for a column that takes null.
    pub fn nullable(mut self) -> Self {
        self.spec.base.nullable();
        self
    }
}

impl ConstraintSpec for SelectConstraintSpec {
    fn name(&self) -> &'static str {
        self.base.column
    }

    fn operators(&self) -> &[QueryOperator] {
        &self.base.operators
    }

    fn to_schema(&self) -> schema::QueryConstraint {
        let mut options = self.options.clone();
        self.option_labels.relabel_options(&mut options);
        self.base.to_schema(options)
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

impl<M: 'static> BuilderConstraint<M> for SelectConstraint<M> {
    fn into_spec(self: Box<Self>) -> Box<dyn ConstraintSpec> {
        Box::new(self.spec)
    }
}

/// A constraint on a relation of the table's model, such as `Post::comments`, which relates a
/// record, or with its inverse, none.
pub struct RelationshipConstraint<M> {
    spec: RelationshipConstraintSpec,
    model: PhantomData<fn() -> M>,
}

struct RelationshipConstraintSpec {
    base: Base,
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
            spec: RelationshipConstraintSpec {
                base: Base::new(
                    relation_name::<R>(),
                    QueryConstraintKind::Relationship,
                    &[QueryOperator::IsFilled],
                ),
            },
            model: PhantomData,
        }
    }

    /// Sets what the builder calls the constraint. It defaults to the relation's name, as in "Comments".
    pub fn label(mut self, label: impl Into<Label>) -> Self {
        self.spec.base.label = Some(label.into());
        self
    }
}

impl ConstraintSpec for RelationshipConstraintSpec {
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

impl<M: 'static> BuilderConstraint<M> for RelationshipConstraint<M> {
    fn into_spec(self: Box<Self>) -> Box<dyn ConstraintSpec> {
        Box::new(self.spec)
    }
}

/// Constraints that [`QueryBuilder::constraints`] accepts: a tuple of up to 16 constraints, or an
/// array or `Vec` of one constraint type.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a list of query builder constraints for this model",
    label = "expected a tuple, array or `Vec` of constraints bound to this table's model",
    note = "write the constraints as a tuple to mix types: `(TextConstraint::new(Post::title), \
            DateConstraint::new(Post::created_at))`",
    note = "for one constraint, write `[constraint]`",
    note = "a tuple holds up to 16 constraints: call `.constraints(..)` again with the rest"
)]
pub trait IntoConstraints<M> {
    /// The constraints, without their model.
    fn into_constraints(self) -> Vec<Box<dyn ConstraintSpec>>;
}

impl<M: 'static, C: BuilderConstraint<M>, const N: usize> IntoConstraints<M> for [C; N] {
    fn into_constraints(self) -> Vec<Box<dyn ConstraintSpec>> {
        Vec::from(self).into_constraints()
    }
}

impl<M: 'static, C: BuilderConstraint<M>> IntoConstraints<M> for Vec<C> {
    fn into_constraints(self) -> Vec<Box<dyn ConstraintSpec>> {
        self.into_iter()
            .map(|constraint| Box::new(constraint).into_spec())
            .collect()
    }
}

macro_rules! tuple_constraints {
    ($($c:ident),+) => {
        impl<M: 'static, $($c: BuilderConstraint<M>),+> IntoConstraints<M> for ($($c,)+) {
            #[allow(non_snake_case)]
            fn into_constraints(self) -> Vec<Box<dyn ConstraintSpec>> {
                let ($($c,)+) = self;
                vec![$(Box::new($c).into_spec()),+]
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
        let schema = serde_json::to_value(builder().label("Segment").spec.to_schema()).unwrap();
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
            json!([
                "is_after",
                "is_before",
                "is_date",
                "is_month",
                "is_year",
                "is_range",
                "is_filled"
            ])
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
            builder().spec.constraint(&value),
            Some(Constraint::All(vec![
                Constraint::Any(vec![
                    Constraint::IsNull("title"),
                    Constraint::Not(Box::new(Constraint::Contains("title", "draft".into()))),
                ]),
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
            builder().spec.constraint(&rules(&format!(
                "filter[builder][0][constraint]={constraint}&filter[builder][0][operator]={operator}&filter[builder][0][value]={value}"
            )))
        };
        let only = |constraint: Constraint| Some(Constraint::All(vec![constraint]));
        assert_eq!(one("views", "equals", "2"), only(Constraint::Equals("views", json!(2))));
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
        assert_eq!(one("expires_on", "is_range", "soon"), None);
        assert_eq!(
            builder().spec.constraint(&rules(
                "filter[builder][0][constraint]=id&filter[builder][0][operator]=is&filter[builder][0][value][]=1&filter[builder][0][value][]=2"
            )),
            only(Constraint::In("id", vec![json!(1), json!(2)]))
        );
    }

    #[test]
    fn the_inverse_of_a_comparison_with_a_value_keeps_the_records_without_one() {
        let one = |constraint: &str, operator: &str, value: &str| {
            builder().spec.constraint(&rules(&format!(
                "filter[builder][0][constraint]={constraint}&filter[builder][0][operator]={operator}.inverse&filter[builder][0][value]={value}"
            )))
        };
        let only = |constraint: Constraint| Some(Constraint::All(vec![constraint]));
        for (column, operator, value, constraint) in [
            ("title", "contains", "a", Constraint::Contains("title", "a".into())),
            ("title", "starts_with", "a", Constraint::StartsWith("title", "a".into())),
            ("title", "ends_with", "a", Constraint::EndsWith("title", "a".into())),
            ("title", "equals", "a", Constraint::Equals("title", json!("a"))),
            ("views", "equals", "2", Constraint::Equals("views", json!(2))),
            ("id", "is", "1", Constraint::In("id", vec![json!(1)])),
        ] {
            assert_eq!(
                one(column, operator, value),
                only(Constraint::Any(vec![
                    Constraint::IsNull(column),
                    Constraint::Not(Box::new(constraint)),
                ])),
                "{operator}"
            );
        }
        for (column, operator, value, constraint) in [
            ("views", "is_min", "2", Constraint::Gte("views", json!(2))),
            (
                "expires_on",
                "is_date",
                "2026-01-31",
                Constraint::Between("expires_on", json!("2026-01-31"), json!("2026-01-31")),
            ),
        ] {
            assert_eq!(
                one(column, operator, value),
                only(Constraint::Not(Box::new(constraint))),
                "{operator}"
            );
        }
    }

    #[test]
    fn a_bound_of_an_integer_column_is_a_whole_number_within_its_range() {
        let range = integer_range(TypeId::of::<i32>()).unwrap();
        let compare =
            |operator, text| compare_whole("stock", operator, whole_numbers(text).expect(text), range).expect(text);
        let nothing = Constraint::Lt("stock", json!(i32::MIN));
        let anything = Constraint::Gte("stock", json!(i32::MIN));
        for (text, at_least, at_most, equal) in [
            (
                "1.5",
                Constraint::Gte("stock", json!(2)),
                Constraint::Lte("stock", json!(1)),
                nothing.clone(),
            ),
            (
                "-1.5",
                Constraint::Gte("stock", json!(-1)),
                Constraint::Lte("stock", json!(-2)),
                nothing.clone(),
            ),
            ("3000000000", nothing.clone(), anything.clone(), nothing.clone()),
            ("-3000000000", anything.clone(), nothing.clone(), nothing.clone()),
            ("1e400", nothing.clone(), anything.clone(), nothing.clone()),
        ] {
            assert_eq!(compare(QueryOperator::IsMin, text), at_least, "at least {text}");
            assert_eq!(compare(QueryOperator::IsMax, text), at_most, "at most {text}");
            assert_eq!(compare(QueryOperator::Equals, text), equal, "equals {text}");
        }
    }

    #[test]
    fn a_whole_number_is_read_from_its_digits() {
        for (text, expected) in [
            ("9007199254740993", (9_007_199_254_740_993, 9_007_199_254_740_993)),
            ("9007199254740992.5", (9_007_199_254_740_992, 9_007_199_254_740_993)),
            ("+1.50e1", (15, 15)),
            ("125e-1", (12, 13)),
            ("2.0", (2, 2)),
            (".5", (0, 1)),
            ("1e-99999999999999999999", (0, 1)),
            ("0e99999999999999999999", (0, 0)),
        ] {
            assert_eq!(whole_numbers(text), Some(expected), "{text}");
        }
        for text in ["", "x", "inf", "nan", "1.2.3", "1e", "0x10"] {
            assert_eq!(whole_numbers(text), None, "{text}");
        }
    }

    #[test]
    fn a_select_rule_takes_only_its_options() {
        let builder = QueryBuilder::<Post>::new()
            .constraints((SelectConstraint::new(Post::VIEWS).options([(1, "One"), (2, "Two")]),));
        let rule = |values: &str| {
            builder.spec.constraint(&rules(&format!(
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
            assert_eq!(builder().spec.constraint(&rules(query)), None, "{query}");
        }
    }

    #[test]
    fn a_tree_past_the_limits_is_rejected() {
        let rule = |prefix: &str, index: u32| {
            format!("{prefix}[{index}][constraint]=published&{prefix}[{index}][operator]=is_true&")
        };
        let hundred: String = (0..100).map(|index| rule("filter[builder]", index)).collect();
        assert!(builder().spec.constraint(&rules(&hundred)).is_some());
        let more: String = (0..101).map(|index| rule("filter[builder]", index)).collect();
        assert_eq!(builder().spec.constraint(&rules(&more)), None);
        assert_eq!(builder().max_rules(2).spec.constraint(&rules(&hundred)), None);

        let nested = |depth: u32| {
            let prefix = (1..depth).fold("filter[builder]".to_owned(), |prefix, _| format!("{prefix}[0][or][0]"));
            rules(&rule(&prefix, 0))
        };
        assert!(builder().spec.constraint(&nested(5)).is_some());
        assert_eq!(builder().spec.constraint(&nested(6)), None);
        assert_eq!(builder().max_depth(1).spec.constraint(&nested(2)), None);
    }

    #[test]
    fn a_withheld_column_loses_its_constraint() {
        let title = rules(
            "filter[builder][0][constraint]=title&filter[builder][0][operator]=contains&filter[builder][0][value]=x",
        );
        assert!(builder().spec.without_columns(&|_| false).is_none());
        let narrowed = builder().spec.without_columns(&|name| name == "title").unwrap();
        let schema = serde_json::to_value(narrowed.to_schema()).unwrap();
        assert_eq!(schema["constraints"][0]["name"], json!("body"));
        assert_eq!(narrowed.constraint(&title), None);
        assert!(builder().spec.constraint(&title).is_some());
    }
}
