use std::any::{TypeId, type_name};
use std::collections::HashMap;
use std::future::Future;
use std::marker::PhantomData;
use std::sync::Arc;
use std::time::Duration;

use laravel::db::Builder;
use laravel::http::Request;
use laravel::inertia::{self, LiveListener, Props};
use laravel::model::Model;
use laravel::time::{ExactDuration, ZonedDateTimeArithmetic};
use serde::Serialize;
use serde_json::{Map, Value};

use super::chart::{ChartFilter, ChartWidget, filter_value};
use super::table::{self, TableDefaults};
use crate::action::Input;
use crate::errors::debug_detail;
use crate::hash::cache_key;
use crate::panel::{AbilityList, AnyPanel};
use crate::relation_manager::scoped_query;
use crate::resource::{BoxAbility, BoxFuture, ModelQuery, TableQuery};
use crate::schema::{self, ColumnSpan, ContainerSize, Responsive};
use crate::{PanelUser, Resource};

/// The name of a widget on the wire, which `#[derive(halogen::widgets::Widget)]` implements: its type's
/// name in the contract's kebab case, as `posts-overview` for `PostsOverview`, or the
/// `#[widget(name = "..")]` it declares. A page carries the widget's data in its `widget:{name}` prop.
#[diagnostic::on_unimplemented(
    message = "`{Self}` has no widget name",
    label = "derive the name of this widget",
    note = "add `#[derive(halogen::widgets::Widget)]` to `{Self}`"
)]
pub trait WidgetName {
    /// The widget's name, such as `posts-overview`.
    const NAME: &'static str;
}

/// A widget of the dashboard or of a resource's page: a stats overview, a chart, a table of a
/// resource's records, or a component of the host's asset module, which its [`Content`](Self::Content)
/// names.
///
/// ```ignore
/// #[derive(Widget)]
/// pub struct PostsOverview;
///
/// impl Widget for PostsOverview {
///     type User = User;
///     type Filters = ();
///     type Content = StatsOverviewWidget;
///
///     async fn content(context: &Context<'_, Self>) -> laravel::Result<StatsOverviewWidget> {
///         let posts = context.scope::<Post>(Post::query());
///         Ok(StatsOverviewWidget::new([
///             Stat::of(posts).label("Posts").count().await?,
///             Stat::of(Post::query()).sum(Post::views).await?.description("All time"),
///         ]))
///     }
/// }
/// ```
///
/// A page lists its widgets with [`Widgets`], which authorizes each one for the user before it
/// computes anything. Each widget's data is a page prop of its own, which the browser loads right
/// after the page, alongside the others, so that a slow widget holds up none of them; a widget whose
/// content fails shows its failure while the rest of the page renders.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a widget",
    label = "no `impl halogen::widgets::Widget` for this type",
    note = "implement `Widget` with the `Content` it shows, such as `StatsOverviewWidget` or `ChartWidget`"
)]
pub trait Widget: WidgetName + Send + Sync + 'static {
    /// The panel's user model.
    type User: PanelUser;

    /// The dashboard's filters, which the widget reads: the dashboard's
    /// [`Filters`](crate::Dashboard::Filters), or `()` on a resource's page or a dashboard without
    /// filters.
    type Filters: Input + Sync;

    /// What it shows: a [`StatsOverviewWidget`](super::StatsOverviewWidget), a
    /// [`ChartWidget`](super::ChartWidget), a [`TableWidget`](super::TableWidget), a
    /// [`CalendarWidget`](super::CalendarWidget), or the props of a [`CustomWidget`](super::CustomWidget).
    type Content: WidgetContent;

    /// The heading above it.
    const HEADING: Option<&'static str> = None;

    /// The text under its heading.
    const DESCRIPTION: Option<&'static str> = None;

    /// The heading above it for the user of `context`, with the page's filters, such as one that
    /// names the days they count: [`HEADING`](Self::HEADING) unless implemented. It runs with the
    /// page, before the widget's content.
    fn heading(context: &Context<'_, Self>) -> Option<String> {
        let _ = context;
        Self::HEADING.map(Into::into)
    }

    /// The text under its heading for the user of `context`, as [`heading`](Self::heading) is, such as one in their
    /// language, `Some(lang::get!("Placed in the last 30 days."))`: [`DESCRIPTION`](Self::DESCRIPTION) unless
    /// implemented.
    fn description(context: &Context<'_, Self>) -> Option<String> {
        let _ = context;
        Self::DESCRIPTION.map(Into::into)
    }

    /// What the widget shows to the user of `context`, with the page's filters, and on a resource's
    /// page, its table's query or its record's key.
    fn content(context: &Context<'_, Self>) -> impl Future<Output = laravel::Result<Self::Content>> + Send;
}

/// What a [`Widget`] shows, which names the component that renders it. The trait is sealed:
/// Halogen renders a stats overview, a chart or a resource's table itself, and a host's
/// [`CustomWidget`](super::CustomWidget) through its asset module.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't the content of a widget",
    label = "no `impl halogen::widgets::CustomWidget` for this type",
    note = "use a built-in content, such as `StatsOverviewWidget` or `ChartWidget`, or implement \
            `halogen::widgets::CustomWidget` for `{Self}`, the props of your component"
)]
pub trait WidgetContent: sealed::Sealed + Send + 'static {
    /// The component that renders it.
    const COMPONENT: &'static str;

    /// Whether its data loads once the widget scrolls into view, as a chart's does, rather than
    /// right after the page, unless the widget is eager.
    const WHEN_VISIBLE: bool = false;

    /// The model of the resource whose records it lists, for a table.
    fn model() -> Option<TypeId> {
        None
    }

    /// The columns of the page's grid that it spans unless its options set them: one by default.
    fn column_span() -> Responsive<ColumnSpan> {
        Responsive::default()
    }

    /// What the page receives of it.
    fn into_data(self) -> laravel::Result<Data>;
}

pub(crate) mod sealed {
    pub trait Sealed {
        /// Whether a component of the host's asset module renders it, rather than Halogen.
        const CUSTOM: bool = false;
    }
}

/// The props of a widget that a component of the host's asset module renders, which the asset
/// module registers under [`COMPONENT`](Self::COMPONENT) with
/// `registerHalogenComponent('SalesMap', lazy(() => import('./sales-map')))`, as a
/// [`CustomField`](crate::custom::CustomField)'s. The component receives them as `props`, beside its
/// `widget`, typed by the TypeScript generated from the `<name>.schema.json` that describes them.
///
/// ```ignore
/// #[derive(Serialize)]
/// pub struct SalesMap {
///     pub regions: Vec<Region>,
/// }
///
/// impl CustomWidget for SalesMap {
///     const COMPONENT: &'static str = "SalesMap";
/// }
///
/// #[derive(Widget)]
/// pub struct SalesByRegion;
///
/// impl Widget for SalesByRegion {
///     type User = User;
///     type Filters = ();
///     type Content = SalesMap;
///     // ..
/// }
/// ```
pub trait CustomWidget: Serialize + Send + 'static {
    /// The name that the asset module registers the component under.
    const COMPONENT: &'static str;

    /// Whether its data loads once the widget scrolls into view, as a chart's does, rather than right
    /// after the page, unless the widget is [`eager`](WidgetOptions::eager): for a map or a chart of the
    /// host's, whose data costs as much as a built-in chart's.
    const WHEN_VISIBLE: bool = false;
}

impl<P: CustomWidget> sealed::Sealed for P {
    const CUSTOM: bool = true;
}

impl<P: CustomWidget> WidgetContent for P {
    const COMPONENT: &'static str = P::COMPONENT;
    const WHEN_VISIBLE: bool = P::WHEN_VISIBLE;

    fn into_data(self) -> laravel::Result<Data> {
        Data::json(self)
    }
}

/// What a page receives of a widget's content: its JSON, or the records of a resource's table,
/// which the panel reads for the user.
pub struct Data(pub(crate) DataKind);

impl std::fmt::Debug for Data {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("Data").finish_non_exhaustive()
    }
}

pub(crate) enum DataKind {
    Json(Value),
    Chart(Box<ChartWidget>),
    Table(TableDefaults),
}

impl Data {
    pub(crate) fn json(value: impl Serialize) -> laravel::Result<Self> {
        Ok(Self(DataKind::Json(serde_json::to_value(value)?)))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub(crate) enum Location {
    Dashboard,
    Index(Box<TableQuery>),
    Record(WidgetPage, String),
}

impl Location {
    fn page(&self) -> Option<WidgetPage> {
        match self {
            Self::Dashboard => None,
            Self::Index(_) => Some(WidgetPage::Index),
            Self::Record(page, _) => Some(*page),
        }
    }
}

/// A page of a resource that shows its header and footer widgets, which
/// [`WidgetOptions::on`] places a widget on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[non_exhaustive]
pub enum WidgetPage {
    /// The list, whose table's query the widget reads.
    Index,
    /// A record's edit page, whose route key the widget reads.
    Edit,
    /// A record's View page, whose route key the widget reads.
    View,
}

impl WidgetPage {
    fn name(self) -> &'static str {
        match self {
            Self::Index => "list",
            Self::Edit => "edit page",
            Self::View => "View page",
        }
    }
}

/// What a widget's [`content`](Widget::content) reads: the user, the dashboard's validated filters,
/// and the page it shows on.
pub struct Context<'a, W: Widget + ?Sized> {
    panel: &'a AnyPanel<W::User>,
    user: &'a W::User,
    filters: &'a W::Filters,
    location: &'a Location,
    resource: Option<&'a dyn Resource<W::User>>,
    query: &'a str,
}

impl<'a, W: Widget + ?Sized> std::fmt::Debug for Context<'a, W> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("Context").finish_non_exhaustive()
    }
}

impl<W: Widget + ?Sized> Context<'_, W> {
    /// The option of the chart's filter `F` that the viewer picked, which the query string carries
    /// as `{widget}[filter]=value`, or `F`'s default when they picked none, or one that `F` doesn't
    /// have. The chart offers `F`'s options through [`ChartWidget::filter`](super::ChartWidget::filter).
    pub fn chart_filter<F: ChartFilter>(&self) -> F {
        self.query_value("filter")
            .and_then(|value| F::VALUES.iter().find(|option| filter_value(*option) == value).cloned())
            .unwrap_or_default()
    }

    // The value of the widget's own query key `key`, which the query string carries as `{widget}[key]`.
    pub(crate) fn query_value(&self, key: &str) -> Option<String> {
        form_urlencoded::parse(self.query.as_bytes())
            .find(|(name, _)| name == key)
            .map(|(_, value)| value.into_owned())
    }

    /// The user the widget shows to.
    pub fn user(&self) -> &W::User {
        self.user
    }

    /// Whether the widget shows in the panel `P`, as in `ctx.is_panel::<Write>()`, for a widget that
    /// several panels' dashboards show and that differs by panel.
    pub fn is_panel<P: crate::PanelId>(&self) -> bool {
        self.panel.id.is::<P>()
    }

    /// The dashboard's filters, validated by the fields of its filters form.
    pub fn filters(&self) -> &W::Filters {
        self.filters
    }

    /// The query of the list's table, when the widget shows above or below a resource's list.
    pub fn table_query(&self) -> Option<&TableQuery> {
        match self.location {
            Location::Index(query) => Some(query),
            _ => None,
        }
    }

    /// The route key of the record, when the widget shows on a record's edit or View page.
    pub fn record_key(&self) -> Option<&str> {
        match self.location {
            Location::Record(_, key) => Some(key),
            _ => None,
        }
    }

    /// The resource's page that the widget shows on, or none on a dashboard.
    pub fn page(&self) -> Option<WidgetPage> {
        self.location.page()
    }

    /// `query`, a query of the model `M`, narrowed to the user's query scope of `M`'s resource in
    /// the panel (its `query` function), so that the widget only counts the records that the user
    /// may list. On a page of `M`'s resource, the page's resource narrows it, which for a nested
    /// resource keeps to the parent record's related records alone. A model without a resource keeps
    /// its query.
    pub fn scope<M: Model>(&self, query: Builder<M>) -> Builder<M> {
        let model = TypeId::of::<M>();
        let resource = match self.resource.filter(|resource| resource.identity().model() == model) {
            Some(resource) => Some(resource),
            None => self.panel.resource_of(model).map(|resource| &**resource),
        };
        match resource {
            Some(resource) => resource
                .authorization()
                .scope(Some(self.user), ModelQuery::new(query))
                .downcast(),
            None => query,
        }
    }
}

/// How a widget shows on a page, which [`Widgets::add_with`] configures.
pub struct WidgetOptions<U> {
    visible_for: Option<BoxAbility<U>>,
    poll: Option<Duration>,
    live: Vec<TypeId>,
    cache: Option<(ZonedDateTimeArithmetic, ZonedDateTimeArithmetic)>,
    eager: bool,
    column_span: Responsive<ColumnSpan>,
    placeholder_height: Option<u32>,
    pages: Vec<WidgetPage>,
    visible_from: Option<ContainerSize>,
    hidden_by_default: bool,
}

impl<U> std::fmt::Debug for WidgetOptions<U> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("WidgetOptions")
            .field("eager", &self.eager)
            .field("placeholder_height", &self.placeholder_height)
            .finish_non_exhaustive()
    }
}

impl<U: Send + Sync + 'static> WidgetOptions<U> {
    /// Shows a resource's header or footer widget on `page` alone, rather than on the list and every
    /// record's edit and View pages; call it again for each other page that shows it, as in
    /// `widget.on(WidgetPage::Edit).on(WidgetPage::View)`. The other pages neither show the widget nor
    /// receive its data, nor load its component's code. A dashboard shows each of its widgets, so the
    /// panel fails to boot when one of a dashboard's widgets is placed.
    pub fn on(mut self, page: WidgetPage) -> Self {
        if !self.pages.contains(&page) {
            self.pages.push(page);
        }
        self
    }

    /// Shows the widget only once the dashboard's grid is `size` wide, such as a wide chart from
    /// `ContainerSize::Xl3`, so that a narrow dashboard leaves it out.
    pub fn visible_from(mut self, size: ContainerSize) -> Self {
        self.visible_from = Some(size);
        self
    }

    /// Offers the widget to the users who arrange the dashboard, rather than showing it to everyone:
    /// `widgets.add_with::<PostsPerWeek>(|widget| widget.hidden_by_default())`. The panel fails to boot
    /// where nobody can add it: on a resource's or a schema page, and on a dashboard without
    /// [layouts](crate::Panel::dashboard_layouts).
    pub fn hidden_by_default(mut self) -> Self {
        self.hidden_by_default = true;
        self
    }

    /// Holds the widget's place at `pixels` tall while its data loads, rather than at the height
    /// that its kind takes, so that the page doesn't move when the data comes.
    pub fn placeholder_height(mut self, pixels: u32) -> Self {
        self.placeholder_height = Some(pixels);
        self
    }

    /// Shows the widget only to the users whom `ability`, a policy method such as
    /// `AdminPolicy::view_revenue`, allows. A user it denies neither sees the widget nor receives its
    /// data, and its content never runs for them, which every reload of its data checks again.
    pub fn visible_for<F, M>(mut self, ability: F) -> Self
    where
        F: crate::IntoAbility<U, (), M>,
        M: 'static,
    {
        self.visible_for = Some(BoxAbility::new(ability));
        self
    }

    /// Reloads the widget's data every `interval` while the page is open. A widget that reloads
    /// [`live`](Self::live) polls only while the panel's socket isn't open.
    pub fn poll(mut self, interval: impl Into<ExactDuration>) -> Self {
        let interval = *interval.into();
        self.poll = Some(interval);
        self
    }

    /// Reloads the widget's data whenever another browser writes a record of the model `M`'s
    /// resource, in a panel that [broadcasts](crate::Panel::broadcasting), such as a stat that
    /// counts the comments waiting for a moderator: `widget.live::<Comment>()`. The reload is a
    /// partial reload of the widget's prop alone, throttled, which keeps the page's filters and
    /// input, and runs the widget's content for the user again. A [`TableWidget`](super::TableWidget)
    /// reloads on its own resource's writes without it, and [`poll`](Self::poll) stays for data that
    /// doesn't come from a resource.
    pub fn live<M: 'static>(mut self) -> Self {
        let model = TypeId::of::<M>();
        if !self.live.contains(&model) {
            self.live.push(model);
        }
        self
    }

    /// Caches the widget's data through `cache::flexible`: for `fresh`, the cached data shows as it
    /// is, and until `stale` it still shows while it is computed again in the background. The cache
    /// key holds the widget, the page, its validated filters, its table query or record, the user,
    /// whose query scope the data follows, the locale, the time zone, and in a panel with tenants, the
    /// request's tenant.
    pub fn cache(
        mut self,
        fresh: impl Into<ZonedDateTimeArithmetic>,
        stale: impl Into<ZonedDateTimeArithmetic>,
    ) -> Self {
        self.cache = Some((fresh.into(), stale.into()));
        self
    }

    /// Sends the widget's data with the page, rather than right after it.
    pub fn eager(mut self) -> Self {
        self.eager = true;
        self
    }

    /// How many of the page's widget columns the widget spans: a number at every container size,
    /// [`ColumnSpan::Full`], or [`Responsive`] of them.
    pub fn column_span(mut self, span: impl Into<Responsive<ColumnSpan>>) -> Self {
        self.column_span = span.into();
        self
    }

    /// Spans every widget column, on every screen.
    pub fn column_span_full(self) -> Self {
        self.column_span(Responsive::all(ColumnSpan::Full))
    }
}

type ContentFn<U, F> =
    fn(Arc<AnyPanel<U>>, U, Arc<F>, Location, Option<PageResource<U>>, String) -> BoxFuture<'static, Data>;

// A widget's heading and description.
type WordsFn<U, F> =
    fn(&AnyPanel<U>, &U, &F, &Location, Option<&dyn Resource<U>>, &str) -> (Option<String>, Option<String>);

type PageResource<U> = Arc<dyn Resource<U>>;

/// A widget as [`Widgets`] lists it, with its options and its type erased.
pub struct WidgetConfiguration<U, F = ()> {
    name: String,
    type_name: &'static str,
    component: &'static str,
    when_visible: bool,
    custom: bool,
    words: WordsFn<U, F>,
    model: Option<TypeId>,
    options: WidgetOptions<U>,
    content: ContentFn<U, F>,
}

impl<U, F> std::fmt::Debug for WidgetConfiguration<U, F> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("WidgetConfiguration")
            .field("name", &self.name)
            .field("type_name", &self.type_name)
            .field("component", &self.component)
            .field("when_visible", &self.when_visible)
            .field("custom", &self.custom)
            .finish_non_exhaustive()
    }
}

impl<U, F> Clone for WidgetConfiguration<U, F> {
    fn clone(&self) -> Self {
        Self {
            name: self.name.clone(),
            type_name: self.type_name,
            component: self.component,
            when_visible: self.when_visible,
            custom: self.custom,
            words: self.words,
            model: self.model,
            options: self.options.clone(),
            content: self.content,
        }
    }
}

impl<U> Clone for WidgetOptions<U> {
    fn clone(&self) -> Self {
        Self {
            visible_for: self.visible_for.clone(),
            poll: self.poll,
            live: self.live.clone(),
            cache: self.cache,
            eager: self.eager,
            column_span: self.column_span,
            placeholder_height: self.placeholder_height,
            pages: self.pages.clone(),
            visible_from: self.visible_from,
            hidden_by_default: self.hidden_by_default,
        }
    }
}

/// The widgets of a page, in order: the dashboard's, typed by its filters `F`, or a resource's
/// header or footer, as its `fn header_widgets(widgets: Widgets<User>) -> Widgets<User>` lists them.
pub struct Widgets<U, F = ()> {
    widgets: Vec<WidgetConfiguration<U, F>>,
    without: Vec<&'static str>,
    owner: PhantomData<fn() -> (U, F)>,
}

impl<U, F> std::fmt::Debug for Widgets<U, F> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("Widgets").finish_non_exhaustive()
    }
}

impl<U: PanelUser, F: Input + Sync> Widgets<U, F> {
    /// No widgets.
    pub fn new() -> Self {
        Self {
            widgets: Vec::new(),
            without: Vec::new(),
            owner: PhantomData,
        }
    }

    /// Adds the widget `W`.
    ///
    /// # Panics
    ///
    /// When the page has `W` already.
    #[track_caller]
    pub fn add<W: Widget<User = U, Filters = F>>(self) -> Self {
        self.add_with::<W>(|options| options)
    }

    /// Adds the widget `W` as `configure` sets its options:
    /// `widgets.add_with::<RevenueChart>(|widget| widget.visible_for(AdminPolicy::view_revenue).poll(Duration::from_secs(30)))`.
    ///
    /// # Panics
    ///
    /// As [`add`](Self::add) does.
    #[track_caller]
    pub fn add_with<W: Widget<User = U, Filters = F>>(
        mut self,
        configure: impl FnOnce(WidgetOptions<U>) -> WidgetOptions<U>,
    ) -> Self {
        let type_name = type_name::<W>();
        let name = W::NAME.to_owned();
        if let Some(other) = self.widgets.iter().find(|widget| widget.name == name) {
            assert!(
                other.type_name != type_name,
                "the widget `{name}` is added twice to the page's `widgets`: add it once"
            );
            panic!(
                "the widgets `{}` and `{type_name}` share the name `{name}`: declare another for one of them with \
                 `#[widget(name = \"..\")]`",
                other.type_name
            );
        }
        assert!(
            !W::Content::COMPONENT.trim().is_empty(),
            "the widget `{name}`'s component is empty: give its `CustomWidget` the name that the asset module registers"
        );
        let options = configure(WidgetOptions {
            visible_for: None,
            poll: None,
            live: Vec::new(),
            cache: None,
            eager: false,
            column_span: W::Content::column_span(),
            placeholder_height: None,
            pages: Vec::new(),
            visible_from: None,
            hidden_by_default: false,
        });
        self.widgets.push(WidgetConfiguration {
            name,
            type_name,
            component: W::Content::COMPONENT,
            when_visible: W::Content::WHEN_VISIBLE,
            custom: <W::Content as sealed::Sealed>::CUSTOM,
            words: words::<W>,
            model: W::Content::model(),
            options,
            content: content::<W>,
        });
        self
    }

    /// Leaves out the widget `W` that the panel adds after the home dashboard's own with
    /// [`Panel::widget`](crate::Panel::widget), such as a plugin's that the host doesn't want on its
    /// dashboard: `widgets.add::<Revenue>().without::<Uptime<User>>()`. Only the home dashboard
    /// shows the panel's widgets, so the panel fails to boot when another dashboard leaves one out,
    /// or when the panel adds no `W`.
    pub fn without<W: Widget<User = U>>(mut self) -> Self {
        if !self.without.contains(&W::NAME) {
            self.without.push(W::NAME);
        }
        self
    }

    /// The widgets, in order.
    ///
    /// # Panics
    ///
    /// When [`without`](Self::without) left out a widget, which only a dashboard does.
    pub fn into_vec(self) -> Vec<WidgetConfiguration<U, F>> {
        assert!(
            self.without.is_empty(),
            "`without::<W>()` leaves out a widget of the panel's home dashboard, which only a dashboard's `widgets` \
             lists"
        );
        self.widgets
    }

    pub(crate) fn into_parts(self) -> (Vec<WidgetConfiguration<U, F>>, Vec<&'static str>) {
        (self.widgets, self.without)
    }
}

impl<U: PanelUser, F: Input + Sync> Default for Widgets<U, F> {
    fn default() -> Self {
        Self::new()
    }
}

fn content<W: Widget>(
    panel: Arc<AnyPanel<W::User>>,
    user: W::User,
    filters: Arc<W::Filters>,
    location: Location,
    resource: Option<PageResource<W::User>>,
    query: String,
) -> BoxFuture<'static, Data> {
    Box::pin(async move {
        let context = Context::<W> {
            panel: &panel,
            user: &user,
            filters: &filters,
            location: &location,
            resource: resource.as_deref(),
            query: &query,
        };
        W::content(&context).await?.into_data()
    })
}

fn words<W: Widget>(
    panel: &AnyPanel<W::User>,
    user: &W::User,
    filters: &W::Filters,
    location: &Location,
    resource: Option<&dyn Resource<W::User>>,
    query: &str,
) -> (Option<String>, Option<String>) {
    let context = Context::<W> {
        panel,
        user,
        filters,
        location,
        resource,
        query,
    };
    (W::heading(&context), W::description(&context))
}

pub(crate) fn prop_name(name: &str) -> String {
    format!("widget:{name}")
}

impl<U, F> WidgetConfiguration<U, F> {
    pub(crate) fn name(&self) -> &str {
        &self.name
    }

    pub(crate) fn type_name(&self) -> &'static str {
        self.type_name
    }

    pub(crate) fn pages(&self) -> &[WidgetPage] {
        &self.options.pages
    }

    pub(crate) fn is_hidden_by_default(&self) -> bool {
        self.options.hidden_by_default
    }

    #[cfg(feature = "dev-mcp")]
    pub(crate) fn component(&self) -> &'static str {
        self.component
    }

    pub(crate) fn custom_component(&self) -> Option<&'static str> {
        self.custom.then_some(self.component)
    }
}

impl<U: Send + Sync + 'static, F> WidgetConfiguration<U, F> {
    pub(crate) fn list_abilities<'p>(&'p self, list: &mut AbilityList<'p, U>) {
        list.ability(self.options.visible_for.as_ref());
    }
}

impl<U: PanelUser, F: Input + Sync> WidgetConfiguration<U, F> {
    pub(crate) async fn can_view(&self, panel: &AnyPanel<U>, user: &U) -> laravel::Result<bool> {
        if let Some(ability) = &self.options.visible_for
            && !ability.check(user).await?.allowed()
        {
            return Ok(false);
        }
        match self.model {
            Some(model) => super::table::can_list(panel, user, model).await,
            None => Ok(true),
        }
    }

    async fn listeners(&self, panel: &AnyPanel<U>, user: &U) -> laravel::Result<Vec<LiveListener>> {
        let mut listeners = Vec::new();
        if !crate::broadcast::is_connected(panel) {
            return Ok(listeners);
        }
        for model in self.model.iter().chain(&self.options.live) {
            if let Some(resource) = panel.resource_of(*model)
                && resource.authorization().can_view_any(Some(user)).await?
            {
                listeners.extend(crate::broadcast::resource_listeners(
                    &panel.channel_path(),
                    crate::tenancy::current_segment().as_deref(),
                    &**resource,
                )?);
            }
        }
        Ok(listeners)
    }

    #[allow(clippy::too_many_arguments)]
    fn schema(
        &self,
        panel: &AnyPanel<U>,
        user: &U,
        filters: &F,
        location: &Location,
        resource: Option<&dyn Resource<U>>,
        query_string: &str,
    ) -> schema::Widget {
        let query = scoped_query(query_string, &self.name);
        let (heading, description) = (self.words)(panel, user, filters, location, resource, &query);
        schema::Widget {
            name: self.name.clone(),
            component: self.component.into(),
            heading,
            description,
            column_span: self.options.column_span,
            polling_interval: self.options.poll.map(|interval| interval.as_millis() as u64),
            eager: self.options.eager,
            when_visible: self.loads_when_visible(),
            visible_from: self.options.visible_from,
            placeholder_height: self.options.placeholder_height,
        }
    }

    fn loads_when_visible(&self) -> bool {
        self.when_visible && !self.options.eager
    }

    fn shows_on(&self, location: &Location) -> bool {
        match location.page() {
            Some(page) => self.options.pages.is_empty() || self.options.pages.contains(&page),
            None => true,
        }
    }

    async fn data(
        &self,
        panel: Arc<AnyPanel<U>>,
        user: U,
        filters: Arc<F>,
        location: Location,
        resource: Option<PageResource<U>>,
        (path, query_string): (String, String),
    ) -> laravel::Result<Value> {
        let Some((fresh, stale)) = self.options.cache else {
            return resolve(
                self.content,
                &self.name,
                panel,
                user,
                filters,
                (location, resource),
                query_string,
            )
            .await;
        };
        let shown = serde_json::to_string(&(
            &*filters,
            user.auth_id(),
            &location,
            resource.as_ref().map(|resource| resource.identity().slug().to_owned()),
            scoped_query(&query_string, &self.name),
            crate::tenancy::ownership::cache_scope(),
            // The data holds the locale's words.
            crate::i18n::locale(),
            crate::i18n::timezone_name(),
            // The links of a table's pages lead back to the page, whose path tells a nested resource's parent too.
            path,
        ))?;
        // The whole digest: two users' keys that met would show one the other's data.
        let key = cache_key("halogen:widget", &[&panel.name(), self.type_name, &shown]);
        let (content, name) = (self.content, self.name.clone());
        laravel::cache::flexible(&key, fresh, stale, async move || {
            resolve(content, &name, panel, user, filters, (location, resource), query_string).await
        })
        .await
    }
}

async fn resolve<U: PanelUser, F>(
    content: ContentFn<U, F>,
    name: &str,
    panel: Arc<AnyPanel<U>>,
    user: U,
    filters: Arc<F>,
    (location, resource): (Location, Option<PageResource<U>>),
    query_string: String,
) -> laravel::Result<Value> {
    let query = scoped_query(&query_string, name);
    match content(
        Arc::clone(&panel),
        user.clone(),
        filters,
        location,
        resource,
        query.clone(),
    )
    .await?
    .0
    {
        DataKind::Json(value) => Ok(value),
        DataKind::Chart(chart) => Ok(serde_json::to_value(linked(&panel, &user, *chart).await?)?),
        DataKind::Table(defaults) => {
            let resource = panel.resource_of(defaults.model()).ok_or_else(|| laravel::abort(404))?;
            let list_url = if defaults.narrows() {
                None
            } else {
                table::list_url(&**resource)?
            };
            let mut page = table::page(&panel, &user, &**resource, defaults, &query).await?;
            page.list_url = list_url;
            Ok(serde_json::to_value(page)?)
        }
    }
}

// `chart` with the lists behind its values that `user` may open in `panel`.
async fn linked<U: PanelUser>(panel: &AnyPanel<U>, user: &U, chart: ChartWidget) -> laravel::Result<schema::Chart> {
    let (mut chart, links) = chart.into_parts();
    let mut open: HashMap<String, bool> = HashMap::new();
    for (dataset, links) in chart.datasets.iter_mut().zip(links) {
        let mut urls = Vec::with_capacity(links.len());
        for link in links {
            let Some(link) = link else {
                urls.push(None);
                continue;
            };
            let index = (link.index)()?;
            let is_open = match open.get(&index) {
                Some(is_open) => *is_open,
                None => {
                    let is_open = table::can_open_list(panel, user, &index).await?;
                    open.insert(index.clone(), is_open);
                    is_open
                }
            };
            urls.push(is_open.then(|| link.under(&index)));
        }
        if urls.iter().any(Option::is_some) {
            dataset.urls = urls;
        }
    }
    Ok(chart)
}

/// A widget apart from a page, as the assistant offers it to a screen, by its name.
pub(crate) trait LoneWidget<U>: Send + Sync {
    fn name(&self) -> &str;

    fn list_abilities<'p>(&'p self, list: &mut AbilityList<'p, U>);

    fn component(&self) -> &'static str;

    fn is_hidden_by_default(&self) -> bool;

    // Its data for `user` with `filters`, its typed `Filters` as JSON, and the table's own query of a table widget. None
    // for a user who may not see it.
    fn lone_data(
        &self,
        panel: Arc<AnyPanel<U>>,
        user: U,
        filters: Map<String, Value>,
        query_string: String,
    ) -> BoxFuture<'_, Option<Value>>;
}

impl<U: PanelUser, F: Input + Sync> LoneWidget<U> for WidgetConfiguration<U, F> {
    fn name(&self) -> &str {
        &self.name
    }

    fn list_abilities<'p>(&'p self, list: &mut AbilityList<'p, U>) {
        WidgetConfiguration::list_abilities(self, list);
    }

    fn component(&self) -> &'static str {
        self.component
    }

    fn is_hidden_by_default(&self) -> bool {
        WidgetConfiguration::is_hidden_by_default(self)
    }

    fn lone_data(
        &self,
        panel: Arc<AnyPanel<U>>,
        user: U,
        filters: Map<String, Value>,
        query_string: String,
    ) -> BoxFuture<'_, Option<Value>> {
        Box::pin(async move {
            if !self.can_view(&panel, &user).await? {
                return Ok(None);
            }
            let filters = Arc::new(F::decode(filters)?);
            let data = self
                .data(
                    panel,
                    user,
                    filters,
                    Location::Dashboard,
                    None,
                    (String::new(), query_string),
                )
                .await?;
            Ok(Some(data))
        })
    }
}

/// The widget `W` apart from a page, with the options that `configure` sets.
pub(crate) fn lone<W: Widget>(
    configure: impl FnOnce(WidgetOptions<W::User>) -> WidgetOptions<W::User>,
) -> Arc<dyn LoneWidget<W::User>>
where
    W::User: PanelUser,
{
    let widget = Widgets::<W::User, W::Filters>::new()
        .add_with::<W>(configure)
        .into_vec()
        .pop();
    Arc::new(widget.expect("`add` adds the widget"))
}

// A widget that the user may not see has neither schema nor prop, so that no reload can reach its content.
pub(crate) async fn props<U: PanelUser, F: Input + Sync>(
    panel: &Arc<AnyPanel<U>>,
    user: &U,
    widgets: &[WidgetConfiguration<U, F>],
    filters: Arc<F>,
    (location, resource): (Location, Option<&PageResource<U>>),
    request: &Request,
) -> laravel::Result<(Vec<schema::Widget>, Props)> {
    let (path, query_string) = (request.uri().path(), request.uri().query().unwrap_or_default());
    let mut schemas = Vec::new();
    let mut props = Props::new();
    if widgets.is_empty() {
        return Ok((schemas, props));
    }
    for widget in widgets {
        if !widget.shows_on(&location) || !widget.can_view(panel, user).await? {
            continue;
        }
        let listeners = widget.listeners(panel, user).await?;
        schemas.push(widget.schema(
            panel,
            user,
            &filters,
            &location,
            resource.map(|resource| &**resource),
            query_string,
        ));
        let (widget_, panel, user) = (widget.clone(), Arc::clone(panel), user.clone());
        let (filters, location) = (Arc::clone(&filters), location.clone());
        let url = (path.to_owned(), query_string.to_owned());
        let resource = resource.cloned();
        let prop = inertia::lazy(async move || {
            let data = widget_.data(panel, user, filters, location, resource, url).await;
            shown_in_debug(data)
        });
        let prop = match (widget.options.eager, widget.loads_when_visible()) {
            (true, _) => prop,
            (false, true) => prop.optional(),
            (false, false) => prop.group(widget.name.clone()),
        };
        let prop = if listeners.is_empty() {
            prop
        } else {
            crate::broadcast::live(prop, &listeners)
        };
        props.insert(prop_name(&widget.name), prop.rescue());
    }
    Ok((schemas, props))
}

// In debug mode the page says why a widget failed, in place of its data.
fn shown_in_debug(data: laravel::Result<Value>) -> laravel::Result<Value> {
    data.or_else(|error| match debug_detail(&error, laravel::config().app.debug) {
        Some(widget_error) => {
            laravel::report(error);
            Ok(serde_json::to_value(schema::WidgetFailure { widget_error })?)
        }
        None => Err(error),
    })
}

pub(crate) fn hidden_by_default_problems<'a, U: 'a, F: 'a>(
    name: &str,
    widgets: impl IntoIterator<Item = &'a WidgetConfiguration<U, F>>,
    place: &str,
) -> Vec<String> {
    widgets
        .into_iter()
        .filter(|widget| widget.is_hidden_by_default())
        .map(|widget| hidden_by_default_problem(name, widget.name(), place))
        .collect()
}

pub(crate) fn hidden_by_default_problem(name: &str, widget: &str, place: &str) -> String {
    format!("{name}'s widget `{widget}` is `hidden_by_default`, and nobody can add it there: leave that to {place}")
}

// One widget in both would share one prop.
pub(crate) fn placement_problems<U>(
    name: &str,
    header: &[WidgetConfiguration<U>],
    footer: &[WidgetConfiguration<U>],
) -> Vec<String> {
    const PAGES: [WidgetPage; 3] = [WidgetPage::Index, WidgetPage::Edit, WidgetPage::View];
    let shows_on = |widget: &WidgetConfiguration<U>, page| widget.pages().is_empty() || widget.pages().contains(&page);
    header
        .iter()
        .flat_map(|above| footer.iter().map(move |below| (above, below)))
        .filter(|(above, below)| above.type_name == below.type_name)
        .filter_map(|(above, below)| {
            let page = PAGES
                .into_iter()
                .find(|page| shows_on(above, *page) && shows_on(below, *page))?;
            Some(format!(
                "{name} shows the widget `{}` in both its header and its footer on its {}: place each on other pages \
                 with `on`",
                above.name,
                page.name(),
            ))
        })
        .collect()
}

pub(crate) async fn resource_props<U: PanelUser>(
    panel: &Arc<AnyPanel<U>>,
    user: &U,
    resource: &PageResource<U>,
    location: Location,
    request: &Request,
) -> laravel::Result<Props> {
    let widgets = (resource.schema().header_widgets(), resource.schema().footer_widgets());
    placed_props(panel, user, resource, widgets, location, request).await
}

// The props of the widgets above and below the content of a page of `resource`.
pub(crate) async fn placed_props<U: PanelUser>(
    panel: &Arc<AnyPanel<U>>,
    user: &U,
    resource: &PageResource<U>,
    (header, footer): (&[WidgetConfiguration<U>], &[WidgetConfiguration<U>]),
    location: Location,
    request: &Request,
) -> laravel::Result<Props> {
    let filters = Arc::new(());
    let (header, header_data) = props(
        panel,
        user,
        header,
        Arc::clone(&filters),
        (location.clone(), Some(resource)),
        request,
    )
    .await?;
    let (footer, footer_data) = props(panel, user, footer, filters, (location, Some(resource)), request).await?;
    Ok(header_data
        .into_iter()
        .chain(footer_data)
        .collect::<Props>()
        .with("headerWidgets", header)
        .with("footerWidgets", footer))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::FixtureUser;
    use crate::widgets::{Stat, StatsOverviewWidget};

    struct Uptime;

    impl WidgetName for Uptime {
        const NAME: &'static str = "uptime";
    }

    impl Widget for Uptime {
        type User = FixtureUser;
        type Filters = ();
        type Content = StatsOverviewWidget;

        async fn content(_context: &Context<'_, Self>) -> laravel::Result<StatsOverviewWidget> {
            Ok(StatsOverviewWidget::new([Stat::new("Uptime", "99.9%")]))
        }
    }

    #[test]
    #[should_panic(expected = "`without::<W>()` leaves out a widget of the panel's home dashboard")]
    fn a_resources_widgets_leave_out_none_of_the_panels() {
        let _ = Widgets::<FixtureUser>::new().without::<Uptime>().into_vec();
    }
}
