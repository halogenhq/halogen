use std::any::{Any, TypeId};
use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

use schemars::Schema;
use serde::Serialize;
use serde_json::Value;

use super::board::BoardSpec;
use super::calendar::CalendarSpec;
use super::callback::QueryClosure;
use super::filters::custom::FilterInput;
use super::layout::ColumnGroupSpec;
use super::pagination::Pagination;
use super::search::SearchEngine;
use super::sort::DefaultLevel;
use super::tab::TabSpec;
use super::{
    Column, Constraint, Filter, FilterValue, FiltersForm, FiltersLayout, GroupSpec, RecordActionsPosition, RecordClick,
    RelationKey, Responsive, SearchMode, SortDirection, Summary, TableDensity,
};
use crate::broadcast::LiveEvent;
use crate::entries::{InfolistAccess, InfolistSpec};
use crate::form::FieldAccess;
use crate::i18n::Label;
use crate::resource::engine::viewer::ErasedUser;
use crate::resource::{BoxFuture, DeclarationId, ErasedRecord, Labels, RecordFn, RecordOptions};
use crate::schema::{self, Color, ColumnLayout, Icon};
use crate::sparkline::RelatedTrend;

/// What the panel reads of a column of a table.
pub trait ColumnSpec: Send + Sync + 'static {
    /// The column's schema.
    fn to_schema(&self) -> schema::Column;

    /// The props every column has.
    fn column(&self) -> &Column;

    /// The props every column has, to change.
    fn column_mut(&mut self) -> &mut Column;

    /// The value that the column computes from `record`, which a computed column shows rather than
    /// one of the record's attributes.
    fn state(&self, _record: &ErasedRecord<'_>) -> Option<Value> {
        None
    }

    /// What the column's closures, such as `tooltip_with`, give the cell of `record`.
    fn cell_state(&self, _record: &ErasedRecord<'_>) -> Option<schema::CellState> {
        None
    }

    /// The currency of `record`'s own amount, for a text column with `money_with`.
    fn currency_of(&self, _record: &ErasedRecord<'_>) -> Option<String> {
        None
    }

    /// The value that fills the bar of `record`'s cell, for a column whose maximum is the record's own,
    /// unless `is_withheld` keeps the column that holds it from the user.
    fn max_value(&self, _record: &ErasedRecord<'_>, _is_withheld: &dyn Fn(&str) -> bool) -> Option<Value> {
        None
    }

    /// Whether a closure of the column, such as `icon_with`, gives its cells an icon, whose drawing the
    /// list then sends beside its records.
    fn has_cell_icons(&self) -> bool {
        false
    }

    /// Whether the column's value names the icon that its cells show, as an icon picker stores it.
    fn names_icon(&self) -> bool {
        false
    }

    /// Renders `value`, the record's value of the column, as the row carries it, such as a Markdown
    /// column's text as sanitized HTML.
    fn render_value(&self, _value: &mut Value) {}

    /// The summaries of the column's values that the table's footer and group rows show.
    fn summaries(&self) -> &[Summary] {
        &[]
    }

    /// The values that a count of the column's icons counts the records of, in the order that it
    /// shows them.
    fn icon_values(&self) -> Vec<Value> {
        Vec::new()
    }

    /// Whether the list computes the column's value apart from its rows, once the table shows.
    fn is_lazy(&self) -> bool {
        false
    }

    /// The related records that a relationship select column offers, none for any other column.
    fn relationship(&self) -> Option<&RecordOptions> {
        None
    }

    /// The values of the options of a select column that `user`, or `()` for a guest, may see but not choose, as its
    /// `disabled_options_with` decides; none for any other column.
    fn disabled_options_for(&self, _user: &(dyn Any + Send + Sync)) -> Vec<String> {
        Vec::new()
    }

    /// The values of a column that one call reads for all of `records`, in their order, as a
    /// [`loaded`](TextColumn::loaded) column and a related value's do; none for any other column.
    fn load(&self, _records: &[ErasedRecord<'_>]) -> Option<BoxFuture<'static, Vec<Value>>> {
        None
    }

    /// The trend of related records that a sparkline column draws, which the list reads for all of its
    /// rows at once; none for any other column.
    fn trend(&self) -> Option<&RelatedTrend> {
        None
    }
}

/// What the panel reads of a filter of a table.
pub trait FilterSpec: Send + Sync + 'static {
    /// The filter's schema.
    fn to_schema(&self) -> schema::Filter;

    /// The props every filter has.
    fn filter(&self) -> &Filter;

    /// What the query-string value asks of the list query, or `None` to ignore a value the filter
    /// doesn't understand.
    fn constraint(&self, value: &FilterValue) -> Option<Constraint>;

    /// Whether the filter reads the whole of `value`, rather than ignoring it or a part of it. A write on every
    /// record that a list matches refuses one that it doesn't.
    fn reads(&self, value: &FilterValue) -> bool {
        self.constraint(value).is_some() && self.input().is_none_or(|input| input.names_all(value))
    }

    /// What reads the filter's value as its typed input, and validates it before the list reads it: a
    /// custom filter's. None by default.
    fn input(&self) -> Option<&FilterInput> {
        None
    }

    /// The filter for a user who may do `access` with the fields of its form, or `None` for a filter
    /// without one.
    fn for_fields(&self, _access: &FieldAccess) -> Option<Arc<dyn FilterSpec>> {
        None
    }

    /// The filter without what it offers on the model columns that `withheld` names, which the
    /// table withholds from the user, or `None` to keep it as it is: a query builder drops their
    /// constraints, so that its rules can't probe their values.
    fn without_columns(&self, _withheld: &dyn Fn(&str) -> bool) -> Option<Arc<dyn FilterSpec>> {
        None
    }

    /// The related records that a relationship filter offers, and how it labels them. None by
    /// default.
    fn record_options(&self) -> Option<&RecordOptions> {
        None
    }

    /// The options that a select filter's `options_with` gives `user`, which each visit of the list
    /// reads, or `None` for a filter without them, or for a user of another type than its closure's,
    /// which the boot refuses. None by default.
    fn load_options(&self, user: ErasedUser<'_>) -> Option<BoxFuture<'static, Vec<schema::SelectOption>>> {
        let _ = user;
        None
    }

    /// The type of the user that `load_options`'s closure takes, by its `TypeId` and its name. None
    /// by default.
    fn options_user(&self) -> Option<(TypeId, &'static str)> {
        None
    }

    /// What keeps the filter from working, for `owner`'s boot check. None by default.
    fn problems(&self, owner: &str) -> Vec<String> {
        let _ = owner;
        Vec::new()
    }

    /// The options that the filter finds on the server for `search`, as the user types. None for a
    /// filter whose options the page holds, which is the default.
    fn search_results(&self, search: String) -> Option<BoxFuture<'static, Vec<schema::SelectOption>>> {
        let _ = search;
        None
    }

    /// The options of `values`, with their labels, among those that a filter finds on the server,
    /// leaving out the values that it doesn't offer. None for a filter whose options the page holds,
    /// which is the default.
    fn option_labels(&self, values: Vec<String>) -> Option<BoxFuture<'static, Vec<schema::SelectOption>>> {
        let _ = values;
        None
    }

    /// The JSON Schema 2020-12 of the filter's value, which a client that lists the records without
    /// the panel's pages, such as an MCP client, sends as JSON, and [`FilterValue::from_json`]
    /// reads: any text by default, and `false`, which no value passes, for a value that JSON Schema
    /// doesn't describe.
    fn json_schema(&self) -> Schema {
        crate::form::json_schema::schema(serde_json::json!({ "type": "string" }))
    }
}

/// What the panel reads of a table.
pub struct TableSpec {
    pub(crate) id: DeclarationId,
    pub(super) model_label: Option<Label>,
    pub(super) plural_model_label: Option<Label>,
    pub(super) columns: Vec<Arc<dyn ColumnSpec>>,
    pub(super) withheld: Vec<&'static str>,
    // Of a lens's table, the columns of its resource's own that show to some users alone and that it lacks.
    pub(super) unshown: Vec<Arc<dyn ColumnSpec>>,
    pub(super) visibility_checked: bool,
    pub(super) relation_keys: Vec<RelationKey>,
    // Of the model's `#[belongs_to]` relations, each with its foreign key.
    pub(crate) foreign_keys: Vec<(&'static str, &'static str)>,
    // The relations whose foreign key `withholding` keeps out.
    pub(super) withheld_relations: Vec<&'static str>,
    pub(super) searched_columns: Vec<&'static str>,
    pub(super) full_text_index: Vec<&'static str>,
    pub(crate) split_search_terms: bool,
    pub(super) search_callback: Option<QueryClosure>,
    pub(crate) search_mode: SearchMode,
    pub(super) search_engine: Option<SearchEngine>,
    pub(super) search_language: Option<&'static str>,
    pub(super) search_vector: bool,
    pub(super) search_placeholder: Option<Label>,
    pub(super) search_debounce: Option<Duration>,
    pub(super) search_on_blur: bool,
    pub(super) filters: Vec<Arc<dyn FilterSpec>>,
    pub(super) filters_layout: Option<FiltersLayout>,
    pub(super) filters_form_columns: Option<Responsive<u8>>,
    pub(super) filters_form: FiltersForm,
    pub(super) tabs: Vec<TabSpec>,
    pub(super) default_tab: Option<&'static str>,
    // What keeps every request of the table to a lens's records, with the lens's name.
    pub(crate) lens_query: Option<(&'static str, QueryClosure)>,
    pub(super) pagination: Pagination,
    pub(super) default_sort: Vec<DefaultLevel>,
    pub(super) reorder: Option<&'static str>,
    pub(super) reorder_direction: Option<SortDirection>,
    pub(super) tree: Option<&'static str>,
    pub(super) max_depth: Option<u64>,
    pub(crate) board: Option<Arc<BoardSpec>>,
    pub(crate) calendar: Option<CalendarSpec>,
    pub(super) groups: Vec<GroupSpec>,
    pub(super) default_group: Option<&'static str>,
    pub(super) record_url: RowLink,
    pub(super) create_another: bool,
    pub(super) empty_state: EmptyState,
    pub(super) poll: Option<Duration>,
    pub(super) poll_toggle: bool,
    pub(super) live_auto: bool,
    pub(super) live_events: Vec<LiveEvent>,
    pub(super) selectable: bool,
    pub(super) without_query_persistence: bool,
    pub(super) lazy_loaded: bool,
    pub(crate) without_saved_views: bool,
    pub(super) density: Option<TableDensity>,
    pub(super) record_actions_position: Option<RecordActionsPosition>,
    pub(super) layout: Vec<ColumnLayout>,
    pub(super) content_grid: Option<Responsive<u8>>,
    pub(super) column_groups: Vec<ColumnGroupSpec>,
    pub(super) heading: Option<Label>,
    pub(super) description: Option<Label>,
    pub(super) striped: bool,
    pub(super) column_borders: bool,
    pub(super) without_stacked_on_mobile: bool,
    // Whether a column that the user sees shows a related record's column which the panel's driver translates.
    pub(super) shows_related_translations: bool,
    pub(super) read_only: ReadOnly,
    pub(super) record_click: Option<RecordClick>,
    pub(super) record_color: Option<RecordFn<Option<Color>>>,
    pub(super) calendar_color: Option<RecordFn<Option<Color>>>,
    pub(super) expansion: Option<Arc<InfolistSpec>>,
    pub(super) expansion_access: Option<InfolistAccess>,
    // The options that the request's user may see but not choose, by the select column's name.
    pub(super) disabled_options: BTreeMap<&'static str, Vec<String>>,
    pub(super) expand_single: bool,
}

impl Default for TableSpec {
    fn default() -> Self {
        Self {
            id: DeclarationId::new(),
            model_label: None,
            plural_model_label: None,
            columns: Vec::new(),
            withheld: Vec::new(),
            unshown: Vec::new(),
            visibility_checked: false,
            relation_keys: Vec::new(),
            foreign_keys: Vec::new(),
            withheld_relations: Vec::new(),
            searched_columns: Vec::new(),
            full_text_index: Vec::new(),
            split_search_terms: true,
            search_callback: None,
            search_mode: SearchMode::Contains,
            search_engine: None,
            search_language: None,
            search_vector: false,
            search_placeholder: None,
            search_debounce: None,
            search_on_blur: false,
            filters: Vec::new(),
            filters_layout: None,
            filters_form_columns: None,
            filters_form: FiltersForm::default(),
            tabs: Vec::new(),
            default_tab: None,
            lens_query: None,
            pagination: Pagination::default(),
            default_sort: Vec::new(),
            reorder: None,
            reorder_direction: None,
            tree: None,
            max_depth: None,
            board: None,
            calendar: None,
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
            record_actions_position: None,
            layout: Vec::new(),
            content_grid: None,
            column_groups: Vec::new(),
            heading: None,
            description: None,
            striped: false,
            column_borders: false,
            without_stacked_on_mobile: false,
            shows_related_translations: false,
            read_only: ReadOnly::Never,
            record_click: None,
            record_color: None,
            calendar_color: None,
            expansion: None,
            expansion_access: None,
            disabled_options: BTreeMap::new(),
            expand_single: false,
        }
    }
}

impl Clone for TableSpec {
    fn clone(&self) -> Self {
        Self {
            // The copy may change before a user sees it.
            id: DeclarationId::new(),
            model_label: self.model_label.clone(),
            plural_model_label: self.plural_model_label.clone(),
            columns: self.columns.clone(),
            withheld: self.withheld.clone(),
            unshown: self.unshown.clone(),
            visibility_checked: self.visibility_checked,
            relation_keys: self.relation_keys.clone(),
            foreign_keys: self.foreign_keys.clone(),
            withheld_relations: self.withheld_relations.clone(),
            searched_columns: self.searched_columns.clone(),
            full_text_index: self.full_text_index.clone(),
            split_search_terms: self.split_search_terms,
            search_callback: self.search_callback.clone(),
            search_mode: self.search_mode,
            search_engine: self.search_engine.clone(),
            search_language: self.search_language,
            search_vector: self.search_vector,
            search_placeholder: self.search_placeholder.clone(),
            search_debounce: self.search_debounce,
            search_on_blur: self.search_on_blur,
            filters: self.filters.clone(),
            filters_layout: self.filters_layout,
            filters_form_columns: self.filters_form_columns,
            filters_form: self.filters_form.clone(),
            tabs: self.tabs.clone(),
            default_tab: self.default_tab,
            lens_query: self.lens_query.clone(),
            pagination: self.pagination.clone(),
            default_sort: self.default_sort.clone(),
            reorder: self.reorder,
            reorder_direction: self.reorder_direction,
            tree: self.tree,
            max_depth: self.max_depth,
            board: self.board.clone(),
            calendar: self.calendar,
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
            record_actions_position: self.record_actions_position,
            layout: self.layout.clone(),
            content_grid: self.content_grid,
            column_groups: self.column_groups.clone(),
            heading: self.heading.clone(),
            description: self.description.clone(),
            striped: self.striped,
            column_borders: self.column_borders,
            without_stacked_on_mobile: self.without_stacked_on_mobile,
            shows_related_translations: self.shows_related_translations,
            read_only: self.read_only.clone(),
            record_click: self.record_click,
            record_color: self.record_color.clone(),
            calendar_color: self.calendar_color.clone(),
            expansion: self.expansion.clone(),
            expansion_access: self.expansion_access.clone(),
            disabled_options: self.disabled_options.clone(),
            expand_single: self.expand_single,
        }
    }
}

impl std::fmt::Debug for TableSpec {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("TableSpec")
            .field("visibility_checked", &self.visibility_checked)
            .field("split_search_terms", &self.split_search_terms)
            .field("search_callback", &self.search_callback)
            .field("search_language", &self.search_language)
            .field("search_vector", &self.search_vector)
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
            .field("expand_single", &self.expand_single)
            .finish_non_exhaustive()
    }
}

impl TableSpec {
    /// `labels` with the words that the table gives its records, for a relation manager's tab.
    pub fn relation_labels(&self, mut labels: Labels) -> Labels {
        if let Some(label) = &self.model_label {
            labels = labels.model_label(label.clone());
        }
        if let Some(label) = &self.plural_model_label {
            labels = labels.plural_model_label(label.clone());
        }
        labels
    }
}

#[derive(Debug, Clone, Default)]
pub(super) struct EmptyState {
    pub(super) heading: Option<Label>,
    pub(super) description: Option<Label>,
    pub(super) icon: Option<Icon>,
    pub(super) actions: Vec<&'static str>,
    pub(super) component: Option<schema::EmptyStateComponent>,
}

#[derive(Clone)]
pub(super) enum ReadOnly {
    Never,
    When(Arc<dyn Any + Send + Sync>),
    Checked(bool),
}

/// What one user, or a guest, may see of a table, as `TableSpec::access` finds it: everything that the
/// table depends on beside what it declares.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct TableAccess {
    // The positions of the columns that the user may not see.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub(super) hidden: Vec<usize>,
    // What the user may do with the fields of the filters' forms that keep them from some, by the filter's position.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub(super) filters: Vec<(usize, FieldAccess)>,
    // The positions of the filters and the tabs that the user may not see.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub(super) hidden_filters: Vec<usize>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub(super) hidden_tabs: Vec<usize>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub(super) shows_related_translations: bool,
    pub(super) read_only: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) expansion: Option<InfolistAccess>,
    // The options that `disabled_options_with` keeps the user from choosing, by the select column's name.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub(super) disabled_options: BTreeMap<&'static str, Vec<String>>,
}

impl TableAccess {
    /// Whether the table offers the user no action and no way to change its records.
    pub fn is_read_only(&self) -> bool {
        self.read_only
    }
}

/// Where a row of the list leads, as `TableSpec::record_url_of` tells.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum RecordUrl {
    /// The record's edit page, or its View page when the user may view but not update it.
    Page,
    /// The URL that [`Table::record_url_with`](super::Table::record_url_with) gives the record.
    Url(String),
    /// Nowhere: the row isn't a link.
    Disabled,
}

#[derive(Clone)]
pub(super) enum RowLink {
    Page,
    Custom(RecordFn<Option<String>>),
    Disabled,
}
