//! Components and pages that the host's own code renders: the contract between the Rust side,
//! which types their props, and the host's asset module, which registers their components (D15).
//!
//! The host adds the module with [`Panel::asset_module`](crate::Panel::asset_module). Inside it,
//! `registerHalogenComponent('MapPicker', () => import('./map-picker'))` registers the loader of the
//! renderer's component of a [`CustomField`], [`CustomColumn`], [`CustomEntry`], [`CustomFilter`]
//! or [`CustomLayout`] by its `COMPONENT`, `registerHalogenPage('Reports', () => import('./reports'))` the page of a
//! [`CustomPage`], and `registerHalogenElement('MapPicker', 'forge-map-picker', () =>
//! import('./map-picker.js'))` a custom element in place of either, which every renderer hosts
//! ([`CustomElements`](crate::CustomElements)). Each one's `Props` are described by a
//! `<name>.schema.json` beside its component, and a field's, column's or entry's `Value` under the
//! schema's `$defs`, which the renderer's TypeScript is generated from.

use std::any::{Any, TypeId};
use std::future::Future;
use std::marker::PhantomData;

use laravel::auth::{Access, Authenticated};
use laravel::http::{IntoResponse, Json, Query, QueryInput, Request, Response};
use laravel::inertia::{self, props};
use laravel::prelude::Inject;
use laravel::routing::{Params, Router};
use laravel::url;
use laravel::validation::ValidatesRequest;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::Panel;
use crate::action::{Input, PageActions};
use crate::cluster::ClusterInfo;
use crate::entries::{EntryBase, EntryKind, entry, entry_component, form_entry};
use crate::form::{Field, FileRules, FormValue, HostLayout, LayoutChild, field};
use crate::http::PanelUser;
use crate::http::handlers::page_action_runs;
use crate::http::precognition::HandlePrecognitiveRequests;
use crate::i18n::Label;
use crate::model_column::{HoldsValue, ModelColumn, Searchable};
use crate::navigation::{Badge, NavigationParent};
use crate::options::HasLabel;
use crate::page::{AnyPage, Navigation, PageOptions, PanelPage};
/// The boxed future of a write that a page's [`transaction`](CustomPage::transaction) runs, as
/// `futures::future::BoxFuture<'a, laravel::Result<T>>` is.
pub use crate::resource::BoxFuture;
use crate::schema::{self, Custom, Icon, Width};
use crate::table::columns::CellStates;
use crate::table::{Column, HostFilter, TableColumn, column};
use crate::tenancy::Segments;
use crate::{Admin, PanelId};

/// A form field whose control is a component of the host's asset module, such as a map that picks
/// a location. The component receives the field's props with `Props` as `component.props`, and
/// the field's state, the JSON of its [`Value`](Self::Value), which it writes back for the form to
/// decode.
///
/// ```ignore
/// #[derive(Serialize)]
/// pub struct MapPickerProps {
///     pub zoom: u8,
/// }
///
/// pub struct MapPicker;
///
/// impl CustomField for MapPicker {
///     const COMPONENT: &'static str = "MapPicker";
///     type Props = MapPickerProps;
///     type Value = Location;
/// }
///
/// MapPicker::new(Venue::location, MapPickerProps { zoom: 13 }).required()
/// ```
///
/// The field validates and writes like a built-in: its rules, conditions and visibility are the
/// server's, and its value decodes into the column's type.
pub trait CustomField: 'static {
    /// The name that the asset module registers the component under, as in
    /// `registerHalogenComponent('MapPicker', ..)`.
    const COMPONENT: &'static str;

    /// What the component receives besides the field's own props.
    type Props: Serialize;

    /// The value that the component writes, without its `Option`: the field binds to a column of
    /// this type or an `Option` of it, and the component's `.schema.json` describes its JSON under
    /// `$defs`.
    type Value: FormValue;

    /// The field of `column`, with `props` for its component.
    ///
    /// # Panics
    ///
    /// When `props` doesn't serialize to JSON, so that the panel fails to boot.
    #[expect(
        clippy::new_ret_no_self,
        reason = "the implementing type names the component; `new` builds its field"
    )]
    #[track_caller]
    fn new<M, C>(column: C, props: Self::Props) -> HostField<M, C::Value>
    where
        C: ModelColumn<M>,
        C::Value: FormValue + HoldsValue<Self::Value>,
    {
        HostField {
            field: Field::new(column.name(), <C::Value as FormValue>::NULLABLE),
            component: component_name(Self::COMPONENT),
            props: props_value(props),
            model: PhantomData,
        }
    }
}

/// A table column whose cells are a component of the host's asset module, which receives the
/// cell's value and record, and `Props` as `column.props`, as [`CustomField`] describes.
pub trait CustomColumn: 'static {
    /// The name that the asset module registers the component under.
    const COMPONENT: &'static str;

    /// What the component receives besides the column's own props.
    type Props: Serialize;

    /// The value that the component shows, without its `Option`, as [`CustomField::Value`] is.
    type Value;

    /// The column of `column`, with `props` for its component.
    ///
    /// # Panics
    ///
    /// When `props` doesn't serialize to JSON, so that the panel fails to boot.
    #[expect(
        clippy::new_ret_no_self,
        reason = "the implementing type names the component; `new` builds its column"
    )]
    #[track_caller]
    fn new<M, C>(column: C, props: Self::Props) -> HostColumn<M, C::Value>
    where
        C: ModelColumn<M>,
        C::Value: HoldsValue<Self::Value>,
    {
        HostColumn {
            column: Column::new(column.name()),
            component: component_name(Self::COMPONENT),
            props: props_value(props),
            tooltip: None,
            description: None,
            cells: CellStates::default(),
            model: PhantomData,
        }
    }
}

/// An entry that is a component of the host's asset module, which receives the record's value and
/// `Props` as `component.props`, as [`CustomField`] describes.
pub trait CustomEntry: 'static {
    /// The name that the asset module registers the component under.
    const COMPONENT: &'static str;

    /// What the component receives besides the entry's own props.
    type Props: Serialize;

    /// The value that the component shows, without its `Option`, as [`CustomField::Value`] is.
    type Value;

    /// The entry of `column`, with `props` for its component.
    ///
    /// # Panics
    ///
    /// When `props` doesn't serialize to JSON, so that the panel fails to boot.
    #[expect(
        clippy::new_ret_no_self,
        reason = "the implementing type names the component; `new` builds its entry"
    )]
    #[track_caller]
    fn new<M, C>(column: C, props: Self::Props) -> HostEntry<M>
    where
        C: ModelColumn<M>,
        C::Value: HoldsValue<Self::Value>,
    {
        HostEntry {
            entry: EntryBase::new(column.name()),
            component: component_name(Self::COMPONENT),
            props: props_value(props),
        }
    }
}

/// A table filter whose control is a component of the host's asset module, such as a map on which
/// the user picks a place and a distance. The component receives the filter's schema with `Props`
/// as `filter.props` and the filter's value, and writes back the [`Value`](Self::Value) as an object
/// of its fields, which the list's query string carries as `filter[name][key]=value`.
///
/// ```ignore
/// #[derive(Input, Serialize, Deserialize)]
/// pub struct Near {
///     pub venue: i64,
///     pub km: u32,
/// }
///
/// pub struct VenueRadius;
///
/// impl CustomFilter for VenueRadius {
///     const COMPONENT: &'static str = "VenueRadius";
///     type Props = VenueRadiusProps;
///     type Value = Near;
/// }
///
/// table.filters((VenueRadius::new("near", VenueRadiusProps { zoom: 11 }).label("Near a venue"),))
///
/// #[filter("near")]
/// fn near(query: Builder<Meetup>, _user: &User, near: &Near) -> Builder<Meetup> { .. }
/// ```
///
/// The resource's `#[filter(name)]` method receives the value typed, once it decodes as `Value`
/// does; a value that doesn't leaves the list unfiltered by it, as a
/// [`QueryFilter`](crate::table::QueryFilter)'s form does.
pub trait CustomFilter: 'static {
    /// The name that the asset module registers the component under.
    const COMPONENT: &'static str;

    /// What the component receives besides the filter's own props.
    type Props: Serialize;

    /// The value that the component writes and the resource's `#[filter(name)]` method reads, which
    /// derives [`Input`] as an action's modal does.
    type Value: Input + Sync;

    /// The filter that reads `filter[name]`, with `props` for its component.
    ///
    /// # Panics
    ///
    /// When `props` doesn't serialize to JSON, so that the panel fails to boot.
    #[track_caller]
    fn new<M>(name: &'static str, props: Self::Props) -> HostFilter<M, Self::Value> {
        HostFilter::new(name, component_name(Self::COMPONENT), props_value(props))
    }
}

/// A layout whose component of the host's asset module draws the components it holds, each of which
/// the panel renders in a slot that the component places, such as a card with a stamp in its corner.
/// The component receives the layout's schema with `Props` as `component.props`, and its children as
/// slots, in their order.
///
/// ```ignore
/// pub struct Postcard;
///
/// impl CustomLayout for Postcard {
///     const COMPONENT: &'static str = "Postcard";
///     type Props = PostcardProps;
/// }
///
/// Postcard::new(PostcardProps { stamp: "Hà Nội".into() }).schema((TextInput::new(Meetup::title),))
/// ```
///
/// Its fields are the form's own, and it shows and hides as a [`Group`](crate::form::Group) does.
pub trait CustomLayout: 'static {
    /// The name that the asset module registers the component under.
    const COMPONENT: &'static str;

    /// What the component receives besides the layout's own props.
    type Props: Serialize;

    /// The layout, with `props` for its component, in a form or an infolist, which Rust infers from
    /// where it is.
    ///
    /// # Panics
    ///
    /// When `props` doesn't serialize to JSON, so that the panel fails to boot.
    #[expect(
        clippy::new_ret_no_self,
        reason = "the implementing type names the component; `new` builds its layout"
    )]
    #[track_caller]
    fn new<C: LayoutChild + ?Sized>(props: Self::Props) -> HostLayout<C> {
        HostLayout::new(component_name(Self::COMPONENT), props_value(props))
    }
}

/// The field that [`CustomField::new`] makes, of a column of `M` whose type is `V`.
pub struct HostField<M, V> {
    field: Field,
    component: &'static str,
    props: Value,
    model: PhantomData<fn() -> (M, V)>,
}

impl<M, V> std::fmt::Debug for HostField<M, V> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("HostField")
            .field("component", &self.component)
            .finish_non_exhaustive()
    }
}

impl<M, V> HostField<M, V> {
    /// Sets the value the create page starts with, which a create also writes when the input
    /// leaves the field out.
    ///
    /// # Panics
    ///
    /// When `value` doesn't serialize to JSON, so that the panel fails to boot.
    #[track_caller]
    pub fn default(mut self, value: impl Into<V>) -> Self
    where
        V: Serialize,
    {
        let value = serde_json::to_value(value.into())
            .unwrap_or_else(|error| panic!("a field's default must serialize to JSON: {error}"));
        self.field.set_default(value);
        self
    }

    fn to_builtin(&self) -> schema::CustomField {
        schema::CustomField {
            component: self.component.into(),
            field: self.field.base(),
            custom: Custom::Field,
            props: self.props.clone(),
        }
    }
}

field!(HostField<V>);

/// The column that [`CustomColumn::new`] makes, of a column of `M` whose type is `V`.
pub struct HostColumn<M, V> {
    column: Column,
    component: &'static str,
    props: Value,
    tooltip: Option<String>,
    description: Option<&'static str>,
    cells: CellStates<M>,
    model: PhantomData<fn() -> (M, V)>,
}

impl<M, V> std::fmt::Debug for HostColumn<M, V> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("HostColumn")
            .field("component", &self.component)
            .finish_non_exhaustive()
    }
}

impl<M, V> HostColumn<M, V> {
    /// Lets users sort the table by this column.
    pub fn sortable(mut self) -> Self {
        self.column.set_sortable();
        self
    }

    /// Includes this column in the table's search, which ignores case and accents, as a
    /// [`TextColumn`](crate::table::TextColumn)'s does.
    pub fn searchable(mut self) -> Self
    where
        V: Searchable,
    {
        self.column.set_searchable();
        self
    }

    /// Searches the column for the exact text, telling case and accents apart, as for paths and
    /// codes.
    pub fn without_search_folding(mut self) -> Self
    where
        V: Searchable,
    {
        self.column.set_search_folded(false);
        self
    }

    /// Gives the column a search of its own under its header, `search_columns[name]=..`, beside the
    /// table's search. It makes the column searchable.
    pub fn searchable_individually(mut self) -> Self
    where
        V: Searchable,
    {
        self.column.set_searchable_individually();
        self
    }

    /// Leaves the column out of the table's search, which a column searched on its own may not need.
    pub fn without_global_search(mut self) -> Self
    where
        V: Searchable,
    {
        self.column.set_without_global_search();
        self
    }

    /// Shows `tooltip` on hover or focus of each cell, around the component.
    pub fn tooltip(mut self, tooltip: impl Into<String>) -> Self {
        self.tooltip = Some(tooltip.into());
        self
    }

    /// Shows the text that `tooltip` gives each record on hover or focus of its cell, or none for
    /// `None`, in place of [`tooltip`](Self::tooltip)'s. The list runs it on the server, for each row.
    pub fn tooltip_with<R: Into<Option<String>>>(mut self, tooltip: impl Fn(&M) -> R + Send + Sync + 'static) -> Self {
        self.cells.tooltip = Some(Box::new(move |record| tooltip(record).into()));
        self
    }

    /// Shows the record's value of `column` below the component, smaller and muted.
    pub fn description<C: ModelColumn<M>>(mut self, column: C) -> Self {
        self.column.set_description(column.name());
        self.description = Some(column.name());
        self
    }

    /// Shows the text that `description` gives each record below the component, smaller and muted, in
    /// place of [`description`](Self::description)'s column. The list runs it on the server, for each
    /// row.
    pub fn description_with<R: Into<Option<String>>>(
        mut self,
        description: impl Fn(&M) -> R + Send + Sync + 'static,
    ) -> Self {
        self.cells.description = Some(Box::new(move |record| description(record).into()));
        self
    }
}

column!(HostColumn<V>);

impl<M: 'static, V: 'static> TableColumn<M> for HostColumn<M, V> {
    fn to_schema(&self) -> schema::Column {
        schema::CustomColumn {
            component: self.component.into(),
            column: self.column.base(),
            tooltip: self.tooltip.clone(),
            description: self.description.map(Into::into),
            custom: Custom::Column,
            props: self.props.clone(),
        }
        .into()
    }

    fn column(&self) -> &Column {
        &self.column
    }

    fn column_mut(&mut self) -> &mut Column {
        &mut self.column
    }

    fn cell_state(&self, record: &M) -> Option<schema::CellState> {
        self.cells.of(record)
    }
}

/// The entry that [`CustomEntry::new`] makes, of a column of `M`.
pub struct HostEntry<M> {
    entry: EntryBase<M>,
    component: &'static str,
    props: Value,
}

impl<M> std::fmt::Debug for HostEntry<M> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("HostEntry")
            .field("component", &self.component)
            .finish_non_exhaustive()
    }
}

impl<M: 'static> EntryKind<M> for HostEntry<M> {
    fn base(&self) -> &EntryBase<M> {
        &self.entry
    }

    fn base_mut(&mut self) -> &mut EntryBase<M> {
        &mut self.entry
    }

    fn to_builtin(&self) -> schema::Component {
        schema::CustomEntry {
            component: self.component.into(),
            entry: self.entry.to_schema(),
            custom: Custom::Entry,
            props: self.props.clone(),
        }
        .into()
    }
}

entry!([] HostEntry<M>);
entry_component!([] HostEntry<M>);
form_entry!([] HostEntry<M>);

/// A page of the panel that a page component of the host's asset module renders, inside the
/// panel's layout, with the props that [`props`](Self::props) gives it. The component receives
/// them as `props`, beside the page's `title`, and the shared props through `usePage()`.
///
/// ```ignore
/// pub struct ReportsPage;
///
/// impl CustomPage for ReportsPage {
///     type User = User;
///     type Props = ReportsProps;
///     type Query = ();
///
///     const COMPONENT: &'static str = "Reports";
///     const SLUG: &'static str = "reports";
///
///     fn title() -> Label {
///         "Reports".into()
///     }
///
///     fn authorize(user: &User) -> impl Future<Output = laravel::Result<Access>> + Send {
///         Ability::check(AdminPolicy::view_reports, Some(user), ())
///     }
///
///     async fn props(_user: &User, _query: ()) -> laravel::Result<ReportsProps> {
///         Ok(ReportsProps { posts: Post::query().count().await? })
///     }
/// }
///
/// Panel::new(AdminPolicy::view_panel).custom_page::<ReportsPage>()
/// ```
///
/// A visit to the page swaps only the content: the sidebar stays mounted, as between Halogen's
/// own pages. A schema page, which needs no Node, is a [`Page`](crate::Page).
///
/// The page's [`Query`](Self::Query) reads its parameters from the query string, such as the month
/// that a calendar shows, and its `props` are a partial prop: the component reloads them alone for
/// other parameters with `router.reload({ only: ['props'], data: { month } })`. Its
/// [`PageHandler`]s take typed `POST`s at `{panel}/{slug}/{handler}`, as when the user drags a meetup
/// to another day, and its [`url`](Self::url) is its typed URL.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a custom page",
    label = "no `impl halogen::custom::CustomPage` for this type",
    note = "implement `CustomPage` with the name of the component that the asset module registers"
)]
pub trait CustomPage: Send + Sync + 'static {
    /// The panel's user model.
    type User: PanelUser;

    /// What the page component receives as `props`.
    type Props: Serialize + Send;

    /// The page's parameters in the query string, which [`props`](Self::props) receives: `()` for
    /// none, or `laravel::http::Query<T>` of a `#[laravel::query]` struct, whose fields with a
    /// fallback fall back to it when the query string leaves them out or holds what they can't read.
    type Query: PageQuery;

    /// The name that the asset module registers the page component under, as in
    /// `registerHalogenPage('Reports', ..)`.
    const COMPONENT: &'static str;

    /// The page's path segment under the panel, such as `reports`.
    const SLUG: &'static str;

    /// The page's heading and the title of its browser tab: words, or a key of a
    /// [`Catalog`](crate::i18n::Catalog), which resolves in the request's locale.
    fn title() -> Label;

    /// The label of its sidebar item, its title unless set.
    fn navigation_label() -> Label {
        Self::title()
    }

    /// The icon of its sidebar item, if any.
    const NAVIGATION_ICON: Option<Icon> = None;

    /// The [`NavigationGroup`](crate::NavigationGroup) of its item, such as `Some(&Desk::Newsroom)`, a
    /// value of the host's type of groups, which [`HasLabel`] names.
    const NAVIGATION_GROUP: Option<&'static (dyn HasLabel + Sync)> = None;

    /// Its item's place in its group, lowest first.
    const NAVIGATION_SORT: Option<i32> = None;

    /// The resource or the page whose item its item nests under, such as
    /// `Some(NavigationParent::of::<PostResource>())`.
    const NAVIGATION_PARENT_ITEM: Option<NavigationParent> = None;

    /// The icon in place of its item's icon while the page is open.
    const NAVIGATION_ACTIVE_ICON: Option<Icon> = None;

    /// Whether the sidebar has an item for the page.
    const SHOULD_REGISTER_NAVIGATION: bool = true;

    /// The [`Cluster`](crate::Cluster) that the page joins, such as
    /// `Some(ClusterInfo::of::<WebsiteCluster>())`: the page lives under the cluster's path, as
    /// `{panel}/website/reports`, starts its breadcrumbs with the cluster's and shows the cluster's
    /// sub-navigation in place of an item in the panel's navigation.
    const CLUSTER: Option<ClusterInfo> = None;

    /// How wide the page's content is at most, or the panel's
    /// [`max_content_width`](crate::Panel::max_content_width).
    const MAX_CONTENT_WIDTH: Option<Width> = None;

    /// Whether the page needs the tenant's subscription, `Some(true)`, or stays open under the panel's
    /// [`requires_tenant_subscription`](crate::Panel::requires_tenant_subscription), `Some(false)`.
    /// None follows the panel.
    const REQUIRES_TENANT_SUBSCRIPTION: Option<bool> = None;

    /// Whether `user` may open the page, usually through a policy method. A user it denies neither
    /// sees the page's item nor may open the page, which is a `403` with the denial's message.
    fn authorize(user: &Self::User) -> impl Future<Output = laravel::Result<Access>> + Send;

    /// What the page component receives for `user` and the page's `query`.
    fn props(user: &Self::User, query: Self::Query) -> impl Future<Output = laravel::Result<Self::Props>> + Send;

    /// The badge of its item for `user`, such as a count, which loads after the page: `None`, by
    /// default, for no badge, or a future of the badge, which may still find none:
    ///
    /// ```ignore
    /// fn navigation_badge(user: &User) -> Option<impl Future<Output = laravel::Result<Option<Badge>>> + Send> {
    ///     Some(async move { Ok(Some(Badge::new(count(user).await?))) })
    /// }
    /// ```
    fn navigation_badge(user: &Self::User) -> Option<impl Future<Output = laravel::Result<Option<Badge>>> + Send> {
        let _ = user;
        None::<std::future::Ready<laravel::Result<Option<Badge>>>>
    }

    /// The actions in the page's header, built on `actions`: `actions.add::<ExportCalendar>()`, where
    /// `ExportCalendar` implements [`PageAction<Self>`](crate::action::PageAction), as a schema
    /// [`Page`](crate::Page)'s do. None by default.
    ///
    /// The panel draws them in the page's header, whatever renders its content, and runs them at
    /// `POST {panel}/{slug}/actions/{action}` under the page's `authorize` and the action's own.
    fn header_actions(actions: PageActions<Self>) -> PageActions<Self>
    where
        Self: Sized,
    {
        actions
    }

    /// The page's typed `POST` handlers, built on `handlers`: `handlers.add::<MoveMeetup>()`, where
    /// `MoveMeetup` implements [`PageHandler<Self>`]. None by default.
    fn handlers(handlers: PageHandlers<Self>) -> PageHandlers<Self>
    where
        Self: Sized,
    {
        handlers
    }

    /// Runs `write`, one of the page's header actions or handlers, in a database transaction when
    /// `enabled`, as [`PanelPage::transaction`] says. A page that writes implements it as
    /// `laravel::db::transaction(async move |_| write.await)` when `enabled`. It runs `write` alone by
    /// default.
    fn transaction<'a, T: Send + 'a>(enabled: bool, write: BoxFuture<'a, T>) -> BoxFuture<'a, T> {
        let _ = enabled;
        write
    }

    /// The page's absolute URL, which follows the panel's path.
    ///
    /// # Errors
    ///
    /// Fails when no panel registers the page.
    fn url() -> laravel::Result<String>
    where
        Self: Sized,
    {
        Self::url_in::<Admin>()
    }

    /// The page's absolute URL in the panel `W`, which registers it at a slug of its own with
    /// [`Panel::custom_page_with`](crate::Panel::custom_page_with), as `CalendarPage::url_in::<Write>()`.
    ///
    /// # Errors
    ///
    /// Fails when the panel `W` doesn't register the page.
    fn url_in<W: PanelId>() -> laravel::Result<String>
    where
        Self: Sized,
    {
        url::route(show::<Self, W>, crate::tenancy::route_params_in::<W>())
    }
}

impl<P: CustomPage> PanelPage for P {
    type User = <P as CustomPage>::User;

    const SLUG: &'static str = <P as CustomPage>::SLUG;

    const CLUSTER: Option<ClusterInfo> = <P as CustomPage>::CLUSTER;

    fn transaction<'a, T: Send + 'a>(enabled: bool, write: BoxFuture<'a, T>) -> BoxFuture<'a, T> {
        <P as CustomPage>::transaction(enabled, write)
    }
}

/// The parameters of a [`CustomPage`] in the query string.
pub trait PageQuery: Send + Sized + 'static {
    /// Reads the parameters from `request`'s query string.
    fn read(request: &Request) -> impl Future<Output = laravel::Result<Self>> + Send;
}

impl PageQuery for () {
    async fn read(_request: &Request) -> laravel::Result<Self> {
        Ok(())
    }
}

impl<T: DeserializeOwned + QueryInput + Send + 'static> PageQuery for Query<T> {
    async fn read(request: &Request) -> laravel::Result<Self> {
        Ok(Self(request.query::<T>().await?))
    }
}

/// A typed `POST` handler of the custom page `P`, at `{panel}/{slug}/{NAME}`, such as moving a meetup
/// to the day that the user drops it on:
///
/// ```ignore
/// #[laravel::input]
/// pub struct MoveMeetupInput {
///     pub meetup: i64,
///     #[validate(date)]
///     pub day: String,
/// }
///
/// #[derive(Serialize)]
/// pub struct MovedMeetup { pub message: String }
///
/// pub struct MoveMeetup;
///
/// impl PageHandler<CalendarPage> for MoveMeetup {
///     const NAME: &'static str = "move-meetup";
///     type Input = MoveMeetupInput;
///     type Output = MovedMeetup;
///
///     async fn authorize(user: &User) -> laravel::Result<Access> {
///         Ok(Access::from(AdminPolicy::schedule_meetups(user)))
///     }
///
///     async fn handle(user: &User, input: MoveMeetupInput) -> laravel::Result<MovedMeetup> { .. }
/// }
/// ```
///
/// The request carries the input as JSON, which its rules validate, as `Valid<Input>` does: invalid
/// input is a `422` with the fields' errors. The handler runs under the page's policy and its own
/// `authorize`, whose denial is a `403` with its message, in the page's
/// [`transaction`](CustomPage::transaction), and answers its output as JSON, which the
/// component's schema describes. [`url`](Self::url) is its typed URL.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a handler of the page `{P}`",
    label = "no `impl halogen::custom::PageHandler<{P}>` for this type",
    note = "implement `halogen::custom::PageHandler<{P}>` for `{Self}`, and add it to the page's `handlers`"
)]
pub trait PageHandler<P: CustomPage>: Send + Sync + 'static {
    /// The handler's path segment under the page, in kebab case, such as `move-meetup`.
    const NAME: &'static str;

    /// What the request's JSON body holds, which its rules validate: a `#[laravel::input]` struct.
    type Input: DeserializeOwned + ValidatesRequest + Send;

    /// What the handler answers, as JSON.
    type Output: Serialize + Send;

    /// Whether `user`, who may open the page, may call the handler. Everyone who may open the page
    /// may by default.
    fn authorize(user: &P::User) -> impl Future<Output = laravel::Result<Access>> + Send {
        let _ = user;
        async { Ok(Access::allow()) }
    }

    /// Handles the validated `input` for `user`.
    fn handle(user: &P::User, input: Self::Input) -> impl Future<Output = laravel::Result<Self::Output>> + Send;

    /// The handler's absolute URL in the admin panel, which follows the request's tenant, for the
    /// component to post to.
    ///
    /// # Errors
    ///
    /// Fails when the admin panel doesn't register the page.
    fn url() -> laravel::Result<String>
    where
        Self: Sized,
    {
        Self::url_in::<Admin>()
    }

    /// The handler's absolute URL in the panel `W`, as the page's [`url_in`](CustomPage::url_in) is,
    /// such as `MoveMeetup::url_in::<Write>()`.
    ///
    /// # Errors
    ///
    /// Fails when the panel `W` doesn't register the page.
    fn url_in<W: PanelId>() -> laravel::Result<String>
    where
        Self: Sized,
    {
        let mut params = crate::tenancy::route_params_in::<W>();
        params.push(("handler", Self::NAME.to_owned()));
        url::route(handle::<P, W>, params)
    }
}

/// Runs a handler for the user, with its input in the request, in the page's transaction when the
/// panel has them, and answers its output as JSON.
type Run<U> = for<'a> fn(&'a U, &'a Request, bool) -> BoxFuture<'a, Response>;

/// The typed `POST` handlers of the custom page `P`, which its
/// [`handlers`](CustomPage::handlers) lists.
pub struct PageHandlers<P: CustomPage> {
    handlers: Vec<(&'static str, Run<P::User>)>,
}

impl<P: CustomPage> std::fmt::Debug for PageHandlers<P> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("PageHandlers").finish_non_exhaustive()
    }
}

impl<P: CustomPage> PageHandlers<P> {
    /// No handlers.
    pub fn new() -> Self {
        Self { handlers: Vec::new() }
    }

    /// Adds the handler `H`, which each panel that registers the page routes.
    ///
    /// # Panics
    ///
    /// When the page has a handler of the same name, or the name is `actions`, which the page's
    /// header actions take, or isn't one kebab-case path segment.
    #[track_caller]
    pub fn add<H: PageHandler<P>>(mut self) -> Self {
        let name = H::NAME;
        assert!(
            !name.is_empty()
                && name
                    .bytes()
                    .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-'),
            "the handler name `{name}` of the page `{}` isn't one kebab-case path segment",
            P::SLUG,
        );
        assert!(
            name != "actions",
            "the handler name `actions` is the page's header actions'"
        );
        assert!(
            self.handlers.iter().all(|(added, _)| *added != name),
            "the handler `{name}` is added twice to the page `{}`",
            P::SLUG,
        );
        self.handlers.push((name, run::<P, H>));
        self
    }

    /// The handler named `name`.
    fn find(&self, name: &str) -> Option<Run<P::User>> {
        self.handlers
            .iter()
            .find(|(added, _)| *added == name)
            .map(|(_, run)| *run)
    }
}

impl<P: CustomPage> Default for PageHandlers<P> {
    fn default() -> Self {
        Self::new()
    }
}

/// Runs the handler `H` of the page `P` for `user` under the handler's `authorize`, with the input of
/// `request`'s JSON body that its rules validated, in the page's transaction when `transactions`.
fn run<'a, P: CustomPage, H: PageHandler<P>>(
    user: &'a P::User,
    request: &'a Request,
    transactions: bool,
) -> BoxFuture<'a, Response> {
    Box::pin(async move {
        H::authorize(user).await?.authorize()?;
        let input: H::Input = request.validate().await?;
        let output = <P as CustomPage>::transaction(transactions, Box::pin(H::handle(user, input))).await?;
        Ok(Json(output).into_response())
    })
}

/// A typed handler of a custom page in the panel `I`, `POST {panel}/{slug}/{handler}`, under the page's
/// policy and the handler's `authorize`, with the JSON body that the input's rules validated, in the
/// page's transaction (see [`PageHandler`]). A name that the page has no handler of is a `404`.
pub(crate) async fn handle<P: CustomPage, I: PanelId>(
    panel: Inject<Panel<P::User, I>>,
    Authenticated(user): Authenticated<P::User>,
    Params(Segments(name)): Params<Segments<String>>,
    mut request: Request,
) -> laravel::Result<Response> {
    let run = panel
        .pages
        .iter()
        .find(|page| page.page_type() == TypeId::of::<P>())
        .and_then(|page| page.as_any().downcast_ref::<RegisteredPage<P>>())
        .and_then(|page| page.handlers.find(&name))
        .ok_or_else(|| laravel::abort(404))?;
    authorize::<P>(&user).await?.authorize()?;
    request.load_input().await?;
    run(&user, &request, panel.writes.database_transactions).await
}

/// The custom page `P`, which [`Panel::custom_page`](crate::Panel::custom_page) registered, with the
/// actions in its header and its handlers built once.
pub(crate) struct RegisteredPage<P: CustomPage> {
    /// The page's path under the panel.
    path: String,
    /// How the panel shows it.
    options: PageOptions<P::User>,
    /// Adds its routes, as the panel's handlers that it was registered with.
    routes: fn(&Self, &mut Router),
    actions: PageActions<P>,
    handlers: PageHandlers<P>,
}

impl<P: CustomPage> RegisteredPage<P> {
    /// The page for the panel `I`, which shows it as `options` say.
    pub(crate) fn new<I: PanelId>(options: PageOptions<P::User>) -> Self {
        Self {
            path: options.path(P::SLUG, P::CLUSTER),
            options,
            routes: Self::add_routes::<I>,
            actions: P::header_actions(PageActions::new()),
            handlers: P::handlers(PageHandlers::new()),
        }
    }

    /// Adds the page's routes, to the handlers of the panel `I`.
    fn add_routes<I: PanelId>(&self, route: &mut Router) {
        let path = format!("/{}", self.path);
        route.get(&path, show::<P, I>);
        route
            .post(&format!("{path}/actions/{{action}}"), page_action_runs::store::<P, I>)
            .middleware(HandlePrecognitiveRequests);
        if !self.handlers.handlers.is_empty() {
            route.post(&format!("{path}/{{handler}}"), handle::<P, I>);
        }
    }

    /// The actions in the page's header as the schema has them, with every field of their modals.
    pub(crate) fn header_actions_schema(&self) -> Vec<schema::ActionItem> {
        self.actions.to_schema()
    }

    /// The page's title in this panel: the panel's for it, or else the page's own.
    fn title(&self) -> Label {
        self.options.title_or(P::title)
    }
}

/// The ability that `P`'s own [`authorize`](CustomPage::authorize) decides, which a permissions
/// editor lists as `ReportsPage::authorize`, by the page's type.
fn ability<P: CustomPage>() -> crate::PolicyAbility {
    crate::PolicyAbility::new(crate::boot::short_name::<P>(), "authorize")
}

/// Whether `user` may open `P`: what the panel's [`authorize_with`](crate::Panel::authorize_with)
/// hooks answer for its [`ability`], or else its own `authorize`.
fn authorize<P: CustomPage>(user: &P::User) -> crate::resource::BoxFuture<'_, Access> {
    crate::macro_support::hooked(ability::<P>(), Some(user), Box::pin(P::authorize(user)))
}

impl<P: CustomPage> AnyPage<P::User> for RegisteredPage<P> {
    fn page_type(&self) -> TypeId {
        TypeId::of::<P>()
    }

    fn ability(&self) -> Option<crate::PolicyAbility> {
        Some(ability::<P>())
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn slug(&self) -> &str {
        &self.path
    }

    fn navigation(&self) -> Option<Navigation> {
        P::SHOULD_REGISTER_NAVIGATION.then(|| {
            self.options.navigation(Navigation {
                label: P::navigation_label(),
                icon: P::NAVIGATION_ICON,
                group: P::NAVIGATION_GROUP,
                sort: P::NAVIGATION_SORT,
                parent: P::NAVIGATION_PARENT_ITEM,
                active_icon: P::NAVIGATION_ACTIVE_ICON,
            })
        })
    }

    fn navigation_badge<'a>(&'a self, user: &'a P::User) -> Option<BoxFuture<'a, Option<Badge>>> {
        self.options
            .badge(user)
            .or_else(|| P::navigation_badge(user).map(|badge| Box::pin(badge) as BoxFuture<'a, Option<Badge>>))
    }

    fn can_access<'a>(&'a self, user: &'a P::User) -> BoxFuture<'a, bool> {
        Box::pin(async move { Ok(authorize::<P>(user).await?.allowed()) })
    }

    fn requires_tenant_subscription(&self) -> Option<bool> {
        P::REQUIRES_TENANT_SUBSCRIPTION
    }

    fn authorize<'a>(&'a self, user: &'a P::User) -> BoxFuture<'a, Access> {
        Box::pin(authorize::<P>(user))
    }

    fn header_actions(&self) -> &dyn Any {
        &self.actions
    }

    fn upload_rules<'a>(
        &'a self,
        user: &'a P::User,
        action: Option<&'a str>,
        path: &'a str,
    ) -> BoxFuture<'a, FileRules> {
        Box::pin(async move {
            authorize::<P>(user).await?.authorize()?;
            // A custom page has no form of its own: only its header actions' modals upload.
            let action = action.ok_or_else(|| laravel::abort(404))?;
            self.actions.upload_rules(user, action, path).await
        })
    }

    fn cluster(&self) -> Option<ClusterInfo> {
        self.options.cluster_or(P::CLUSTER)
    }

    fn routes(&self, route: &mut Router) {
        (self.routes)(self, route);
    }
}

/// A custom page, `GET {panel}/{slug}`, under the page's policy: its component with its title, its
/// content's width, the actions in its header that the user may see, as `headerActions`, and the
/// props that the page gives the user for the query string's parameters, which a partial reload of
/// `props` asks for alone. A page of a cluster starts its breadcrumbs with the cluster's and shows
/// the cluster's sub-navigation.
pub async fn show<P: CustomPage, I: PanelId>(
    panel: Inject<Panel<P::User, I>>,
    Authenticated(user): Authenticated<P::User>,
    request: Request,
) -> laravel::Result<inertia::Page> {
    authorize::<P>(&user).await?.authorize()?;
    let (page, actions) = panel.find_page_actions::<P>()?;
    let title = page
        .as_any()
        .downcast_ref::<RegisteredPage<P>>()
        .map_or_else(P::title, RegisteredPage::title)
        .text();
    let cluster = match page.cluster() {
        Some(cluster) => Some(crate::cluster::page_props(&panel, &user, cluster, page.slug(), &title).await?),
        None => None,
    };
    let header = actions.header_for(&user).await?;
    let query = P::Query::read(&request).await?;
    let mut props = props! {
        title => title,
        maxContentWidth => P::MAX_CONTENT_WIDTH,
        headerActions => header.actions,
        actionStates => header.states,
        props => inertia::lazy(async move || P::props(&user, query).await),
    };
    props.extend(cluster.into_iter().flatten());
    Ok(inertia::render(P::COMPONENT, props).without_ssr())
}

/// `component`, which names a registered component.
///
/// # Panics
///
/// When it is blank, which no registered component is named.
#[track_caller]
fn component_name(component: &'static str) -> &'static str {
    assert!(
        !component.trim().is_empty(),
        "a custom component's `COMPONENT` is empty: give it the name that the asset module registers"
    );
    component
}

#[track_caller]
fn props_value(props: impl Serialize) -> Value {
    serde_json::to_value(props)
        .unwrap_or_else(|error| panic!("a custom component's props must serialize to JSON: {error}"))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::entries::{Entry, InfolistComponent};
    use crate::form::{FormComponent, Operation};
    use crate::model_column::fixtures::Post;

    #[derive(Serialize)]
    struct PickerProps {
        zoom: u8,
    }

    struct Picker;

    // Bound to `Post::BODY`, an `Option<String>`, and to `Post::TITLE`, a `String`.
    impl CustomField for Picker {
        const COMPONENT: &'static str = "MapPicker";
        type Props = PickerProps;
        type Value = String;
    }

    impl CustomColumn for Picker {
        const COMPONENT: &'static str = "MapPreview";
        type Props = PickerProps;
        type Value = String;
    }

    impl CustomEntry for Picker {
        const COMPONENT: &'static str = "MapPreview";
        type Props = PickerProps;
        type Value = String;
    }

    #[test]
    fn a_custom_field_is_a_field_of_its_column_with_its_props() {
        let picker = <Picker as CustomField>::new(Post::BODY, PickerProps { zoom: 12 })
            .label("Where")
            .required()
            .hidden_on(Operation::View);
        assert_eq!(
            serde_json::to_value(FormComponent::<Post>::to_schema(&picker)).unwrap(),
            json!({
                "component": "MapPicker",
                "custom": "field",
                "name": "body",
                "label": "Where",
                "required": true,
                "hiddenOn": ["view"],
                "props": { "zoom": 12 },
            })
        );
        let fields = FormComponent::<Post>::fields(&picker);
        assert_eq!(fields[0].name(), "body");
        assert!(fields[0].is_nullable());
        assert!(!fields[0].rules().is_empty());

        let picker = <Picker as CustomField>::new(Post::TITLE, PickerProps { zoom: 12 });
        assert!(!FormComponent::<Post>::fields(&picker)[0].is_nullable());
    }

    #[test]
    fn a_custom_columns_cells_and_a_custom_entry_carry_their_props() {
        let column = <Picker as CustomColumn>::new(Post::TITLE, PickerProps { zoom: 3 }).sortable();
        let schema = serde_json::to_value(TableColumn::<Post>::to_schema(&column)).unwrap();
        assert_eq!(
            (
                &schema["component"],
                &schema["custom"],
                &schema["props"],
                &schema["sortable"]
            ),
            (
                &json!("MapPreview"),
                &json!("column"),
                &json!({ "zoom": 3 }),
                &json!(true)
            )
        );

        let entry = <Picker as CustomEntry>::new(Post::TITLE, PickerProps { zoom: 5 }).label("Map");
        let schema = serde_json::to_value(InfolistComponent::<Post>::to_schema(&entry)).unwrap();
        assert_eq!(
            schema,
            json!({
                "component": "MapPreview",
                "custom": "entry",
                "name": "title",
                "label": "Map",
                "props": { "zoom": 5 },
            })
        );
        assert_eq!(Entry::<Post>::name(&entry), "title");
    }

    #[test]
    fn a_custom_field_is_live_as_a_built_in_is() {
        async fn keep(_: &mut crate::form::FormState<Post>, _: &()) -> laravel::Result<()> {
            Ok(())
        }
        let picker = <Picker as CustomField>::new(Post::BODY, PickerProps { zoom: 12 })
            .live_on_blur()
            .after_state_updated(keep);
        let schema = serde_json::to_value(FormComponent::<Post>::to_schema(&picker)).unwrap();
        assert_eq!(schema["live"], json!({ "onBlur": true }));
    }

    #[test]
    fn a_custom_column_searches_aligns_and_describes_as_a_text_column_does() {
        let column = <Picker as CustomColumn>::new(Post::TITLE, PickerProps { zoom: 3 })
            .searchable_individually()
            .alignment(schema::Alignment::End)
            .tooltip("Where it is")
            .description(Post::BODY)
            .description_with(|_: &Post| Some("Hà Nội".to_owned()));
        let schema = serde_json::to_value(TableColumn::<Post>::to_schema(&column)).unwrap();
        assert_eq!(
            (
                &schema["searchable"],
                &schema["searchableIndividually"],
                &schema["alignment"],
                &schema["tooltip"],
                &schema["description"],
            ),
            (
                &json!(true),
                &json!(true),
                &json!("end"),
                &json!("Where it is"),
                &json!("body")
            )
        );
        assert_eq!(TableColumn::<Post>::column(&column).description(), Some("body"));
        let cell = TableColumn::<Post>::cell_state(&column, &Post).unwrap();
        assert_eq!(cell.description.as_deref(), Some("Hà Nội"));
        assert_eq!(cell.tooltip, None);
    }

    #[test]
    fn custom_filters_and_layouts_name_their_component() {
        #[derive(Serialize, serde::Deserialize)]
        struct Near {
            km: u32,
        }

        impl Input for Near {
            fn decode(values: serde_json::Map<String, Value>) -> laravel::Result<Self> {
                Ok(serde_json::from_value(Value::Object(values))?)
            }
        }

        struct Radius;

        impl CustomFilter for Radius {
            const COMPONENT: &'static str = "VenueRadius";
            type Props = PickerProps;
            type Value = Near;
        }

        impl CustomLayout for Radius {
            const COMPONENT: &'static str = "Postcard";
            type Props = ();
        }

        let filter = <Radius as CustomFilter>::new::<Post>("near", PickerProps { zoom: 11 });
        let schema = serde_json::to_value(crate::table::TableFilter::<Post>::to_schema(&filter)).unwrap();
        assert_eq!(
            (&schema["component"], &schema["custom"], &schema["props"]),
            (&json!("VenueRadius"), &json!("filter"), &json!({ "zoom": 11 }))
        );

        let layout: HostLayout<dyn FormComponent<Post>> = <Radius as CustomLayout>::new(());
        let schema = serde_json::to_value(FormComponent::<Post>::to_schema(&layout)).unwrap();
        assert_eq!(
            schema,
            json!({ "component": "Postcard", "custom": "layout", "props": null, "children": [] })
        );
    }

    #[test]
    fn a_custom_widget_loads_when_visible_as_a_chart_does() {
        use crate::widgets::{CustomWidget, WidgetContent};

        #[derive(Serialize)]
        struct ReadersMap;

        impl CustomWidget for ReadersMap {
            const COMPONENT: &'static str = "ReadersMap";
            const WHEN_VISIBLE: bool = true;
        }

        const { assert!(<ReadersMap as WidgetContent>::WHEN_VISIBLE) };
        assert_eq!(<ReadersMap as WidgetContent>::COMPONENT, "ReadersMap");
    }

    #[test]
    #[should_panic(expected = "`COMPONENT` is empty")]
    fn a_custom_component_needs_a_name() {
        struct Nameless;
        impl CustomColumn for Nameless {
            const COMPONENT: &'static str = " ";
            type Props = ();
            type Value = String;
        }
        let _ = Nameless::new(Post::TITLE, ());
    }
}
