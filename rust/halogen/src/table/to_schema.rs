use serde_json::Value;

use super::sort::DefaultLevel;
use super::tab::TabSpec;
use super::{ColumnSpec, DEFAULT_FILTERS_COLUMNS, PaginationMode, TableSpec};
use crate::i18n::Label;
use crate::resource::PageHeaders;
use crate::schema;
use crate::schema::{ActionItem, Columns, ContainerSize, FiltersLayout, Responsive, Width};
use crate::site::within;

impl TableSpec {
    /// The table's schema, whose cards take their default places without the record's title: the
    /// first text column that isn't a badge heads them.
    pub fn to_schema(&self) -> schema::Table {
        self.to_titled_schema(None)
    }

    fn column_schema(&self, column: &dyn ColumnSpec) -> schema::Column {
        let mut schema = column.to_schema();
        if let Some(disabled) = self.disabled_options.get(column.column().name()) {
            schema
                .props
                .insert("disabledOptions".into(), disabled.as_slice().into());
        }
        schema
    }

    pub(crate) fn to_titled_schema(&self, title: Option<&str>) -> schema::Table {
        let layout = self.filters_layout.unwrap_or_default();
        let mut table =
            schema::Table {
                columns: self
                    .shown_columns()
                    .map(|column| self.column_schema(&**column))
                    .collect(),
                filters: self.shown_filters().map(|filter| filter.to_schema()).collect(),
                default_sort: self.shown_default_sort().next().map(DefaultLevel::to_schema),
                default_sort_then: self.shown_default_sort().skip(1).map(DefaultLevel::to_schema).collect(),
                create_another: self.create_another,
                searchable: self.search_callback.is_some() || !self.searchable_columns().is_empty(),
                search_labels: self.search_labels(),
                search_placeholder: self.search_placeholder.as_ref().map(Label::text),
                search_debounce: self
                    .search_debounce
                    .map(|debounce| u64::try_from(debounce.as_millis()).unwrap_or(u64::MAX)),
                search_on_blur: self.search_on_blur,
                search_mode: self.matching_search_mode(),
                groups: self.groups_schema(),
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
                        "the table's `default_tab` names `{name}`, which isn't one of its tabs: name one of them"
                    );
                    name.to_owned()
                }),
                selectable: self.selectable,
                without_query_persistence: self.without_query_persistence,
                lazy_loaded: self.lazy_loaded && self.pagination_mode() != PaginationMode::Infinite,
                without_saved_views: self.without_saved_views,
                density: self.density,
                record_actions_position: self.record_actions_position,
                tabs: self.tabs.iter().map(TabSpec::to_schema).collect(),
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
                filters_form_schema: self.filters_form_schema(),
                empty_state_heading: self.empty_state.heading.as_ref().map(Label::text),
                empty_state_description: self.empty_state.description.as_ref().map(Label::text),
                empty_state_icon: self.empty_state.icon,
                polling_interval: self
                    .poll
                    .map(|interval| u64::try_from(interval.as_millis()).unwrap_or(u64::MAX)),
                polling_toggle: self.poll_toggle && self.poll.is_some(),
                heading: self.heading.as_ref().map(Label::text),
                description: self.description.as_ref().map(Label::text),
                striped: self.striped,
                column_borders: self.column_borders,
                without_stacked_on_mobile: self.without_stacked_on_mobile,
                columns_layout: super::layout::shown_layout(&self.layout, &|name| self.is_shown(name)),
                content_grid: self.content_grid,
                column_groups: self
                    .column_groups
                    .iter()
                    .map(|group| group.to_schema(&|name| self.is_shown(name)))
                    .filter(|group| !group.columns.is_empty())
                    .collect(),
                read_only: self.is_read_only(),
                board: self.board_schema(),
                calendar: self.calendar_schema(),
                reorderable: self.is_reorderable() && !self.is_read_only(),
                tree: self.tree_schema(),
                empty_state_actions: self.empty_state.actions.iter().map(|&name| name.to_owned()).collect(),
                empty_state_component: self.empty_state.component.clone(),
                record_click: self.record_click,
                expansion: self.expansion.as_ref().map(|infolist| match &self.expansion_access {
                    Some(access) => infolist.to_schema_for(access),
                    None => infolist.to_schema(),
                }),
                expand_single: self.expand_single,
                // A list page drops it in a panel that doesn't broadcast, and adds it in one that does.
                live: self.live_auto.then_some(schema::Live { auto: true }),
                locales: (self.has_translatable_columns() || self.shows_related_translations)
                    .then(crate::form::translatable::current)
                    .flatten(),
                ..schema::Table::default()
            };
        self.pagination_schema(&mut table);
        super::cards::default_places(&mut table.columns, title);
        table
    }

    // A name that no filter has stays, for the boot check to refuse.
    fn filters_form_schema(&self) -> Vec<schema::FiltersFormComponent> {
        let parts = self.filters_form.parts.iter().map(|part| part.to_schema()).collect();
        let is_declared =
            |name: &str| self.filters_form.withheld.contains(&name) || self.filter_names().any(|own| own == name);
        super::shown_parts(parts, |name| self.filter_named(name).is_some() || !is_declared(name))
    }

    /// What the table asks of its list that it can't have, which `owner`'s boot check refuses: pages
    /// that it can't have, as a page larger than a selection, two tabs of one name, a filter or a
    /// named sort without its `order_with`, a search mode that the table's `search_with` or paging
    /// leaves unused, an order kept across pages or groups, a tree beside pages, tabs, groups, cards or an
    /// expansion, a filter's form that its check refuses,
    /// and an entry of the row expansion that can't show there.
    pub fn list_problems(&self, owner: &str) -> Vec<String> {
        let mut problems = self.pagination_problems(owner);
        for (index, tab) in self.tabs.iter().enumerate() {
            if self.tabs[..index].iter().any(|other| other.name() == tab.name()) {
                problems.push(format!("{owner}'s table has two tabs named `{}`: keep one", tab.name()));
            }
        }
        for (index, column) in self.columns.iter().enumerate() {
            let name = column.column().name();
            if self.columns[..index].iter().any(|other| other.column().name() == name) {
                let problem = format!("{owner}'s table has two columns named `{name}`: keep one");
                problems.push(column.column().site().of(problem));
            }
        }
        problems.extend(self.closure_problems(owner));
        problems.extend(self.filters.iter().flat_map(|filter| filter.problems(owner)));
        problems.extend(self.search_problems(owner));
        problems.extend(self.reorder_problems(owner));
        problems.extend(self.tree_problems(owner));
        problems.extend(self.board_problems(owner));
        problems.extend(self.calendar_problems(owner));
        for column in self.columns.iter().map(|column| column.column()) {
            if column.searches_locale_map() {
                problems.push(column.site().of(format!(
                    "{owner}'s `{}` column searches a JSON column, whose text only a translatable column reads: add \
                     `translatable()` to it",
                    column.name()
                )));
            }
        }
        for column in self.columns.iter().map(|column| column.column()) {
            if column.opens_images() && column.storage().is_none() {
                problems.push(column.site().of(format!(
                    "{owner}'s `{}` column opens its images' files, which it reads from no disk: add `disk(..)`",
                    column.name()
                )));
            }
        }
        for filter in &self.filters {
            if let Some(input) = filter.input() {
                problems.extend(input.form_problems(&format!("{owner}'s `{}` filter", filter.filter().name())));
            }
        }
        let expansion = self.expansion.iter().flat_map(|expansion| expansion.problems());
        problems
            .extend(expansion.map(|problem| within(&problem, |problem| format!("{owner}'s row expansion: {problem}"))));
        let place = format!("{owner}'s row expansion");
        problems.extend(
            self.expansion
                .iter()
                .flat_map(|expansion| expansion.page_problems(&place)),
        );
        problems
    }

    fn is_shown(&self, name: &str) -> bool {
        self.iter_columns().any(|column| column.name() == name)
    }
}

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
                "{owner}'s `{}` column runs `{action}` on a click, which isn't among its `record_actions`: \
                 add it there too",
                column.name
            ));
        }
    }
    for action in &table.empty_state_actions {
        if !has(&headers.index, action) {
            problems.push(format!(
                "{owner}'s table offers `{action}` in its empty state, which isn't among its \
                 `index_header_actions`: add it there too"
            ));
        }
    }
    problems
}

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
