//! Components and pages that the host's own code renders: the contract between the Rust side,
//! which types their props, and the host's asset module, which registers their components (D15).
//!
//! The host adds the module with [`Panel::asset_module`](crate::Panel::asset_module). Inside it,
//! `registerHalogenComponent('MapPicker', () => import('./map-picker'))` registers the loader of the
//! renderer's component of a [`CustomField`], [`CustomColumn`] or [`CustomEntry`] by its
//! `COMPONENT`, `registerHalogenPage('Reports', () => import('./reports'))` the page of a
//! [`CustomPage`], and `registerHalogenElement('MapPicker', 'forge-map-picker', () =>
//! import('./map-picker.js'))` a custom element in place of either, which every renderer hosts
//! ([`CustomElements`](crate::CustomElements)). Each one's `Props` derives ts-rs's [`TS`], which
//! `cargo test` exports next to the module, so that the component is typed by the same struct that
//! the server serializes.

use std::any::{Any, TypeId};
use std::future::Future;
use std::marker::PhantomData;

use laravel::auth::{Access, Authenticated};
use laravel::inertia::{self, props};
use laravel::prelude::Inject;
use laravel::routing::Router;
use serde::Serialize;
use serde_json::Value;
use ts_rs::TS;

use crate::Panel;
use crate::action::PageActions;
use crate::entries::{EntryBase, EntryKind, entry, entry_component, form_entry};
use crate::form::{Field, FileRules, FormValue, field};
use crate::http::PanelUser;
use crate::http::handlers::page_action_runs;
use crate::http::precognition::HandlePrecognitiveRequests;
use crate::model_column::ModelColumn;
use crate::navigation::Badge;
use crate::options::HasLabel;
use crate::page::{AnyPage, Navigation, PanelPage};
use crate::resource::BoxFuture;
use crate::schema::{self, Custom, Icon, Width};
use crate::table::{Column, TableColumn, column};

/// A form field whose control is a component of the host's asset module, such as a map that picks
/// a location. The component receives the field's props with `Props` as `component.props`, and
/// the field's value, which it writes back as the JSON that the column decodes from.
///
/// ```ignore
/// #[derive(Serialize, halogen::TS)]
/// #[ts(crate = "halogen::ts_rs", export, export_to = "../resources/js/halogen/map-picker.gen.ts")]
/// pub struct MapPickerProps {
///     pub zoom: u8,
/// }
///
/// pub struct MapPicker;
///
/// impl CustomField for MapPicker {
///     const COMPONENT: &'static str = "MapPicker";
///     type Props = MapPickerProps;
/// }
///
/// MapPicker::new(Meetup::location, MapPickerProps { zoom: 13 }).required()
/// ```
///
/// The field validates and writes like a built-in: its rules, conditions and visibility are the
/// server's, and its value decodes into the column's type.
pub trait CustomField: 'static {
    /// The name that the asset module registers the component under, as in
    /// `registerHalogenComponent('MapPicker', ..)`.
    const COMPONENT: &'static str;

    /// What the component receives besides the field's own props.
    type Props: Serialize + TS;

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
        C::Value: FormValue,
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
    type Props: Serialize + TS;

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
    fn new<M, C: ModelColumn<M>>(column: C, props: Self::Props) -> HostColumn<M, C::Value> {
        HostColumn {
            column: Column::new(column.name()),
            component: component_name(Self::COMPONENT),
            props: props_value(props),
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
    type Props: Serialize + TS;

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
    fn new<M, C: ModelColumn<M>>(column: C, props: Self::Props) -> HostEntry<M> {
        HostEntry {
            entry: EntryBase::new(column.name()),
            component: component_name(Self::COMPONENT),
            props: props_value(props),
        }
    }
}

/// The field that [`CustomField::new`] makes, of a column of `M` whose type is `V`.
pub struct HostField<M, V> {
    field: Field,
    component: &'static str,
    props: Value,
    model: PhantomData<fn() -> (M, V)>,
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
    model: PhantomData<fn() -> (M, V)>,
}

impl<M, V> HostColumn<M, V> {
    /// Lets users sort the table by this column.
    pub fn sortable(mut self) -> Self {
        self.column.set_sortable();
        self
    }
}

column!(HostColumn<V>);

impl<M: 'static, V: 'static> TableColumn<M> for HostColumn<M, V> {
    fn to_schema(&self) -> schema::Column {
        schema::CustomColumn {
            component: self.component.into(),
            column: self.column.base(),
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
}

/// The entry that [`CustomEntry::new`] makes, of a column of `M`.
pub struct HostEntry<M> {
    entry: EntryBase<M>,
    component: &'static str,
    props: Value,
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
///
///     const COMPONENT: &'static str = "Reports";
///     const SLUG: &'static str = "reports";
///     const TITLE: &'static str = "Reports";
///
///     fn authorize(user: &User) -> impl Future<Output = laravel::Result<Access>> + Send {
///         Ability::check(AdminPolicy::view_reports, Some(user), ())
///     }
///
///     async fn props(_user: &User) -> laravel::Result<ReportsProps> {
///         Ok(ReportsProps { posts: Post::query().count().await? })
///     }
/// }
///
/// Panel::new(AdminPolicy::view_panel).custom_page::<ReportsPage>()
/// ```
///
/// A visit to the page swaps only the content: the sidebar stays mounted, as between Halogen's
/// own pages. A schema page, which needs no Node, is a [`Page`](crate::Page).
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a custom page",
    label = "no `impl halogen::custom::CustomPage` for this type",
    note = "implement `CustomPage` with the name of the component that the asset module registers"
)]
pub trait CustomPage: Send + Sync + 'static {
    /// The panel's user model.
    type User: PanelUser;

    /// What the page component receives as `props`.
    type Props: Serialize + TS + Send;

    /// The name that the asset module registers the page component under, as in
    /// `registerHalogenPage('Reports', ..)`.
    const COMPONENT: &'static str;

    /// The page's path segment under the panel, such as `reports`.
    const SLUG: &'static str;

    /// The page's heading and the title of its browser tab.
    const TITLE: &'static str;

    /// The label of its sidebar item, its title unless set.
    const NAVIGATION_LABEL: &'static str = Self::TITLE;

    /// The icon of its sidebar item, if any.
    const NAVIGATION_ICON: Option<Icon> = None;

    /// The [`NavigationGroup`](crate::NavigationGroup) of its item, such as `Some(&Desk::Newsroom)`, a
    /// value of the host's type of groups, which [`HasLabel`] names.
    const NAVIGATION_GROUP: Option<&'static (dyn HasLabel + Sync)> = None;

    /// Its item's place in its group, lowest first.
    const NAVIGATION_SORT: Option<i32> = None;

    /// Whether the sidebar has an item for the page.
    const SHOULD_REGISTER_NAVIGATION: bool = true;

    /// How wide the page's content is at most, or the panel's
    /// [`max_content_width`](crate::Panel::max_content_width).
    const MAX_CONTENT_WIDTH: Option<Width> = None;

    /// Whether `user` may open the page, usually through a policy method. A user it denies neither
    /// sees the page's item nor may open the page, which is a `403` with the denial's message.
    fn authorize(user: &Self::User) -> impl Future<Output = laravel::Result<Access>> + Send;

    /// What the page component receives for `user`.
    fn props(user: &Self::User) -> impl Future<Output = laravel::Result<Self::Props>> + Send;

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
}

impl<P: CustomPage> PanelPage for P {
    type User = <P as CustomPage>::User;

    const SLUG: &'static str = <P as CustomPage>::SLUG;
}

/// The custom page `P`, which [`Panel::custom_page`](crate::Panel::custom_page) registered, with the
/// actions in its header built once.
pub(crate) struct RegisteredPage<P: CustomPage> {
    actions: PageActions<P>,
}

impl<P: CustomPage> RegisteredPage<P> {
    pub(crate) fn new() -> Self {
        Self {
            actions: P::header_actions(PageActions::new()),
        }
    }

    /// The actions in the page's header as the schema has them, with every field of their modals.
    pub(crate) fn header_actions_schema(&self) -> Vec<schema::ActionItem> {
        self.actions.to_schema()
    }
}

impl<P: CustomPage> AnyPage<P::User> for RegisteredPage<P> {
    fn page_type(&self) -> TypeId {
        TypeId::of::<P>()
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn slug(&self) -> &'static str {
        P::SLUG
    }

    fn navigation(&self) -> Option<Navigation> {
        P::SHOULD_REGISTER_NAVIGATION.then_some(Navigation {
            label: P::NAVIGATION_LABEL,
            icon: P::NAVIGATION_ICON,
            group: P::NAVIGATION_GROUP,
            sort: P::NAVIGATION_SORT,
        })
    }

    fn navigation_badge<'a>(&'a self, user: &'a P::User) -> Option<BoxFuture<'a, Option<Badge>>> {
        P::navigation_badge(user).map(|badge| Box::pin(badge) as BoxFuture<'a, Option<Badge>>)
    }

    fn can_access<'a>(&'a self, user: &'a P::User) -> BoxFuture<'a, bool> {
        Box::pin(async move { Ok(P::authorize(user).await?.allowed()) })
    }

    fn authorize<'a>(&'a self, user: &'a P::User) -> BoxFuture<'a, Access> {
        Box::pin(P::authorize(user))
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
            P::authorize(user).await?.authorize()?;
            // A custom page has no form of its own: only its header actions' modals upload.
            let action = action.ok_or_else(|| laravel::abort(404))?;
            self.actions.upload_rules(user, action, path).await
        })
    }

    fn routes(&self, route: &mut Router) {
        let path = format!("/{}", P::SLUG);
        route.get(&path, show::<P>);
        route
            .post(&format!("{path}/actions/{{action}}"), page_action_runs::store::<P>)
            .middleware(HandlePrecognitiveRequests);
    }
}

/// A custom page, `GET {panel}/{slug}`, under the page's policy: its component with its title, its
/// content's width, the actions in its header that the user may see, as `headerActions`, and the
/// props that the page gives the user.
pub async fn show<P: CustomPage>(
    panel: Inject<Panel<P::User>>,
    Authenticated(user): Authenticated<P::User>,
) -> laravel::Result<inertia::Page> {
    P::authorize(&user).await?.authorize()?;
    let (_, actions) = panel.find_page_actions::<P>()?;
    let header_actions = actions.to_schema_for(&user).await?;
    let props = P::props(&user).await?;
    Ok(inertia::render(
        P::COMPONENT,
        props! {
            title => P::TITLE,
            maxContentWidth => P::MAX_CONTENT_WIDTH,
            headerActions => header_actions,
            props => props,
        },
    )
    .without_ssr())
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

    #[derive(Serialize, TS)]
    struct PickerProps {
        zoom: u8,
    }

    struct Picker;

    impl CustomField for Picker {
        const COMPONENT: &'static str = "MapPicker";
        type Props = PickerProps;
    }

    impl CustomColumn for Picker {
        const COMPONENT: &'static str = "MapPreview";
        type Props = PickerProps;
    }

    impl CustomEntry for Picker {
        const COMPONENT: &'static str = "MapPreview";
        type Props = PickerProps;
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
    #[should_panic(expected = "`COMPONENT` is empty")]
    fn a_custom_component_needs_a_name() {
        struct Nameless;
        impl CustomColumn for Nameless {
            const COMPONENT: &'static str = " ";
            type Props = ();
        }
        let _ = Nameless::new(Post::TITLE, ());
    }
}
