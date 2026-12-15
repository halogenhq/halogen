//! The tests of the navigation that a panel declares and a request shows.

use std::any::TypeId;

use super::build::{Entry, group};
use super::*;
use crate::Panel;
use crate::schema::Color;

#[derive(Clone, Copy)]
enum Desk {
    Shop,
    Empty,
    Blog,
    Settings,
}

impl From<Desk> for Label {
    fn from(desk: Desk) -> Self {
        match desk {
            Desk::Shop => "Shop",
            Desk::Empty => "Empty",
            Desk::Blog => "Blog",
            Desk::Settings => "Settings",
        }
        .into()
    }
}

fn entry(group: Option<Desk>, label: &str, sort: Option<i32>) -> Entry {
    Entry {
        group: group.map(Label::from),
        target: None,
        parent: None,
        item: schema::NavigationItem {
            label: label.into(),
            sort,
            ..schema::NavigationItem::default()
        },
    }
}

struct Posts;
struct Categories;
struct Tags;

/// The entry of the resource `T`, under the resource `P` when given.
fn typed<T: 'static>(group: Option<Desk>, label: &str, parent: Option<TypeId>) -> Entry {
    Entry {
        target: Some(TypeId::of::<T>()),
        parent,
        ..entry(group, label, None)
    }
}

#[test]
fn a_child_follows_under_its_parent_in_its_group() {
    let posts = Some(TypeId::of::<Posts>());
    let entries = vec![
        typed::<Categories>(Some(Desk::Blog), "Categories", posts),
        typed::<Posts>(Some(Desk::Blog), "Posts", None),
        typed::<Tags>(Some(Desk::Blog), "Tags", posts),
        entry(Some(Desk::Blog), "Comments", None),
    ];
    let groups = group(&[], entries);
    assert_eq!(labels(&groups), [(Some("Blog"), vec!["Posts", "Comments"])]);
    let children: Vec<_> = groups[0].items[0]
        .children
        .iter()
        .map(|item| item.label.as_str())
        .collect();
    assert_eq!(children, ["Categories", "Tags"], "the children keep their order");
}

#[test]
fn a_child_whose_parent_the_user_does_not_see_in_its_group_stays_in_its_place() {
    let posts = Some(TypeId::of::<Posts>());
    let hidden_parent = vec![typed::<Categories>(Some(Desk::Blog), "Categories", posts)];
    assert_eq!(labels(&group(&[], hidden_parent)), [(Some("Blog"), vec!["Categories"])]);
    let elsewhere = vec![
        typed::<Posts>(Some(Desk::Blog), "Posts", None),
        typed::<Categories>(Some(Desk::Shop), "Categories", posts),
    ];
    let groups = group(&[], elsewhere);
    assert_eq!(
        labels(&groups),
        [(Some("Blog"), vec!["Posts"]), (Some("Shop"), vec!["Categories"])]
    );
    assert!(groups[0].items[0].children.is_empty());
}

#[test]
fn the_user_menu_and_the_bell_follow_the_navigation_and_the_topbar() {
    let configured = Shell::default();
    assert_eq!(configured.user_menu_position(), UserMenuPosition::Topbar);
    let footed = Shell {
        user_menu_position: UserMenuPosition::Sidebar,
        ..Shell::default()
    };
    assert_eq!(footed.user_menu_position(), UserMenuPosition::Sidebar);
    assert_eq!(
        configured.bell_position(DatabaseNotificationsPosition::Topbar),
        DatabaseNotificationsPosition::Topbar
    );
    let top = Shell {
        top_navigation: true,
        ..Shell::default()
    };
    assert_eq!(top.user_menu_position(), UserMenuPosition::Topbar);
    let bare = Shell {
        without_navigation: true,
        ..Shell::default()
    };
    assert_eq!(
        bare.bell_position(DatabaseNotificationsPosition::Sidebar),
        DatabaseNotificationsPosition::Topbar
    );
    let without_topbar = Shell {
        without_topbar: true,
        user_menu_position: UserMenuPosition::Topbar,
        ..Shell::default()
    };
    assert_eq!(without_topbar.user_menu_position(), UserMenuPosition::Sidebar);
    assert_eq!(
        without_topbar.bell_position(DatabaseNotificationsPosition::Topbar),
        DatabaseNotificationsPosition::Sidebar
    );
}

#[test]
fn a_shell_whose_parts_leave_each_other_no_room_is_a_problem() {
    assert!(Shell::default().problems().is_empty());
    let shell = |top_navigation, without_navigation, without_topbar| Shell {
        top_navigation,
        without_navigation,
        without_topbar,
        ..Shell::default()
    };
    assert_eq!(shell(true, false, true).problems().len(), 1);
    assert_eq!(shell(true, true, false).problems().len(), 1);
    assert_eq!(shell(false, true, true).problems().len(), 1);
    assert!(shell(false, false, true).problems().is_empty());
}

#[derive(Clone, serde::Serialize)]
struct User;

impl laravel::auth::Authenticatable for User {
    type Id = i64;

    fn auth_id(&self) -> i64 {
        1
    }

    fn auth_password(&self) -> Option<&laravel::hash::PasswordHash> {
        None
    }

    fn remember_token(&self) -> Option<&str> {
        None
    }
}

#[test]
fn an_item_under_a_parent_that_the_panel_does_not_register_is_a_problem() {
    let panel = Panel::new(crate::any_user::<User>)
        .navigation_item(NavigationItem::new("Reports").url("/reports").parent_item::<Posts>());
    let problems = problems(&panel);
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(problems[0].contains("`Posts`, isn't a resource or a page that the panel registers"));
}

#[test]
fn an_activity_item_needs_the_page_and_no_other_activity_item() {
    let panel = Panel::new(crate::any_user::<User>).navigation_item(NavigationItem::activity());
    let found = problems(&panel);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].contains("which the panel doesn't have: open it with `activity_log_page`"));
    let twice = Panel::new(crate::any_user::<User>)
        .navigation_item(NavigationItem::activity())
        .navigation_item(NavigationItem::activity());
    assert!(
        problems(&twice)
            .iter()
            .any(|problem| problem == "two navigation items lead to the Activity page: keep one")
    );
}

#[test]
fn a_builder_group_added_twice_keeps_its_first_settings_and_both_items() {
    let builder = NavigationBuilder::<User>::new()
        .group(
            NavigationGroup::new(Desk::Blog).icon(Icon::Newspaper),
            [NavigationItem::new("Posts").url("/admin/posts")],
        )
        .items([NavigationItem::new("Home").url("/").group(Desk::Shop)])
        .group(
            NavigationGroup::new(Desk::Blog),
            [NavigationItem::new("Tags").url("/admin/tags")],
        );
    assert_eq!(builder.groups.len(), 1);
    assert_eq!(builder.groups[0].icon, Some(Icon::Newspaper));
    let groups: Vec<_> = builder
        .items
        .iter()
        .map(|(group, _)| group.as_ref().map(Label::text))
        .collect();
    assert_eq!(groups, [Some("Blog".to_owned()), None, Some("Blog".to_owned())]);
}

#[test]
fn groups_of_the_same_words_are_one() {
    let declared = [NavigationGroup::new("Blog").icon(Icon::Newspaper)];
    let entries = vec![
        entry(Some(Desk::Blog), "Posts", None),
        Entry {
            group: Some(String::from("Blog").into()),
            ..entry(None, "Tags", None)
        },
    ];
    let groups = group(&declared, entries);
    assert_eq!(labels(&groups), [(Some("Blog"), vec!["Posts", "Tags"])]);
    assert_eq!(groups[0].icon, Some(Icon::Newspaper));
}

fn labels(groups: &[schema::NavigationGroup]) -> Vec<(Option<&str>, Vec<&str>)> {
    groups
        .iter()
        .map(|group| {
            let items = group.items.iter().map(|item| item.label.as_str()).collect();
            (group.label.as_deref(), items)
        })
        .collect()
}

#[test]
fn ungrouped_items_lead_then_the_declared_groups_then_the_others() {
    let declared = [
        NavigationGroup::new(Desk::Shop).icon(Icon::ShoppingCart).collapsible(),
        NavigationGroup::new(Desk::Empty),
        NavigationGroup::new(Desk::Blog).collapsed(),
    ];
    let entries = vec![
        entry(Some(Desk::Settings), "Roles", None),
        entry(Some(Desk::Blog), "Posts", None),
        entry(None, "Users", None),
        entry(Some(Desk::Shop), "Orders", None),
    ];
    let groups = group(&declared, entries);
    assert_eq!(
        labels(&groups),
        [
            (None, vec!["Users"]),
            (Some("Shop"), vec!["Orders"]),
            (Some("Blog"), vec!["Posts"]),
            (Some("Settings"), vec!["Roles"]),
        ]
    );
    assert_eq!(groups[1].icon, Some(Icon::ShoppingCart));
    assert!(groups[1].collapsible && !groups[1].collapsed);
    assert!(
        groups[2].collapsible && groups[2].collapsed,
        "a collapsed group is collapsible"
    );
    assert!(!groups[3].collapsible);
}

#[test]
fn sorted_items_come_first_lowest_first() {
    let entries = vec![
        entry(None, "Tags", None),
        entry(None, "Comments", Some(3)),
        entry(None, "Posts", Some(1)),
        entry(None, "Users", None),
    ];
    assert_eq!(
        labels(&group(&[], entries)),
        [(None, vec!["Posts", "Comments", "Tags", "Users"])]
    );
}

#[test]
fn the_sidebar_collapses_to_its_icons_unless_set() {
    let collapsed = Sidebar::new().width("18rem").collapsed_width("4rem").to_schema(true);
    assert_eq!(collapsed.collapsible, SidebarCollapsible::Icon);
    assert_eq!(
        (collapsed.width.as_deref(), collapsed.collapsed_width.as_deref()),
        (Some("18rem"), Some("4rem"))
    );
    assert!(collapsed.is_collapsed);
    assert_eq!(
        Sidebar::new().fully_collapsible().to_schema(false).collapsible,
        SidebarCollapsible::Offcanvas
    );
    let fixed = Sidebar::new().without_collapsing().to_schema(true);
    assert!(!fixed.is_collapsed, "a sidebar that never collapses ignores the cookie");
}

#[test]
fn the_sidebar_opens_over_the_page_below_the_renderers_breakpoint_unless_set() {
    assert_eq!(Sidebar::new().to_schema(false).breakpoint, None);
    assert_eq!(
        Sidebar::new().breakpoint(ScreenSize::Md).to_schema(false).breakpoint,
        Some(ScreenSize::Md)
    );
}

#[test]
#[should_panic(expected = "`18rem;}` isn't a CSS length")]
fn a_width_cannot_end_the_rule() {
    let _ = Sidebar::new().width("18rem;}");
}

#[test]
fn a_badge_carries_its_tooltip() {
    let Badge(badge) = Badge::new(3).color(Color::Info).tooltip("Meetups this week");
    assert_eq!(badge.label, "3");
    assert_eq!(badge.tooltip.as_deref(), Some("Meetups this week"));
}

struct Website;

impl crate::Cluster for Website {
    const SLUG: &'static str = "website";

    fn title() -> crate::i18n::Label {
        "Website".into()
    }
}

/// A custom page of the Blog group that every user opens, whose item nests under the item of the
/// `parent` that it declares, with its icon while active, and which joins the `cluster` that it names.
macro_rules! page {
    ($name:ident, $slug:literal $(, parent = $parent:ty)? $(, cluster = $cluster:ty)?) => {
        struct $name;

        impl crate::PanelPage for $name {
            type User = User;

            const SLUG: &'static str = $slug;
            $(
                const NAVIGATION_ACTIVE_ICON: Option<Icon> = Some(Icon::CalendarCheck);
                const NAVIGATION_PARENT_ITEM: Option<NavigationParent> = Some(NavigationParent::of::<$parent>());
            )?
            $(const CLUSTER: Option<crate::cluster::ClusterInfo> =
                Some(crate::cluster::ClusterInfo::of::<$cluster>());)?

            fn title() -> crate::i18n::Label {
                stringify!($name).into()
            }

            fn navigation_group() -> Option<Label> {
                Some(Desk::Blog.into())
            }
        }

        impl crate::custom::CustomPage for $name {
            type Props = ();
            type Query = ();

            const COMPONENT: &'static str = "Page";

            async fn authorize(_user: &User) -> laravel::Result<laravel::auth::Access> {
                Ok(laravel::auth::Access::allow())
            }

            async fn props(_user: &User, _query: ()) -> laravel::Result<()> {
                Ok(())
            }
        }
    };
}

page!(Calendar, "calendar");
page!(Agenda, "agenda", parent = Calendar);
page!(Venues, "venues", parent = Agenda);
page!(Itself, "itself", parent = Itself);
page!(Orphan, "orphan", parent = Posts);
page!(Domains, "domains", cluster = Website);
page!(Redirects, "redirects", parent = Calendar, cluster = Website);
page!(Hosting, "hosting", parent = Domains);

/// A page that no user opens.
struct Archive;

impl crate::PanelPage for Archive {
    type User = User;
    const SLUG: &'static str = "archive";

    fn title() -> crate::i18n::Label {
        "Archive".into()
    }
}

impl crate::custom::CustomPage for Archive {
    type Props = ();
    type Query = ();

    const COMPONENT: &'static str = "Page";

    async fn authorize(_user: &User) -> laravel::Result<laravel::auth::Access> {
        Ok(laravel::auth::Access::deny("Closed."))
    }

    async fn props(_user: &User, _query: ()) -> laravel::Result<()> {
        Ok(())
    }
}

fn calendar() -> Panel<User> {
    Panel::new(crate::any_user::<User>)
        .custom_page::<Calendar>()
        .custom_page::<Agenda>()
}

#[tokio::test]
async fn a_page_nests_under_the_parent_that_it_declares_with_its_icon_while_active() {
    let groups = navigation(&calendar(), Some(&User)).await.unwrap();
    assert_eq!(labels(&groups), [(Some("Blog"), vec!["Calendar"])]);
    let agenda = &groups[0].items[0].children[0];
    assert_eq!(agenda.label, "Agenda");
    assert_eq!(agenda.active_icon, Some(Icon::CalendarCheck));
    assert!(problems(&calendar()).is_empty(), "{:?}", problems(&calendar()));
}

#[tokio::test]
async fn the_panels_item_keeps_what_the_page_declares_unless_it_sets_its_own() {
    let kept = calendar().navigation_item(NavigationItem::page::<Agenda>().sort(1));
    let groups = navigation(&kept, Some(&User)).await.unwrap();
    assert_eq!(groups[0].items[0].children[0].label, "Agenda");
    assert_eq!(groups[0].items[0].children[0].active_icon, Some(Icon::CalendarCheck));

    let own = calendar().navigation_item(
        NavigationItem::page::<Agenda>()
            .parent_item::<Agenda>()
            .active_icon(Icon::Calendar),
    );
    assert!(
        problems(&own)
            .iter()
            .any(|problem| problem == "the navigation item `Agenda` is its own parent"),
        "the item's parent replaces the declared one: {:?}",
        problems(&own)
    );
    let replaced = calendar().navigation_item(NavigationItem::page::<Agenda>().active_icon(Icon::Calendar));
    let groups = navigation(&replaced, Some(&User)).await.unwrap();
    assert_eq!(groups[0].items[0].children[0].active_icon, Some(Icon::Calendar));
}

#[test]
fn a_declared_parent_that_the_item_cannot_nest_under_is_a_problem() {
    let cases: [(Panel<User>, &str); 7] = [
        (
            calendar().custom_page::<Venues>(),
            "the parent of the navigation item `venues`, `Agenda`, is itself under another item: the navigation \
             nests one level",
        ),
        (
            calendar().custom_page::<Itself>(),
            "the navigation item `itself` is its own parent",
        ),
        (
            calendar().custom_page::<Orphan>(),
            "the parent of the navigation item `orphan`, `Posts`, isn't a resource or a page that the panel registers",
        ),
        (
            calendar().navigation_item(NavigationItem::page::<Agenda>().group(Desk::Shop)),
            "the navigation item `agenda` is in another group than its parent `Calendar`: put it in its parent's \
             group",
        ),
        (
            calendar().custom_page::<Redirects>(),
            "the navigation item `website/redirects` joins the cluster `Website`, whose sub-navigation doesn't nest: \
             leave out its parent `Calendar`",
        ),
        (
            calendar().custom_page::<Domains>().custom_page::<Hosting>(),
            "the parent of the navigation item `hosting`, `Domains`, joins the cluster `Website` and shows in its \
             sub-navigation: nest the item under another",
        ),
        (
            calendar()
                .custom_page::<Domains>()
                .navigation_item(NavigationItem::page::<Domains>()),
            "a navigation item names `Domains`, which joins the cluster `Website` and shows in its sub-navigation: \
             name the cluster with `NavigationItem::cluster::<Website>()`",
        ),
    ];
    for (panel, expected) in cases {
        let found = problems(&panel);
        assert!(found.iter().any(|problem| problem == expected), "{expected}: {found:?}");
    }
}

#[test]
fn a_cluster_members_active_icon_is_a_problem() {
    let found = problems(&calendar().custom_page::<Redirects>());
    let expected = "the navigation item `website/redirects` joins the cluster `Website`, whose sub-navigation keeps \
                    its items' icons: leave out its active icon";
    assert!(found.iter().any(|problem| problem == expected), "{found:?}");
}

#[test]
fn a_clusters_item_needs_a_member() {
    let empty = calendar().navigation_item(NavigationItem::cluster::<Website>());
    assert!(
        problems(&empty).contains(
            &"a navigation item names the cluster `Website`, which none of the panel's resources and pages joins: \
              add one with `cluster = Website`"
                .to_owned()
        ),
        "{:?}",
        problems(&empty)
    );
    let joined = calendar()
        .custom_page::<Domains>()
        .navigation_item(NavigationItem::cluster::<Website>());
    assert!(problems(&joined).is_empty(), "{:?}", problems(&joined));
}

#[tokio::test]
async fn an_items_own_badge_shows_only_with_its_item() {
    let panel = calendar()
        .custom_page::<Archive>()
        .navigation_item(NavigationItem::page::<Calendar>().badge_with(|_: User| async { Ok(Some(Badge::new(2))) }))
        .navigation_item(NavigationItem::page::<Archive>().badge_with(|_: User| async { Ok(Some(Badge::new(5))) }));
    let badges = super::badges::badges(&panel, &User).await.unwrap();
    let labels: Vec<_> = badges.values().map(|badge| badge.label.as_str()).collect();
    assert_eq!(
        labels,
        ["2"],
        "the Archive page that the user may not open keeps its badge: {badges:?}"
    );
}

fn application() -> laravel::Application {
    laravel::Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .create()
}

/// A resource's item in a catalog's group, beside the group that the panel declares with its icon.
fn catalog_group(group: Option<Label>) -> Entry {
    Entry {
        group,
        ..entry(None, "Posts", None)
    }
}

#[laravel::test(app = application)]
fn a_catalogs_group_is_one_group_in_every_locale(_app: laravel::Application) {
    crate::i18n::set_locale("vi");
    let declared = [NavigationGroup::new(crate::i18n::TestCatalog::Calendar).icon(Icon::Calendar)];
    let groups = group(
        &declared,
        vec![catalog_group(Some(crate::i18n::TestCatalog::Calendar.into()))],
    );
    assert_eq!(labels(&groups), [(Some("Lịch"), vec!["Posts"])]);
    assert_eq!(groups[0].icon, Some(Icon::Calendar));
    let undeclared = group(
        &[],
        vec![catalog_group(Some(crate::i18n::TestCatalog::Calendar.into()))],
    );
    assert_eq!(
        labels(&undeclared),
        [(Some("Lịch"), vec!["Posts"])],
        "a group that the panel doesn't declare is headed in the request's locale too"
    );
    let words = group(&declared, vec![catalog_group(Some("Calendar".into()))]);
    assert_eq!(
        labels(&words),
        [(Some("Calendar"), vec!["Posts"])],
        "words that read as a key's message are another group"
    );
}
