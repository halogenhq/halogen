//! The list page of a resource, built from columns and filters bound to typed model columns.

mod builder;
mod cards;
mod column;
pub(crate) mod columns;
mod count;
mod filter;
pub(crate) mod filters;
mod group;
mod layout;
mod pagination;
mod query;
pub(crate) mod reorder;
pub(crate) mod saved_view;
pub(crate) mod search;
pub(crate) mod sort;
mod source;
mod summaries;
mod tab;
#[cfg(test)]
mod tests;
mod to_schema;

pub(crate) use column::column;
pub use column::{Collation, Column, Nulls};
pub use columns::checkbox_column::CheckboxColumn;
pub use columns::color_column::{ColorColumn, Colors};
pub use columns::icon_column::{IconColumn, ListItems, Listed};
pub use columns::image_column::{Described, ImageColumn, Undescribed};
pub use columns::select_column::SelectColumn;
pub use columns::text_column::{Aggregated, Computed, Counted, Joined, Loaded, Related, Stored, TextColumn};
pub use columns::text_input_column::TextInputColumn;
pub use columns::toggle_column::ToggleColumn;
pub(crate) use count::{limited_total, reversed_window};
pub use filter::{
    Constraint, Filter, FilterValue, FiltersFormPart, FiltersGrid, FiltersSection, IntoFiltersFormParts,
    MAX_FILTER_DEPTH, MAX_FILTER_VALUES,
};
pub(crate) use filter::{FiltersForm, filter, filter_modifiers, filters_form_problems, read_filter_key};
pub use filters::custom::{FilterForm, HostFilter, Indicator};
pub use filters::date_filter::DateFilter;
pub use filters::query_builder::{
    BooleanConstraint, BuilderConstraint, DateConstraint, DateOperator, IntoConstraints, MAX_DEPTH, MAX_RULES,
    NumberConstraint, NumberOperator, QueryBuilder, RelationshipConstraint, SelectConstraint, TextConstraint,
    TextOperator,
};
pub use filters::query_filter::QueryFilter;
pub(crate) use filters::select_filter::option_text;
pub use filters::select_filter::{EMPTY_OPTION, SelectFilter};
pub use filters::ternary_filter::TernaryFilter;
pub use filters::trashed_filter::{Trashed, TrashedFilter};
pub use group::{Group, GroupOrder, GroupSpec, IntoGroups};
pub use layout::{CollapsiblePanel, ColumnGroup, IntoLayoutComponents, LayoutComponent, Part, Split, Stack};
pub use pagination::{MAX_CLIENT_SIDE_RECORDS, MAX_SELECTABLE_RECORDS, PER_PAGE_OPTIONS, PaginationMode};
pub use query::LazyStates;
pub use reorder::ReorderColumn;
pub use search::{IntoSearchColumns, MAX_ENGINE_RESULTS, MAX_RELATED_MATCHES, SearchColumn, SearchMode};
pub use sort::{MAX_SORT_LEVELS, Sort, SortDirection, SortTarget, level_param, sort_param};
pub use source::{Row, RowField, SourcePage, SourceQuery, TableSource, source_problems};
pub use summaries::{Average, Count, IntoSummarizers, Range, RangeValues, Ranged, Sum, Summarizer, Summary};
pub use tab::{Is, Tab};

pub use crate::model_column::{RelationKey, RelationValue};
pub use crate::schema::{
    Alignment, CardRole, ColumnManagerLayout, Columns, ContainerSize, DateStyle, FiltersLayout, FontFamily, FontWeight,
    IconSize, RecordActionsPosition, RecordClick, Responsive, TableDensity, TextSize, VerticalAlignment, Width,
};

/// The query-string key that names a list's open [`Tab`], as in `?tab=published`. A
/// [`TableQuery`] holds it among its filters, so that a table's constraints read it as they read
/// the filters' values.
///
/// [`TableQuery`]: crate::resource::TableQuery
pub const TAB: &str = "tab";

/// The columns that a table's filters take unless it sets them: as many of four as keep 14rem each in
/// the filters' container, so one in a popover, a sheet or an aside, and four above a wide table.
pub const DEFAULT_FILTERS_COLUMNS: u8 = 4;

/// The longest search a table runs, in characters, as long as the search input takes.
pub const MAX_SEARCH_LENGTH: usize = 1000;

/// The most words a search is split into. A longer search is searched for as a whole, so that it
/// can't expand into an unbounded number of conditions.
pub const MAX_SEARCH_TERMS: usize = 50;

use std::any::Any;
use std::sync::Arc;
use std::time::Duration;

use serde_json::Value;

pub(crate) use self::to_schema::action_problems;
use crate::broadcast::LiveEvent;
use crate::entries::{Infolist, InfolistAccess};
use crate::form::tuples;
use crate::i18n::Label;
use crate::resource::RecordOptions;
use crate::schema;
use crate::schema::{Color, ColumnLayout, Icon};
use pagination::Pagination;
use sort::DefaultLevel;

/// A column of a `Table<M>`.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a column of a `Table<{M}>`",
    label = "this column isn't bound to a column of `{M}`",
    note = "a table's columns take its own model's columns, as in `TextColumn::new(Post::title)` in a `Table<Post>`",
    note = "an `ImageColumn` is a column once `alt(..)` describes its images or `decorative()` says they need no description"
)]
pub trait TableColumn<M>: Send + Sync + 'static {
    /// The column's schema.
    fn to_schema(&self) -> schema::Column;

    /// The props every column has.
    fn column(&self) -> &Column;

    /// The props every column has, to change.
    fn column_mut(&mut self) -> &mut Column;

    /// The value that the column computes from `record`, which a computed column shows rather than
    /// one of the record's attributes.
    fn state(&self, _record: &M) -> Option<Value> {
        None
    }

    /// What the column's closures, such as `tooltip_with`, give the cell of `record`.
    fn cell_state(&self, _record: &M) -> Option<schema::CellState> {
        None
    }

    /// Renders `value`, the record's value of the column, as the row carries it, such as a Markdown
    /// column's text as sanitized HTML.
    fn render_value(&self, _value: &mut Value) {}

    /// The summaries of the column's values that the table's footer and group rows show.
    fn summaries(&self) -> &[Summary] {
        &[]
    }

    /// Whether the list computes the column's value apart from its rows, once the table shows.
    fn is_lazy(&self) -> bool {
        false
    }

    /// The related records that a relationship select column offers, none for any other column.
    fn relationship(&self) -> Option<&crate::resource::RecordOptions> {
        None
    }

    /// The values of a [`loaded`](TextColumn::loaded) column for `records`, in their order, which
    /// one call reads for them all; none for any other column.
    fn load(&self, _records: &[&M]) -> Option<crate::resource::BoxFuture<'static, Vec<Value>>> {
        None
    }
}

/// A filter of a `Table<M>`.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a filter of a `Table<{M}>`",
    label = "this filter isn't bound to a column of `{M}`",
    note = "a table's filters take its own model's columns, as in `TernaryFilter::new(Post::published)` in a `Table<Post>`"
)]
pub trait TableFilter<M>: Send + Sync + 'static {
    /// The filter's schema.
    fn to_schema(&self) -> schema::Filter;

    /// The props every filter has.
    fn filter(&self) -> &Filter;

    /// What the query-string value asks of the list query, or `None` to ignore a value the filter
    /// doesn't understand.
    fn constraint(&self, value: &FilterValue) -> Option<Constraint>;

    /// What the filter asks of the list query while the query string sets no value of it: nothing,
    /// unless its method also runs on either choice.
    fn blank_constraint(&self) -> Option<Constraint> {
        None
    }

    /// The resource's `#[ternary(name)]` method that applies the filter, if any.
    fn ternary_method(&self) -> Option<&'static str> {
        None
    }

    /// The form that collects the filter's value, which validates it before the list reads it: a
    /// custom [`QueryFilter`]'s. None by default.
    fn form(&self) -> Option<&dyn FilterForm> {
        None
    }

    /// The filter without what it offers on the model columns that `withheld` names, which the
    /// table withholds from the user, or `None` to keep it as it is: a query builder drops their
    /// constraints, so that its rules can't probe their values.
    fn without_columns(&self, _withheld: &dyn Fn(&str) -> bool) -> Option<Arc<dyn TableFilter<M>>> {
        None
    }

    /// The related records that a relationship filter offers, and how it labels them. None by
    /// default.
    fn record_options(&self) -> Option<&RecordOptions> {
        None
    }

    /// The JSON Schema 2020-12 of the filter's value, which a client that lists the records without
    /// the panel's pages, such as an MCP client, sends as JSON, and [`FilterValue::from_json`]
    /// reads: any text by default, and `false`, which no value passes, for a value that JSON Schema
    /// doesn't describe.
    fn json_schema(&self) -> schemars::Schema {
        crate::form::json_schema::schema(serde_json::json!({ "type": "string" }))
    }
}

impl<M: 'static> TableColumn<M> for Box<dyn TableColumn<M>> {
    fn to_schema(&self) -> schema::Column {
        (**self).to_schema()
    }

    fn column(&self) -> &Column {
        (**self).column()
    }

    fn column_mut(&mut self) -> &mut Column {
        (**self).column_mut()
    }

    fn state(&self, record: &M) -> Option<Value> {
        (**self).state(record)
    }

    fn cell_state(&self, record: &M) -> Option<schema::CellState> {
        (**self).cell_state(record)
    }

    fn render_value(&self, value: &mut Value) {
        (**self).render_value(value);
    }

    fn summaries(&self) -> &[Summary] {
        (**self).summaries()
    }

    fn is_lazy(&self) -> bool {
        (**self).is_lazy()
    }

    fn relationship(&self) -> Option<&crate::resource::RecordOptions> {
        (**self).relationship()
    }

    fn load(&self, records: &[&M]) -> Option<crate::resource::BoxFuture<'static, Vec<Value>>> {
        (**self).load(records)
    }
}

impl<M: 'static> TableFilter<M> for Box<dyn TableFilter<M>> {
    fn to_schema(&self) -> schema::Filter {
        (**self).to_schema()
    }

    fn filter(&self) -> &Filter {
        (**self).filter()
    }

    fn constraint(&self, value: &FilterValue) -> Option<Constraint> {
        (**self).constraint(value)
    }

    fn blank_constraint(&self) -> Option<Constraint> {
        (**self).blank_constraint()
    }

    fn ternary_method(&self) -> Option<&'static str> {
        (**self).ternary_method()
    }

    fn form(&self) -> Option<&dyn FilterForm> {
        (**self).form()
    }

    fn without_columns(&self, withheld: &dyn Fn(&str) -> bool) -> Option<Arc<dyn TableFilter<M>>> {
        (**self).without_columns(withheld)
    }

    fn json_schema(&self) -> schemars::Schema {
        (**self).json_schema()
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
/// withheld: it leaves the schema, the records the page receives, and the search, sorts and filters
/// on its column, unless another column shows that column. Until [`for_user`](Self::for_user)
/// checks them for a user, every column with a `visible_for` is withheld.
///
/// The search looks in the [`searchable`](TextColumn::searchable) columns and those that
/// [`searchable`](Self::searchable) adds. It splits the search into words, and finds the records
/// where each word matches one of those columns, unless
/// [`without_split_search_terms`](Self::without_split_search_terms) searches for it as a whole.
pub struct Table<M> {
    model_label: Option<Label>,
    plural_model_label: Option<Label>,
    /// The columns but the hidden ones, and once `visible_for` checked them for a user, but those the
    /// user may not see.
    columns: Vec<Arc<dyn TableColumn<M>>>,
    /// The names of the columns that the table withholds.
    withheld: Vec<&'static str>,
    /// Whether `for_user` checked the columns' `visible_for` for a user.
    visibility_checked: bool,
    /// The names of the relation columns, which `#[halogen::resource]` reads from their paths.
    relation_keys: Vec<RelationKey>,
    /// The model columns that `searchable` adds to the search.
    searched_columns: Vec<&'static str>,
    /// The text columns that a full-text index covers, which `#[halogen::resource]` reads at boot.
    full_text_index: Vec<&'static str>,
    pub(crate) split_search_terms: bool,
    search_method: Option<&'static str>,
    pub(crate) search_mode: SearchMode,
    search_language: Option<&'static str>,
    search_placeholder: Option<Label>,
    search_debounce: Option<Duration>,
    search_on_blur: bool,
    filters: Vec<Arc<dyn TableFilter<M>>>,
    filters_layout: Option<FiltersLayout>,
    filters_form_columns: Option<Responsive<u8>>,
    filters_form: FiltersForm,
    tabs: Vec<Tab<M>>,
    default_tab: Option<&'static str>,
    pagination: Pagination,
    default_sort: Vec<DefaultLevel>,
    /// The model column that keeps the order that the user puts the records in.
    reorder: Option<&'static str>,
    reorder_direction: Option<SortDirection>,
    groups: Vec<GroupSpec>,
    default_group: Option<&'static str>,
    record_url: RowLink<M>,
    create_another: bool,
    empty_state: EmptyState,
    poll: Option<Duration>,
    poll_toggle: bool,
    /// Whether a broadcast change refreshes the list at once, rather than offering a refresh.
    live_auto: bool,
    /// The host's events that refresh the list beside the panel's own writes.
    live_events: Vec<LiveEvent>,
    selectable: bool,
    without_query_persistence: bool,
    lazy_loaded: bool,
    pub(crate) without_saved_views: bool,
    density: Option<TableDensity>,
    column_manager_layout: Option<ColumnManagerLayout>,
    column_manager_columns: Option<u8>,
    record_actions_position: Option<RecordActionsPosition>,
    /// The columns layout, whose columns are among `columns`.
    layout: Vec<ColumnLayout>,
    content_grid: Option<Responsive<u8>>,
    column_groups: Vec<schema::ColumnGroup>,
    heading: Option<String>,
    description: Option<String>,
    striped: bool,
    column_borders: bool,
    without_stacked_on_mobile: bool,
    read_only: ReadOnly,
    record_click: Option<RecordClick>,
    open_record_url_in_new_tab: bool,
    record_color: Option<ArcRecordColor<M>>,
    expansion: Option<Arc<Infolist<M>>>,
    expansion_access: Option<InfolistAccess>,
    expand_single: bool,
}

impl<M> std::fmt::Debug for Table<M> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Table")
            .field("visibility_checked", &self.visibility_checked)
            .field("split_search_terms", &self.split_search_terms)
            .field("search_method", &self.search_method)
            .field("search_language", &self.search_language)
            .field("search_on_blur", &self.search_on_blur)
            .field("default_tab", &self.default_tab)
            .field("default_group", &self.default_group)
            .field("create_another", &self.create_another)
            .field("poll_toggle", &self.poll_toggle)
            .field("live_auto", &self.live_auto)
            .field("live_events", &self.live_events)
            .field("selectable", &self.selectable)
            .field("without_query_persistence", &self.without_query_persistence)
            .field("lazy_loaded", &self.lazy_loaded)
            .field("without_saved_views", &self.without_saved_views)
            .field("heading", &self.heading)
            .field("description", &self.description)
            .field("striped", &self.striped)
            .field("column_borders", &self.column_borders)
            .field("without_stacked_on_mobile", &self.without_stacked_on_mobile)
            .field("open_record_url_in_new_tab", &self.open_record_url_in_new_tab)
            .field("expand_single", &self.expand_single)
            .finish_non_exhaustive()
    }
}

/// What a list says when it has no records at all.
#[derive(Debug, Clone, Default)]
struct EmptyState {
    heading: Option<String>,
    description: Option<String>,
    icon: Option<Icon>,
    /// The names of the list page's header actions that it offers.
    actions: Vec<&'static str>,
    component: Option<schema::EmptyStateComponent>,
}

type ArcRecordColor<M> = Arc<dyn Fn(&M) -> Option<Color> + Send + Sync>;

/// Whether a table is read-only for a user.
#[derive(Clone)]
enum ReadOnly {
    /// For no one, as by default.
    Never,
    /// For the users whom the `BoxAbility<U>` allows, which `Table::visible_for` checks against the
    /// panel's user type. Until it does, the table is read-only.
    When(Arc<dyn Any + Send + Sync>),
    /// As `visible_for` found for its user.
    Checked(bool),
}

/// Where a row of the list leads, which [`Table::record_url_of`] tells.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RecordUrl {
    /// The record's edit page, or its View page when the user may view but not update it.
    Page,
    /// The URL that [`Table::record_url_with`] gives the record.
    Url(String),
    /// Nowhere: the row isn't a link.
    Disabled,
}

type ArcRecordUrl<M> = Arc<dyn Fn(&M) -> Option<String> + Send + Sync>;

enum RowLink<M> {
    Page,
    Custom(ArcRecordUrl<M>),
    Disabled,
}

impl<M> Clone for RowLink<M> {
    fn clone(&self) -> Self {
        match self {
            Self::Page => Self::Page,
            Self::Custom(url) => Self::Custom(Arc::clone(url)),
            Self::Disabled => Self::Disabled,
        }
    }
}

impl<M: 'static> Table<M> {
    /// Names one record in a relation manager's table.
    pub fn model_label(mut self, label: impl Into<Label>) -> Self {
        self.model_label = Some(label.into());
        self
    }

    /// Names several records in a relation manager's table.
    pub fn plural_model_label(mut self, label: impl Into<Label>) -> Self {
        self.plural_model_label = Some(label.into());
        self
    }

    #[doc(hidden)]
    pub fn relation_labels(&self, mut labels: crate::resource::Labels) -> crate::resource::Labels {
        if let Some(label) = &self.model_label {
            assert!(
                label.words().is_some() || self.plural_model_label.is_some(),
                "give `plural_model_label` too for a translated model label"
            );
            labels = labels.model_label(label.clone());
        }
        if let Some(label) = &self.plural_model_label {
            labels = labels.plural_model_label(label.clone());
        }
        labels
    }

    /// A table with no columns.
    pub fn new() -> Self {
        Self {
            model_label: None,
            plural_model_label: None,
            columns: Vec::new(),
            withheld: Vec::new(),
            visibility_checked: false,
            relation_keys: Vec::new(),
            searched_columns: Vec::new(),
            full_text_index: Vec::new(),
            split_search_terms: true,
            search_method: None,
            search_mode: SearchMode::Contains,
            search_language: None,
            search_placeholder: None,
            search_debounce: None,
            search_on_blur: false,
            filters: Vec::new(),
            filters_layout: None,
            filters_form_columns: None,
            filters_form: FiltersForm::default(),
            tabs: Vec::new(),
            default_tab: None,
            pagination: Pagination::default(),
            default_sort: Vec::new(),
            reorder: None,
            reorder_direction: None,
            groups: Vec::new(),
            default_group: None,
            record_url: RowLink::Page,
            create_another: true,
            empty_state: EmptyState::default(),
            poll: None,
            poll_toggle: false,
            live_auto: false,
            live_events: Vec::new(),
            selectable: false,
            without_query_persistence: false,
            lazy_loaded: false,
            without_saved_views: false,
            density: None,
            column_manager_layout: None,
            column_manager_columns: None,
            record_actions_position: None,
            layout: Vec::new(),
            content_grid: None,
            column_groups: Vec::new(),
            heading: None,
            description: None,
            striped: false,
            column_borders: false,
            without_stacked_on_mobile: false,
            read_only: ReadOnly::Never,
            record_click: None,
            open_record_url_in_new_tab: false,
            record_color: None,
            expansion: None,
            expansion_access: None,
            expand_single: false,
        }
    }
}

impl<M> Clone for Table<M> {
    fn clone(&self) -> Self {
        Self {
            model_label: self.model_label.clone(),
            plural_model_label: self.plural_model_label.clone(),
            columns: self.columns.clone(),
            withheld: self.withheld.clone(),
            visibility_checked: self.visibility_checked,
            relation_keys: self.relation_keys.clone(),
            searched_columns: self.searched_columns.clone(),
            full_text_index: self.full_text_index.clone(),
            split_search_terms: self.split_search_terms,
            search_method: self.search_method,
            search_mode: self.search_mode,
            search_language: self.search_language,
            search_placeholder: self.search_placeholder.clone(),
            search_debounce: self.search_debounce,
            search_on_blur: self.search_on_blur,
            filters: self.filters.clone(),
            filters_layout: self.filters_layout,
            filters_form_columns: self.filters_form_columns,
            filters_form: self.filters_form.clone(),
            tabs: self.tabs.clone(),
            default_tab: self.default_tab,
            pagination: self.pagination.clone(),
            default_sort: self.default_sort.clone(),
            reorder: self.reorder,
            reorder_direction: self.reorder_direction,
            groups: self.groups.clone(),
            default_group: self.default_group,
            record_url: self.record_url.clone(),
            create_another: self.create_another,
            empty_state: self.empty_state.clone(),
            poll: self.poll,
            poll_toggle: self.poll_toggle,
            live_auto: self.live_auto,
            live_events: self.live_events.clone(),
            selectable: self.selectable,
            without_query_persistence: self.without_query_persistence,
            lazy_loaded: self.lazy_loaded,
            without_saved_views: self.without_saved_views,
            density: self.density,
            column_manager_layout: self.column_manager_layout,
            column_manager_columns: self.column_manager_columns,
            record_actions_position: self.record_actions_position,
            layout: self.layout.clone(),
            content_grid: self.content_grid,
            column_groups: self.column_groups.clone(),
            heading: self.heading.clone(),
            description: self.description.clone(),
            striped: self.striped,
            column_borders: self.column_borders,
            without_stacked_on_mobile: self.without_stacked_on_mobile,
            read_only: self.read_only.clone(),
            record_click: self.record_click,
            open_record_url_in_new_tab: self.open_record_url_in_new_tab,
            record_color: self.record_color.clone(),
            expansion: self.expansion.clone(),
            expansion_access: self.expansion_access.clone(),
            expand_single: self.expand_single,
        }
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
    note = "write the columns as a tuple to mix types: `(TextColumn::new(Post::title), IconColumn::new(Post::published).boolean())`",
    note = "a tuple holds up to 32 columns: call `.columns(..)` again with the rest",
    note = "an `ImageColumn` is a column once `alt(..)` describes its images or `decorative()` says they need no description"
)]
pub trait IntoColumns<M> {
    /// The columns, boxed.
    fn into_columns(self) -> Vec<Box<dyn TableColumn<M>>>;
}

/// Filters that [`Table::filters`] accepts: a tuple of up to 32 filters, or an array or `Vec` of one
/// filter type.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a list of table filters for this model",
    label = "expected a tuple, array or `Vec` of filters bound to this table's model",
    note = "write the filters as a tuple to mix types: `(TernaryFilter::new(Post::published), SelectFilter::new(Post::status))`",
    note = "a tuple holds up to 32 filters: call `.filters(..)` again with the rest"
)]
pub trait IntoFilters<M> {
    /// The filters, boxed.
    fn into_filters(self) -> Vec<Box<dyn TableFilter<M>>>;
}

impl<M: 'static, C: TableColumn<M>, const N: usize> IntoColumns<M> for [C; N] {
    fn into_columns(self) -> Vec<Box<dyn TableColumn<M>>> {
        Vec::from(self).into_columns()
    }
}

impl<M: 'static, C: TableColumn<M>> IntoColumns<M> for Vec<C> {
    fn into_columns(self) -> Vec<Box<dyn TableColumn<M>>> {
        self.into_iter()
            .map(|column| Box::new(column) as Box<dyn TableColumn<M>>)
            .collect()
    }
}

impl<M: 'static, F: TableFilter<M>, const N: usize> IntoFilters<M> for [F; N] {
    fn into_filters(self) -> Vec<Box<dyn TableFilter<M>>> {
        Vec::from(self).into_filters()
    }
}

impl<M: 'static, F: TableFilter<M>> IntoFilters<M> for Vec<F> {
    fn into_filters(self) -> Vec<Box<dyn TableFilter<M>>> {
        self.into_iter()
            .map(|filter| Box::new(filter) as Box<dyn TableFilter<M>>)
            .collect()
    }
}

macro_rules! tuple_lists {
    ($($c:ident),+) => {
        impl<M: 'static, $($c: TableColumn<M>),+> IntoColumns<M> for ($($c,)+) {
            fn into_columns(self) -> Vec<Box<dyn TableColumn<M>>> {
                #[expect(non_snake_case, reason = "the bindings reuse the type parameters' names")]
                let ($($c,)+) = self;
                vec![$(Box::new($c)),+]
            }
        }

        impl<M: 'static, $($c: TableFilter<M>),+> IntoFilters<M> for ($($c,)+) {
            fn into_filters(self) -> Vec<Box<dyn TableFilter<M>>> {
                #[expect(non_snake_case, reason = "the bindings reuse the type parameters' names")]
                let ($($c,)+) = self;
                vec![$(Box::new($c)),+]
            }
        }
    };
}

tuples!(tuple_lists);
