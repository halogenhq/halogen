use std::borrow::Borrow;
use std::collections::BTreeMap;
use std::sync::Arc;

use schemars::Schema;
use serde_json::{Map, Value};

use super::callback::{Argument, QueryCallback};
use super::column::{Collation, Column, Nulls};
use super::filter::{Constraint, FilterValue};
use super::filters::custom::FilterInput;
use super::group::{GroupOrder, GroupSpec};
use super::sort::{DefaultLevel, SortTarget};
use super::tab::TabSpec;
use super::{ColumnSpec, FilterSpec, MAX_SEARCH_LENGTH, MAX_SEARCH_TERMS, TableSpec};
#[cfg(feature = "dev-mcp")]
use crate::dev_mcp::ComponentAbility;
use crate::entries::PeekSpec;
use crate::form::{FormSpec, OPTIONS_LIMIT, json_schema};
use crate::icon_nodes;
use crate::model_type::ModelType;
use crate::panel::AbilityList;
use crate::resource::engine::query::ModelQuery;
use crate::resource::engine::viewer::{ErasedUser, Viewer};
use crate::resource::{ErasedRecord, RecordOptions, TableQuery};
use crate::schema;
use crate::schema::props::{ListLayout, SortLevel};

impl TableSpec {
    pub(crate) fn shown_columns(&self) -> impl Iterator<Item = &Arc<dyn ColumnSpec>> {
        self.columns
            .iter()
            .filter(|column| self.visibility_checked || !column.column().has_visibility_check())
    }

    #[cfg(feature = "dev-mcp")]
    pub(crate) fn declared(&self) -> Self {
        Self {
            visibility_checked: true,
            ..self.clone()
        }
    }

    /// Lists in `list` the `visible_for` of the table's columns, filters and tabs, and the abilities of the infolist that
    /// expands a row and of its filters' forms.
    pub(crate) fn list_abilities<'p, U: Send + Sync + 'static>(&'p self, list: &mut AbilityList<'p, U>) {
        for column in self.columns.iter().chain(&self.unshown) {
            list.ability(column.column().visible_ability::<U>());
        }
        if let Some(infolist) = &self.expansion {
            infolist.list_abilities(list);
        }
        for filter in &self.filters {
            list.ability(filter.filter().visible_ability::<U>());
            if let Some(form) = filter.input().and_then(FilterInput::form) {
                form.list_abilities(list);
            }
        }
        for tab in &self.tabs {
            list.ability(tab.visible_ability::<U>());
        }
    }

    #[cfg(feature = "dev-mcp")]
    pub(crate) fn abilities<U: Send + Sync + 'static>(&self) -> Vec<ComponentAbility> {
        let columns = self.columns.iter().filter_map(|column| {
            let column = column.column();
            Some(ComponentAbility::column(
                column.name(),
                column.visible_ability::<U>()?.ability()?,
            ))
        });
        let filters = self.filters.iter().filter_map(|filter| {
            let filter = filter.filter();
            Some(ComponentAbility::filter(
                filter.name(),
                filter.visible_ability::<U>()?.ability()?,
            ))
        });
        let tabs = self.tabs.iter().filter_map(|tab| {
            Some(ComponentAbility::tab(
                tab.name(),
                tab.visible_ability::<U>()?.ability()?,
            ))
        });
        let entries = self.expansion.iter().flat_map(|infolist| infolist.abilities());
        columns.chain(filters).chain(tabs).chain(entries).collect()
    }

    // Those whose cells link their related record, whether a user sees them or not.
    pub(crate) fn related_link_columns(&self) -> impl Iterator<Item = &'static str> {
        self.columns
            .iter()
            .map(|column| column.column())
            .filter(|column| column.links_related())
            .map(Column::name)
    }

    // Those whose cells peek at their related record, whether a user sees them or not.
    pub(crate) fn peek_columns(&self) -> impl Iterator<Item = (&'static str, &PeekSpec)> {
        self.columns
            .iter()
            .filter_map(|column| Some((column.column().name(), column.column().peek()?)))
    }

    /// The columns the table shows.
    pub fn iter_columns(&self) -> impl Iterator<Item = &Column> {
        self.shown_columns().map(|column| column.column())
    }

    /// `problem` with the line in front of it that makes the column `name`.
    pub(crate) fn placed(&self, name: &str, problem: String) -> String {
        match self.iter_columns().find(|column| column.name() == name) {
            Some(column) => column.site().of(problem),
            None => problem,
        }
    }

    /// Whether a column's cells write the record, as a `ToggleColumn`'s do, or a move on its board or its
    /// calendar does, so that each row carries its version, which the write sends.
    pub fn has_editable_columns(&self) -> bool {
        self.shown_board().is_some()
            || self
                .shown_calendar()
                .is_some_and(|calendar| calendar.written().next().is_some())
            || self.iter_columns().any(Column::is_editable)
    }

    /// Whether the table withholds the model column `name`: whether a column of it is hidden, or
    /// not visible to the user, and no other column shows it. The page receives no value of a
    /// withheld column, and can't search, sort, filter or group by it.
    pub fn is_withheld(&self, name: &str) -> bool {
        let is_unchecked =
            || !self.visibility_checked && self.unshown.iter().any(|column| column.column().name() == name);
        (self.withheld.contains(&name) || is_unchecked()) && !self.iter_columns().any(|column| column.name() == name)
    }

    // A relation tells what its foreign key holds.
    pub(super) fn is_relation_withheld(&self, relation: &str) -> bool {
        self.foreign_keys
            .iter()
            .any(|&(name, foreign_key)| name == relation && self.is_withheld(foreign_key))
    }

    // Whether the table withholds `column`, a column of the model's, or of the record that `relation` relates, which
    // leaves with a foreign key that `withholding` keeps out.
    pub(crate) fn withholds_searched(&self, column: &str, relation: Option<&str>) -> bool {
        self.is_withheld(column) || relation.is_some_and(|relation| self.withheld_relations.contains(&relation))
    }

    pub(super) fn shown_filters(&self) -> impl Iterator<Item = &Arc<dyn FilterSpec>> {
        self.filters.iter().filter(|filter| {
            let Some(column) = filter.filter().column() else {
                return true;
            };
            let titles_withheld = |options: &RecordOptions| self.is_withheld(&format!("{column}__{}", options.title()));
            !self.is_withheld(column)
                && !self.is_relation_withheld(column)
                && !filter.record_options().is_some_and(titles_withheld)
        })
    }

    /// The JSON Schema 2020-12 of the filters' values, which a client that lists the records without
    /// the panel's pages, such as an MCP client, sends by filter name: an object of the filters the
    /// table offers, each by [`TableFilter::json_schema`], titled by its label, and closed to any
    /// other name. A filter whose value JSON Schema doesn't describe, a
    /// [`QueryBuilder`](super::QueryBuilder)'s, is left out.
    pub fn filters_json_schema(&self) -> Schema {
        let mut properties = Map::new();
        for filter in self.shown_filters() {
            let mut value = filter.json_schema();
            if value.as_bool() == Some(false) {
                continue;
            }
            value.insert("title".into(), filter.filter().label().into());
            properties.insert(filter.filter().name().to_owned(), value.to_value());
        }
        json_schema::object(properties, Vec::new(), true)
    }

    pub(crate) fn filter_models(&self) -> Vec<(&'static str, ModelType)> {
        let model = |filter: &Arc<dyn FilterSpec>| Some((filter.filter().name(), filter.record_options()?.model()?));
        self.filters.iter().filter_map(model).collect()
    }

    pub(crate) fn filter_names(&self) -> impl Iterator<Item = &'static str> {
        self.filters.iter().map(|filter| filter.filter().name())
    }

    // After the table's own, as `Panel::resources_with` adds them.
    pub(crate) fn add_filters(&mut self, filters: &[Arc<dyn FilterSpec>]) {
        self.filters.extend(filters.iter().cloned());
    }

    pub(crate) fn remove_trashed_filter(&mut self) {
        self.filters.retain(|filter| !lists_trash(&**filter));
    }

    pub(crate) fn filter_named(&self, name: &str) -> Option<&dyn FilterSpec> {
        self.shown_filters()
            .find(|filter| filter.filter().name() == name)
            .map(|filter| &**filter)
    }

    pub(crate) fn sort_names(&self) -> Vec<&'static str> {
        let mut names: Vec<&'static str> = Vec::new();
        let sorted = self
            .iter_columns()
            .filter(|column| column.is_sortable())
            .map(Column::name)
            .chain(self.shown_default_sort().map(|level| level.name));
        for name in sorted {
            if !names.contains(&name) {
                names.push(name);
            }
        }
        names
    }

    pub(super) fn shown_default_sort(&self) -> impl Iterator<Item = &DefaultLevel> {
        self.default_sort
            .iter()
            .filter(|level| level.named || !self.is_withheld(level.name))
    }

    /// The levels of the table's default sort, for the user who sees the table.
    pub fn default_sort_levels(&self) -> Vec<SortLevel> {
        self.shown_default_sort()
            .map(|level| SortLevel {
                name: level.name.to_owned(),
                descending: level.direction.is_descending(),
            })
            .collect()
    }

    /// The columns a search looks in: those of the searchable columns, then those that
    /// `searchable` adds, but the withheld ones. A table that searches
    /// `search_with` a closure looks in none.
    pub fn searchable_columns(&self) -> Vec<&'static str> {
        if self.search_callback.is_some() {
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

    pub(super) fn search_labels(&self) -> Option<Vec<String>> {
        if self.search_callback.is_some() {
            return Some(Vec::new());
        }
        let unshown: Vec<String> = self
            .searched_columns
            .iter()
            .filter(|&&name| !self.is_withheld(name) && !self.iter_columns().any(|column| column.name() == name))
            .map(|&name| crate::i18n::Label::attribute(name).text())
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

    /// Whether the table searches through the closure that `search_with`
    /// gives it, rather than in its searchable columns.
    pub fn has_search_callback(&self) -> bool {
        self.search_callback.is_some()
    }

    /// The closure that `search_with` gives the table, with `search` bound,
    /// which a list applies to its model's query for its user.
    pub fn search_callback(&self, search: &str) -> Option<QueryCallback> {
        let closure = self.search_callback.as_ref()?;
        Some(closure.bind("search", Argument::Search(search.to_owned())))
    }

    /// The searches of the columns searched on their own that `query` asks for, each with the
    /// model columns it looks in: only the shown columns that are
    /// [`searchable_individually`](super::TextColumn::searchable_individually).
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
    /// unless the column is [`without_search_folding`](super::TextColumn::without_search_folding).
    pub fn is_search_folded(&self, name: &str) -> bool {
        self.iter_columns()
            .find(|column| column.name() == name)
            .is_none_or(Column::is_search_folded)
    }

    /// The terms of `search`, each of which a record must match in one of the
    /// [`searchable_columns`](Self::searchable_columns): its words, or with
    /// `without_split_search_terms()`, the whole search. A quoted phrase, as in `"rust release" notes`, is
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
        for level in self.shown_default_sort().filter(|level| !level.named) {
            if !columns.contains(&level.name) {
                columns.push(level.name);
            }
        }
        columns
    }

    /// The names of the named sorts that the table may be sorted by, which its
    /// `default_sort_by` names.
    pub fn named_sorts(&self) -> Vec<&'static str> {
        self.default_sort
            .iter()
            .filter(|level| level.named)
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
                .find(|level| !level.named && level.name == sort)
                .map(|level| vec![level.name]),
        }
    }

    /// What a sort by `sort` orders the records by: the columns of
    /// [`sort_columns`](Self::sort_columns), or the closure of one of the
    /// [`named_sorts`](Self::named_sorts). None when the table can't be sorted by `sort`.
    pub fn sort_target(&self, sort: &str) -> Option<SortTarget> {
        match self.sort_columns(sort) {
            Some(columns) => Some(SortTarget::Columns(columns)),
            None => self
                .default_sort
                .iter()
                .find(|level| level.named && level.name == sort)
                .and_then(|level| level.order.clone())
                .map(SortTarget::Query),
        }
    }

    pub(super) fn shown_groups(&self) -> impl Iterator<Item = &GroupSpec> {
        self.groups.iter().filter(|group| {
            !self.is_withheld(group.name())
                && !group
                    .relation()
                    .is_some_and(|relation| self.is_relation_withheld(relation))
        })
    }

    pub(crate) fn groups_schema(&self) -> Vec<schema::TableGroup> {
        self.shown_groups().map(GroupSpec::to_schema).collect()
    }

    pub(super) fn query_group(&self, query: &TableQuery) -> Option<(&GroupSpec, bool)> {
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
    ///
    /// [`TrashedFilter`]: super::TrashedFilter
    pub fn has_trashed_filter(&self) -> bool {
        self.filters.iter().any(|filter| lists_trash(&**filter))
    }

    /// Whether the table has groups.
    pub fn has_groups(&self) -> bool {
        !self.groups.is_empty()
    }

    /// The columns of the groups that the table offers a user who sees every column, each with
    /// whether labels order its groups.
    pub fn group_columns(&self) -> Vec<(&'static str, bool)> {
        let everyone = Self {
            visibility_checked: true,
            ..self.clone()
        };
        everyone
            .shown_groups()
            .map(|group| (group.name(), group.is_labelled()))
            .collect()
    }

    /// The groups of a page's records, whose values are `values`, in order, or none when `query`
    /// groups no records: each record's value of the group's column and the value that titles its
    /// group, which for a group by a related record is the related record's column and the value of
    /// its foreign key the other.
    pub fn record_groups(
        &self,
        query: &TableQuery,
        values: impl IntoIterator<Item = (Value, Value)>,
    ) -> Option<Vec<schema::props::RecordGroup>> {
        self.query_group(query).map(|(group, _)| group.record_groups(values))
    }

    /// Where a sort by `sort` puts the records without a value: the column's
    /// [`sort_nulls`](super::TextColumn::sort_nulls), or last.
    pub fn sort_nulls(&self, sort: &str) -> Nulls {
        self.sorted_column(sort).map_or(Nulls::Last, Column::nulls)
    }

    /// How a sort by `sort` orders text: the column's [`sort_collation`](super::TextColumn::sort_collation),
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
    /// what the columns' closures, such as `tooltip_with`, give its cells, by column name, and under
    /// [`MAX_VALUES`](schema::MAX_VALUES) the maximums of its progress columns, by column name. The
    /// [`lazy`](super::TextColumn::lazy) columns' values are among them when `lazy` is
    /// [`LazyStates::Inline`], where a [`loaded`](super::TextColumn::loaded) column's is `null` until
    /// the page's [`loaded_states`](Self::loaded_states) take its place.
    pub fn computed_states(&self, record: &ErasedRecord<'_>, lazy: LazyStates) -> Map<String, Value> {
        let mut states: Map<String, Value> = self
            .shown_columns()
            .filter(|column| lazy == LazyStates::Inline || !column.is_lazy())
            .filter_map(|column| {
                let loaded = || column.is_lazy().then_some(Value::Null);
                Some((column.column().name().to_owned(), column.state(record).or_else(loaded)?))
            })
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
        let max_values: Map<String, Value> = self
            .shown_columns()
            .filter_map(|column| {
                let max = column.max_value(record, &|name| self.is_withheld(name))?;
                Some((column.column().name().to_owned(), max))
            })
            .collect();
        if !max_values.is_empty() {
            states.insert(schema::MAX_VALUES.into(), Value::Object(max_values));
        }
        if let Some(color) = self.record_color.as_ref().and_then(|color| color.call(record)) {
            states.insert(
                schema::RECORD_COLOR.into(),
                serde_json::to_value(color).unwrap_or(Value::Null),
            );
        }
        states
    }

    pub(crate) fn is_cell_disabled(&self, name: &str, record: &ErasedRecord<'_>) -> bool {
        self.columns
            .iter()
            .filter(|column| column.column().is_editable() && column.column().name() == name)
            .any(|column| column.cell_state(record).is_some_and(|state| state.disabled))
    }

    /// The values that the table's [`lazy`](super::TextColumn::lazy) columns compute from `record`, by
    /// column name, rendered as [`render_values`](Self::render_values) renders a row's.
    pub fn lazy_states(&self, record: &ErasedRecord<'_>) -> Map<String, Value> {
        self.shown_columns()
            .filter(|column| column.is_lazy())
            .filter_map(|column| {
                let mut value = column.state(record)?;
                column.render_value(&mut value);
                Some((column.column().name().to_owned(), value))
            })
            .collect()
    }

    /// The values that the table's columns that load them at once, as a
    /// [`loaded`](super::TextColumn::loaded) column and a related value's do, read for `records`, by
    /// column name for each record in their order, rendered as [`lazy_states`](Self::lazy_states)
    /// renders them: one call of each column's loader.
    pub async fn loaded_states(&self, records: &[ErasedRecord<'_>]) -> laravel::Result<Vec<Map<String, Value>>> {
        let mut states = vec![Map::new(); records.len()];
        for column in self.shown_columns() {
            let Some(loading) = column.load(records) else {
                continue;
            };
            for (state, mut value) in states.iter_mut().zip(loading.await?) {
                column.render_value(&mut value);
                state.insert(column.column().name().to_owned(), value);
            }
        }
        Ok(states)
    }

    /// Gives each row of `records`, a paginator of `found`, its [`loaded_states`](Self::loaded_states), for a page that
    /// asks for none later.
    pub(crate) async fn fill_loaded_columns(
        &self,
        records: &mut Value,
        found: &[ErasedRecord<'_>],
    ) -> laravel::Result<()> {
        if !self.has_lazy_columns() {
            return Ok(());
        }
        let loaded = self.loaded_states(found).await?;
        let rows = records.get_mut("data").and_then(Value::as_array_mut);
        for (row, values) in rows.into_iter().flatten().zip(loaded) {
            if let Value::Object(row) = row {
                row.extend(values);
            }
        }
        Ok(())
    }

    /// Whether a column that the table shows is [`lazy`](super::TextColumn::lazy).
    pub fn has_lazy_columns(&self) -> bool {
        self.shown_columns().any(|column| column.is_lazy())
    }

    /// Renders the values of `records`, the list's paginator, as the columns show them: the text of
    /// a [`markdown`](super::TextColumn::markdown) or [`html`](super::TextColumn::html) column becomes HTML that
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

    /// Whether a column that the table shows is [`translatable`](super::TextColumn::translatable).
    pub fn has_translatable_columns(&self) -> bool {
        self.iter_columns().any(Column::is_translatable)
    }

    // Whether the user sees them or not.
    pub(crate) fn translatable_column_names(&self) -> impl Iterator<Item = &'static str> {
        self.columns
            .iter()
            .map(|column| column.column())
            .filter(|column| column.is_translatable())
            .map(Column::name)
    }

    // The columns that the table's search and each column's own look in, whether the user sees them or not.
    pub(crate) fn declared_search_columns(&self) -> impl Iterator<Item = &'static str> {
        self.columns
            .iter()
            .map(|column| column.column())
            .filter(|column| column.is_searchable() || column.is_searchable_individually())
            .flat_map(Column::search_columns)
            .chain(self.searched_columns.iter().copied())
    }

    /// Whether the shown column `name` is [`translatable`](super::TextColumn::translatable), so that
    /// a sort and a search read it in the request's content locale.
    pub fn is_translatable(&self, name: &str) -> bool {
        self.iter_columns()
            .any(|column| column.is_translatable() && column.name() == name)
    }

    /// The names of the translatable columns, whose values a row shows in the request's content locale.
    pub(crate) fn translatable_columns(&self) -> Vec<&'static str> {
        self.iter_columns()
            .filter(|column| column.is_translatable())
            .map(Column::name)
            .collect()
    }

    /// The drawings of the icons that the closures of the columns and of the record actions give the
    /// page's records, and that the values of the icon columns name: `records` is the list's
    /// paginator, of which only the cells of those columns are read, and `record_actions` what each
    /// action is on each record.
    pub fn record_icon_nodes(
        &self,
        records: &Value,
        record_actions: &BTreeMap<String, BTreeMap<String, schema::RecordActionState>>,
    ) -> schema::IconNodes {
        let mut nodes = icon_nodes::of_action_states(record_actions);
        let columns: Vec<&str> = self
            .shown_columns()
            .filter(|column| column.has_cell_icons())
            .map(|column| column.column().name())
            .collect();
        let rows = || records.get("data").and_then(Value::as_array).into_iter().flatten();
        for column in self.shown_columns().filter(|column| column.names_icon()) {
            let values = rows().filter_map(|row| row.get(column.column().name()));
            nodes.extend(icon_nodes::of_names(values.flat_map(icon_nodes::names_in)));
        }
        if !columns.is_empty() {
            let cells = rows().filter_map(|row| row.get(schema::CELL_STATES));
            nodes.extend(icon_nodes::of_names(cells.flat_map(|cells| {
                columns
                    .iter()
                    .filter_map(move |column| cells.get(column)?.get("icon")?.as_str())
            })));
        }
        nodes
    }

    /// The constraints that the `filter[..]` values of a query string ask for, and those of `tab`,
    /// the tab that its `tab` names, or else of the default or the first tab. Unknown filters, tabs
    /// and values are ignored. A lens's table starts with the lens's own.
    pub fn constraints<K: AsRef<str>, V: Borrow<FilterValue>>(
        &self,
        tab: Option<&str>,
        values: impl IntoIterator<Item = (K, V)>,
    ) -> Vec<Constraint> {
        let lens = self.lens_query.iter();
        let mut constraints: Vec<Constraint> = lens
            .map(|(name, query)| Constraint::Query(query.bind(name, Argument::None)))
            .collect();
        for (name, value) in values {
            if let Some(filter) = self.filter_named(name.as_ref()) {
                constraints.extend(filter.constraint(value.borrow()));
            }
        }
        let tab = tab.and_then(|name| self.tab_named(name)).or_else(|| self.open_tab());
        constraints.extend(tab.into_iter().flat_map(TabSpec::constraints));
        constraints
    }

    /// The query string that opens the list on every record that `search` finds: with the filters
    /// cleared when some have a default, and on the first tab that keeps every record when the one
    /// that it opens on doesn't. `None` when each tab leaves some out.
    pub(crate) fn query_of_all(&self, search: &str) -> Option<String> {
        let mut query = form_urlencoded::Serializer::new(String::new());
        if self
            .shown_filters()
            .any(|filter| filter.to_schema().props.contains_key("default"))
        {
            query.append_pair("filter[]", "");
        }
        query.append_pair("search", search);
        if self.open_tab().is_some_and(|tab| !tab.keeps_all()) {
            query.append_pair("tab", self.tabs.iter().find(|tab| tab.keeps_all())?.name());
        }
        Some(query.finish())
    }

    fn open_tab(&self) -> Option<&TabSpec> {
        self.default_tab
            .and_then(|name| self.tabs.iter().find(|tab| tab.name() == name))
            .or(self.tabs.first())
    }

    fn tab_named(&self, name: &str) -> Option<&TabSpec> {
        self.tabs.iter().find(|tab| tab.name() == name)
    }

    /// The names of the table's filters that keep the records through their own query alone: its
    /// [`QueryFilter`]s, [`TernaryFilter::query`]s and custom filters.
    ///
    /// [`QueryFilter`]: super::QueryFilter
    /// [`TernaryFilter::query`]: super::TernaryFilter::query
    pub fn query_filters(&self) -> Vec<&'static str> {
        self.filters
            .iter()
            .filter(|filter| filter.filter().is_query())
            .map(|filter| filter.filter().name())
            .collect()
    }

    /// Whether a filter, a tab or the lens of the table narrows a model's query through a closure.
    pub fn has_query_callbacks(&self) -> bool {
        self.lens_query.is_some()
            || self.filters.iter().any(|filter| filter.filter().closure().is_some())
            || self.tabs.iter().any(|tab| tab.closure().is_some())
    }

    pub(super) fn closure_problems(&self, owner: &str) -> Vec<String> {
        let mut problems: Vec<String> = self
            .filters
            .iter()
            .map(|filter| filter.filter())
            .filter(|filter| filter.is_query() && filter.closure().is_none())
            .map(|filter| {
                format!(
                    "{owner}'s `{}` filter keeps every record: give it its query with `query_with`",
                    filter.name()
                )
            })
            .collect();
        for level in self
            .default_sort
            .iter()
            .filter(|level| level.named && level.order.is_none())
        {
            problems.push(format!(
                "{owner}'s `{}` sort orders nothing: give `Sort::named({:?}, ..)` its order with `order_with`",
                level.name, level.name
            ));
        }
        problems
    }

    /// Why the table's closures can't run for the panel's user `U`, for `owner`'s boot check: a
    /// filter's, a tab's, the search's or the lens's closure that takes a user of another type.
    pub fn callback_problems<U: 'static>(&self, owner: &str) -> Vec<String> {
        let options = self.filters.iter().filter_map(|filter| {
            let (user, user_type) = filter.options_user()?;
            (user != std::any::TypeId::of::<U>()).then(|| {
                format!(
                    "{owner}'s `{}` filter's `options_with` takes a `{user_type}`, but the panel's user is a `{}`",
                    filter.filter().name(),
                    std::any::type_name::<U>()
                )
            })
        });
        let filters = self.filters.iter().filter_map(|filter| {
            let closure = filter.filter().closure()?;
            closure.user_problem::<U>(&format!("{owner}'s `{}` filter's `query_with`", filter.filter().name()))
        });
        let tabs = self.tabs.iter().filter_map(|tab| {
            tab.closure()?
                .user_problem::<U>(&format!("{owner}'s `{}` tab's `query_with`", tab.name()))
        });
        let visible_filters = self.filters.iter().filter_map(|filter| {
            let filter = filter.filter();
            filter
                .visible_for()?
                .user_problem::<U>(&format!("{owner}'s `{}` filter's `visible_for`", filter.name()))
        });
        let visible_tabs = self.tabs.iter().filter_map(|tab| {
            tab.visible_for()?
                .user_problem::<U>(&format!("{owner}'s `{}` tab's `visible_for`", tab.name()))
        });
        let search = self
            .search_callback
            .as_ref()
            .and_then(|closure| closure.user_problem::<U>(&format!("{owner}'s `search_with`")));
        let lens = self
            .lens_query
            .as_ref()
            .and_then(|(_, closure)| closure.user_problem::<U>(&format!("{owner}'s `query_with`")));
        let board = self.board_user_problem::<U>(owner);
        options
            .chain(filters)
            .chain(tabs)
            .chain(visible_filters)
            .chain(visible_tabs)
            .chain(search)
            .chain(lens)
            .chain(board)
            .collect()
    }

    // A custom filter's value goes when its input refuses it, and a filter whose options the server finds keeps
    // the values that its labels name.
    pub(crate) async fn validate_filters(
        &self,
        mut filters: std::collections::BTreeMap<String, FilterValue>,
        viewer: &dyn Viewer,
    ) -> laravel::Result<std::collections::BTreeMap<String, FilterValue>> {
        for filter in &self.filters {
            let name = filter.filter().name();
            let Some(value) = filters.get(name) else {
                continue;
            };
            if let Some(input) = filter.input() {
                if !input.is_valid(value, viewer).await? {
                    filters.remove(name);
                }
                continue;
            }
            let (chosen, is_one) = (value.values().to_vec(), value.as_str().is_some());
            let Some(labelled) = filter.option_labels(chosen.clone()) else {
                continue;
            };
            let offered: Vec<String> = labelled.await?.into_iter().map(|option| option.value).collect();
            let mut kept: Vec<String> = chosen.into_iter().filter(|value| offered.contains(value)).collect();
            if kept.is_empty() {
                filters.remove(name);
                continue;
            }
            let value = if is_one {
                FilterValue::One(kept.swap_remove(0))
            } else {
                FilterValue::Many(kept)
            };
            filters.insert(name.to_owned(), value);
        }
        Ok(filters)
    }

    /// The names of the filters of `query` whose value the shown filters don't read, or that they don't hold.
    pub(crate) fn unread_filters(&self, query: &TableQuery) -> Vec<String> {
        let is_unread = |name: &str, value| !self.filter_named(name).is_some_and(|filter| filter.reads(value));
        let filters = query.filters.iter();
        filters
            .filter(|(name, value)| is_unread(name, value))
            .map(|(name, _)| name.clone())
            .collect()
    }

    /// What `query` narrows the list by that the table doesn't read, which a page ignores: a filter as
    /// `filters.status`, a column's search as `search_columns.email`, and `search`, `tab` and `layout`.
    pub(crate) async fn unread(&self, query: &TableQuery, viewer: &dyn Viewer) -> laravel::Result<Vec<String>> {
        let mut unread: Vec<String> = Vec::new();
        let has_layout = match query.layout {
            Some(ListLayout::Board) => self.shown_board().is_some(),
            Some(ListLayout::Calendar) => self.shown_calendar().is_some(),
            None => true,
        };
        if !has_layout {
            unread.push("layout".to_owned());
        }
        if query.search.is_some() && !self.has_search_callback() && self.searchable_columns().is_empty() {
            unread.push("search".to_owned());
        }
        if query.tab.as_deref().is_some_and(|tab| self.tab_named(tab).is_none()) {
            unread.push("tab".to_owned());
        }
        let searched = |name: &str| {
            self.iter_columns()
                .any(|column| column.is_searchable_individually() && column.name() == name)
        };
        let searches = query.search_columns.keys().filter(|name| !searched(name));
        unread.extend(searches.map(|name| format!("search_columns.{name}")));
        let mut filters = self.unread_filters(query);
        if filters.is_empty() {
            // What a filter finds out as it runs, such as whether its form's rules accept the value.
            let read = self.validate_filters(query.filters.clone(), viewer).await?;
            let changed = query
                .filters
                .iter()
                .filter(|(name, value)| read.get(*name) != Some(value));
            filters.extend(changed.map(|(name, _)| name.clone()));
        }
        unread.extend(filters.into_iter().map(|name| format!("filters.{name}")));
        Ok(unread)
    }

    /// The options that the shown filter `name` finds on the server: those of `values` with their
    /// labels, when there are some, or else those that it finds for `search`. None when no such filter
    /// finds its options there.
    pub async fn filter_search_results(
        &self,
        name: &str,
        search: &str,
        values: Vec<String>,
    ) -> laravel::Result<Option<Vec<schema::SelectOption>>> {
        let Some(filter) = self.filter_named(name) else {
            return Ok(None);
        };
        let found = if values.is_empty() {
            filter.search_results(search.to_owned())
        } else {
            filter.option_labels(values)
        };
        match found {
            Some(found) => Ok(Some(found.await?)),
            None => Ok(None),
        }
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
                let indicators = filter.input()?.indicators(filters.get(name)?);
                (!indicators.is_empty()).then(|| (name.to_owned(), indicators))
            })
            .collect()
    }

    /// The forms of the table's filters that collect their value with one, by filter name.
    pub fn filter_forms(&self) -> Vec<(&str, &FormSpec)> {
        self.filters
            .iter()
            .filter_map(|filter| Some((filter.filter().name(), filter.input()?.form()?)))
            .collect()
    }

    /// What the filters' forms hold for `filters`, a query's validated filters' values, by filter name, as `viewer`
    /// sees them.
    pub(crate) async fn filled_filter_forms(
        &self,
        filters: &BTreeMap<String, FilterValue>,
        viewer: &dyn Viewer,
    ) -> laravel::Result<BTreeMap<String, schema::FilterForm>> {
        let mut forms = BTreeMap::new();
        for filter in self.shown_filters() {
            let name = filter.filter().name();
            let (Some(input), Some(value)) = (filter.input(), filters.get(name)) else {
                continue;
            };
            if let Some(form) = input.form() {
                forms.insert(
                    name.to_owned(),
                    viewer.filter_form(form, input.form_values(value)).await?,
                );
            }
        }
        Ok(forms)
    }

    /// Whether a filter of the table reads its options as each visit of the list asks, with
    /// [`options_with`](super::SelectFilter::options_with).
    pub fn loads_filter_options(&self) -> bool {
        self.filters.iter().any(|filter| filter.options_user().is_some())
    }

    /// Gives each filter of `schema`, this table's schema, that reads its options with
    /// [`options_with`](super::SelectFilter::options_with), the options of `user` as its `options`,
    /// labels keyed by value.
    pub(crate) async fn fill_loaded_options(
        &self,
        schema: &mut schema::Table,
        user: ErasedUser<'_>,
    ) -> laravel::Result<()> {
        for (filter, filter_schema) in self.shown_filters().zip(&mut schema.filters) {
            let Some(load) = filter.load_options(user) else {
                continue;
            };
            let labels: Map<String, Value> = load
                .await?
                .into_iter()
                .map(|option| (option.value, Value::String(option.label)))
                .collect();
            filter_schema.props.insert("options".into(), Value::Object(labels));
        }
        Ok(())
    }

    /// Whether a relationship filter of the relation `relation` loads its options with the page: one
    /// that isn't searchable, or that [`preload`](super::SelectFilter::preload)s them. A searchable one that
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
    /// `options`, labels keyed by value, which `#[halogen::resource]` reads, at most one more than
    /// [`OPTIONS_LIMIT`]. With more than [`OPTIONS_LIMIT`], a filter searches the related records as the
    /// user types, starting with the first ones.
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
            let is_empty = match props.get("options") {
                Some(options) => options.as_object().is_some_and(Map::is_empty),
                None => true,
            };
            if filter.filter().column() == Some(relation) && props.contains_key("relationship") && preloads && is_empty
            {
                props.insert("options".into(), Value::Object(labels.clone()));
                if searches {
                    props.insert("searchable".into(), Value::Bool(true));
                }
            }
        }
    }

    /// The related records that the relationship filter of the relation `relation` offers, at most
    /// `limit` of them, as its [`query_with`](super::SelectFilter::query_with) narrows them and its
    /// [`option_label_with`](super::SelectFilter::option_label_with) labels them. None when no filter
    /// is one.
    pub fn relationship_options(&self, relation: &str, limit: u64) -> Option<RecordOptions> {
        let mut options = self.relationship_filter(relation)?.clone();
        options.set_limit(limit);
        Some(options)
    }

    /// Whether the relationship filter of the relation `relation` narrows the related records that
    /// it offers, so that the list keeps the records related to those alone.
    pub fn narrows_relationship(&self, relation: &str) -> bool {
        self.relationship_filter(relation)
            .is_some_and(RecordOptions::modifies_query)
    }

    // `query`, a query of the related model of the relation `relation`, as its relationship filter narrows it for `user`.
    pub(crate) fn relationship_query(
        &self,
        relation: &str,
        query: ModelQuery,
        user: Option<ErasedUser<'_>>,
    ) -> laravel::Result<ModelQuery> {
        match self.relationship_filter(relation) {
            Some(options) => options.modify_query(query, user),
            None => Ok(query),
        }
    }

    /// The related records that the relationship select column `name` offers, when the table has
    /// such a column, whether or not the user sees it.
    pub fn relationship_column_options(&self, name: &str) -> Option<RecordOptions> {
        self.columns
            .iter()
            .filter(|column| column.column().name() == name)
            .find_map(|column| column.relationship())
            .cloned()
    }

    fn relationship_filter(&self, relation: &str) -> Option<&RecordOptions> {
        self.filters
            .iter()
            .filter(|filter| filter.filter().column() == Some(relation))
            .find_map(|filter| filter.record_options())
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
    ///   `filter[]`, which sets none;
    /// - on its calendar's default view and today, when the calendar's query names neither;
    /// - in the request's content locale, for a table with translatable columns.
    pub fn apply_defaults(mut self, table: &schema::Table, query_string: &str) -> Self {
        self.locale = table.locales.as_ref().and_then(|_| crate::form::translatable::shown());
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
        match default_tab {
            Some(default_tab) if !table.tabs.iter().any(|tab| Some(&tab.name) == self.tab.as_ref()) => {
                self.tab = Some(default_tab.name.clone());
            }
            Some(_) => {}
            None => self.tab = None,
        }
        self.apply_filter_defaults(table, query_string);
        // A layout groups and pages the records its own way.
        if self.layout.is_some() {
            self.group = None;
            self.page = None;
            self.cursor = None;
        }
        if self.layout == Some(ListLayout::Calendar)
            && let Some(calendar) = &table.calendar
        {
            super::calendar::shown(&mut self, calendar);
        }
        self
    }

    /// Filters the query by the filters' defaults when `query_string` sets none of the filters of `table`, as
    /// [`apply_defaults`](Self::apply_defaults) does.
    pub(crate) fn apply_filter_defaults(&mut self, table: &schema::Table, query_string: &str) {
        let sets_filters = form_urlencoded::parse(query_string.as_bytes()).any(|(key, _)| key.starts_with("filter["));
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
    }
}

/// Where a list's rows find the values of the table's [`lazy`](super::TextColumn::lazy) columns.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum LazyStates {
    /// In each row, as a relation manager's and a table widget's rows carry them.
    #[default]
    Inline,
    /// Nowhere yet: the list's page asks for them once its table shows.
    Deferred,
    /// Apart from the rows, by route key, which the page asked for.
    Loaded,
}

fn lists_trash(filter: &dyn FilterSpec) -> bool {
    matches!(filter.constraint(&"1".into()), Some(Constraint::Trashed(_)))
}
