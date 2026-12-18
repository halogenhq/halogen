mod breadcrumbs;
mod changes;
mod form;
mod options;
mod record;
mod schema;
mod store;
mod sub_navigation;
mod table;

use std::any::{Any, TypeId};

use laravel::auth::Access;
use laravel::routing::Router;

pub(crate) use self::breadcrumbs::record_breadcrumbs;
pub(crate) use self::changes::changes;
pub(crate) use self::form::{MountedRecord, denial, mounted_record, object, unique_in};
pub use self::options::PageOptions;
pub use self::record::RecordPage;
pub(crate) use self::record::{AnyRecordPage, RecordFrame, Submitted};
pub use self::schema::Page;
pub(crate) use self::schema::{Registered, VERSION, authorize, authorize_submit};
pub use self::store::PageStore;
pub(crate) use self::sub_navigation::{
    ActivePage, SubPage, parse_record_page_path, record_page_path, relation_slug, sub_navigation, sub_navigation_badges,
};
pub use self::sub_navigation::{NestedResource, SubNavigation, SubNavigationPage, nested_problems};
pub use self::table::PageTable;
pub(crate) use self::table::TABLE;
use crate::PanelUser;
use crate::activity_log::timeline::Narrowing;
use crate::cluster::ClusterInfo;
use crate::form::{FileRules, FormSpec};
use crate::i18n::Label;
use crate::model_database::transaction_on;
use crate::navigation::{Badge, NavigationParent};
use crate::panel::AbilityList;
use crate::resource::BoxFuture;
use crate::schema::Icon;

/// A page of the panel: a schema [`Page`], a [`CustomPage`](crate::custom::CustomPage) or a
/// [`Dashboard`](crate::Dashboard), with its user, its path, its title and its sidebar item, which
/// every kind declares the same way. `#[halogen::page]` implements it for a schema page from its
/// arguments, and a custom page or a dashboard implements it beside its own trait:
///
/// ```ignore
/// impl PanelPage for AudienceDashboard {
///     type User = User;
///     const SLUG: &'static str = "audience";
///     const NAVIGATION_ICON: Option<Icon> = Some(Icon::ChartLine);
///
///     fn title() -> Label {
///         "Audience".into()
///     }
///
///     fn navigation_group() -> Option<Label> {
///         Some(Desk::Audience.into())
///     }
/// }
/// ```
///
/// The actions in a page's header ([`PageAction`](crate::action::PageAction)) know the page by it,
/// so that an action is the same type whichever kind of page shows it.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a page of the panel",
    label = "no `impl halogen::PanelPage` for this type",
    note = "add `#[halogen::page(..)]` to an `impl halogen::Page for {Self}` block, or implement `halogen::PanelPage` \
            for a custom page or a dashboard"
)]
pub trait PanelPage: Send + Sync + 'static {
    /// The panel's user model.
    type User: PanelUser;

    /// The page's path segment under the panel, such as `settings`. A dashboard's is empty for the
    /// panel's home page.
    const SLUG: &'static str;

    /// The [`Cluster`](crate::Cluster) that the page joins, as in `cluster = WebsiteCluster` on
    /// `#[halogen::page]` or `Some(ClusterInfo::of::<WebsiteCluster>())`: the page lives under the
    /// cluster's path, as `{panel}/website/settings`, starts its breadcrumbs with the cluster's and
    /// shows the cluster's sub-navigation rather than an item of the panel's navigation.
    const CLUSTER: Option<ClusterInfo> = None;

    /// The page's heading and the title of its browser tab: words, or a key of a
    /// [`Catalog`](crate::i18n::Catalog), which resolves in the request's locale. The panel refuses
    /// to boot a page at a slug without one. The home dashboard's, unless set, is the panel's own
    /// "Dashboard", translated.
    fn title() -> Label {
        Label::from("")
    }

    /// The label of its sidebar item, its title unless set.
    fn navigation_label() -> Label {
        Self::title()
    }

    /// The icon of its sidebar item, if any.
    const NAVIGATION_ICON: Option<Icon> = None;

    /// The [`NavigationGroup`](crate::NavigationGroup) of its item, such as
    /// `Some(Desk::Newsroom.into())`: a value of the host's type of groups, which
    /// [`HasLabel`](crate::HasLabel) names and turns into a label, matched by its key.
    fn navigation_group() -> Option<Label> {
        None
    }

    /// Its item's place in its group, lowest first.
    const NAVIGATION_SORT: Option<i32> = None;

    /// The resource or the page whose item its item nests under, such as
    /// `Some(NavigationParent::of::<PostResource>())`.
    const NAVIGATION_PARENT_ITEM: Option<NavigationParent> = None;

    /// The icon in place of its item's icon while the page is open.
    const NAVIGATION_ACTIVE_ICON: Option<Icon> = None;

    /// Whether the sidebar has an item for the page. The home dashboard is the panel's own Dashboard
    /// item.
    const SHOULD_REGISTER_NAVIGATION: bool = true;
}

pub(crate) struct Navigation {
    pub label: Label,
    pub icon: Option<Icon>,
    pub group: Option<Label>,
    pub sort: Option<i32>,
    pub parent: Option<NavigationParent>,
    pub active_icon: Option<Icon>,
}

pub(crate) fn navigation<P: PanelPage>() -> Option<Navigation> {
    P::SHOULD_REGISTER_NAVIGATION.then(|| Navigation {
        label: P::navigation_label(),
        icon: P::NAVIGATION_ICON,
        group: P::navigation_group(),
        sort: P::NAVIGATION_SORT,
        parent: P::NAVIGATION_PARENT_ITEM,
        active_icon: P::NAVIGATION_ACTIVE_ICON,
    })
}

pub(crate) fn transaction<'a, T: Send + 'a>(enabled: bool, write: BoxFuture<'a, T>) -> BoxFuture<'a, T> {
    if !enabled {
        return write;
    }
    Box::pin(async move { transaction_on(&laravel::db::default_connection()?, write).await })
}

pub(crate) trait AnyPage<U>: Send + Sync + 'static {
    fn page_type(&self) -> TypeId;

    fn as_any(&self) -> &dyn Any;

    fn slug(&self) -> &str;

    fn navigation(&self) -> Option<Navigation>;

    fn navigation_badge<'a>(&'a self, user: &'a U) -> Option<BoxFuture<'a, Option<Badge>>>;

    fn can_access<'a>(&'a self, user: &'a U) -> BoxFuture<'a, bool>;

    fn authorize<'a>(&'a self, user: &'a U) -> BoxFuture<'a, Access>;

    fn ability(&self) -> Option<crate::PolicyAbility> {
        None
    }

    // What the page checks: the method that lets a user open it, and its actions' and its form's abilities.
    fn abilities<'p>(&'p self, list: &mut AbilityList<'p, U>)
    where
        U: Send + Sync + 'static,
    {
        list.user(self.ability(), None, move |user| self.can_access(user));
    }

    fn has_discussions(&self) -> bool {
        false
    }

    fn can_moderate_discussion<'a>(&'a self, user: &'a U) -> BoxFuture<'a, bool> {
        let _ = user;
        Box::pin(async { Ok(false) })
    }

    // Whether the activity log keeps the saves of the page's form and the runs of its header actions. The Activity page
    // shows them under `title`, with the fields that `narrowing` leaves the viewer.
    fn has_activity_log(&self) -> bool {
        true
    }

    fn has_submit(&self) -> bool {
        false
    }

    fn title(&self) -> String {
        String::new()
    }

    // Each header action's name and label.
    fn action_labels(&self) -> Vec<(String, String)> {
        Vec::new()
    }

    fn narrowing<'a>(&'a self, user: &'a U) -> BoxFuture<'a, Narrowing> {
        let _ = user;
        Box::pin(async { Ok(Narrowing::of_actions(self.title(), self.action_labels())) })
    }

    fn header_actions(&self) -> &dyn Any;

    // The names of its header actions that run on the queue, which the panel's database notifications run.
    fn queued_actions(&self) -> Vec<String> {
        Vec::new()
    }

    // A queued run's job runs the header action by its name, as the request that queued it would have.
    fn run_header_action<'a>(
        &'a self,
        user: &'a U,
        action: &'a str,
        input: serde_json::Map<String, serde_json::Value>,
        transactions: bool,
    ) -> BoxFuture<'a, crate::ActionResult>;

    // The user must be allowed to open the page, run the action and change the field: a `403` otherwise.
    fn upload_rules<'a>(&'a self, user: &'a U, action: Option<&'a str>, path: &'a str) -> BoxFuture<'a, FileRules>;

    fn related_models(&self) -> Vec<(&'static str, TypeId)> {
        Vec::new()
    }

    // The forms of the header actions' modals, by the action's name.
    fn modal_forms(&self) -> Vec<(&str, &FormSpec)> {
        Vec::new()
    }

    fn table_model(&self) -> Option<TypeId> {
        None
    }

    fn cluster(&self) -> Option<ClusterInfo> {
        None
    }

    fn as_cluster(&self) -> Option<ClusterInfo> {
        None
    }

    fn requires_tenant_subscription(&self) -> Option<bool> {
        None
    }

    fn routes(&self, route: &mut Router);
}

#[cfg(test)]
mod tests {
    use std::future::Future;
    use std::sync::LazyLock;

    use super::*;
    use crate::custom::{CustomPage, RegisteredPage};
    use crate::dashboard::{Dashboard, RegisteredDashboard};
    use crate::form::Form;
    use crate::i18n::{Catalog, Messages};
    use crate::testing::FixtureUser as User;
    use crate::widgets::Widgets;
    use crate::{Admin, Cluster};

    #[test]
    fn a_write_without_transactions_runs_alone_outside_any_application() {
        let write: BoxFuture<'_, i32> = Box::pin(async { Ok(7) });
        let mut context = std::task::Context::from_waker(std::task::Waker::noop());
        let ran = match std::pin::pin!(transaction(false, write)).poll(&mut context) {
            std::task::Poll::Ready(ran) => ran,
            std::task::Poll::Pending => panic!("the write is ready at once"),
        };
        assert_eq!(ran.unwrap(), 7);
    }

    struct Events;

    impl From<Events> for Label {
        fn from(_: Events) -> Self {
            "Events".into()
        }
    }

    struct Agenda;

    macro_rules! calendar_item {
        ($slug:literal) => {
            type User = User;
            const SLUG: &'static str = $slug;
            const NAVIGATION_ICON: Option<Icon> = Some(Icon::Calendar);
            const NAVIGATION_SORT: Option<i32> = Some(3);
            const NAVIGATION_PARENT_ITEM: Option<NavigationParent> = Some(NavigationParent::of::<Agenda>());
            const NAVIGATION_ACTIVE_ICON: Option<Icon> = Some(Icon::CalendarCheck);

            fn title() -> Label {
                "Calendar".into()
            }

            fn navigation_group() -> Option<Label> {
                Some(Events.into())
            }
        };
    }

    struct Schedule;

    impl PanelPage for Schedule {
        calendar_item!("schedule");
    }

    impl Page for Schedule {
        type Data = ();

        async fn authorize(_user: &User) -> laravel::Result<Access> {
            Ok(Access::allow())
        }

        fn components(form: Form<()>) -> Form<()> {
            form
        }
    }

    struct Calendar;

    impl PanelPage for Calendar {
        calendar_item!("calendar");
    }

    impl CustomPage for Calendar {
        type Props = ();
        type Query = ();

        const COMPONENT: &'static str = "Calendar";

        async fn authorize(_user: &User) -> laravel::Result<Access> {
            Ok(Access::allow())
        }

        async fn props(_user: &User, _query: ()) -> laravel::Result<()> {
            Ok(())
        }
    }

    struct Meetups;

    impl PanelPage for Meetups {
        calendar_item!("meetups");
    }

    impl Dashboard for Meetups {
        type Filters = ();

        fn widgets(widgets: Widgets<User>) -> Widgets<User> {
            widgets
        }
    }

    struct Home;

    impl PanelPage for Home {
        calendar_item!("");
    }

    impl Dashboard for Home {
        type Filters = ();

        fn widgets(widgets: Widgets<User>) -> Widgets<User> {
            widgets
        }
    }

    struct Hidden;

    impl PanelPage for Hidden {
        type User = User;
        const SLUG: &'static str = "hidden";
        const SHOULD_REGISTER_NAVIGATION: bool = false;
    }

    fn shown(navigation: Option<Navigation>) -> Option<[String; 6]> {
        navigation.map(|navigation| {
            [
                navigation.label.text(),
                format!("{:?}", navigation.icon),
                format!("{:?}", navigation.group.as_ref().map(Label::text)),
                format!("{:?}", navigation.sort),
                format!("{:?}", navigation.parent),
                format!("{:?}", navigation.active_icon),
            ]
        })
    }

    #[test]
    fn every_kind_of_page_reads_one_set_of_navigation_constants() {
        let schedule = shown(navigation::<Schedule>());
        assert_eq!(
            schedule,
            Some([
                "Calendar".to_owned(),
                format!("{:?}", Some(Icon::Calendar)),
                "Some(\"Events\")".to_owned(),
                "Some(3)".to_owned(),
                "Some(NavigationParent(\"Agenda\"))".to_owned(),
                format!("{:?}", Some(Icon::CalendarCheck)),
            ])
        );
        assert_eq!(shown(navigation::<Calendar>()), schedule);
        assert_eq!(shown(navigation::<Meetups>()), schedule);

        let registered: [Box<dyn AnyPage<User>>; 3] = [
            Box::new(Registered::<Schedule>::new::<Admin>(PageOptions::new())),
            Box::new(RegisteredPage::<Calendar>::new::<Admin>(PageOptions::new())),
            Box::new(RegisteredDashboard::<Meetups>::new::<Admin>()),
        ];
        for page in &registered {
            assert_eq!(shown(page.navigation()), schedule, "{}", page.slug());
        }

        assert!(RegisteredDashboard::<Home>::new::<Admin>().navigation().is_none());
        assert!(navigation::<Hidden>().is_none());
    }

    #[derive(Clone, Copy)]
    enum Forge {
        Website,
    }

    impl Catalog for Forge {
        const KEYS: &'static [Self] = &[Self::Website];
        const LOCALES: &'static [(&'static str, &'static str)] = &[("en", r#"{ "website": "Website" }"#)];

        fn key(self) -> &'static str {
            "website"
        }

        fn messages() -> &'static Messages {
            static MESSAGES: LazyLock<Messages> = LazyLock::new(|| Messages::new(Forge::LOCALES));
            &MESSAGES
        }
    }

    struct Settings;

    impl PanelPage for Settings {
        type User = User;
        const SLUG: &'static str = "settings";

        fn title() -> Label {
            Forge::Website.into()
        }
    }

    struct WebsiteCluster;

    impl Cluster for WebsiteCluster {
        const SLUG: &'static str = "website";

        fn title() -> Label {
            Forge::Website.into()
        }

        fn breadcrumb() -> Label {
            "Site".into()
        }
    }

    fn heading<P: PanelPage>() -> Label {
        P::title()
    }

    fn crumb<C: Cluster>() -> Label {
        C::breadcrumb()
    }

    #[test]
    fn titles_and_labels_are_labels() {
        assert_eq!(heading::<Settings>().text(), "Website");
        assert_eq!(<Settings as PanelPage>::navigation_label().text(), "Website");
        assert_eq!(heading::<Hidden>().text(), "");
        assert_eq!(crumb::<WebsiteCluster>().text(), "Site");
        assert_eq!(<WebsiteCluster as Cluster>::navigation_label().text(), "Website");
    }
}
