use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::{Responsive, SelectOption, components};

/// A table filter, read from `filter[name]=value`. `component` names the renderer, for example
/// `TernaryFilter`, and the remaining keys are its props.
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
            Self::IsTrue => "is_true",
            Self::Is => "is",
            Self::IsFilled => "is_filled",
        }
    }
}

/// A chip above a list that says what a custom filter keeps, which the filter's `indicators` give
/// for its value.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FilterIndicator {
    /// What the chip says.
    pub label: String,
    /// Whether the chip offers to remove what it says: the field it names, or else the whole
    /// filter.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub removable: bool,
    /// The field of the filter's form that removing the chip clears.
    #[serde(default, skip_serializing_if = "Option::is_none")]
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
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FiltersFormGrid {
    /// How many columns the filters take at each size of their container.
    pub columns: Responsive<u8>,
    /// The names of the filters, in order.
    pub filters: Vec<String>,
}

/// A section of a table's filters, under a heading.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FiltersFormSection {
    /// The section's heading.
    pub heading: String,
    /// The text under the heading.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// How many columns the filters take at each size of their container, one without it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub columns: Option<Responsive<u8>>,
    /// Whether the heading folds the section away.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub collapsible: bool,
    /// The names of the filters, in order.
    pub filters: Vec<String>,
}
