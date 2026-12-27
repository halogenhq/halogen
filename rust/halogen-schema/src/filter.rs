use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::props::OptionLabels;
use crate::{Form, Responsive, SelectOption, components};

/// A table filter, read from `filter[name]=value`. `component` names the renderer, for example
/// `TernaryFilter`, and the remaining keys are its props. A [`BuiltinFilter`] converts into it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Filter {
    /// The name of the renderer, such as `SelectFilter`.
    pub component: String,
    /// The filter's key in `filter[name]`.
    pub name: String,
    /// The filter's label.
    pub label: String,
    /// The renderer's own props, by their camelCase names.
    #[serde(flatten)]
    pub props: Map<String, Value>,
}

/// A filter that Halogen ships, with typed props. It converts into the open [`Filter`] that a table
/// carries, and the renderer tells built-ins apart by their `component`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "component")]
pub enum BuiltinFilter {
    /// A [`TernaryFilter`].
    TernaryFilter(TernaryFilter),
    /// A [`TrashedFilter`].
    TrashedFilter(TrashedFilter),
    /// A [`SelectFilter`].
    SelectFilter(SelectFilter),
    /// A [`QueryFilter`].
    QueryFilter(QueryFilter),
    /// A [`QueryBuilder`].
    QueryBuilder(QueryBuilder),
    /// A [`DateFilter`].
    DateFilter(DateFilter),
}

impl From<BuiltinFilter> for Filter {
    fn from(builtin: BuiltinFilter) -> Self {
        let Ok(filter) = serde_json::to_value(builtin).and_then(serde_json::from_value) else {
            unreachable!("a built-in filter serializes to an object with its component, name and label");
        };
        filter
    }
}

macro_rules! builtin_filter {
    ($ty:ident) => {
        impl From<$ty> for BuiltinFilter {
            fn from(filter: $ty) -> Self {
                Self::$ty(filter)
            }
        }

        impl From<$ty> for Filter {
            fn from(filter: $ty) -> Self {
                BuiltinFilter::$ty(filter).into()
            }
        }
    };
}

/// The props every built-in filter has.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FilterBase {
    /// The filter's key in `filter[name]`.
    pub name: String,
    /// The filter's label.
    pub label: String,
    /// Whether the filter shows whatever the user chose, rather than as the user adds it from the
    /// "Add filter" menu once another filter is always on.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub always_on: bool,
    /// Whether the list shows the filter as a button of its own beside its search, which applies as
    /// it changes. A table has at most three.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub promoted: bool,
}

/// A filter of yes, no or either, `filter[name]=1` or `0`, on a column's value, on whether a column
/// is set, or through the filter's own query.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TernaryFilter {
    /// The props every filter has.
    #[serde(flatten)]
    pub filter: FilterBase,
    /// The label of the choice that doesn't filter, "All" without one.
    pub placeholder: Option<String>,
    /// The label of the choice that keeps the `true`, or set, values, "Yes" without one.
    pub true_label: Option<String>,
    /// The label of the choice that keeps the `false`, or null, values, "No" without one.
    pub false_label: Option<String>,
    /// The choice while the query string sets none of the table's filters: `1` or `0`.
    pub default: Option<String>,
}

builtin_filter!(TernaryFilter);

/// The filter of the records in the trash, `filter[trashed]=1` for them beside the others and `0`
/// for them alone.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrashedFilter {
    /// The props every filter has.
    #[serde(flatten)]
    pub filter: FilterBase,
}

builtin_filter!(TrashedFilter);

/// A filter of options, `filter[name]=value`, or with `multiple`, `filter[name][]=value`.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SelectFilter {
    /// The props every filter has.
    #[serde(flatten)]
    pub filter: FilterBase,
    /// The choices' labels, keyed by value, in the order they are shown. A relationship filter that
    /// loads its related records with the page gets them as the page renders.
    pub options: Option<Map<String, Value>>,
    /// The label of the choice that doesn't filter, "All" without one.
    pub placeholder: Option<String>,
    /// Whether the user can choose several values.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub multiple: bool,
    /// Whether the user can search the choices.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub searchable: bool,
    /// Whether the server finds the choices as the user types, and labels the chosen ones, through
    /// the filter-options endpoint.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub search_results: bool,
    /// Whether a searchable relationship filter loads its first related records with the page.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub preload: bool,
    /// Whether a choice keeps the records without a value.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub empty_option: bool,
    /// The label of the choice that keeps the records without a value, "None" without one.
    pub empty_option_label: Option<String>,
    /// The relation whose related records the filter chooses from, in place of fixed options.
    pub relationship: Option<SelectFilterRelationship>,
    /// The choice while the query string sets none of the table's filters: a value, or a list of
    /// them for a `multiple` filter.
    pub default: Option<FilterDefault>,
}

builtin_filter!(SelectFilter);

/// The relation of a relationship [`SelectFilter`], whose related records it offers.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SelectFilterRelationship {
    /// The relation's name.
    pub name: String,
    /// The related model's column that labels each record.
    pub title_attribute: String,
}

/// A [`SelectFilter`]'s choice while the query string sets none of the table's filters.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum FilterDefault {
    /// One value.
    One(String),
    /// Several values, of a `multiple` filter.
    Many(Vec<String>),
}

/// A filter that applies its own query: a checkbox, or a toggle, while `filter[name]=1`, or with a
/// form, the form's values as `filter[name][field]=value`.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QueryFilter {
    /// The props every filter has.
    #[serde(flatten)]
    pub filter: FilterBase,
    /// Whether the filter shows a toggle rather than a checkbox.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub toggle: bool,
    /// `1` when the filter is on while the query string sets none of the table's filters.
    pub default: Option<String>,
    /// The form that collects the filter's values, in place of the checkbox.
    pub form: Option<Form>,
}

builtin_filter!(QueryFilter);

/// A filter of rules that the user builds from the table's constraints.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QueryBuilder {
    /// The props every filter has.
    #[serde(flatten)]
    pub filter: FilterBase,
    /// The constraints and the limits of the rules.
    #[serde(flatten)]
    pub props: QueryBuilderProps,
}

builtin_filter!(QueryBuilder);

/// A filter of a range of days, `filter[name]=from..until`, either end of which may be left out, or
/// the name of a [`DateRange`], `filter[name]=last_7_days`.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DateFilter {
    /// The props every filter has.
    #[serde(flatten)]
    pub filter: FilterBase,
    /// Whether either end may name a minute too, beside its day.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub time: bool,
    /// The range while the query string sets none of the table's filters.
    pub default: Option<DateRange>,
}

builtin_filter!(DateFilter);

/// A range of days by its name, which moves with the calendar: the server works out its days on each
/// request, in the panel's time zone.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde_with::SerializeDisplay, serde_with::DeserializeFromStr)]
pub enum DateRange {
    /// Today.
    Today,
    /// Yesterday.
    Yesterday,
    /// Seven days, of which today is the last.
    Last7Days,
    /// Thirty days, of which today is the last.
    Last30Days,
    /// Seven days, of which today is the first.
    Next7Days,
    /// Thirty days, of which today is the first.
    Next30Days,
    /// The whole week that holds today, which starts on the day that the panel's calendars start it on, by its
    /// formatting locale.
    ThisWeek,
    /// The whole week before this one.
    LastWeek,
    /// The whole month that holds today.
    ThisMonth,
    /// The whole month before this one.
    LastMonth,
    /// The whole quarter that holds today, the first of which starts in January.
    ThisQuarter,
    /// The whole quarter before this one.
    LastQuarter,
    /// The whole year that holds today.
    ThisYear,
    /// Every day before today.
    BeforeToday,
    /// Every day after today.
    AfterToday,
}

impl DateRange {
    /// Every range, in the order that a date filter offers them.
    pub const ALL: [Self; 15] = [
        Self::Today,
        Self::Yesterday,
        Self::Last7Days,
        Self::Last30Days,
        Self::Next7Days,
        Self::Next30Days,
        Self::ThisWeek,
        Self::LastWeek,
        Self::ThisMonth,
        Self::LastMonth,
        Self::ThisQuarter,
        Self::LastQuarter,
        Self::ThisYear,
        Self::BeforeToday,
        Self::AfterToday,
    ];

    /// The range's name in a query string, such as `last_7_days`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Today => "today",
            Self::Yesterday => "yesterday",
            Self::Last7Days => "last_7_days",
            Self::Last30Days => "last_30_days",
            Self::Next7Days => "next_7_days",
            Self::Next30Days => "next_30_days",
            Self::ThisWeek => "this_week",
            Self::LastWeek => "last_week",
            Self::ThisMonth => "this_month",
            Self::LastMonth => "last_month",
            Self::ThisQuarter => "this_quarter",
            Self::LastQuarter => "last_quarter",
            Self::ThisYear => "this_year",
            Self::BeforeToday => "before_today",
            Self::AfterToday => "after_today",
        }
    }
}

impl fmt::Display for DateRange {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Why a string isn't a [`DateRange`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DateRangeError(String);

impl fmt::Display for DateRangeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "`{}` isn't a range of days, such as `last_7_days`", self.0)
    }
}

impl std::error::Error for DateRangeError {}

impl FromStr for DateRange {
    type Err = DateRangeError;

    fn from_str(name: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|range| range.as_str() == name)
            .ok_or_else(|| DateRangeError(name.to_owned()))
    }
}

/// The props of a `QueryBuilder` filter, whose rules the query string carries as
/// `filter[name][..]`: rules keyed by position, each either a constraint's rule,
/// `{constraint, operator, value}`, or an "or" block, `{or: {..}}`, whose groups, keyed by position,
/// are rules of their own. An operator ending in `.inverse` keeps the records that the operator
/// doesn't.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QueryBuilderProps {
    /// What the rules may constrain, in the order the builder offers them.
    pub constraints: Vec<QueryConstraint>,
    /// The most rules that the tree holds, counting each constraint's rule but not the blocks.
    pub max_rules: u32,
    /// How deep the tree nests: the builder's own rules are at depth 1, and each "or" block's
    /// groups one deeper.
    pub max_depth: u32,
}

/// A constraint that a query builder's rule may apply, on a column of the table's model or a
/// relation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QueryConstraint {
    /// The constraint's name in a rule's `constraint`.
    pub name: String,
    /// What the builder calls it.
    pub label: String,
    /// What kind of value the constraint compares, which picks its input.
    pub kind: QueryConstraintKind,
    /// The operators that a rule may apply, in the order the builder offers them.
    pub operators: Vec<QueryOperator>,
    /// The choices of a select constraint, in order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub options: Vec<SelectOption>,
}

/// What kind of value a query builder's constraint compares.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum QueryConstraintKind {
    /// Text, compared ignoring case.
    Text,
    /// A number.
    Number,
    /// A date, or a date and time, compared by days.
    Date,
    /// A boolean.
    Boolean,
    /// One of a list of choices.
    Select,
    /// The records that a relation relates.
    Relationship,
}

/// An operator of a query builder's constraint. Each has its inverse too, `{operator}.inverse`,
/// which keeps the records that the operator doesn't.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QueryOperator {
    /// The text contains the rule's text.
    Contains,
    /// The text starts with the rule's text.
    StartsWith,
    /// The text ends with the rule's text.
    EndsWith,
    /// The value equals the rule's.
    Equals,
    /// The number is at least the rule's.
    IsMin,
    /// The number is at most the rule's.
    IsMax,
    /// The date is after the rule's day.
    IsAfter,
    /// The date is before the rule's day.
    IsBefore,
    /// The date is on the rule's day.
    IsDate,
    /// The date is in the rule's month, `YYYY-MM`.
    IsMonth,
    /// The date is in the rule's year.
    IsYear,
    /// The date is in the days that the rule's [`DateRange`] names.
    IsRange,
    /// The boolean is true.
    IsTrue,
    /// The value is one of the rule's choices.
    Is,
    /// The column holds a value, or the relation relates a record.
    IsFilled,
}

impl QueryOperator {
    /// The operator's name in a rule's `operator`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Contains => "contains",
            Self::StartsWith => "starts_with",
            Self::EndsWith => "ends_with",
            Self::Equals => "equals",
            Self::IsMin => "is_min",
            Self::IsMax => "is_max",
            Self::IsAfter => "is_after",
            Self::IsBefore => "is_before",
            Self::IsDate => "is_date",
            Self::IsMonth => "is_month",
            Self::IsYear => "is_year",
            Self::IsRange => "is_range",
            Self::IsTrue => "is_true",
            Self::Is => "is",
            Self::IsFilled => "is_filled",
        }
    }
}

/// What a filter's form holds for the value that the query gives it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FilterForm {
    /// The values as the form's fields write them, by field: a number for a number field, whose text
    /// the query string carries. A field that the query leaves out has none.
    pub values: Map<String, Value>,
    /// The labels of the records that the form's relationship selects hold, by field.
    pub option_labels: OptionLabels,
}

/// A chip above a list that says what a custom filter keeps, which the filter's `indicators` give
/// for its value.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FilterIndicator {
    /// What the chip says.
    pub label: String,
    /// Whether the chip offers to remove what it says: the field it names, or else the whole
    /// filter.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub removable: bool,
    /// The field of the filter's form that removing the chip clears.
    pub field: Option<String>,
}

/// Where a table shows its filters, under Filament's names. Where the table's container is too
/// narrow for a layout beside or above the records, the layout becomes the Filters button, while the
/// active filters' chips stay above the list.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum FiltersLayout {
    /// In a popover behind a Filters button, the default.
    #[default]
    Dropdown,
    /// In a modal behind a Filters button.
    Modal,
    /// Above the table, side by side.
    AboveContent,
    /// Above the table, behind a Filters button that shows and hides them.
    AboveContentCollapsible,
    /// Below the table, side by side.
    BelowContent,
    /// In a sidebar before the table, at its start.
    BeforeContent,
    /// In a sidebar after the table, at its end.
    AfterContent,
    /// In a sidebar before the table, which a Filters button shows and hides.
    BeforeContentCollapsible,
    /// In a sidebar after the table, which a Filters button shows and hides.
    AfterContentCollapsible,
}

/// A part of a table's filters form, which lays out the filters it names.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum FiltersFormComponent {
    /// The filters in columns of equal width at each size of their container.
    Grid(FiltersFormGrid),
    /// The filters under a heading, in columns of their own.
    Section(FiltersFormSection),
}

/// A grid of a table's filters.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FiltersFormGrid {
    /// How many columns the filters take at each size of their container.
    pub columns: Responsive<u8>,
    /// The names of the filters, in order.
    pub filters: Vec<String>,
}

/// A section of a table's filters, under a heading.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FiltersFormSection {
    /// The section's heading.
    pub heading: String,
    /// The text under the heading.
    pub description: Option<String>,
    /// How many columns the filters take at each size of their container, one without it.
    pub columns: Option<Responsive<u8>>,
    /// Whether the heading folds the section away.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub collapsible: bool,
    /// The names of the filters, in order.
    pub filters: Vec<String>,
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::tests::round_trip;

    fn base(name: &str, label: &str) -> FilterBase {
        FilterBase {
            name: name.into(),
            label: label.into(),
            always_on: false,
            promoted: false,
        }
    }

    #[test]
    fn a_ternary_filter_round_trips_with_its_labels() {
        let published = round_trip(BuiltinFilter::TernaryFilter(TernaryFilter {
            filter: base("published", "Published"),
            placeholder: Some("Any".into()),
            true_label: Some("Published".into()),
            false_label: Some("Drafts".into()),
            default: Some("1".into()),
        }));
        assert_eq!(
            published,
            json!({
                "component": "TernaryFilter",
                "name": "published",
                "label": "Published",
                "placeholder": "Any",
                "trueLabel": "Published",
                "falseLabel": "Drafts",
                "default": "1",
            })
        );
    }

    #[test]
    fn a_trashed_filter_is_its_base_alone() {
        let trashed = round_trip(BuiltinFilter::TrashedFilter(TrashedFilter {
            filter: base("trashed", "Trashed"),
        }));
        assert_eq!(
            trashed,
            json!({ "component": "TrashedFilter", "name": "trashed", "label": "Trashed" })
        );
    }

    #[test]
    fn a_select_filter_round_trips_its_options_relationship_and_default() {
        let status = round_trip(BuiltinFilter::SelectFilter(SelectFilter {
            filter: FilterBase {
                always_on: true,
                promoted: true,
                ..base("status", "Status")
            },
            options: Some(Map::from_iter([("draft".to_owned(), json!("Draft"))])),
            multiple: true,
            default: Some(FilterDefault::Many(vec!["draft".into()])),
            ..SelectFilter::default()
        }));
        assert_eq!(
            status,
            json!({
                "component": "SelectFilter",
                "name": "status",
                "label": "Status",
                "alwaysOn": true,
                "promoted": true,
                "options": { "draft": "Draft" },
                "multiple": true,
                "default": ["draft"],
            })
        );
        let author = round_trip(BuiltinFilter::SelectFilter(SelectFilter {
            filter: base("author", "Author"),
            relationship: Some(SelectFilterRelationship {
                name: "author".into(),
                title_attribute: "name".into(),
            }),
            searchable: true,
            preload: true,
            empty_option: true,
            empty_option_label: Some("Nobody".into()),
            default: Some(FilterDefault::One("3".into())),
            ..SelectFilter::default()
        }));
        assert_eq!(
            author["relationship"],
            json!({ "name": "author", "titleAttribute": "name" })
        );
        assert_eq!(
            (&author["emptyOption"], &author["emptyOptionLabel"], &author["default"]),
            (&json!(true), &json!("Nobody"), &json!("3"))
        );
        assert!(author.get("options").is_none() && author.get("multiple").is_none());
        let topics = round_trip(BuiltinFilter::SelectFilter(SelectFilter {
            filter: base("topics", "Topics"),
            multiple: true,
            search_results: true,
            ..SelectFilter::default()
        }));
        assert_eq!(topics["searchResults"], json!(true));
        assert!(author.get("searchResults").is_none());
    }

    #[test]
    fn a_query_filter_round_trips_as_a_toggle_or_a_form() {
        let mine = round_trip(BuiltinFilter::QueryFilter(QueryFilter {
            filter: base("mine", "Mine"),
            toggle: true,
            default: Some("1".into()),
            form: None,
        }));
        assert_eq!(
            mine,
            json!({ "component": "QueryFilter", "name": "mine", "label": "Mine", "toggle": true, "default": "1" })
        );
        let reading = round_trip(BuiltinFilter::QueryFilter(QueryFilter {
            filter: base("reading_time", "Reading time"),
            form: Some(Form::default()),
            ..QueryFilter::default()
        }));
        assert!(reading["form"].is_object() && reading.get("toggle").is_none());
    }

    #[test]
    fn a_query_builder_and_a_date_filter_round_trip() {
        let builder = round_trip(BuiltinFilter::QueryBuilder(QueryBuilder {
            filter: base("builder", "Segment"),
            props: QueryBuilderProps {
                constraints: Vec::new(),
                max_rules: 100,
                max_depth: 5,
            },
        }));
        assert_eq!(
            builder,
            json!({
                "component": "QueryBuilder",
                "name": "builder",
                "label": "Segment",
                "constraints": [],
                "maxRules": 100,
                "maxDepth": 5,
            })
        );
        let published = round_trip(BuiltinFilter::DateFilter(DateFilter {
            filter: base("published_at", "Published at"),
            time: true,
            default: Some(DateRange::Last7Days),
        }));
        assert_eq!(published["time"], json!(true));
        assert_eq!(published["default"], json!("last_7_days"));
    }

    #[test]
    fn a_built_in_converts_into_the_open_filter() {
        let filter: Filter = TernaryFilter {
            filter: base("featured", "Featured"),
            ..TernaryFilter::default()
        }
        .into();
        assert_eq!(
            (filter.component.as_str(), filter.name.as_str(), filter.label.as_str()),
            ("TernaryFilter", "featured", "Featured")
        );
        assert!(filter.props.is_empty());
        let filter: Filter = DateFilter {
            filter: base("created_at", "Created"),
            time: true,
            default: None,
        }
        .into();
        assert_eq!(filter.props["time"], json!(true));
    }
}
