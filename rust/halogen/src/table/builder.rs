use std::any::Any;
use std::sync::Arc;
use std::time::Duration;

use laravel::broadcast::Broadcast;
use laravel::time::ExactDuration;
use serde_json::{Map, Value};

use super::callback::{Argument, QueryClosure};
use super::filter::IntoFiltersFormParts;
use super::filters::custom::FilterInput;
use super::group::{Group, IntoGroups};
use super::layout::{ColumnGroup, IntoLayoutComponents, part_specs};
use super::sort::{Sort, SortDirection};
use super::spec::{ReadOnly, RowLink};
use super::tab::Tab;
use super::{ColumnSpec, IntoColumns, IntoFilters, RecordUrl, Table, TableAccess, TableSpec};
use crate::ModelColumn;
use crate::action::ActionName;
use crate::broadcast::LiveEvent;
use crate::entries::{Infolist, InfolistSpec};
use crate::form::FieldAccess;
use crate::i18n::Label;
use crate::model_column::RelationKey;
use crate::render_hook::HookComponent;
use crate::resource::{BoxAbility, ErasedRecord, RecordFn};
use crate::schema::{Color, EntryStates, FiltersLayout, Icon, RecordActionsPosition, RecordClick, TableDensity, Width};
use crate::url::is_safe_url;

impl<M: 'static> Table<M> {
    /// The table that `#[halogen::resource]` builds, which names its relation columns by `keys`,
    /// read from the paths of their relations in the resource's `table()`.
    pub fn with_relation_keys(keys: impl IntoIterator<Item = RelationKey>) -> Self {
        let mut table = Self::new();
        table.spec.relation_keys = keys.into_iter().collect();
        table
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
            self.spec.add_column(column);
        }
        self
    }

    /// Lays each record out as a card of its columns, as `layout` places them, rather than as a row
    /// of cells, on every screen, and adds the columns after the table's other columns. `layout` is
    /// a tuple of up to 32 columns, [`Split`]s, [`Stack`]s and [`CollapsiblePanel`]s, one above the other:
    ///
    /// ```ignore
    /// table.columns_layout((
    ///     Split::new((
    ///         ImageColumn::new(Venue::photos).decorative(),
    ///         Stack::new((TextColumn::new(Venue::name).weight(FontWeight::SemiBold), TextColumn::new(Venue::city))),
    ///     ))
    ///     .from(ContainerSize::Md),
    ///     CollapsiblePanel::new([TextColumn::new(Venue::capacity).numeric(0)]).collapsible(),
    /// ))
    /// ```
    ///
    /// The cards have no header, so the list sorts through a select of its sortable columns, and
    /// [`content_grid`](Self::content_grid) sets them side by side.
    ///
    /// # Panics
    ///
    /// When a relation column's relation has no name, as [`columns`](Self::columns) does.
    ///
    /// [`Split`]: super::Split
    /// [`Stack`]: super::Stack
    /// [`CollapsiblePanel`]: super::CollapsiblePanel
    #[track_caller]
    pub fn columns_layout(mut self, layout: impl IntoLayoutComponents<M>) -> Self {
        for part in part_specs(layout) {
            if let Some(part) = part.into_layout(&mut |column| self.spec.add_column(column)) {
                self.spec.layout.push(part);
            }
        }
        self
    }

    /// Sets the cards of the [`columns_layout`](Self::columns_layout) side by side, `columns` of
    /// them by the list's container size, as in `Responsive::new(1).from(ContainerSize::Md, 2).from(ContainerSize::Xl, 3)`.
    /// One card fills each line without it.
    pub fn content_grid(mut self, columns: impl Into<crate::schema::Columns>) -> Self {
        self.spec.content_grid = Some(columns.into().into_responsive());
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
            .filter_map(|column| self.spec.add_column(column))
            .collect();
        self.spec.column_groups.push(group.into_spec(names));
        self
    }

    /// Sets the heading above the table. A dashboard's table widget heads its table with the
    /// widget's own heading.
    pub fn heading(mut self, heading: impl Into<Label>) -> Self {
        self.spec.heading = Some(heading.into());
        self
    }

    /// Sets the text under the table's [`heading`](Self::heading).
    pub fn description(mut self, description: impl Into<Label>) -> Self {
        self.spec.description = Some(description.into());
        self
    }

    /// Tints every other row, which helps the eye follow a row across a wide table.
    pub fn striped(mut self) -> Self {
        self.spec.striped = true;
        self
    }

    /// Parts the columns with lines, as the rows are.
    pub fn column_borders(mut self) -> Self {
        self.spec.column_borders = true;
        self
    }

    /// Shows the table's rows as rows of cells on phones too, which scroll sideways. By default a
    /// phone shows each row as a card of label and value pairs, with the row's actions and a select
    /// that sorts the list, since every list is one that someone works through on a phone.
    pub fn without_stacked_on_mobile(mut self) -> Self {
        self.spec.without_stacked_on_mobile = true;
        self
    }

    /// Makes the table read-only for the users whom `ability` allows, a policy method that takes no
    /// record, as in `PostPolicy::read_only`: it offers them no record or toolbar action, no column
    /// action and no selection, and the panel refuses their run of one of its actions with a `403`,
    /// unless the record's View or edit page offers that action too. It is checked on each request, by
    /// the method alone, even when [`ability!`](crate::ability) names it: the panel's
    /// [`authorize_with`](crate::Panel::authorize_with) hooks don't answer it and
    /// [`abilities`](crate::AnyPanel::abilities) doesn't list it, since a hook that denies what a role
    /// lacks would lift the restriction.
    pub fn read_only_for<U, F, K>(mut self, ability: F) -> Self
    where
        U: Send + Sync + 'static,
        F: crate::IntoAbility<U, (), K>,
        K: 'static,
    {
        self.spec.read_only = ReadOnly::When(Arc::new(BoxAbility::restriction(ability)));
        self
    }

    /// Offers the list page's header action `A`, such as an import, in the empty state of a list
    /// without records, where the user may run it. `A` must be one of the resource's
    /// `index_header_actions`, which the panel checks as it boots.
    pub fn empty_state_action<A: ActionName>(mut self) -> Self {
        self.spec.empty_state.actions.push(A::NAME);
        self
    }

    /// Shows the host's component `C` in the place of the empty state, with `props`, as a render
    /// hook's component, which its asset module registers as either kind of component.
    ///
    /// # Panics
    ///
    /// When `props` don't serialize to JSON.
    #[track_caller]
    pub fn empty_state<C: HookComponent>(mut self, props: C::Props) -> Self {
        let props = serde_json::to_value(props)
            .unwrap_or_else(|error| panic!("the props of `{}` must serialize to JSON: {error}", C::COMPONENT));
        self.spec.empty_state.component = Some(crate::schema::EmptyStateComponent {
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
        self.spec.record_click = Some(click);
        self
    }

    /// Tints the row of each record in the color that `color` gives it, or leaves it as it is for
    /// `None`, as spam comments show in danger. The color is one of the design system's, so that the
    /// tint holds its contrast in both themes.
    pub fn record_color_with(mut self, color: impl Fn(&M) -> Option<Color> + Send + Sync + 'static) -> Self {
        self.spec.record_color = Some(RecordFn::new(color));
        self
    }

    /// Lets each row expand to `infolist`, whose entries the page loads for the record as its row
    /// expands, as a comment's full body under its two-line excerpt. A button at the row's start
    /// expands and collapses it, and so does a click on the row with `RecordClick::Expand`. Its
    /// entries show the record's own columns.
    pub fn expand(mut self, infolist: Infolist<M>) -> Self {
        self.spec.expansion = Some(Arc::new(infolist.into()));
        self
    }

    /// Collapses the expanded row as another expands, so that one row at a time shows its
    /// [`expand`](Self::expand).
    pub fn expand_single(mut self) -> Self {
        self.spec.expand_single = true;
        self
    }

    /// Adds filters after the ones the table already has. Pass a tuple of up to 32 to mix filter
    /// types, or an array or `Vec` of one type.
    pub fn filters(mut self, filters: impl IntoFilters<M>) -> Self {
        self.spec
            .filters
            .extend(filters.into_filters().into_iter().map(Arc::from));
        self
    }

    /// Sets where the filters show. Without a layout, they show in a popover behind a Filters button,
    /// which counts the active filters. Below `md`, every layout is a Filters button, which opens a
    /// sheet, while their chips stay above the list.
    pub fn filters_layout(mut self, layout: FiltersLayout) -> Self {
        self.spec.filters_layout = Some(layout);
        self
    }

    /// Lays the filters out in `columns` of equal width, each with its label above its control: a
    /// number, of which the container shows as many as keep 14rem each, or [`Responsive`] of them,
    /// as in `filters_form_columns(Responsive::new(1).from(ContainerSize::Sm, 2).from(ContainerSize::Lg, 4))`.
    /// Without it, they take as many of four columns as their container holds: four above a wide
    /// table, and one in a popover, a sheet or a sidebar.
    ///
    /// [`Responsive`]: super::Responsive
    pub fn filters_form_columns(mut self, columns: impl Into<crate::schema::Columns>) -> Self {
        self.spec.filters_form_columns = Some(columns.into().into_responsive());
        self
    }

    /// Makes the filters wait for an Apply button, which filters the list once with every change,
    /// in a layout beside the list, whose filters apply as each changes otherwise. The filters of a
    /// popover, a modal and a sheet wait by default, as Filament's do.
    pub fn defer_filters(mut self) -> Self {
        self.spec.filters_form.defer = Some(true);
        self
    }

    /// Applies each filter as it changes, in a popover, a modal or a sheet too, without an Apply
    /// button.
    pub fn without_deferred_filters(mut self) -> Self {
        self.spec.filters_form.defer = Some(false);
        self
    }

    /// Sets how wide the filters' popover or modal is. A popover is `sm` wide unless
    /// [`filters_form_columns`](Self::filters_form_columns) sets columns, and then as wide as its
    /// most columns need, and a modal is `lg` wide.
    pub fn filters_form_width(mut self, width: Width) -> Self {
        self.spec.filters_form.width = Some(width);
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
            super::filter::is_css_length(&height),
            "a filters form's max height is a CSS length such as `32rem`, not `{height}`"
        );
        self.spec.filters_form.max_height = Some(height);
        self
    }

    /// Lays the filters form out in grids and sections of the filters they name, a tuple of up to 8
    /// [`FiltersGrid`]s and [`FiltersSection`]s. The filters that no part names follow them, in the
    /// form's columns. The panel fails to boot when a part names a filter that the table hasn't, or
    /// one that another part names.
    ///
    /// [`FiltersGrid`]: super::FiltersGrid
    /// [`FiltersSection`]: super::FiltersSection
    pub fn filters_form_schema(mut self, parts: impl IntoFiltersFormParts) -> Self {
        self.spec.filters_form.parts = parts.into_parts();
        self
    }

    /// Adds tabs above the list after the ones the table already has, each of which keeps the
    /// records it matches. The first is open until the user opens another.
    pub fn tabs(mut self, tabs: impl IntoIterator<Item = Tab<M>>) -> Self {
        self.spec.tabs.extend(tabs.into_iter().map(|tab| tab.spec));
        self
    }

    /// Opens the tab named `name` until the user opens another, rather than the first.
    ///
    /// # Panics
    ///
    /// When the table has no tab named `name`, as its schema is built, so that the panel fails to
    /// boot.
    pub fn default_tab(mut self, name: &'static str) -> Self {
        self.spec.default_tab = Some(name);
        self
    }

    /// Adds groups that the user may group the records by, `group=name`, after the ones the table
    /// already has: the group's value orders the records before the sort, and each group's records
    /// follow each other under a row that names it. Pass a tuple of up to 32 to mix column types, or
    /// an array or `Vec` of one type.
    ///
    /// # Panics
    ///
    /// When a group by a related record has no name, as [`columns`](Self::columns) does.
    #[track_caller]
    pub fn groups(mut self, groups: impl IntoGroups<M>) -> Self {
        for mut group in groups.into_specs() {
            group.name_relation(&self.spec.relation_keys);
            self.spec.groups.retain(|known| known.name() != group.name());
            self.spec.groups.push(group);
        }
        self
    }

    /// Groups the records by `group` while the query names no group, and offers it first among the
    /// table's groups. An empty `group=` lists the records ungrouped.
    ///
    /// # Panics
    ///
    /// When a group by a related record has no name, as [`columns`](Self::columns) does.
    #[track_caller]
    pub fn default_group<V>(mut self, group: Group<M, V>) -> Self {
        let mut group = group.into_spec();
        group.name_relation(&self.spec.relation_keys);
        self.spec.default_group = Some(group.name());
        self.spec.groups.retain(|known| known.name() != group.name());
        self.spec.groups.insert(0, group);
        self
    }

    /// Sets the heading of the list when it has no records at all. It says "No posts" without one.
    pub fn empty_state_heading(mut self, heading: impl Into<Label>) -> Self {
        self.spec.empty_state.heading = Some(heading.into());
        self
    }

    /// Sets the text under the heading of the list when it has no records at all.
    pub fn empty_state_description(mut self, description: impl Into<Label>) -> Self {
        self.spec.empty_state.description = Some(description.into());
        self
    }

    /// Sets the icon above the heading of the list when it has no records at all.
    pub fn empty_state_icon(mut self, icon: Icon) -> Self {
        self.spec.empty_state.icon = Some(icon);
        self
    }

    /// Reloads the list's records every `interval` while the page is open, keeping the selection.
    ///
    /// # Panics
    ///
    /// When `interval` is shorter than a second.
    #[track_caller]
    pub fn poll(mut self, interval: impl Into<ExactDuration>) -> Self {
        let interval = *interval.into();
        assert!(
            interval >= Duration::from_secs(1),
            "a table can't poll more often than once a second: choose a longer interval"
        );
        self.spec.poll = Some(interval);
        self
    }

    /// Lets each viewer pause the [polling](Self::poll) and resume it, from a switch above the
    /// list, which the browser keeps per user (D22): a moderator who reads a long comment stops the
    /// queue from moving under them. A table that doesn't poll shows no switch.
    pub fn polling_toggle(mut self) -> Self {
        self.spec.poll_toggle = true;
        self
    }

    /// Refreshes the list at once when its records change in another browser, rather than offering
    /// a "N updated · Refresh" pill, as a moderation queue does whose moderators work it together. The
    /// panel fails to boot unless it [broadcasts](crate::Panel::broadcasting) its writes.
    pub fn auto_refresh(mut self) -> Self {
        self.spec.live_auto = true;
        self
    }

    /// Refreshes the list on the host's broadcast event `E` too, which the host dispatches on the
    /// private channel `channel` for a write outside the panel, such as a reader's comment that the
    /// website saves: `live_on_channel::<CommentPosted>("comments.{tenant}")`. The list takes it as it
    /// takes its records' writes in the panel, behind the refresh pill unless it
    /// [refreshes at once](Self::auto_refresh), and so do the resource's navigation badge and the
    /// widgets that follow its records. It listens under the name that `#[derive(Event)]` gives the
    /// event. The panel fails to boot unless it [broadcasts](crate::Panel::broadcasting).
    ///
    /// In a panel with tenants, the channel's `{tenant}` segment is the list's tenant's, as the panel's
    /// URLs name it, so that a tenant's lists hear their own tenant's events alone. The panel's
    /// broadcasting endpoint lets a user subscribe to the channel when the policy of a resource whose
    /// list follows it lets them list its records, so the event carries IDs alone, as every subscriber
    /// receives it. The panel refuses to boot when the channel is one of its own (`halogen.` and
    /// `halogen-`), isn't a channel's name or holds another segment in braces, and in a panel with
    /// tenants when it lacks `{tenant}`.
    pub fn live_on_channel<E: Broadcast>(mut self, channel: &'static str) -> Self {
        self.spec.live_events.push(LiveEvent::new::<E>(channel));
        self
    }

    /// Searches for the search as a whole, where it is split into words by default, each of which
    /// must match. Splitting finds "rust release" in "Release notes for Rust", at the cost of a
    /// condition per word, which a large table may feel.
    pub fn without_split_search_terms(mut self) -> Self {
        self.spec.split_search_terms = false;
        self
    }

    /// Sorts the list by `column` while its query asks for no sort, and shows the sort in the header.
    /// The table may then be sorted by `column`, whether or not one of its columns is `sortable()`.
    pub fn default_sort<C: ModelColumn<M>>(mut self, column: C, direction: SortDirection) -> Self {
        let level = match direction {
            SortDirection::Asc => Sort::asc(column),
            SortDirection::Desc => Sort::desc(column),
        };
        self.spec.default_sort = vec![level.level()];
        self
    }

    /// Sorts the list by `levels` in turn while its query asks for no sort, each of which orders the
    /// records that the ones before it order alike, as in
    /// `default_sort_by([Sort::asc(Post::stage), Sort::desc(Post::published_at)])`. The table may
    /// then be sorted by each level's column, and by each [`Sort::named`] sort, which a query asks
    /// for by its name.
    pub fn default_sort_by(mut self, levels: impl IntoIterator<Item = Sort<M>>) -> Self {
        self.spec.default_sort = levels.into_iter().map(|level| level.level()).collect();
        self
    }

    /// The search input's placeholder, which names the searched columns without one, as in
    /// "Search title or slug".
    pub fn search_placeholder(mut self, placeholder: impl Into<Label>) -> Self {
        self.spec.search_placeholder = Some(placeholder.into());
        self
    }

    /// How long the search input waits after the last keystroke before it searches: 500 ms by
    /// default.
    pub fn search_debounce(mut self, debounce: impl Into<ExactDuration>) -> Self {
        let debounce = *debounce.into();
        self.spec.search_debounce = Some(debounce);
        self
    }

    /// Searches only as the search input loses the focus or the user presses Enter, rather than as
    /// the user types, for a search that costs the database much.
    pub fn search_on_blur(mut self) -> Self {
        self.spec.search_on_blur = true;
        self
    }

    /// Links each row to the URL that `url` gives its record, rather than to the record's edit or
    /// View page. A row whose URL is `None`, or neither relative nor `http`, `https`, `mailto` or `tel`,
    /// isn't a link: a `javascript:` URL could run script in the panel.
    ///
    /// ```ignore
    /// table.record_url_with(|post: &Post| post.published.then(|| format!("/blog/{}", post.slug)))
    /// ```
    pub fn record_url_with<R: Into<Option<String>>>(mut self, url: impl Fn(&M) -> R + Send + Sync + 'static) -> Self {
        self.spec.record_url = RowLink::Custom(RecordFn::new(move |record: &M| url(record).into()));
        self
    }

    /// Leaves the rows unlinked. Their actions still lead to the record's pages.
    pub fn without_record_url(mut self) -> Self {
        self.spec.record_url = RowLink::Disabled;
        self
    }

    /// Lets the rows be selected without a bulk action, for the record actions whose definition
    /// [`access_selected_records`](crate::ActionDefinition::access_selected_records) reads the
    /// selection, as "Copy category to selected" copies a post's category to the selected posts.
    pub fn selectable(mut self) -> Self {
        self.spec.selectable = true;
        self
    }

    /// Forgets the list's search, filters, sort and page once the user leaves it. By default the
    /// browser keeps them for each user, and a visit to the list without a query, such as from the
    /// sidebar, returns to them.
    pub fn without_query_persistence(mut self) -> Self {
        self.spec.without_query_persistence = true;
        self
    }

    /// Loads the list's records after its page, which paints at once with the table's frame and
    /// placeholders of its rows: for a list whose query is slow, such as one over a large table. The
    /// records, and what goes with them, arrive as deferred props in one request. A table widget of
    /// the resource loads its records with the widget's own data either way. A list
    /// that scrolls infinitely loads its first records with the page. The boot refuses it on a
    /// relation manager's table.
    pub fn lazy_loaded(mut self) -> Self {
        self.spec.lazy_loaded = true;
        self
    }

    /// How dense the rows are until the viewer chooses: compact by default,
    /// or comfortable for a list read row by row on touch screens.
    pub fn density(mut self, density: TableDensity) -> Self {
        self.spec.density = Some(density);
        self
    }

    /// Moves the row actions between the selection's checkboxes and the other columns, with
    /// `RecordActionsPosition::BeforeColumns`, or before every column, the checkboxes included, with
    /// `RecordActionsPosition::BeforeCells`. They come after the other columns by default, and stay
    /// in view wherever they are as the other columns scroll sideways.
    pub fn record_actions_position(mut self, position: RecordActionsPosition) -> Self {
        self.spec.record_actions_position = Some(position);
        self
    }

    /// Leaves "Create and add another" off the create page.
    pub fn without_create_another(mut self) -> Self {
        self.spec.create_another = false;
        self
    }
}

impl TableSpec {
    #[track_caller]
    fn add_column(&mut self, mut column: Box<dyn ColumnSpec>) -> Option<String> {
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

    /// Whether the table is read-only for the user that [`for_user`](Self::for_user) checked it
    /// for. A table with a `read_only_for` that no user check has run on is read-only.
    pub fn is_read_only(&self) -> bool {
        match self.read_only {
            ReadOnly::Never => false,
            ReadOnly::When(_) => true,
            ReadOnly::Checked(read_only) => read_only,
        }
    }

    /// The states of the `expand`'s entries on `record`, whose attributes are
    /// `attributes`, without those that the entries' `visible_for` or `visible` hide from `user`, or
    /// `None` for a table that doesn't expand.
    pub async fn expansion_states<U: Send + Sync + 'static>(
        &self,
        user: Option<&U>,
        record: &ErasedRecord<'_>,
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

    pub(crate) fn expansion(&self) -> Option<&InfolistSpec> {
        self.expansion.as_deref()
    }

    pub(crate) fn is_expandable(&self) -> bool {
        self.expansion.is_some()
    }

    /// The host's events that refresh the list beside the panel's own writes, which
    /// `live_on_channel` adds.
    pub fn live_events(&self) -> &[LiveEvent] {
        &self.live_events
    }

    /// The table as `user` sees it, or a guest when `user` is `None`, without the columns, the filters
    /// and the tabs whose `visible_for` denies them. Check it on each request, and build the page's schema and query
    /// from it.
    ///
    /// # Panics
    ///
    /// When a `visible_for` checks another user type than `U`.
    pub async fn for_user<U: Send + Sync + 'static>(&self, user: Option<&U>) -> laravel::Result<Self> {
        Ok(self.for_access(&self.access(user).await?))
    }

    /// What `user`, or a guest when `user` is `None`, may see of the table: everything that
    /// [`for_user`](Self::for_user) asks of the user.
    ///
    /// # Panics
    ///
    /// As [`for_user`](Self::for_user).
    pub async fn access<U: Send + Sync + 'static>(&self, user: Option<&U>) -> laravel::Result<TableAccess> {
        let (mut hidden, mut filters) = (Vec::new(), Vec::new());
        let (mut hidden_filters, mut hidden_tabs) = (Vec::new(), Vec::new());
        let mut disabled_options = self.disabled_options.clone();
        if !self.visibility_checked {
            for (position, column) in self.columns.iter().chain(&self.unshown).enumerate() {
                if !column.column().is_visible_for(user).await? {
                    hidden.push(position);
                    continue;
                }
                let disabled = column.disabled_options_for(match user {
                    Some(user) => user,
                    None => &(),
                });
                if !disabled.is_empty() {
                    disabled_options.insert(column.column().name(), disabled);
                }
            }
            for (position, tab) in self.tabs.iter().enumerate() {
                if !tab.is_visible_for(user).await? {
                    hidden_tabs.push(position);
                }
            }
            for (position, filter) in self.filters.iter().enumerate() {
                if !filter.filter().is_visible_for(user).await? {
                    hidden_filters.push(position);
                    continue;
                }
                let Some(form) = filter.input().and_then(FilterInput::form) else {
                    continue;
                };
                let access = form
                    .access_of(user.map(|user| user as &(dyn Any + Send + Sync)))
                    .await?;
                if access != FieldAccess::default() {
                    filters.push((position, access));
                }
            }
        }
        let mut shows_related_translations = false;
        for (position, column) in self.columns.iter().enumerate() {
            shows_related_translations = shows_related_translations
                || !hidden.contains(&position) && column.column().shows_related_translation().await;
        }
        // A guest writes nothing, so the table offers them no action.
        let read_only = match &self.read_only {
            _ if user.is_none() => true,
            ReadOnly::Never => false,
            ReadOnly::When(ability) => {
                let ability = ability.downcast_ref::<BoxAbility<U>>().unwrap_or_else(|| {
                    panic!(
                        "the table's `read_only_for` checks another user than the panel's `{}`",
                        std::any::type_name::<U>()
                    )
                });
                ability.check_viewer(user).await?.allowed()
            }
            ReadOnly::Checked(read_only) => *read_only,
        };
        let expansion = match (&self.expansion, &self.expansion_access) {
            (Some(infolist), None) => Some(infolist.access(user).await?),
            (_, checked) => checked.clone(),
        };
        Ok(TableAccess {
            hidden,
            filters,
            hidden_filters,
            hidden_tabs,
            shows_related_translations,
            read_only,
            expansion,
            disabled_options,
        })
    }

    /// The table as one user sees it, by their `access`.
    pub fn for_access(&self, access: &TableAccess) -> Self {
        let mut table = Self {
            columns: Vec::with_capacity(self.columns.len()),
            visibility_checked: true,
            shows_related_translations: access.shows_related_translations,
            read_only: ReadOnly::Checked(access.read_only),
            expansion_access: access.expansion.clone(),
            disabled_options: access.disabled_options.clone(),
            ..self.clone()
        };
        for (position, column) in self.columns.iter().chain(&self.unshown).enumerate() {
            if access.hidden.contains(&position) {
                table.withheld.push(column.column().name());
            } else if position < self.columns.len() {
                table.columns.push(Arc::clone(column));
            }
        }
        table.filters = self
            .filters
            .iter()
            .enumerate()
            .filter(|(position, _)| !access.hidden_filters.contains(position))
            .map(|(position, filter)| {
                let fields = access.filters.iter().find(|(filter, _)| *filter == position);
                fields
                    .and_then(|(_, fields)| filter.for_fields(fields))
                    .or_else(|| {
                        filter.without_columns(&|name| table.is_withheld(name) || table.is_relation_withheld(name))
                    })
                    .unwrap_or_else(|| Arc::clone(filter))
            })
            .collect();
        let hidden_filters = access.hidden_filters.iter();
        table.filters_form.withheld = hidden_filters
            .map(|&position| self.filters[position].filter().name())
            .collect();
        if !access.hidden_tabs.is_empty() {
            let tabs = self.tabs.iter().enumerate();
            let shown = tabs.filter(|(position, _)| !access.hidden_tabs.contains(position));
            table.tabs = shown.map(|(_, tab)| tab.clone()).collect();
            table.default_tab = self
                .default_tab
                .filter(|name| table.tabs.iter().any(|tab| tab.name() == *name));
        }
        table
    }

    /// Withholds from each user the columns that `own`, the table of the lens's resource, withholds from
    /// them, but for those that the lens declares itself.
    pub(crate) fn withhold_as(&mut self, own: &Self) {
        let is_declared = |name: &str| {
            self.withheld.contains(&name) || self.columns.iter().any(|column| column.column().name() == name)
        };
        let checked = own
            .columns
            .iter()
            .filter(|column| column.column().has_visibility_check());
        let unshown = checked.filter(|column| !is_declared(column.column().name()));
        self.unshown = unshown.cloned().collect();
    }

    /// The table without the model columns `columns` at all, as a client outside the panel's pages
    /// reads it when [`AiAccess::without_fields`](crate::ai::AiAccess::without_fields) keeps them
    /// out: they leave the rows, the search, the sorts, the filters, the groups and the summaries, even
    /// where another column shows them, since a match or an aggregate would tell their values. A
    /// column that describes its records with one of them stays without it. What the table shows of a
    /// relation whose foreign key is one of them, such as the author's name beside `user_id`, leaves
    /// too, since it tells whom the key names, and so does a computed column, whose closure may read
    /// one of them.
    pub fn withholding(mut self, columns: &[&'static str]) -> Self {
        if columns.is_empty() {
            return self;
        }
        self.withheld_relations = self
            .foreign_keys
            .iter()
            .filter(|(_, foreign_key)| columns.contains(foreign_key))
            .map(|&(relation, _)| relation)
            .collect();
        self.columns.retain(|column| {
            let column = column.column();
            !column.is_computed()
                && !columns.contains(&column.name())
                && column
                    .relation_name()
                    .is_none_or(|relation| !self.withheld_relations.contains(&relation))
        });
        let of_relations = self
            .relation_keys
            .iter()
            .filter(|key| self.withheld_relations.contains(&key.relation()))
            .map(RelationKey::key);
        for name in columns.iter().copied().chain(of_relations) {
            if !self.withheld.contains(&name) {
                self.withheld.push(name);
            }
        }
        self.filters = self
            .filters
            .iter()
            .map(|filter| {
                filter
                    .without_columns(&|name| columns.contains(&name) || self.is_relation_withheld(name))
                    .unwrap_or_else(|| Arc::clone(filter))
            })
            .collect();
        self
    }

    /// Where the row of `record` leads.
    pub fn record_url_of(&self, record: &ErasedRecord<'_>) -> RecordUrl {
        match &self.record_url {
            RowLink::Page => RecordUrl::Page,
            RowLink::Custom(url) => match url.call(record) {
                Some(url) if is_safe_url(&url) => RecordUrl::Url(url),
                _ => RecordUrl::Disabled,
            },
            RowLink::Disabled => RecordUrl::Disabled,
        }
    }

    /// Whether the list loads its records after its page, as `lazy_loaded`
    /// sets.
    pub fn is_lazy_loaded(&self) -> bool {
        self.lazy_loaded
    }

    /// The most records that a bulk action, or a record action that reads the selection, runs on
    /// (see `max_selectable_records`).
    pub fn selection_limit(&self) -> u64 {
        self.pagination.max_selectable_records
    }
}

impl<M: crate::model_column::HasQuery> Table<M> {
    /// Searches the list through `search`, which takes the model's query, the panel's user and the
    /// search, rather than in the searchable columns, as Filament's `searchUsing` does: a search
    /// that no column's text holds, such as a full-text index. The table shows its search input
    /// without a searchable column.
    ///
    /// ```ignore
    /// table.search_with(|query, _user: &User, search: &str| query.filter(Order::number.eq(search)))
    /// ```
    ///
    /// A guest's search runs none: it finds no record for a guest.
    pub fn search_with<U, F>(mut self, search: F) -> Self
    where
        U: Send + Sync + 'static,
        F: Fn(M::Query, &U, &str) -> M::Query + Send + Sync + 'static,
    {
        self.spec.search_callback = Some(QueryClosure::new(
            move |query: M::Query, user: &U, argument: &Argument| match argument {
                Argument::Search(text) => search(query, user, text.as_str()),
                _ => query,
            },
        ));
        self
    }
}
