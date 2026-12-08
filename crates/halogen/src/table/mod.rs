//! The list page of a resource, built from columns and filters bound to typed model columns.

mod cards;
mod column;
pub(crate) mod columns;
mod count;
mod filter;
pub(crate) mod filters;
mod group;
mod layout;
mod pagination;
pub(crate) mod saved_view;
pub(crate) mod search;
pub(crate) mod sort;
mod source;
mod tab;

pub(crate) use column::column;
pub use column::{Collation, Column, Nulls};
pub use columns::checkbox_column::CheckboxColumn;
pub use columns::color_column::{ColorColumn, Colors};
pub use columns::icon_column::{IconColumn, ListItems, Listed};
pub use columns::image_column::{Described, ImageColumn, Undescribed};
pub use columns::select_column::SelectColumn;
pub use columns::text_column::{Aggregated, Computed, Counted, Related, Stored, TextColumn};
pub use columns::text_input_column::TextInputColumn;
pub use columns::toggle_column::ToggleColumn;
pub use count::{limited_total, reversed_window};
pub use filter::{
    Constraint, Filter, FilterValue, FiltersFormPart, FiltersGrid, FiltersSection, IntoFiltersFormParts,
    MAX_FILTER_DEPTH, MAX_FILTER_VALUES,
};
pub(crate) use filter::{FiltersForm, filter, filter_modifiers, filters_form_problems, read_filter_key};
pub use filters::custom::{FilterForm, Indicator};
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
pub use layout::{ColumnGroup, IntoLayoutComponents, LayoutComponent, Panel, Part, Split, Stack};
pub use pagination::{MAX_CLIENT_SIDE_RECORDS, MAX_SELECTABLE_RECORDS, PER_PAGE_OPTIONS, PaginationMode};
pub use search::{MAX_ENGINE_RESULTS, MAX_RELATED_MATCHES, SearchMode};
pub use sort::{MAX_SORT_LEVELS, Sort, SortDirection, SortTarget, level_param, sort_param};
pub use source::{Row, RowField, SourcePage, SourceQuery, TableSource, source_problems};
pub use tab::{Is, Tab};

pub use crate::model_column::{RelationKey, RelationValue};
pub use crate::schema::{
    Alignment, CardRole, ColumnManagerLayout, Columns, ContainerSize, DateStyle, FiltersLayout, FontFamily, FontWeight,
    IconSize, RecordActionsPosition, RecordClick, Responsive, TableDensity, TextSize, VerticalAlignment, Width,
};

/// The query-string key that names a list's open [`Tab`], as in `?tab=published`. A
/// [`TableQuery`] holds it among its filters, so that a table's constraints read it as they read
/// the filters' values.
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
use std::borrow::Borrow;
use std::sync::Arc;
use std::time::Duration;

use serde_json::{Map, Value};

use crate::action::ActionName;
use crate::entries::{Infolist, InfolistAccess};
use crate::form::{OPTIONS_LIMIT, tuples};
use crate::i18n::Label;
#[cfg(feature = "custom-components")]
use crate::render_hook::HookComponent;
use crate::resource::{BoxAbility, PageHeaders, TableQuery};
use crate::schema::props::SortLevel;
use crate::schema::{ActionItem, Color, ColumnLayout, EntryStates, Icon};
use crate::url::is_safe_url;
use crate::{IntoModelColumns, ModelColumn, schema};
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

    /// What the column's closures, such as `tooltip_using`, give the cell of `record`.
    fn cell_state(&self, _record: &M) -> Option<schema::CellState> {
        None
    }

    /// Renders `value`, the record's value of the column, as the row carries it, such as a Markdown
    /// column's text as sanitized HTML.
    fn render_value(&self, _value: &mut Value) {}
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
}

/// The list page of the model `M`.
///
/// ```ignore
/// Table::new()
///     .columns((
///         TextColumn::new(User::name).sortable().searchable(),
///         TextColumn::new(User::created_at).date_time(),
///         TextColumn::new(User::salary).money("EUR").visible_when(UserPolicy::view_salary),
///     ))
///     .filters([TernaryFilter::new(User::email_verified_at).name("verified")])
/// ```
///
/// A column that is [`hidden`](TextColumn::hidden), or whose `visible_when` the user fails, is
/// withheld: it leaves the schema, the records the page receives, and the search, sorts and filters
/// on its column, unless another column shows that column. Until [`visible_to`](Self::visible_to)
/// checks them for a user, every column with a `visible_when` is withheld.
///
/// The search looks in the [`searchable`](TextColumn::searchable) columns and those that
/// [`searchable`](Self::searchable) adds. It splits the search into words, and finds the records
/// where each word matches one of those columns, unless
/// [`split_search_terms(false)`](Self::split_search_terms) searches for it as a whole.
pub struct Table<M> {
    /// The columns but the hidden ones, and once `visible_to` checked them for a user, but those the
    /// user may not see.
    columns: Vec<Arc<dyn TableColumn<M>>>,
    /// The names of the columns that the table withholds.
    withheld: Vec<&'static str>,
    /// Whether `visible_to` checked the columns' `visible_when` for a user.
    visibility_checked: bool,
    /// The names of the relation columns, which `#[halogen::resource]` reads from their paths.
    relation_keys: Vec<RelationKey>,
    /// The model columns that `searchable` adds to the search.
    searched_columns: Vec<&'static str>,
    split_search_terms: bool,
    search_method: Option<&'static str>,
    search_mode: SearchMode,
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
    groups: Vec<GroupSpec>,
    default_group: Option<&'static str>,
    record_url: RowLink<M>,
    create_another: bool,
    empty_state: EmptyState,
    poll: Option<Duration>,
    poll_toggle: bool,
    /// Whether a broadcast change refreshes the list at once, rather than offering a refresh.
    live_auto: bool,
    selectable: bool,
    without_query_persistence: bool,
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
    /// For the users whom the `BoxAbility<U>` allows, which `Table::visible_to` checks against the
    /// panel's user type. Until it does, the table is read-only.
    When(Arc<dyn Any + Send + Sync>),
    /// As `visible_to` found for its user.
    Checked(bool),
}

/// Where a row of the list leads, which [`Table::record_url_of`] tells.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RecordUrl {
    /// The record's edit page, or its View page when the user may view but not update it.
    Page,
    /// The URL that [`Table::record_url`] gives the record.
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
    /// A table with no columns.
    pub fn new() -> Self {
        Self {
            columns: Vec::new(),
            withheld: Vec::new(),
            visibility_checked: false,
            relation_keys: Vec::new(),
            searched_columns: Vec::new(),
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
            groups: Vec::new(),
            default_group: None,
            record_url: RowLink::Page,
            create_another: true,
            empty_state: EmptyState::default(),
            poll: None,
            poll_toggle: false,
            live_auto: false,
            selectable: false,
            without_query_persistence: false,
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

    /// The table that `#[halogen::resource]` builds, which names its relation columns by `keys`,
    /// read from the paths of their relations in the resource's `table()`.
    pub fn with_relation_keys(keys: impl IntoIterator<Item = RelationKey>) -> Self {
        Self {
            relation_keys: keys.into_iter().collect(),
            ..Self::new()
        }
    }

    /// Adds columns after the ones the table already has. Pass a tuple of up to 32 to mix column
    /// types, or an array or `Vec` of one type.
    ///
    /// # Panics
    ///
    /// When a relation column's relation has no name, because the table isn't a
    /// `#[halogen::resource]`'s, or its `table()` doesn't write the relation as a path.
    #[track_caller]
    pub fn columns(mut self, columns: impl IntoColumns<M>) -> Self {
        for column in columns.into_columns() {
            self.add_column(column);
        }
        self
    }

    /// Adds `column` after the table's other columns, and gives its name, or `None` when it is
    /// [`hidden`](TextColumn::hidden).
    #[track_caller]
    fn add_column(&mut self, mut column: Box<dyn TableColumn<M>>) -> Option<String> {
        column.column_mut().name_relation(&self.relation_keys);
        let base = column.column();
        let name = base.name();
        if base.is_hidden() || base.has_visibility_check() {
            self.withheld.push(name);
        }
        if base.is_hidden() {
            return None;
        }
        self.columns.push(Arc::from(column));
        Some(name.to_owned())
    }

    /// Lays each record out as a card of its columns, as `layout` places them, rather than as a row
    /// of cells, on every screen, and adds the columns after the table's other columns. `layout` is
    /// a tuple of up to 32 columns, [`Split`]s, [`Stack`]s and [`Panel`]s, one above the other:
    ///
    /// ```ignore
    /// table.columns_layout((
    ///     Split::new((
    ///         ImageColumn::new(Venue::photos).decorative(),
    ///         Stack::new((TextColumn::new(Venue::name).weight(FontWeight::SemiBold), TextColumn::new(Venue::city))),
    ///     ))
    ///     .from(ContainerSize::Md),
    ///     Panel::new((TextColumn::new(Venue::capacity).numeric(0),)).collapsible(),
    /// ))
    /// ```
    ///
    /// The cards have no header, so the list sorts through a select of its sortable columns, and
    /// [`content_grid`](Self::content_grid) sets them side by side.
    ///
    /// # Panics
    ///
    /// When a relation column's relation has no name, as [`columns`](Self::columns) does.
    #[track_caller]
    pub fn columns_layout(mut self, layout: impl IntoLayoutComponents<M>) -> Self {
        for part in layout.into_parts() {
            if let Some(part) = part.into_layout(&mut |column| self.add_column(column)) {
                self.layout.push(part);
            }
        }
        self
    }

    /// Sets the cards of the [`columns_layout`](Self::columns_layout) side by side, `columns` of
    /// them by the list's container size, as in `Responsive::new(1).at(ContainerSize::Md, 2).at(ContainerSize::Xl, 3)`.
    /// One card fills each line without it.
    pub fn content_grid(mut self, columns: impl Into<crate::schema::Columns>) -> Self {
        self.content_grid = Some(columns.into().into_responsive());
        self
    }

    /// Adds the columns of `group` after the table's other columns, under its heading.
    ///
    /// # Panics
    ///
    /// When a relation column's relation has no name, as [`columns`](Self::columns) does.
    #[track_caller]
    pub fn column_group(mut self, mut group: ColumnGroup<M>) -> Self {
        let names = std::mem::take(&mut group.columns)
            .into_iter()
            .filter_map(|column| self.add_column(column))
            .collect();
        self.column_groups.push(group.to_schema(names));
        self
    }

    /// Sets the heading above the table. A dashboard's table widget heads its table with the
    /// widget's own heading.
    pub fn heading(mut self, heading: impl Into<String>) -> Self {
        self.heading = Some(heading.into());
        self
    }

    /// Sets the text under the table's [`heading`](Self::heading).
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Tints every other row, which helps the eye follow a row across a wide table.
    pub fn striped(mut self) -> Self {
        self.striped = true;
        self
    }

    /// Parts the columns with lines, as the rows are.
    pub fn column_borders(mut self) -> Self {
        self.column_borders = true;
        self
    }

    /// Shows the table's rows as rows of cells on phones too, which scroll sideways. By default a
    /// phone shows each row as a card of label and value pairs, with the row's actions and a select
    /// that sorts the list, since every list is one that someone works through on a phone.
    pub fn without_stacked_on_mobile(mut self) -> Self {
        self.without_stacked_on_mobile = true;
        self
    }

    /// Makes the table read-only for the users whom `ability` allows, a policy method that takes no
    /// record, as in `PostPolicy::read_only`: it offers them no record or toolbar action, no column
    /// action and no selection, and the panel refuses their run of one of its actions with a `403`,
    /// unless the record's View or edit page offers that action too. It is checked on each request.
    pub fn read_only_when<U, F, K>(mut self, ability: F) -> Self
    where
        U: Send + Sync + 'static,
        F: laravel::auth::Ability<U, (), K> + 'static,
        K: 'static,
    {
        self.read_only = ReadOnly::When(Arc::new(BoxAbility::new(ability)));
        self
    }

    /// Whether the table is read-only for the user that [`visible_to`](Self::visible_to) checked it
    /// for. A table with a `read_only_when` that no user check has run on is read-only.
    pub fn is_read_only(&self) -> bool {
        match self.read_only {
            ReadOnly::Never => false,
            ReadOnly::When(_) => true,
            ReadOnly::Checked(read_only) => read_only,
        }
    }

    /// Offers the list page's header action `A`, such as an import, in the empty state of a list
    /// without records, where the user may run it. `A` must be one of the resource's
    /// `index_header_actions`, which the panel checks as it boots.
    pub fn empty_state_action<A: ActionName>(mut self) -> Self {
        self.empty_state.actions.push(A::NAME);
        self
    }

    /// Shows the host's component `C` in the place of the empty state, with `props`, as a render
    /// hook's component, which its asset module registers as either kind of component.
    ///
    /// # Panics
    ///
    /// When `props` don't serialize to JSON.
    #[cfg(feature = "custom-components")]
    #[track_caller]
    pub fn empty_state<C: HookComponent>(mut self, props: C::Props) -> Self {
        let props = serde_json::to_value(props)
            .unwrap_or_else(|error| panic!("the props of `{}` must serialize to JSON: {error}", C::COMPONENT));
        self.empty_state.component = Some(schema::EmptyStateComponent {
            component: C::COMPONENT.to_owned(),
            props,
        });
        self
    }

    /// Sets what a click on a row does: it opens the row's URL by default (`RecordClick::Page`),
    /// selects the row (`RecordClick::Select`), expands it to the table's [`expand`](Self::expand)
    /// (`RecordClick::Expand`), or opens the record's View page in a modal (`RecordClick::Preview`).
    /// A row whose click does anything but open its URL isn't a link.
    pub fn record_click(mut self, click: RecordClick) -> Self {
        self.record_click = Some(click);
        self
    }

    /// Opens each row's URL in a new tab, for a table whose rows lead outside the panel.
    pub fn open_record_url_in_new_tab(mut self) -> Self {
        self.open_record_url_in_new_tab = true;
        self
    }

    /// Tints the row of each record in the color that `color` gives it, or leaves it as it is for
    /// `None`, as spam comments show in danger. The color is one of the design system's, so that the
    /// tint holds its contrast in both themes.
    pub fn record_color(mut self, color: impl Fn(&M) -> Option<Color> + Send + Sync + 'static) -> Self {
        self.record_color = Some(Arc::new(color));
        self
    }

    /// Lets each row expand to `infolist`, whose entries the page loads for the record as its row
    /// expands, as a comment's full body under its two-line excerpt. A button at the row's start
    /// expands and collapses it, and so does a click on the row with `RecordClick::Expand`. Its
    /// entries show the record's own columns.
    pub fn expand(mut self, infolist: Infolist<M>) -> Self {
        self.expansion = Some(Arc::new(infolist));
        self
    }

    /// Collapses the expanded row as another expands, so that one row at a time shows its
    /// [`expand`](Self::expand).
    pub fn expand_single(mut self) -> Self {
        self.expand_single = true;
        self
    }

    /// The states of the [`expand`](Self::expand)'s entries on `record`, whose attributes are
    /// `attributes`, without those that the entries' `visible_to` or `visible` hide from `user`, or
    /// `None` for a table that doesn't expand.
    pub async fn expansion_states<U: Send + Sync + 'static>(
        &self,
        user: Option<&U>,
        record: &M,
        attributes: &Map<String, Value>,
    ) -> laravel::Result<Option<EntryStates>> {
        match &self.expansion {
            Some(infolist) => {
                let access = infolist.access_to(user, record).await?;
                Ok(Some(infolist.entry_states(record, attributes, &access).await?))
            }
            None => Ok(None),
        }
    }

    /// Adds filters after the ones the table already has. Pass a tuple of up to 32 to mix filter
    /// types, or an array or `Vec` of one type.
    ///
    /// # Panics
    ///
    /// When a filter is named `tab`, which the query string keeps for the list's [`Tab`]s.
    #[track_caller]
    pub fn filters(mut self, filters: impl IntoFilters<M>) -> Self {
        for filter in filters.into_filters() {
            assert!(
                filter.filter().name() != TAB,
                "a table filter can't be named `{TAB}`: the query string names the list's tab with it"
            );
            self.filters.push(Arc::from(filter));
        }
        self
    }

    /// Sets where the filters show. Without a layout, they show in a popover behind a Filters button,
    /// which counts the active filters. Below `md`, every layout is a Filters button, which opens a
    /// sheet, while their chips stay above the list.
    pub fn filters_layout(mut self, layout: FiltersLayout) -> Self {
        self.filters_layout = Some(layout);
        self
    }

    /// Lays the filters out in `columns` of equal width, each with its label above its control: a
    /// number, of which the container shows as many as keep 14rem each, or [`Responsive`] of them,
    /// as in `filters_form_columns(Responsive::new(1).at(ContainerSize::Sm, 2).at(ContainerSize::Lg, 4))`.
    /// Without it, they take as many of four columns as their container holds: four above a wide
    /// table, and one in a popover, a sheet or a sidebar.
    pub fn filters_form_columns(mut self, columns: impl Into<crate::schema::Columns>) -> Self {
        self.filters_form_columns = Some(columns.into().into_responsive());
        self
    }

    /// Makes the filters wait for an Apply button, which filters the list once with every change,
    /// in a layout beside the list, whose filters apply as each changes otherwise. The filters of a
    /// popover, a modal and a sheet wait by default, as Filament's do.
    pub fn defer_filters(mut self) -> Self {
        self.filters_form.defer = Some(true);
        self
    }

    /// Applies each filter as it changes, in a popover, a modal or a sheet too, without an Apply
    /// button.
    pub fn without_deferred_filters(mut self) -> Self {
        self.filters_form.defer = Some(false);
        self
    }

    /// Sets how wide the filters' popover or modal is. A popover is `sm` wide unless
    /// [`filters_form_columns`](Self::filters_form_columns) sets columns, and then as wide as its
    /// most columns need, and a modal is `lg` wide.
    pub fn filters_form_width(mut self, width: Width) -> Self {
        self.filters_form.width = Some(width);
        self
    }

    /// Sets how tall the filters' popover or modal grows before it scrolls, a CSS length such as
    /// `"32rem"` or `"70vh"`.
    ///
    /// # Panics
    ///
    /// When `height` isn't a positive number of `px`, `rem`, `em`, `vh`, `dvh` or `svh`.
    #[track_caller]
    pub fn filters_form_max_height(mut self, height: impl Into<String>) -> Self {
        let height = height.into();
        assert!(
            filter::is_css_length(&height),
            "a filters form's max height is a CSS length such as `32rem`, not `{height}`"
        );
        self.filters_form.max_height = Some(height);
        self
    }

    /// Lays the filters form out in grids and sections of the filters they name, a tuple of up to 8
    /// [`FiltersGrid`]s and [`FiltersSection`]s. The filters that no part names follow them, in the
    /// form's columns. The panel fails to boot when a part names a filter that the table hasn't, or
    /// one that another part names.
    pub fn filters_form_schema(mut self, parts: impl IntoFiltersFormParts) -> Self {
        self.filters_form.parts = parts.into_parts();
        self
    }

    /// Adds tabs above the list after the ones the table already has, each of which keeps the
    /// records it matches. The first is open until the user opens another.
    pub fn tabs(mut self, tabs: impl IntoIterator<Item = Tab<M>>) -> Self {
        self.tabs.extend(tabs);
        self
    }

    /// Opens the tab named `name` until the user opens another, rather than the first.
    ///
    /// # Panics
    ///
    /// When the table has no tab named `name`, as its schema is built, so that the panel fails to
    /// boot.
    pub fn default_tab(mut self, name: &'static str) -> Self {
        self.default_tab = Some(name);
        self
    }

    /// Adds groups that the user may group the records by, `group=name`, after the ones the table
    /// already has: the group's value orders the records before the sort, and each group's records
    /// follow each other under a row that names it. Pass a tuple of up to 32 to mix column types, or
    /// an array or `Vec` of one type.
    pub fn groups(mut self, groups: impl IntoGroups<M>) -> Self {
        for group in groups.into_specs() {
            self.groups.retain(|known| known.name() != group.name());
            self.groups.push(group);
        }
        self
    }

    /// Groups the records by `group` while the query names no group, and offers it first among the
    /// table's groups. An empty `group=` lists the records ungrouped.
    pub fn default_group<V>(mut self, group: Group<M, V>) -> Self {
        let group = group.into_spec();
        self.default_group = Some(group.name());
        self.groups.retain(|known| known.name() != group.name());
        self.groups.insert(0, group);
        self
    }

    /// Sets the heading of the list when it has no records at all. It says "No posts" without one.
    pub fn empty_state_heading(mut self, heading: impl Into<String>) -> Self {
        self.empty_state.heading = Some(heading.into());
        self
    }

    /// Sets the text under the heading of the list when it has no records at all.
    pub fn empty_state_description(mut self, description: impl Into<String>) -> Self {
        self.empty_state.description = Some(description.into());
        self
    }

    /// Sets the icon above the heading of the list when it has no records at all.
    pub fn empty_state_icon(mut self, icon: Icon) -> Self {
        self.empty_state.icon = Some(icon);
        self
    }

    /// Reloads the list's records every `interval` while the page is open, keeping the selection.
    ///
    /// # Panics
    ///
    /// When `interval` is shorter than a millisecond.
    #[track_caller]
    pub fn poll(mut self, interval: Duration) -> Self {
        assert!(
            interval.as_millis() > 0,
            "a table can't poll more often than every millisecond"
        );
        self.poll = Some(interval);
        self
    }

    /// Lets each viewer pause the [polling](Self::poll) and resume it, from a switch above the
    /// list, which the browser keeps per user (D22): a moderator who reads a long comment stops the
    /// queue from moving under them. The panel refuses to boot when the table doesn't poll.
    pub fn with_polling_toggle(mut self) -> Self {
        self.poll_toggle = true;
        self
    }

    /// Refreshes the list at once when its records change in another browser, rather than offering
    /// a "N updated · Refresh" pill, as a moderation queue does whose moderators work it together. It
    /// takes effect in a panel that [broadcasts](crate::Panel::broadcasting) its writes.
    pub fn auto_refresh(mut self) -> Self {
        self.live_auto = true;
        self
    }

    /// The table as `user` sees it, or a guest when `user` is `None`, without the columns whose
    /// `visible_when` denies them. Check it on each request, and build the page's schema and query
    /// from it.
    ///
    /// # Panics
    ///
    /// When a column's `visible_when` checks another user type than `U`.
    pub async fn visible_to<U: Send + Sync + 'static>(&self, user: Option<&U>) -> laravel::Result<Self> {
        let mut columns = Vec::with_capacity(self.columns.len());
        let mut withheld = self.withheld.clone();
        for column in &self.columns {
            if self.visibility_checked || column.column().is_visible_to(user).await? {
                columns.push(Arc::clone(column));
            } else {
                withheld.push(column.column().name());
            }
        }
        // A guest writes nothing, so the table offers them no action.
        let read_only = match &self.read_only {
            _ if user.is_none() => ReadOnly::Checked(true),
            ReadOnly::When(ability) => {
                let ability = ability.downcast_ref::<BoxAbility<U>>().unwrap_or_else(|| {
                    panic!(
                        "the table's `read_only_when` checks another user than the panel's `{}`",
                        std::any::type_name::<U>()
                    )
                });
                ReadOnly::Checked(ability.check_viewer(user).await?.allowed())
            }
            checked => checked.clone(),
        };
        let expansion_access = match (&self.expansion, &self.expansion_access) {
            (Some(infolist), None) => Some(infolist.access(user).await?),
            (_, checked) => checked.clone(),
        };
        let mut table = Self {
            columns,
            withheld,
            visibility_checked: true,
            read_only,
            expansion_access,
            ..self.clone()
        };
        let filters = table
            .filters
            .iter()
            .map(|filter| {
                filter
                    .without_columns(&|name| table.is_withheld(name))
                    .unwrap_or_else(|| Arc::clone(filter))
            })
            .collect();
        table.filters = filters;
        Ok(table)
    }

    /// Adds model columns to the search, whether or not the table shows them, as in
    /// `searchable((Post::id, Post::slug))`. A text column matches the words it contains, as a
    /// searchable column does. Any other column matches a word that decodes as its type and equals
    /// its value: `42` finds the post whose `id` is 42, and `abc` none. Pass a tuple of up to 32 to
    /// mix column types, or an array or `Vec` of one type.
    pub fn searchable(mut self, columns: impl IntoModelColumns<M>) -> Self {
        for name in columns.into_names() {
            if !self.searched_columns.contains(&name) {
                self.searched_columns.push(name);
            }
        }
        self
    }

    /// Whether the search is split into words, each of which must match (the default), or searched
    /// for as a whole. Splitting finds "rust release" in "Release notes for Rust", at the cost of a
    /// condition per word, which a large table may feel.
    pub fn split_search_terms(mut self, split: bool) -> Self {
        self.split_search_terms = split;
        self
    }

    /// Sorts the list by `column` while its query asks for no sort, and shows the sort in the header.
    /// The table may then be sorted by `column`, whether or not one of its columns is `sortable()`.
    pub fn default_sort<C: ModelColumn<M>>(mut self, column: C, direction: SortDirection) -> Self {
        let level = match direction {
            SortDirection::Asc => Sort::asc(column),
            SortDirection::Desc => Sort::desc(column),
        };
        self.default_sort = vec![level.level()];
        self
    }

    /// Sorts the list by `levels` in turn while its query asks for no sort, each of which orders the
    /// records that the ones before it order alike, as in
    /// `default_sort_by([Sort::asc(Post::stage), Sort::desc(Post::published_at)])`. The table may
    /// then be sorted by each level's column, and by each `Sort::using` method, which a query asks
    /// for by its name.
    pub fn default_sort_by(mut self, levels: impl IntoIterator<Item = Sort<M>>) -> Self {
        self.default_sort = levels.into_iter().map(|level| level.level()).collect();
        self
    }

    /// Searches the list through the resource's `#[search(name)]` method, which receives the query
    /// and the search, rather than in the searchable columns: a search that no column's text holds,
    /// such as a full-text index. The table shows its search input without a searchable column.
    ///
    /// ```ignore
    /// #[search("full_text")]
    /// fn full_text(query: Builder<Post>, user: &User, search: &str) -> Builder<Post> { .. }
    /// ```
    pub fn search_using(mut self, name: &'static str) -> Self {
        self.search_method = Some(name);
        self
    }

    /// The search input's placeholder, which names the searched columns without one, as in
    /// "Search title or slug".
    pub fn search_placeholder(mut self, placeholder: impl Into<Label>) -> Self {
        self.search_placeholder = Some(placeholder.into());
        self
    }

    /// How long the search input waits after the last keystroke before it searches: 500 ms by
    /// default.
    pub fn search_debounce(mut self, debounce: Duration) -> Self {
        self.search_debounce = Some(debounce);
        self
    }

    /// Searches only as the search input loses the focus or the user presses Enter, rather than as
    /// the user types, for a search that costs the database much.
    pub fn search_on_blur(mut self) -> Self {
        self.search_on_blur = true;
        self
    }

    /// Links each row to the URL that `url` gives its record, rather than to the record's edit or
    /// View page. A row whose URL is `None`, or neither relative nor `http`, `https`, `mailto` or `tel`,
    /// isn't a link: a `javascript:` URL could run script in the panel.
    ///
    /// ```ignore
    /// table.record_url(|post: &Post| post.published.then(|| format!("/blog/{}", post.slug)))
    /// ```
    pub fn record_url<R: Into<Option<String>>>(mut self, url: impl Fn(&M) -> R + Send + Sync + 'static) -> Self {
        self.record_url = RowLink::Custom(Arc::new(move |record| url(record).into()));
        self
    }

    /// Leaves the rows unlinked. Their actions still lead to the record's pages.
    pub fn without_record_url(mut self) -> Self {
        self.record_url = RowLink::Disabled;
        self
    }

    /// Where the row of `record` leads.
    pub fn record_url_of(&self, record: &M) -> RecordUrl {
        if self.record_click.is_some_and(|click| click != RecordClick::Page) {
            return RecordUrl::Disabled;
        }
        match &self.record_url {
            RowLink::Page => RecordUrl::Page,
            RowLink::Custom(url) => match url(record) {
                Some(url) if is_safe_url(&url) => RecordUrl::Url(url),
                _ => RecordUrl::Disabled,
            },
            RowLink::Disabled => RecordUrl::Disabled,
        }
    }

    /// Lets the rows be selected without a bulk action, for the record actions whose definition
    /// [`access_selected_records`](crate::ActionDefinition::access_selected_records) reads the
    /// selection, as "Copy category to selected" copies a post's category to the selected posts.
    pub fn selectable(mut self) -> Self {
        self.selectable = true;
        self
    }

    /// Forgets the list's search, filters, sort and page once the user leaves it. By default the
    /// browser keeps them for each user, and a visit to the list without a query, such as from the
    /// sidebar, returns to them.
    pub fn without_query_persistence(mut self) -> Self {
        self.without_query_persistence = true;
        self
    }

    /// How dense the rows are until the viewer chooses in the column manager: compact by default,
    /// or comfortable for a list read row by row on touch screens.
    pub fn density(mut self, density: TableDensity) -> Self {
        self.density = Some(density);
        self
    }

    /// Opens the column manager in a modal rather than a dropdown, for a table with many columns.
    /// The manager shows once a column is [`toggleable`](crate::table::TextColumn::toggleable).
    pub fn column_manager_layout(mut self, layout: ColumnManagerLayout) -> Self {
        self.column_manager_layout = Some(layout);
        self
    }

    /// Lists the table's columns in the column manager in `columns` columns, from 1 to 4.
    ///
    /// # Panics
    ///
    /// When `columns` is 0 or more than 4.
    pub fn column_manager_columns(mut self, columns: u8) -> Self {
        assert!(
            (1..=4).contains(&columns),
            "a column manager lists its columns in 1 to 4 columns"
        );
        self.column_manager_columns = Some(columns);
        self
    }

    /// Moves the row actions between the selection's checkboxes and the other columns, with
    /// `RecordActionsPosition::BeforeColumns`, or before every column, the checkboxes included, with
    /// `RecordActionsPosition::BeforeCells`. They come after the other columns by default, and stay
    /// in view wherever they are as the other columns scroll sideways.
    pub fn record_actions_position(mut self, position: RecordActionsPosition) -> Self {
        self.record_actions_position = Some(position);
        self
    }

    /// The most records that a bulk action, or a record action that reads the selection, runs on
    /// (see [`max_selectable_records`](Self::max_selectable_records)).
    pub fn selection_limit(&self) -> u64 {
        self.pagination.max_selectable_records
    }

    /// Leaves "Create & create another" off the create page.
    pub fn without_create_another(mut self) -> Self {
        self.create_another = false;
        self
    }

    /// The columns the table shows.
    pub(crate) fn shown_columns(&self) -> impl Iterator<Item = &Arc<dyn TableColumn<M>>> {
        self.columns
            .iter()
            .filter(|column| self.visibility_checked || !column.column().has_visibility_check())
    }

    /// The columns the table shows.
    pub fn iter_columns(&self) -> impl Iterator<Item = &Column> {
        self.shown_columns().map(|column| column.column())
    }

    /// Whether a column's cells write the record, as a `ToggleColumn`'s do, so that each row carries
    /// its version, which the write sends.
    pub fn has_editable_columns(&self) -> bool {
        self.iter_columns().any(Column::is_editable)
    }

    /// Whether the table withholds the model column `name`: whether a column of it is hidden, or
    /// not visible to the user, and no other column shows it. The page receives no value of a
    /// withheld column, and can't search, sort or filter by it.
    pub fn is_withheld(&self, name: &str) -> bool {
        self.withheld.contains(&name) && !self.iter_columns().any(|column| column.name() == name)
    }

    /// The filters the table offers: the query filters, and those on a column it doesn't withhold.
    fn shown_filters(&self) -> impl Iterator<Item = &Arc<dyn TableFilter<M>>> {
        self.filters
            .iter()
            .filter(|filter| filter.filter().column().is_none_or(|column| !self.is_withheld(column)))
    }

    /// The filter that reads `filter[name]`.
    fn filter_named(&self, name: &str) -> Option<&dyn TableFilter<M>> {
        self.shown_filters()
            .find(|filter| filter.filter().name() == name)
            .map(|filter| &**filter)
    }

    /// The levels of the table's default sort, but those on a withheld column.
    fn shown_default_sort(&self) -> impl Iterator<Item = &DefaultLevel> {
        self.default_sort
            .iter()
            .filter(|level| level.method || !self.is_withheld(level.name))
    }

    /// The columns a search looks in: those of the searchable columns, then those that
    /// [`searchable`](Self::searchable) adds, but the withheld ones. A table searched
    /// [`search_using`](Self::search_using) a method looks in none.
    pub fn searchable_columns(&self) -> Vec<&'static str> {
        if self.search_method.is_some() {
            return Vec::new();
        }
        let mut columns: Vec<&'static str> = Vec::new();
        let searched = self
            .iter_columns()
            .filter(|column| column.is_searchable())
            .flat_map(Column::search_columns)
            .chain(self.searched_columns.iter().copied());
        for name in searched {
            if !columns.contains(&name) && !self.is_withheld(name) {
                columns.push(name);
            }
        }
        columns
    }

    /// The labels that the search input's default placeholder names, when they aren't those of the
    /// columns marked searchable, which the renderer names otherwise: with the model columns that
    /// [`Table::searchable`] adds and no column shows, or none for a [`Table::search_using`]
    /// method.
    fn search_labels(&self) -> Option<Vec<String>> {
        if self.search_method.is_some() {
            return Some(Vec::new());
        }
        let unshown: Vec<String> = self
            .searched_columns
            .iter()
            .filter(|&&name| !self.is_withheld(name) && !self.iter_columns().any(|column| column.name() == name))
            .map(|&name| crate::model_column::label_for(name))
            .collect();
        if unshown.is_empty() {
            return None;
        }
        let mut labels: Vec<String> = self
            .iter_columns()
            .filter(|column| column.is_searchable())
            .map(Column::label)
            .collect();
        labels.extend(unshown);
        labels.dedup();
        Some(labels)
    }

    /// The resource's `#[search(name)]` method that searches the table, if any.
    pub fn search_method(&self) -> Option<&'static str> {
        self.search_method
    }

    /// The searches of the columns searched on their own that `query` asks for, each with the
    /// model columns it looks in: only the shown columns that are
    /// [`searchable_individually`](TextColumn::searchable_individually).
    pub fn individual_searches<'q>(&self, query: &'q TableQuery) -> Vec<(Vec<&'static str>, &'q str)> {
        query
            .search_columns
            .iter()
            .filter_map(|(name, search)| {
                let column = self
                    .iter_columns()
                    .find(|column| column.is_searchable_individually() && column.name() == name)?;
                let columns: Vec<_> = column
                    .search_columns()
                    .into_iter()
                    .filter(|name| !self.is_withheld(name))
                    .collect();
                (!columns.is_empty() && !search.trim().is_empty()).then_some((columns, search.as_str()))
            })
            .collect()
    }

    /// Whether the search ignores case and accents in the searchable column `name`, as it does
    /// unless the column is [`without_search_folding`](TextColumn::without_search_folding).
    pub fn is_search_folded(&self, name: &str) -> bool {
        self.iter_columns()
            .find(|column| column.name() == name)
            .is_none_or(Column::is_search_folded)
    }

    /// The terms of `search`, each of which a record must match in one of the
    /// [`searchable_columns`](Self::searchable_columns): its words, or with
    /// `split_search_terms(false)`, the whole search. A quoted phrase, as in `"rust release" notes`, is
    /// one term. The search is cut to [`MAX_SEARCH_LENGTH`] characters, and one of more than
    /// [`MAX_SEARCH_TERMS`] words is searched for as a whole.
    pub fn search_terms(&self, search: &str) -> Vec<String> {
        let search: String = search.trim().chars().take(MAX_SEARCH_LENGTH).collect();
        if !self.split_search_terms {
            return if search.is_empty() { Vec::new() } else { vec![search] };
        }
        let mut terms = Vec::new();
        let mut term = String::new();
        let mut quoted = false;
        for character in search.chars() {
            match character {
                '"' => quoted = !quoted,
                character if character.is_whitespace() && !quoted => terms.push(std::mem::take(&mut term)),
                character => term.push(character),
            }
        }
        terms.push(term);
        let terms: Vec<String> = terms
            .into_iter()
            .map(|term| term.trim().to_owned())
            .filter(|term| !term.is_empty())
            .collect();
        if terms.len() > MAX_SEARCH_TERMS {
            vec![search]
        } else {
            terms
        }
    }

    /// The columns the table may be sorted by: its sortable columns and its default sort's.
    pub fn sortable_columns(&self) -> Vec<&'static str> {
        let mut columns: Vec<_> = self
            .iter_columns()
            .filter(|column| column.is_sortable())
            .map(Column::name)
            .collect();
        for level in self.shown_default_sort().filter(|level| !level.method) {
            if !columns.contains(&level.name) {
                columns.push(level.name);
            }
        }
        columns
    }

    /// The `#[sort(name)]` methods that the table may be sorted by, which its
    /// [`default_sort_by`](Self::default_sort_by) names.
    pub fn sort_methods(&self) -> Vec<&'static str> {
        self.default_sort
            .iter()
            .filter(|level| level.method)
            .map(|level| level.name)
            .collect()
    }

    /// The model columns that a sort by `sort`, one of the [`sortable_columns`](Self::sortable_columns),
    /// orders by in turn: the column itself, or those that a computed column is `sortable_by`. None
    /// when the table can't be sorted by `sort`.
    pub fn sort_columns(&self, sort: &str) -> Option<Vec<&'static str>> {
        match self.sorted_column(sort) {
            Some(column) => Some(column.sort_columns()),
            None => self
                .shown_default_sort()
                .find(|level| !level.method && level.name == sort)
                .map(|level| vec![level.name]),
        }
    }

    /// What a sort by `sort` orders the records by: the columns of
    /// [`sort_columns`](Self::sort_columns), or one of the [`sort_methods`](Self::sort_methods).
    /// None when the table can't be sorted by `sort`.
    pub fn sort_target(&self, sort: &str) -> Option<SortTarget> {
        match self.sort_columns(sort) {
            Some(columns) => Some(SortTarget::Columns(columns)),
            None => self
                .sort_methods()
                .into_iter()
                .find(|&method| method == sort)
                .map(SortTarget::Method),
        }
    }

    /// The groups that the table offers: those on a column it doesn't withhold.
    fn shown_groups(&self) -> impl Iterator<Item = &GroupSpec> {
        self.groups.iter().filter(|group| !self.is_withheld(group.name()))
    }

    /// The group that `query` groups the records by, among the groups the table offers, and
    /// whether its groups run from the highest value down.
    fn query_group(&self, query: &TableQuery) -> Option<(&GroupSpec, bool)> {
        let level = query.group.as_ref()?;
        let group = self.shown_groups().find(|group| group.name() == level.name)?;
        Some((group, level.descending))
    }

    /// How `query`'s group orders the records before the sort, when it names one of the table's
    /// groups.
    pub fn group_order(&self, query: &TableQuery) -> Option<GroupOrder> {
        self.query_group(query)
            .map(|(group, descending)| group.order(descending))
    }

    /// Whether the table has a [`TrashedFilter`], which only a resource that soft-deletes its records
    /// can apply.
    pub fn has_trashed_filter(&self) -> bool {
        self.filters
            .iter()
            .any(|filter| matches!(filter.constraint(&"1".into()), Some(Constraint::Trashed(_))))
    }

    /// Whether the table has groups.
    pub fn has_groups(&self) -> bool {
        !self.groups.is_empty()
    }

    /// The columns of the groups that the table offers, each with whether labels order its groups.
    pub fn group_columns(&self) -> Vec<(&'static str, bool)> {
        self.shown_groups()
            .map(|group| (group.name(), group.is_labelled()))
            .collect()
    }

    /// The groups of a page's records, whose values of `query`'s group's column are `values`, in
    /// order, or none when `query` groups no records.
    pub fn record_groups(
        &self,
        query: &TableQuery,
        values: impl IntoIterator<Item = Value>,
    ) -> Option<Vec<schema::props::RecordGroup>> {
        self.query_group(query).map(|(group, _)| group.record_groups(values))
    }

    /// Where a sort by `sort` puts the records without a value: the column's
    /// [`sort_nulls`](TextColumn::sort_nulls), or last.
    pub fn sort_nulls(&self, sort: &str) -> Nulls {
        self.sorted_column(sort).map_or(Nulls::Last, Column::nulls)
    }

    /// How a sort by `sort` orders text: the column's [`sort_collation`](TextColumn::sort_collation),
    /// or alphabetically, upper and lower case together.
    pub fn sort_collation(&self, sort: &str) -> Collation {
        self.sorted_column(sort)
            .map_or(Collation::CaseInsensitive, Column::collation)
    }

    fn sorted_column(&self, sort: &str) -> Option<&Column> {
        self.iter_columns()
            .find(|column| column.is_sortable() && column.name() == sort)
    }

    /// The values that the table's computed columns compute from `record`, by column name, which
    /// its row carries beside the record's attributes, and under [`CELL_STATES`](schema::CELL_STATES)
    /// what the columns' closures, such as `tooltip_using`, give its cells, by column name.
    pub fn computed_states(&self, record: &M) -> Map<String, Value> {
        let mut states: Map<String, Value> = self
            .shown_columns()
            .filter_map(|column| Some((column.column().name().to_owned(), column.state(record)?)))
            .collect();
        let cells: Map<String, Value> = self
            .shown_columns()
            .filter_map(|column| {
                let state = column.cell_state(record)?;
                Some((column.column().name().to_owned(), serde_json::to_value(state).ok()?))
            })
            .collect();
        if !cells.is_empty() {
            states.insert(schema::CELL_STATES.into(), Value::Object(cells));
        }
        if let Some(color) = self.record_color.as_ref().and_then(|color| color(record)) {
            states.insert(
                schema::RECORD_COLOR.into(),
                serde_json::to_value(color).unwrap_or(Value::Null),
            );
        }
        states
    }

    /// Renders the values of `records`, the list's paginator, as the columns show them: the text of
    /// a [`markdown`](TextColumn::markdown) or [`html`](TextColumn::html) column becomes HTML that
    /// the rich editor's allow-list sanitized, so that no page receives the text as written.
    pub fn render_values(&self, records: &mut Value) {
        let Some(rows) = records.get_mut("data").and_then(Value::as_array_mut) else {
            return;
        };
        for row in rows {
            for column in self.shown_columns() {
                if let Some(value) = row.get_mut(column.column().name()) {
                    column.render_value(value);
                }
            }
        }
    }

    /// The constraints that the `filter[..]` values of a query string ask for, and those of the tab
    /// that its [`TAB`] value names, or else of the first tab. Unknown filters, tabs and values are
    /// ignored.
    pub fn constraints<K: AsRef<str>, V: Borrow<FilterValue>>(
        &self,
        values: impl IntoIterator<Item = (K, V)>,
    ) -> Vec<Constraint> {
        let mut tab = self.open_tab();
        let mut constraints = Vec::new();
        let mut set: Vec<&str> = Vec::new();
        for (name, value) in values {
            let (name, value) = (name.as_ref(), value.borrow());
            if name == TAB {
                tab = self.tab_named(value).or(tab);
            } else if let Some(filter) = self.filter_named(name) {
                set.push(filter.filter().name());
                constraints.extend(filter.constraint(value).or_else(|| filter.blank_constraint()));
            }
        }
        for filter in self.shown_filters() {
            if !set.contains(&filter.filter().name()) {
                constraints.extend(filter.blank_constraint());
            }
        }
        constraints.extend(tab.into_iter().flat_map(|tab| tab.constraints().iter().cloned()));
        constraints
    }

    /// The tab that is open until the user opens another: the [`default_tab`](Self::default_tab), or
    /// the first.
    fn open_tab(&self) -> Option<&Tab<M>> {
        self.default_tab
            .and_then(|name| self.tabs.iter().find(|tab| tab.name() == name))
            .or(self.tabs.first())
    }

    fn tab_named(&self, value: &FilterValue) -> Option<&Tab<M>> {
        let name = value.as_str()?;
        self.tabs.iter().find(|tab| tab.name() == name)
    }

    /// The names of the table's [`QueryFilter`]s, each of which the resource's `#[filter(name)]`
    /// method applies.
    pub fn query_filters(&self) -> Vec<&'static str> {
        self.filters
            .iter()
            .filter(|filter| filter.filter().is_query() && filter.ternary_method().is_none())
            .map(|filter| filter.filter().name())
            .collect()
    }

    /// The resource's `#[ternary(name)]` methods that the table's [`TernaryFilter::query`] filters
    /// run.
    pub fn ternary_methods(&self) -> Vec<&'static str> {
        self.filters
            .iter()
            .filter_map(|filter| filter.ternary_method())
            .collect()
    }

    /// The resource's `#[tab(name)]` methods that the table's [`Tab::query`] tabs run.
    pub fn tab_methods(&self) -> Vec<&'static str> {
        self.tabs.iter().flat_map(Tab::methods).collect()
    }

    /// `filters`, a query's filters' values, without the custom filters' values that their forms'
    /// rules reject, so that the list isn't filtered by them.
    pub(crate) async fn validate_filters(
        &self,
        mut filters: std::collections::BTreeMap<String, FilterValue>,
    ) -> laravel::Result<std::collections::BTreeMap<String, FilterValue>> {
        for filter in &self.filters {
            let (Some(form), name) = (filter.form(), filter.filter().name()) else {
                continue;
            };
            if let Some(value) = filters.get(name)
                && !form.is_valid(value).await?
            {
                filters.remove(name);
            }
        }
        Ok(filters)
    }

    /// The chips of the custom filters that `filters`, a query's validated filters' values, set, by
    /// filter name, as their `indicators` give them.
    pub fn filter_indicators(
        &self,
        filters: &std::collections::BTreeMap<String, FilterValue>,
    ) -> std::collections::BTreeMap<String, Vec<schema::FilterIndicator>> {
        self.shown_filters()
            .filter_map(|filter| {
                let name = filter.filter().name();
                let indicators = filter.form()?.indicators(filters.get(name)?);
                (!indicators.is_empty()).then(|| (name.to_owned(), indicators))
            })
            .collect()
    }

    /// Whether a relationship filter of the relation `relation` loads its options with the page: one
    /// that isn't searchable, or that [`preload`](SelectFilter::preload)s them. A searchable one that
    /// doesn't searches them as the user types, so the page reads none.
    pub fn loads_relationship_options(&self, relation: &str) -> bool {
        self.shown_filters().any(|filter| {
            let schema = filter.to_schema();
            let is_set = |key: &str| schema.props.get(key) == Some(&Value::Bool(true));
            filter.filter().column() == Some(relation)
                && schema.props.contains_key("relationship")
                && !schema.props.contains_key("options")
                && (!is_set("searchable") || is_set("preload"))
        })
    }

    /// Gives each relationship filter of the relation `relation` in `schema`, this table's schema, that
    /// [`loads_relationship_options`](Self::loads_relationship_options) the related records as its
    /// `options`, labels keyed by value. `#[halogen::resource]` reads them, at most one more than
    /// [`OPTIONS_LIMIT`], because `halogen` builds without a database driver. With more than
    /// [`OPTIONS_LIMIT`], a filter searches the related records as the user types, starting with the
    /// first ones.
    pub fn fill_relationship_options(
        &self,
        schema: &mut schema::Table,
        relation: &str,
        mut options: Vec<schema::SelectOption>,
    ) {
        let searches = options.len() as u64 > OPTIONS_LIMIT;
        options.truncate(OPTIONS_LIMIT as usize);
        let labels: Map<String, Value> = options
            .into_iter()
            .map(|option| (option.value, Value::String(option.label)))
            .collect();
        for (filter, filter_schema) in self.shown_filters().zip(&mut schema.filters) {
            let props = &mut filter_schema.props;
            let is_set = |key: &str| props.get(key) == Some(&Value::Bool(true));
            let preloads = !is_set("searchable") || is_set("preload");
            if filter.filter().column() == Some(relation)
                && props.contains_key("relationship")
                && preloads
                && !props.contains_key("options")
            {
                props.insert("options".into(), Value::Object(labels.clone()));
                if searches {
                    props.insert("searchable".into(), Value::Bool(true));
                }
            }
        }
    }

    /// The table's schema, whose cards take their default places without the record's title: the
    /// first text column that isn't a badge heads them.
    pub fn to_schema(&self) -> schema::Table {
        self.to_titled_schema(None)
    }

    /// The table's schema, for records whose title is the column `title`, which the record's card
    /// takes as its heading unless a column of the table takes a place on the card itself.
    pub(crate) fn to_titled_schema(&self, title: Option<&str>) -> schema::Table {
        let layout = self.filters_layout.unwrap_or_default();
        let mut table =
            schema::Table {
                columns: self.shown_columns().map(|column| column.to_schema()).collect(),
                filters: self.shown_filters().map(|filter| filter.to_schema()).collect(),
                default_sort: self.shown_default_sort().next().copied().map(DefaultLevel::to_schema),
                default_sort_then: self
                    .shown_default_sort()
                    .skip(1)
                    .copied()
                    .map(DefaultLevel::to_schema)
                    .collect(),
                create_another: self.create_another,
                searchable: self.search_method.is_some() || !self.searchable_columns().is_empty(),
                search_labels: self.search_labels(),
                search_placeholder: self.search_placeholder.as_ref().map(Label::text),
                search_debounce: self
                    .search_debounce
                    .map(|debounce| u64::try_from(debounce.as_millis()).unwrap_or(u64::MAX)),
                search_on_blur: self.search_on_blur,
                search_mode: self.search_mode,
                groups: self.shown_groups().map(GroupSpec::to_schema).collect(),
                default_group: self
                    .default_group
                    .and_then(|name| self.shown_groups().find(|group| group.name() == name))
                    .map(|group| schema::DefaultSort {
                        column: group.name().into(),
                        descending: group.to_schema().descending,
                    }),
                default_tab: self.default_tab.map(|name| {
                    assert!(
                        self.tabs.iter().any(|tab| tab.name() == name),
                        "the table's `default_tab` names `{name}`, which isn't one of its tabs"
                    );
                    name.to_owned()
                }),
                selectable: self.selectable,
                without_query_persistence: self.without_query_persistence,
                without_saved_views: self.without_saved_views,
                density: self.density,
                column_manager_layout: self.column_manager_layout,
                column_manager_columns: self.column_manager_columns,
                record_actions_position: self.record_actions_position,
                tabs: self.tabs.iter().map(Tab::to_schema).collect(),
                filters_layout: layout,
                filters_form_columns: self
                    .filters_form_columns
                    .unwrap_or_else(|| Columns::from(DEFAULT_FILTERS_COLUMNS).into_responsive()),
                defer_filters: self.filters_form.defer,
                filters_form_width: Some(self.filters_form.width.unwrap_or(
                    match (layout, &self.filters_form_columns) {
                        (FiltersLayout::Modal, _) => Width::Large,
                        (FiltersLayout::Dropdown, Some(columns)) => fitting_width(columns),
                        _ => Width::Small,
                    },
                )),
                filters_form_max_height: self.filters_form.max_height.clone(),
                filters_form_schema: self.filters_form.parts.clone(),
                empty_state_heading: self.empty_state.heading.clone(),
                empty_state_description: self.empty_state.description.clone(),
                empty_state_icon: self.empty_state.icon,
                polling_interval: self
                    .poll
                    .map(|interval| u64::try_from(interval.as_millis()).unwrap_or(u64::MAX)),
                polling_toggle: self.poll_toggle && self.poll.is_some(),
                heading: self.heading.clone(),
                description: self.description.clone(),
                striped: self.striped,
                column_borders: self.column_borders,
                without_stacked_on_mobile: self.without_stacked_on_mobile,
                columns_layout: layout::shown_layout(&self.layout, &|name| self.is_shown(name)),
                content_grid: self.content_grid,
                column_groups: self
                    .column_groups
                    .iter()
                    .map(|group| schema::ColumnGroup {
                        columns: group
                            .columns
                            .iter()
                            .filter(|name| self.is_shown(name))
                            .cloned()
                            .collect(),
                        ..group.clone()
                    })
                    .filter(|group| !group.columns.is_empty())
                    .collect(),
                read_only: self.is_read_only(),
                empty_state_actions: self.empty_state.actions.iter().map(|&name| name.to_owned()).collect(),
                empty_state_component: self.empty_state.component.clone(),
                record_click: self.record_click,
                open_record_url_in_new_tab: self.open_record_url_in_new_tab,
                expansion: self.expansion.as_ref().map(|infolist| match &self.expansion_access {
                    Some(access) => infolist.to_schema_for(access),
                    None => infolist.to_schema(),
                }),
                expand_single: self.expand_single,
                // A list page drops it in a panel that doesn't broadcast, and adds it in one that does.
                live: self.live_auto.then_some(schema::Live { auto: true }),
                ..schema::Table::default()
            };
        self.pagination_schema(&mut table);
        cards::default_places(&mut table.columns, title);
        table
    }

    /// What the table asks of its list that it can't have, which `owner`'s boot check refuses: pages
    /// that it can't have, as a page larger than a selection, a count limit on a table that doesn't
    /// count, a search mode that the table's search method or paging leaves unused, and a polling
    /// toggle on a table that doesn't poll.
    pub fn list_problems(&self, owner: &str) -> Vec<String> {
        let mut problems = self.pagination_problems(owner);
        problems.extend(self.count_problems(owner));
        problems.extend(self.search_problems(owner));
        if self.poll_toggle && self.poll.is_none() {
            problems.push(format!(
                "{owner}'s `with_polling_toggle()` toggles nothing: add `poll(..)` to the table"
            ));
        }
        problems
    }

    /// Whether the table shows a column named `name`.
    fn is_shown(&self, name: &str) -> bool {
        self.iter_columns().any(|column| column.name() == name)
    }
}

/// What the table of `owner`, a resource, whose schema is `table`, names that the resource
/// lacks: a column's `action` that isn't among its record actions, and an empty state's action
/// that isn't among the list page's header actions, `headers.index`. The panel fails to boot on
/// them.
pub(crate) fn action_problems(owner: &str, table: &schema::Table, headers: &PageHeaders) -> Vec<String> {
    let has = |items: &[ActionItem], name: &str| {
        items
            .iter()
            .flat_map(ActionItem::actions)
            .any(|action| action.name == name)
    };
    let mut problems = Vec::new();
    for column in &table.columns {
        if let Some(Value::String(action)) = column.props.get("action")
            && !has(&table.record_actions, action)
        {
            problems.push(format!(
                "{owner}'s `{}` column runs `{action}` on a click, which isn't among its `record_actions`",
                column.name
            ));
        }
    }
    for action in &table.empty_state_actions {
        if !has(&headers.index, action) {
            problems.push(format!(
                "{owner}'s table offers `{action}` in its empty state, which isn't among its \
                 `index_header_actions`"
            ));
        }
    }
    problems
}

impl<M> Clone for Table<M> {
    fn clone(&self) -> Self {
        Self {
            columns: self.columns.clone(),
            withheld: self.withheld.clone(),
            visibility_checked: self.visibility_checked,
            relation_keys: self.relation_keys.clone(),
            searched_columns: self.searched_columns.clone(),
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
            groups: self.groups.clone(),
            default_group: self.default_group,
            record_url: self.record_url.clone(),
            create_another: self.create_another,
            empty_state: self.empty_state.clone(),
            poll: self.poll,
            poll_toggle: self.poll_toggle,
            live_auto: self.live_auto,
            selectable: self.selectable,
            without_query_persistence: self.without_query_persistence,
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

impl TableQuery {
    /// The query as the list of `table`, a table's schema, runs it, parsed from `query_string`, so
    /// that the page shows what the list does:
    ///
    /// - sorted by the table's default sort when it asks for no sort, unless it searches a table
    ///   that orders what its search finds by relevance;
    /// - grouped by the table's default group when it names none, unless an empty `group=` asks for
    ///   no group;
    /// - on the table's default tab, or else its first, when it names none of its tabs;
    /// - filtered by the filters' defaults when the query string sets none of the table's filters,
    ///   as when the list first opens. A list whose filters the user cleared sends an empty
    ///   `filter[]`, which sets none.
    pub fn with_defaults(mut self, table: &schema::Table, query_string: &str) -> Self {
        let by_relevance = table.search_mode.orders_by_relevance()
            && self.search.as_deref().is_some_and(|search| !search.trim().is_empty());
        if self.sort.is_empty() && !by_relevance {
            self.sort = table
                .default_sort
                .iter()
                .chain(&table.default_sort_then)
                .map(|level| SortLevel {
                    name: level.column.clone(),
                    descending: level.descending,
                })
                .collect();
        }
        let keys: Vec<String> = form_urlencoded::parse(query_string.as_bytes())
            .map(|(key, _)| key.into_owned())
            .collect();
        if let (None, Some(group)) = (&self.group, &table.default_group)
            && !keys.iter().any(|key| key == "group")
        {
            self.group = Some(SortLevel {
                name: group.column.clone(),
                descending: group.descending,
            });
        }
        let default_tab = table
            .default_tab
            .as_ref()
            .and_then(|name| table.tabs.iter().find(|tab| tab.name == *name))
            .or(table.tabs.first());
        if let Some(default_tab) = default_tab {
            let named = self.filters.get(TAB).and_then(FilterValue::as_str);
            if !table.tabs.iter().any(|tab| Some(tab.name.as_str()) == named) {
                self.filters.insert(TAB.into(), default_tab.name.as_str().into());
            }
        }
        let sets_filters = keys
            .iter()
            .any(|key| key.starts_with("filter[") && key != "filter[tab]");
        if !sets_filters {
            for filter in &table.filters {
                let default = match filter.props.get("default") {
                    Some(Value::String(value)) => FilterValue::One(value.clone()),
                    Some(Value::Array(values)) => FilterValue::Many(
                        values
                            .iter()
                            .filter_map(|value| value.as_str().map(Into::into))
                            .collect(),
                    ),
                    _ => continue,
                };
                self.filters.insert(filter.name.clone(), default);
            }
        }
        self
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

/// The width of a popover whose filters show in `columns`: a size wider than the container size
/// from which the most of them show, which leaves room for the popover's padding.
fn fitting_width(columns: &Responsive<u8>) -> Width {
    let mut widest = (columns.get(None).copied().unwrap_or(1), None);
    for size in ContainerSize::ALL {
        if let Some(&count) = columns.get(Some(size))
            && count > widest.0
        {
            widest = (count, Some(size));
        }
    }
    match widest.1 {
        None => Width::Small,
        Some(ContainerSize::Xs) => Width::Small,
        Some(ContainerSize::Sm) => Width::Medium,
        Some(ContainerSize::Md) => Width::Large,
        Some(ContainerSize::Lg) => Width::ExtraLarge,
        Some(ContainerSize::Xl) => Width::TwoExtraLarge,
        Some(ContainerSize::Xl2) => Width::ThreeExtraLarge,
        Some(ContainerSize::Xl3) => Width::FourExtraLarge,
        Some(ContainerSize::Xl4) => Width::FiveExtraLarge,
        Some(ContainerSize::Xl5) => Width::SixExtraLarge,
        Some(ContainerSize::Xl6) => Width::SevenExtraLarge,
        Some(ContainerSize::Xl7) => Width::Full,
    }
}
#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use serde_json::json;

    use super::*;
    use crate::model_column::fixtures::{Post, User};

    fn table() -> Table<Post> {
        Table::new()
            .columns((
                TextColumn::new(Post::ID).label("ID").sortable(),
                TextColumn::new(Post::TITLE).sortable().searchable(),
                TextColumn::new(Post::BODY).badge().searchable().toggleable(),
                IconColumn::new(Post::PUBLISHED).boolean(),
                TextColumn::new(Post::CREATED_AT).date_time().sortable().toggleable(),
            ))
            .filters((
                TernaryFilter::new(Post::PUBLISHED_AT).name("scheduled"),
                TernaryFilter::new(Post::PUBLISHED),
                SelectFilter::new(Post::TITLE).label("Exact title"),
            ))
    }

    /// The `filter[..]` values of a query string, one per filter.
    fn on<const N: usize>(values: [(&'static str, &'static str); N]) -> BTreeMap<&'static str, FilterValue> {
        values.into_iter().map(|(name, value)| (name, value.into())).collect()
    }

    #[test]
    fn query_filters_are_shown_and_constrain_through_their_method() {
        let table = Table::<Post>::new()
            .columns((TextColumn::new(Post::RATING).hidden(),))
            .filters((
                QueryFilter::new("rating").toggle(),
                SelectFilter::new(Post::TITLE).options([("a", "A"), ("b", "B")]),
            ));
        assert_eq!(table.query_filters(), ["rating"]);
        assert_eq!(names(&table.to_schema().filters), [json!("rating"), json!("title")]);
        let values = BTreeMap::from([("rating", FilterValue::from("1")), ("title", ["a", "b"].into())]);
        assert_eq!(
            table.constraints(&values),
            [
                Constraint::Query("rating", "1".into()),
                Constraint::In("title", vec![json!("a"), json!("b")]),
            ]
        );
    }

    #[test]
    fn a_filters_popover_is_as_wide_as_the_columns_it_sets_need() {
        let width = |table: Table<Post>| table.to_schema().filters_form_width;
        assert_eq!(width(Table::new()), Some(Width::Small));
        assert_eq!(width(Table::new().filters_form_columns(2)), Some(Width::Large));
        assert_eq!(width(Table::new().filters_form_columns(4)), Some(Width::FiveExtraLarge));
        assert_eq!(
            width(
                Table::new()
                    .filters_form_columns(2)
                    .filters_layout(FiltersLayout::Modal)
            ),
            Some(Width::Large)
        );
        assert_eq!(
            width(Table::new().filters_form_columns(4).filters_form_width(Width::Medium)),
            Some(Width::Medium)
        );
    }

    #[test]
    fn a_card_takes_the_record_title_unless_the_columns_take_their_places() {
        let cards = |table: schema::Table| -> Vec<_> { table.columns.iter().map(|column| column.card).collect() };
        assert_eq!(
            cards(table().to_titled_schema(Some("title"))),
            [
                None,
                Some(CardRole::Title),
                Some(CardRole::Badge),
                Some(CardRole::Meta),
                Some(CardRole::Meta)
            ]
        );
        let placed = Table::<Post>::new().columns((
            TextColumn::new(Post::TITLE).card_title(),
            TextColumn::new(Post::BODY).card_description(),
            TextColumn::new(Post::RATING).badge().card_badge(),
            TextColumn::new(Post::CREATED_AT).date_time().card_meta(),
            TextColumn::new(Post::ID),
        ));
        assert_eq!(
            cards(placed.to_titled_schema(Some("title"))),
            [
                Some(CardRole::Title),
                Some(CardRole::Description),
                Some(CardRole::Badge),
                Some(CardRole::Meta),
                None
            ]
        );
    }

    #[test]
    fn columns_and_filters_serialize() {
        let schema = serde_json::to_value(table().to_schema()).unwrap();
        assert_eq!(
            schema["columns"][0],
            json!({
                "component": "TextColumn",
                "name": "id",
                "label": "ID",
                "sortable": true,
                "searchable": false,
                "toggleable": false,
                "card": "title",
            })
        );
        assert_eq!(schema["columns"][2]["component"], json!("TextColumn"));
        assert_eq!(schema["columns"][2]["badge"], json!(true));
        assert_eq!(schema["columns"][3]["component"], json!("IconColumn"));
        assert_eq!(schema["columns"][4]["format"], json!("dateTime"));
        assert_eq!(schema["columns"][4]["label"], json!("Created at"));
        assert_eq!(
            schema["filters"][0],
            json!({ "component": "TernaryFilter", "name": "scheduled", "label": "Scheduled" })
        );
        assert_eq!(schema["filters"][2]["label"], json!("Exact title"));
        assert_eq!(schema["recordActions"], json!([]));
    }

    #[test]
    fn sorting_and_searching_are_whitelisted() {
        let table = table();
        assert_eq!(table.sortable_columns(), ["id", "title", "created_at"]);
        assert_eq!(table.searchable_columns(), ["title", "body"]);
        assert_eq!(
            table
                .filters
                .iter()
                .filter_map(|filter| filter.filter().column())
                .collect::<Vec<_>>(),
            ["published_at", "published", "title"]
        );
    }

    #[test]
    fn the_table_searches_its_searchable_columns_and_those_it_adds() {
        let table = table().searchable((Post::ID, Post::TITLE)).searchable([Post::VIEWS]);
        assert_eq!(table.searchable_columns(), ["title", "body", "id", "views"]);
        assert!(table.to_schema().searchable);

        let unsearchable = Table::<Post>::new().columns((TextColumn::new(Post::TITLE),));
        assert!(unsearchable.searchable_columns().is_empty());
        let schema = serde_json::to_value(unsearchable.to_schema()).unwrap();
        assert!(schema.get("searchable").is_none(), "no search box: {schema}");
    }

    #[test]
    fn the_search_names_its_labels_only_where_the_columns_cant() {
        assert_eq!(table().to_schema().search_labels, None);
        let added = table().searchable((Post::ID, Post::VIEWS));
        assert_eq!(
            added.to_schema().search_labels,
            Some(vec!["Title".into(), "Body".into(), "Views".into()])
        );
        assert_eq!(
            table().search_using("full_text").to_schema().search_labels,
            Some(Vec::new())
        );
    }

    #[test]
    fn an_added_search_column_that_the_table_withholds_isnt_searched() {
        let table = rated().searchable((Post::RATING, Post::ID));
        assert_eq!(table.searchable_columns(), ["title", "id"]);
        let admin = ready(table.visible_to(Some(&Viewer { is_admin: true }))).unwrap();
        assert_eq!(admin.searchable_columns(), ["title", "rating", "id"]);
    }

    #[test]
    fn a_search_splits_into_words_unless_told_not_to() {
        let table = table();
        assert_eq!(table.search_terms("  rust   release\t"), ["rust", "release"]);
        assert_eq!(table.search_terms(r#""rust release" notes"#), ["rust release", "notes"]);
        assert_eq!(table.search_terms(r#""" "#), Vec::<String>::new());
        assert_eq!(table.search_terms("   "), Vec::<String>::new());
        let many = vec!["w"; MAX_SEARCH_TERMS + 1].join(" ");
        assert_eq!(table.search_terms(&many), std::slice::from_ref(&many));
        let long = "x".repeat(MAX_SEARCH_LENGTH + 10);
        assert_eq!(table.search_terms(&long)[0].len(), MAX_SEARCH_LENGTH);

        let whole = table.split_search_terms(false);
        assert_eq!(whole.search_terms(" rust  release "), ["rust  release"]);
        assert_eq!(whole.search_terms(" "), Vec::<String>::new());
    }

    #[test]
    fn filter_values_become_constraints() {
        let values = on([
            ("scheduled", "0"),
            ("published", "true"),
            ("title", "Hello"),
            ("unknown", "1"),
        ]);
        assert_eq!(
            table().constraints(values),
            [
                Constraint::Equals("published", json!(true)),
                Constraint::IsNull("published_at"),
                Constraint::Equals("title", json!("Hello")),
            ]
        );
        assert_eq!(
            table().constraints(on([("scheduled", "1")])),
            [Constraint::IsNotNull("published_at")]
        );
        assert!(table().constraints(on([("scheduled", "maybe")])).is_empty());
    }

    #[test]
    fn relationship_filters_get_their_options() {
        let table = Table::<Post>::new().filters((
            SelectFilter::relationship(Post::user, User::NAME).name("author"),
            SelectFilter::new(Post::ID).options([(1, "One")]),
            TernaryFilter::new(Post::PUBLISHED),
        ));
        assert!(table.loads_relationship_options("user"));
        assert!(!table.loads_relationship_options("category"));
        let mut schema = table.to_schema();
        table.fill_relationship_options(&mut schema, "user", vec![option("7", "Ann")]);
        let schema = serde_json::to_value(schema).unwrap();
        assert_eq!(schema["filters"][0]["options"], json!({ "7": "Ann" }));
        assert!(schema["filters"][0].get("searchable").is_none());
        assert_eq!(schema["filters"][1]["options"], json!({ "1": "One" }));
        assert!(schema["filters"][2].get("options").is_none());
    }

    fn option(value: &str, label: &str) -> schema::SelectOption {
        schema::SelectOption::new(value, label)
    }

    #[test]
    fn a_relationship_filter_of_more_records_than_it_loads_searches_them() {
        let table = Table::<Post>::new().filters((SelectFilter::relationship(Post::user, User::NAME),));
        let mut schema = table.to_schema();
        let options = (0..=OPTIONS_LIMIT).map(|key| option(&key.to_string(), "Ann")).collect();
        table.fill_relationship_options(&mut schema, "user", options);
        let filter = &schema.filters[0].props;
        assert_eq!(
            filter["options"].as_object().map(Map::len),
            Some(OPTIONS_LIMIT as usize)
        );
        assert_eq!(filter["searchable"], json!(true));
    }

    #[test]
    fn a_default_sort_sorts_a_query_that_asks_for_none() {
        let scheduled = table().default_sort(Post::PUBLISHED_AT, SortDirection::Desc);
        assert_eq!(
            scheduled.sortable_columns(),
            ["id", "title", "created_at", "published_at"]
        );
        let schema = scheduled.to_schema();
        assert_eq!(
            serde_json::to_value(&schema).unwrap()["defaultSort"],
            json!({ "column": "published_at", "descending": true })
        );

        let query = TableQuery::parse("search=x").with_defaults(&schema, "search=x");
        assert_eq!(sort_param(&query.sort), "-published_at");
        let query = TableQuery::parse("sort=title").with_defaults(&schema, "sort=title");
        assert_eq!(sort_param(&query.sort), "title");

        let sorted = table().default_sort(Post::TITLE, SortDirection::Asc);
        assert_eq!(sorted.sortable_columns(), ["id", "title", "created_at"]);
        let query = TableQuery::parse("").with_defaults(&sorted.to_schema(), "");
        assert_eq!(sort_param(&query.sort), "title");
        assert!(
            TableQuery::parse("")
                .with_defaults(&table().to_schema(), "")
                .sort
                .is_empty()
        );
    }

    #[test]
    fn rows_link_to_their_page_unless_the_table_says_otherwise() {
        assert_eq!(table().record_url_of(&Post), RecordUrl::Page);
        assert_eq!(table().without_record_url().record_url_of(&Post), RecordUrl::Disabled);
        assert_eq!(
            table().record_url(|_| "/blog/hello".to_owned()).record_url_of(&Post),
            RecordUrl::Url("/blog/hello".into())
        );
        assert_eq!(table().record_url(|_| None).record_url_of(&Post), RecordUrl::Disabled);
    }

    #[test]
    fn a_record_url_links_only_when_it_is_safe() {
        for url in ["/blog/1", "https://example.com", "mailto:a@b.c"] {
            let table = table().record_url(move |_| url.to_owned());
            assert_eq!(table.record_url_of(&Post), RecordUrl::Url(url.to_owned()), "{url}");
        }
        for url in ["javascript:alert(1)", " JavaScript:alert(1)", "data:text/html,x"] {
            let table = table().record_url(move |_| url.to_owned());
            assert_eq!(table.record_url_of(&Post), RecordUrl::Disabled, "{url}");
        }
    }

    #[test]
    fn create_another_is_on_unless_turned_off() {
        assert!(table().to_schema().create_another);
        assert!(!table().without_create_another().to_schema().create_another);
    }

    #[test]
    fn a_nullable_bool_is_filtered_on_its_value() {
        let table = Table::<Post>::new().filters([TernaryFilter::new(Post::FEATURED)]);
        assert_eq!(
            table.constraints(on([("featured", "1")])),
            [Constraint::Equals("featured", json!(true))]
        );
        assert_eq!(
            table.constraints(on([("featured", "0")])),
            [Constraint::Equals("featured", json!(false))]
        );
    }

    /// The output of a future that is ready at once, as a sync policy method's check is.
    fn ready<T>(future: impl Future<Output = T>) -> T {
        let mut context = std::task::Context::from_waker(std::task::Waker::noop());
        match std::pin::pin!(future).poll(&mut context) {
            std::task::Poll::Ready(output) => output,
            std::task::Poll::Pending => panic!("the future isn't ready"),
        }
    }

    struct Viewer {
        is_admin: bool,
    }

    fn view_rating(viewer: &Viewer) -> bool {
        viewer.is_admin
    }

    fn names(schema: &[impl serde::Serialize]) -> Vec<Value> {
        schema
            .iter()
            .map(|item| serde_json::to_value(item).unwrap()["name"].clone())
            .collect()
    }

    fn rated() -> Table<Post> {
        Table::new()
            .columns((
                TextColumn::new(Post::TITLE).sortable().searchable(),
                TextColumn::new(Post::RATING)
                    .money("EUR")
                    .sortable()
                    .visible_when(view_rating),
                TextColumn::new(Post::BODY).searchable().sortable().hidden(),
            ))
            .filters((
                TernaryFilter::new(Post::RATING).name("rated"),
                TernaryFilter::new(Post::BODY).name("has_body"),
                TernaryFilter::new(Post::FEATURED),
            ))
            .default_sort(Post::RATING, SortDirection::Desc)
    }

    fn view_title(_viewer: Option<&Viewer>) -> bool {
        true
    }

    #[test]
    fn a_guest_sees_the_columns_whose_ability_takes_one_and_writes_nothing() {
        let table = rated().columns((TextColumn::new(Post::BODY).visible_when(view_title),));
        let guest = ready(table.visible_to(None::<&Viewer>)).unwrap();
        assert!(
            guest.is_withheld("rating"),
            "an ability that takes `&Viewer` denies a guest"
        );
        assert!(
            !guest.is_withheld("body"),
            "one that takes `Option<&Viewer>` runs for a guest"
        );
        assert!(guest.is_read_only() && guest.to_schema().read_only);
        let admin = ready(table.visible_to(Some(&Viewer { is_admin: true }))).unwrap();
        assert!(!admin.is_read_only());
    }

    #[test]
    fn a_column_shows_only_to_the_users_its_ability_allows() {
        let values = on([("rated", "1"), ("has_body", "1"), ("featured", "1")]);
        for table in [
            rated(),
            ready(rated().visible_to(Some(&Viewer { is_admin: false }))).unwrap(),
        ] {
            let schema = table.to_schema();
            assert_eq!(names(&schema.columns), [json!("title")]);
            assert_eq!(names(&schema.filters), [json!("featured")]);
            assert_eq!(schema.default_sort, None);
            assert_eq!(table.sortable_columns(), ["title"]);
            assert_eq!(table.searchable_columns(), ["title"]);
            assert_eq!(table.sort_columns("rating"), None);
            assert_eq!(
                table.constraints(&values),
                [Constraint::Equals("featured", json!(true))]
            );
            assert!(table.is_withheld("rating") && table.is_withheld("body") && !table.is_withheld("title"));
        }

        let table = ready(rated().visible_to(Some(&Viewer { is_admin: true }))).unwrap();
        let schema = table.to_schema();
        assert_eq!(names(&schema.columns), [json!("title"), json!("rating")]);
        assert_eq!(schema.columns[1].props["numeric"], json!({ "currency": "EUR" }));
        assert_eq!(names(&schema.filters), [json!("rated"), json!("featured")]);
        assert_eq!(schema.default_sort.unwrap().column, "rating");
        assert_eq!(table.sortable_columns(), ["title", "rating"]);
        assert_eq!(table.searchable_columns(), ["title"]);
        assert_eq!(table.sort_columns("rating"), Some(vec!["rating"]));
        assert_eq!(table.constraints(&values).len(), 2);
        assert!(!table.is_withheld("rating") && table.is_withheld("body"));
    }

    #[test]
    fn a_column_that_another_column_shows_isnt_withheld() {
        let table = Table::<Post>::new()
            .columns((
                TextColumn::new(Post::BODY).searchable().hidden(),
                TextColumn::new(Post::BODY).limit(20),
            ))
            .filters([TernaryFilter::new(Post::BODY)]);
        assert!(!table.is_withheld("body"));
        assert_eq!(names(&table.to_schema().columns), [json!("body")]);
        assert!(table.searchable_columns().is_empty());
        assert_eq!(table.constraints(on([("body", "1")])), [Constraint::IsNotNull("body")]);
    }

    #[test]
    fn computed_columns_compute_their_states_and_sort_by_their_columns() {
        let table = Table::<Post>::new().columns((
            TextColumn::new(Post::TITLE),
            TextColumn::computed("headline", |_: &Post| "Hello")
                .sortable_by([Post::TITLE])
                .sortable_by([Post::BODY]),
            TextColumn::computed("score", |_: &Post| 3).visible_when(view_rating),
        ));
        assert_eq!(
            table.computed_states(&Post),
            Map::from_iter([("headline".to_owned(), json!("Hello"))])
        );
        assert_eq!(table.sortable_columns(), ["headline"]);
        assert_eq!(table.sort_columns("headline"), Some(vec!["title", "body"]));
        assert_eq!(table.sort_columns("title"), None);
        let admin = ready(table.visible_to(Some(&Viewer { is_admin: true }))).unwrap();
        assert_eq!(admin.computed_states(&Post)["score"], json!(3));
    }

    #[test]
    fn rows_carry_their_cells_states_and_rendered_values() {
        let table = Table::<Post>::new()
            .columns((
                TextColumn::new(Post::TITLE).tooltip_using(|_: &Post| Some("Pinned".to_owned())),
                TextColumn::new(Post::BODY).markdown(),
                IconColumn::new(Post::PUBLISHED).boolean().color_using(|_: &Post| None),
            ))
            .record_actions_position(RecordActionsPosition::BeforeCells);
        assert_eq!(
            table.computed_states(&Post),
            Map::from_iter([(
                schema::CELL_STATES.to_owned(),
                json!({ "title": { "tooltip": "Pinned" } })
            )])
        );
        assert_eq!(
            serde_json::to_value(table.to_schema()).unwrap()["recordActionsPosition"],
            json!("beforeCells")
        );

        let mut records = json!({ "data": [{ "title": "*Hi*", "body": "*Hi*" }], "total": 1 });
        table.render_values(&mut records);
        assert_eq!(records["data"][0], json!({ "title": "*Hi*", "body": "<em>Hi</em>" }));
    }

    #[test]
    #[should_panic(expected = "checks another user")]
    fn visibility_is_checked_for_the_panels_user_type() {
        let _ = ready(rated().visible_to(Some(&"guest")));
    }

    fn tabbed() -> Table<Post> {
        table().tabs([
            Tab::new("all"),
            Tab::new("published").filter(Post::PUBLISHED, true).badge_count(),
        ])
    }

    #[test]
    fn the_open_tab_constrains_the_list_and_the_first_is_open_without_one() {
        let table = tabbed();
        let published = || Constraint::Equals("published", json!(true));
        assert_eq!(table.constraints(on([("tab", "published")])), [published()]);
        assert!(table.constraints(on([("tab", "all")])).is_empty());
        assert!(table.constraints(on([("tab", "unknown")])).is_empty());
        assert_eq!(
            table.constraints(on([("tab", "published"), ("title", "Hello")])),
            [Constraint::Equals("title", json!("Hello")), published()]
        );
        let first = Table::<Post>::new().tabs([
            Tab::new("published").filter(Post::PUBLISHED, true),
            Tab::new("drafts").filter(Post::PUBLISHED, false),
        ]);
        assert_eq!(first.constraints(on([])), [published()]);
    }

    #[test]
    fn tabs_parse_from_the_query_string_and_open_the_first_by_default() {
        let schema = tabbed().to_schema();
        assert_eq!(
            serde_json::to_value(&schema).unwrap()["tabs"],
            json!([{ "name": "all", "label": "All" }, { "name": "published", "label": "Published", "badgeCount": true }])
        );
        let query = TableQuery::parse("tab=published").with_defaults(&schema, "tab=published");
        assert_eq!(query.filters[TAB], "published".into());
        for raw in ["", "tab=other"] {
            let query = TableQuery::parse(raw).with_defaults(&schema, raw);
            assert_eq!(query.filters[TAB], "all".into(), "{raw:?}");
        }
        assert!(
            !TableQuery::parse("")
                .with_defaults(&table().to_schema(), "")
                .filters
                .contains_key(TAB)
        );
    }

    #[test]
    #[should_panic(expected = "can't be named `tab`")]
    fn no_filter_takes_the_tabs_key() {
        let _ = Table::<Post>::new().filters([TernaryFilter::new(Post::PUBLISHED).name("tab")]);
    }

    #[test]
    fn defaults_filter_a_list_whose_query_string_sets_no_filter() {
        let schema = Table::<Post>::new()
            .filters((
                SelectFilter::new(Post::ID).multiple().default([1, 2]),
                TernaryFilter::new(Post::PUBLISHED).default(true),
                QueryFilter::new("mine").default(),
                TernaryFilter::new(Post::FEATURED),
            ))
            .to_schema();
        let defaults = BTreeMap::from([
            ("id".to_owned(), FilterValue::from(["1", "2"])),
            ("mine".to_owned(), "1".into()),
            ("published".to_owned(), "1".into()),
        ]);
        for raw in ["", "search=x&page=2", "tab=all", "filter[tab]=all"] {
            let mut filters = TableQuery::parse(raw).with_defaults(&schema, raw).filters;
            filters.remove(TAB);
            assert_eq!(filters, defaults, "{raw:?}");
        }
        let featured = TableQuery::parse("filter[featured]=1").with_defaults(&schema, "filter[featured]=1");
        assert_eq!(featured.filters, BTreeMap::from([("featured".to_owned(), "1".into())]));
        for cleared in ["filter[]=", "filter%5B%5D="] {
            assert!(
                TableQuery::parse(cleared)
                    .with_defaults(&schema, cleared)
                    .filters
                    .is_empty()
            );
        }
    }

    #[test]
    fn layout_empty_state_and_polling_are_in_the_schema() {
        let schema = table()
            .filters_layout(FiltersLayout::AboveContent)
            .empty_state_heading("No posts yet")
            .empty_state_description("Write the first one.")
            .empty_state_icon(Icon::Newspaper)
            .poll(Duration::from_secs(10))
            .to_schema();
        let schema = serde_json::to_value(schema).unwrap();
        assert_eq!(
            [
                &schema["filtersLayout"],
                &schema["emptyStateHeading"],
                &schema["emptyStateDescription"],
                &schema["emptyStateIcon"],
                &schema["pollingInterval"],
            ],
            [
                &json!("aboveContent"),
                &json!("No posts yet"),
                &json!("Write the first one."),
                &json!("newspaper"),
                &json!(10_000),
            ]
        );
        let plain = serde_json::to_value(table().to_schema()).unwrap();
        assert_eq!(
            [
                &plain["filtersLayout"],
                &plain["filtersFormColumns"],
                &plain["filtersFormWidth"]
            ],
            [
                &json!("dropdown"),
                &json!({ "default": 1, "md": 2, "2xl": 3, "4xl": 4 }),
                &json!("sm")
            ]
        );
        for key in ["tabs", "emptyStateHeading", "pollingInterval", "pollingToggle"] {
            assert!(plain.get(key).is_none(), "{key}");
        }
    }

    #[test]
    fn a_polling_toggle_needs_a_poll() {
        let toggled = table().poll(Duration::from_secs(30)).with_polling_toggle();
        assert_eq!(
            serde_json::to_value(toggled.to_schema()).unwrap()["pollingToggle"],
            json!(true)
        );
        assert!(toggled.list_problems("Comments").is_empty());
        assert_eq!(
            table().with_polling_toggle().list_problems("Comments"),
            ["Comments's `with_polling_toggle()` toggles nothing: add `poll(..)` to the table"]
        );
    }

    #[test]
    fn selection_persistence_density_and_column_manager_are_in_the_schema_and_survive_a_user_check() {
        let plain = serde_json::to_value(table().to_schema()).unwrap();
        for key in [
            "selectable",
            "withoutQueryPersistence",
            "density",
            "columnManagerLayout",
            "columnManagerColumns",
        ] {
            assert!(plain.get(key).is_none(), "{key}");
        }
        let table = table()
            .selectable()
            .without_query_persistence()
            .density(TableDensity::Comfortable)
            .column_manager_layout(ColumnManagerLayout::Modal)
            .column_manager_columns(2);
        let checked = ready(table.visible_to(Some(&Viewer { is_admin: false }))).unwrap();
        let schema = serde_json::to_value(checked.to_schema()).unwrap();
        assert_eq!(schema["selectable"], json!(true));
        assert_eq!(schema["withoutQueryPersistence"], json!(true));
        assert_eq!(schema["density"], json!("comfortable"));
        assert_eq!(schema["columnManagerLayout"], json!("modal"));
        assert_eq!(schema["columnManagerColumns"], json!(2));
    }

    #[test]
    fn a_searchable_relationship_filter_loads_its_options_only_when_it_preloads_them() {
        let table = Table::<Post>::new().filters((
            SelectFilter::relationship(Post::user, User::NAME)
                .name("searched")
                .searchable(),
            SelectFilter::relationship(Post::user, User::NAME)
                .name("preloaded")
                .searchable()
                .preload(),
        ));
        assert!(!table.loads_relationship_options("other"));
        let mut schema = table.to_schema();
        table.fill_relationship_options(&mut schema, "user", vec![option("7", "Ann")]);
        assert!(!schema.filters[0].props.contains_key("options"));
        assert_eq!(schema.filters[1].props["options"], json!({ "7": "Ann" }));
    }

    #[test]
    fn a_columns_layout_adds_its_columns_and_lays_the_cards_out() {
        let table = Table::<Post>::new()
            .columns_layout((
                Split::new((
                    Stack::new((TextColumn::new(Post::TITLE), TextColumn::new(Post::BODY))).alignment(Alignment::End),
                    TextColumn::new(Post::VIEWS).grow(),
                ))
                .from(ContainerSize::Md),
                Panel::new((TextColumn::new(Post::CREATED_AT).date_time(),)).collapsed(),
            ))
            .content_grid(Responsive::default().at(ContainerSize::Md, 2));
        let schema = serde_json::to_value(table.to_schema()).unwrap();
        assert_eq!(
            names(&table.to_schema().columns),
            [json!("title"), json!("body"), json!("views"), json!("created_at")]
        );
        assert_eq!(schema["columns"][2]["grow"], json!(true));
        assert_eq!(
            schema["columnsLayout"],
            json!([
                {
                    "type": "split",
                    "from": "md",
                    "components": [
                        {
                            "type": "stack",
                            "alignment": "end",
                            "components": [{ "type": "column", "name": "title" }, { "type": "column", "name": "body" }],
                        },
                        { "type": "column", "name": "views" },
                    ],
                },
                {
                    "type": "panel",
                    "collapsible": true,
                    "collapsed": true,
                    "components": [{ "type": "column", "name": "created_at" }],
                },
            ])
        );
        assert_eq!(schema["contentGrid"], json!({ "md": 2 }));
    }

    #[test]
    fn a_layout_and_a_group_keep_only_the_columns_that_the_user_sees() {
        let table = Table::<Post>::new()
            .columns_layout((
                Stack::new((TextColumn::new(Post::TITLE),)),
                Panel::new((TextColumn::new(Post::RATING).visible_when(view_rating),)),
            ))
            .column_group(
                ColumnGroup::new("Scores", (TextColumn::new(Post::VIEWS).visible_when(view_rating),))
                    .alignment(Alignment::Start)
                    .wrap_header(),
            );
        let editor = ready(table.visible_to(Some(&Viewer { is_admin: true })))
            .unwrap()
            .to_schema();
        assert_eq!(editor.columns_layout.len(), 2);
        assert_eq!(
            serde_json::to_value(&editor.column_groups).unwrap(),
            json!([{ "label": "Scores", "columns": ["views"], "alignment": "start", "wrapHeader": true }])
        );
        let reader = ready(table.visible_to(Some(&Viewer { is_admin: false })))
            .unwrap()
            .to_schema();
        assert_eq!(
            reader.columns_layout,
            [ColumnLayout::Stack {
                components: vec![ColumnLayout::Column { name: "title".into() }],
                alignment: None,
            }]
        );
        assert!(reader.column_groups.is_empty());
    }

    #[test]
    fn a_table_is_read_only_for_the_users_its_ability_allows() {
        let table = Table::<Post>::new()
            .columns((TextColumn::new(Post::TITLE),))
            .read_only_when(|viewer: &Viewer| !viewer.is_admin);
        assert!(table.is_read_only(), "unchecked, a table that may be read-only is");
        let reader = ready(table.visible_to(Some(&Viewer { is_admin: false }))).unwrap();
        assert!(reader.is_read_only());
        assert!(reader.to_schema().read_only);
        let admin = ready(table.visible_to(Some(&Viewer { is_admin: true }))).unwrap();
        assert!(!admin.is_read_only());
        assert!(!Table::<Post>::new().is_read_only());
    }

    #[test]
    fn rows_that_do_something_else_on_a_click_lead_nowhere_and_carry_their_color() {
        let table = Table::<Post>::new()
            .columns((TextColumn::new(Post::TITLE),))
            .record_click(RecordClick::Select)
            .record_color(|_: &Post| Some(Color::Danger))
            .open_record_url_in_new_tab()
            .striped()
            .column_borders()
            .heading("Posts")
            .description("Every post")
            .without_stacked_on_mobile();
        assert_eq!(table.record_url_of(&Post), RecordUrl::Disabled);
        assert_eq!(table.computed_states(&Post)[schema::RECORD_COLOR], json!("danger"));
        let schema = serde_json::to_value(table.to_schema()).unwrap();
        for (key, value) in [
            ("recordClick", json!("select")),
            ("openRecordUrlInNewTab", json!(true)),
            ("striped", json!(true)),
            ("columnBorders", json!(true)),
            ("heading", json!("Posts")),
            ("description", json!("Every post")),
            ("withoutStackedOnMobile", json!(true)),
        ] {
            assert_eq!(schema[key], value, "{key}");
        }
        let page = Table::<Post>::new().record_click(RecordClick::Page);
        assert_eq!(page.record_url_of(&Post), RecordUrl::Page);
    }

    #[test]
    fn a_column_action_and_an_empty_state_action_must_be_the_resources_own() {
        let table = Table::<Post>::new()
            .columns((TextColumn::new(Post::TITLE).action::<Publish>(),))
            .empty_state_action::<Publish>()
            .to_schema();
        assert_eq!(table.columns[0].props["action"], json!("publish"));
        let problems = action_problems("PostResource", &table, &PageHeaders::default());
        assert_eq!(
            problems,
            [
                "PostResource's `title` column runs `publish` on a click, which isn't among its `record_actions`",
                "PostResource's table offers `publish` in its empty state, which isn't among its `index_header_actions`",
            ]
        );
    }

    struct Publish;

    impl ActionName for Publish {
        const NAME: &'static str = "publish";
    }
}
