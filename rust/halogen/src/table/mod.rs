//! The list page of a resource, built from columns and filters bound to typed model columns.

pub(crate) mod board;
mod builder;
pub(crate) mod calendar;
pub(crate) mod callback;
mod cards;
mod column;
pub(crate) mod columns;
mod count;
mod filter;
pub(crate) mod filters;
mod group;
mod layout;
pub(crate) mod pagination;
pub(crate) mod planner;
mod query;
pub(crate) mod reorder;
pub(crate) mod saved_view;
pub(crate) mod search;
pub(crate) mod sort;
pub(crate) mod source;
pub(crate) mod span;
pub(crate) mod spec;
mod summaries;
mod tab;
#[cfg(test)]
mod tests;
mod to_schema;
pub(crate) mod tree;

pub use crate::sparkline::{RelatedRows, Trended};
pub use board::Board;
pub use calendar::Calendar;
pub use callback::{KeysCallback, QueryCallback, SortCallback};
pub(crate) use column::column;
pub use column::{Collation, Column, Nulls};
pub use columns::checkbox_column::CheckboxColumn;
pub use columns::color_column::{ColorColumn, Colors};
pub use columns::icon_column::{IconColumn, ListItems, Listed};
pub use columns::image_column::{Described, ImageColumn, StoredImages, Undescribed};
pub use columns::progress_column::ProgressColumn;
pub use columns::select_column::SelectColumn;
pub use columns::sparkline_column::SparklineColumn;
pub use columns::text_column::{
    Aggregated, ColumnList, Computed, Existence, Joined, Loaded, Related, Stored, TextColumn,
};
pub use columns::text_input_column::TextInputColumn;
pub use columns::toggle_column::ToggleColumn;
pub(crate) use count::{limited_total, reversed_window};
pub use filter::{
    Constraint, Filter, FilterValue, FiltersFormPart, FiltersGrid, FiltersSection, IntoFiltersFormParts,
    MAX_FILTER_VALUES,
};
pub(crate) use filter::{FiltersForm, filter, filter_modifiers, filters_form_problems, read_filter_key};
pub use filters::custom::{HostFilter, Indicator};
pub use filters::date_filter::DateFilter;
pub use filters::query_builder::{
    BooleanConstraint, BuilderConstraint, DateConstraint, DateOperator, IntoConstraints, MAX_DEPTH, MAX_RULES,
    NumberConstraint, NumberOperator, QueryBuilder, RelationshipConstraint, SelectConstraint, TextConstraint,
    TextOperator,
};
pub use filters::query_filter::QueryFilter;
pub(crate) use filters::select_filter::option_text;
pub use filters::select_filter::{ByQuery, EMPTY_OPTION, SelectFilter};
pub use filters::ternary_filter::TernaryFilter;
pub use filters::trashed_filter::{Trashed, TrashedFilter};
pub use filters::untranslated_filter::UntranslatedFilter;
pub use group::{Group, GroupOrder, GroupSpec, IntoGroups};
pub use layout::{CollapsiblePanel, ColumnGroup, IntoLayoutComponents, LayoutComponent, Part, Split, Stack};
pub use pagination::{MAX_CLIENT_SIDE_RECORDS, MAX_SELECTABLE_RECORDS, PaginationMode};
pub use planner::{Planner, PlannerRows};
pub use query::LazyStates;
pub use reorder::ReorderColumn;
pub(crate) use search::MAX_RELATED_MATCHES;
pub use search::{IntoSearchColumns, MAX_ENGINE_RESULTS, SearchColumn, SearchMode};
pub use sort::{MAX_SORT_LEVELS, Sort, SortDirection, SortTarget};
pub(crate) use sort::{level_param, sort_param};
pub(crate) use source::SourceOffer;
pub(crate) use source::records_of;
pub use source::{Row, RowField, SourcePage, SourceQuery, TableSource, source_problems};
pub(crate) use spec::{ColumnSpec, FilterSpec, TableSpec};
pub use spec::{RecordUrl, TableAccess};
pub use summaries::{
    Average, Count, CustomSummary, IntoSummarizers, Range, RangeValues, Ranged, Sum, Summarizer, Summary,
};
pub use tab::{Is, Tab};

pub use crate::model_column::{RelationKey, RelationValue};
pub use crate::resource::TableQuery;
pub use crate::schema::props::{CalendarView, PlannerView};
pub use crate::schema::{
    Alignment, CardRole, Columns, ContainerSize, DateRange, DateStyle, FiltersLayout, FontFamily, FontWeight, IconSize,
    PhoneFormat, RecordActionsPosition, RecordClick, Responsive, TableDensity, TextSize, VerticalAlignment, Width,
};

/// The columns that a table's filters take unless it sets them: as many of four as keep 14rem each in
/// the filters' container, so one in a popover, a sheet or an aside, and four above a wide table.
pub const DEFAULT_FILTERS_COLUMNS: u8 = 4;

/// The longest search a table runs, in characters, as long as the search input takes.
pub const MAX_SEARCH_LENGTH: usize = 1000;

/// The most words a search is split into. A longer search is searched for as a whole, so that it
/// can't expand into an unbounded number of conditions.
pub const MAX_SEARCH_TERMS: usize = 50;

use std::marker::PhantomData;

pub(crate) use self::to_schema::action_problems;
use crate::form::tuples;
use crate::i18n::Label;
use crate::schema;

/// A column of a `Table<M>`.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a column of a `Table<{M}>`",
    label = "this column isn't bound to a column of `{M}`",
    note = "a table's columns take its own model's columns, as in `TextColumn::new(Post::title)` in a `Table<Post>`",
    note = "an `ImageColumn` is a column once `alt(..)` describes its images or `decorative()` says they need no \
            description"
)]
pub trait TableColumn<M>: Send + Sync + 'static {
    /// The column without its model, as the panel reads it.
    fn into_spec(self: Box<Self>) -> Box<dyn ColumnSpec>;
}

/// A filter of a `Table<M>`.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a filter of a `Table<{M}>`",
    label = "this filter isn't bound to a column of `{M}`",
    note = "a table's filters take its own model's columns, as in `TernaryFilter::new(Post::published)` in a \
            `Table<Post>`"
)]
pub trait TableFilter<M>: Send + Sync + 'static {
    /// The filter without its model, as the panel reads it.
    fn into_spec(self: Box<Self>) -> Box<dyn FilterSpec>;
}

impl<M: 'static> TableColumn<M> for Box<dyn TableColumn<M>> {
    fn into_spec(self: Box<Self>) -> Box<dyn ColumnSpec> {
        (*self).into_spec()
    }
}

impl<M: 'static> TableFilter<M> for Box<dyn TableFilter<M>> {
    fn into_spec(self: Box<Self>) -> Box<dyn FilterSpec> {
        (*self).into_spec()
    }
}

/// The list page of the model `M`.
///
/// ```ignore
/// Table::new()
///     .columns((
///         TextColumn::new(User::name).sortable().searchable(),
///         TextColumn::new(User::created_at).date_time(),
///         TextColumn::new(User::salary).money("EUR").visible_for(UserPolicy::view_salary),
///     ))
///     .filters([TernaryFilter::new(User::email_verified_at).name("verified")])
/// ```
///
/// A column that is [`hidden`](TextColumn::hidden), or whose `visible_for` ability the user fails, is
/// withheld: it leaves the schema, the records the page receives, and the search, sorts, filters and
/// groups on its column, unless another column shows that column. A relation follows its foreign
/// key: once `Post::category_id` is withheld, no group, filter or query builder's constraint reads
/// `Post::category`. Until `for_user` checks them for a user, every column with a `visible_for` is
/// withheld.
///
/// The search looks in the [`searchable`](TextColumn::searchable) columns and those that
/// [`searchable`](Self::searchable) adds. It splits the search into words, and finds the records
/// where each word matches one of those columns, unless
/// [`without_split_search_terms`](Self::without_split_search_terms) searches for it as a whole.
pub struct Table<M> {
    spec: TableSpec,
    model: PhantomData<fn() -> M>,
}

impl<M> From<Table<M>> for TableSpec {
    fn from(table: Table<M>) -> Self {
        table.spec.in_order()
    }
}

impl<M> Clone for Table<M> {
    fn clone(&self) -> Self {
        Self {
            spec: self.spec.clone(),
            model: PhantomData,
        }
    }
}

impl<M> std::fmt::Debug for Table<M> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_tuple("Table").field(&self.spec).finish()
    }
}

impl<M: 'static> Table<M> {
    /// Names one record in a relation manager's table.
    pub fn model_label(mut self, label: impl Into<Label>) -> Self {
        self.spec.model_label = Some(label.into());
        self
    }

    /// Names several records in a relation manager's table.
    pub fn plural_model_label(mut self, label: impl Into<Label>) -> Self {
        self.spec.plural_model_label = Some(label.into());
        self
    }

    /// A table with no columns.
    pub fn new() -> Self {
        Self {
            spec: TableSpec::default(),
            model: PhantomData,
        }
    }

    /// The table's schema, whose cards take their default places without the record's title: the
    /// first text column that isn't a badge heads them.
    pub fn to_schema(&self) -> schema::Table {
        self.spec.clone().in_order().to_schema()
    }
}

impl<M: 'static> Default for Table<M> {
    fn default() -> Self {
        Self::new()
    }
}

/// Columns that [`Table::columns`] accepts: a tuple of up to 32 columns, or an array or `Vec` of one
/// column type. Each shape has an implementation of its own, as
/// [`IntoComponents`](crate::form::IntoComponents) does, so that a column of another model is an
/// error at that column.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a list of table columns for this model",
    label = "expected a tuple, array or `Vec` of columns bound to this table's model",
    note = "write the columns as a tuple to mix types: `(TextColumn::new(Post::title), \
            IconColumn::new(Post::published).boolean())`",
    note = "for one column, write `[column]`",
    note = "a tuple holds up to 32 columns: call `.columns(..)` again with the rest",
    note = "an `ImageColumn` is a column once `alt(..)` describes its images or `decorative()` says they need no \
            description"
)]
pub trait IntoColumns<M> {
    /// The columns, without their model.
    fn into_columns(self) -> Vec<Box<dyn ColumnSpec>>;
}

/// Filters that [`Table::filters`] accepts: a tuple of up to 32 filters, or an array or `Vec` of one
/// filter type.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a list of table filters for this model",
    label = "expected a tuple, array or `Vec` of filters bound to this table's model",
    note = "write the filters as a tuple to mix types: `(TernaryFilter::new(Post::published), \
            SelectFilter::new(Post::status))`",
    note = "for one filter, write `[filter]`",
    note = "a tuple holds up to 32 filters: call `.filters(..)` again with the rest"
)]
pub trait IntoFilters<M> {
    /// The filters, without their model.
    fn into_filters(self) -> Vec<Box<dyn FilterSpec>>;
}

impl<M: 'static, C: TableColumn<M>, const N: usize> IntoColumns<M> for [C; N] {
    fn into_columns(self) -> Vec<Box<dyn ColumnSpec>> {
        Vec::from(self).into_columns()
    }
}

impl<M: 'static, C: TableColumn<M>> IntoColumns<M> for Vec<C> {
    fn into_columns(self) -> Vec<Box<dyn ColumnSpec>> {
        self.into_iter().map(|column| Box::new(column).into_spec()).collect()
    }
}

impl<M: 'static, F: TableFilter<M>, const N: usize> IntoFilters<M> for [F; N] {
    fn into_filters(self) -> Vec<Box<dyn FilterSpec>> {
        Vec::from(self).into_filters()
    }
}

impl<M: 'static, F: TableFilter<M>> IntoFilters<M> for Vec<F> {
    fn into_filters(self) -> Vec<Box<dyn FilterSpec>> {
        self.into_iter().map(|filter| Box::new(filter).into_spec()).collect()
    }
}

macro_rules! tuple_lists {
    ($($c:ident),+) => {
        impl<M: 'static, $($c: TableColumn<M>),+> IntoColumns<M> for ($($c,)+) {
            fn into_columns(self) -> Vec<Box<dyn ColumnSpec>> {
                #[expect(non_snake_case, reason = "the bindings reuse the type parameters' names")]
                let ($($c,)+) = self;
                vec![$(Box::new($c).into_spec()),+]
            }
        }

        impl<M: 'static, $($c: TableFilter<M>),+> IntoFilters<M> for ($($c,)+) {
            fn into_filters(self) -> Vec<Box<dyn FilterSpec>> {
                #[expect(non_snake_case, reason = "the bindings reuse the type parameters' names")]
                let ($($c,)+) = self;
                vec![$(Box::new($c).into_spec()),+]
            }
        }
    };
}

tuples!(tuple_lists);
