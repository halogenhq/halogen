//! The navigation of a request: the visible entries of the resources, pages and items, grouped and
//! nested under their parents, and the problems that fail the panel's boot.

use std::any::TypeId;
use std::hash::{BuildHasher, DefaultHasher, Hash, Hasher, RandomState};
use std::sync::LazyLock;

use serde_json::Value;

use super::items::{NavigationItem, NavigationParent, Registered, Target};
use super::{NavigationBuilder, NavigationGroup};
use crate::Resource;
use crate::cluster::ClusterInfo;
use crate::http::PanelUser;
use crate::i18n::Label;
use crate::page::AnyPage;
use crate::panel::AnyPanel;
use crate::resource::BoxAbility;
use crate::schema::{self, Icon};

/// The path of the panel's Activity page under the panel, or under its tenant.
pub(super) const ACTIVITY_PATH: &str = "/activity";

/// What tells this run of the application from the others, so that a deploy, which may change
/// which items a user sees, sends each user's sidebar and user menu again.
static RUN: LazyLock<u64> = LazyLock::new(|| RandomState::new().hash_one("halogen.navigation"));

/// The key under which the browser keeps the sidebar and the user menu of the user whose
/// `attributes` these are, as `once` props, so that a visit from a page that has them computes
/// neither. It changes with the user and any of their attributes, such as their role, with the
/// tenant whose segment the URL names, whose pages the items lead to, with the locale, the panel's
/// messages and the application's run, and the browser then asks for both again.
pub(crate) fn key<U>(panel: &AnyPanel<U>, attributes: &Value, tenant: Option<&str>, locale: &str) -> String {
    let mut hasher = DefaultHasher::new();
    (
        panel.channel_path(),
        attributes.to_string(),
        tenant,
        locale,
        panel.localization.translator.version(),
        *RUN,
    )
        .hash(&mut hasher);
    format!("{:016x}", hasher.finish())
}

/// Whether `ability`, an item's visibility, allows `user`, or a guest when `user` is `None`: an item
/// without one shows to everyone.
pub(super) async fn is_visible<U: PanelUser>(
    ability: Option<&BoxAbility<U>>,
    user: Option<&U>,
) -> laravel::Result<bool> {
    Ok(match ability {
        Some(ability) => ability.check_viewer(user).await?.allowed(),
        None => true,
    })
}

/// An item of the navigation before it joins its group and its parent.
pub(super) struct Entry {
    pub(super) group: Option<Label>,
    /// The resource or the page whose item it is, which a child names as its parent.
    pub(super) target: Option<TypeId>,
    pub(super) parent: Option<TypeId>,
    pub(super) item: schema::NavigationItem,
}

/// A resource or a page that the panel registers.
pub(super) enum Found<'a, U> {
    Resource(&'a dyn Resource<U>),
    Page(&'a dyn AnyPage<U>),
}

/// The resource or the page of the type `id`, when the panel registers it.
pub(super) fn find<U: 'static>(panel: &AnyPanel<U>, id: TypeId) -> Option<Found<'_, U>> {
    if let Some(slug) = panel.resource_slugs.get(&id) {
        return panel
            .resources
            .iter()
            .find(|resource| resource.identity().slug() == slug)
            .map(|resource| Found::Resource(&**resource));
    }
    panel
        .pages
        .iter()
        .find(|page| page.page_type() == id)
        .map(|page| Found::Page(&**page))
}

/// The panel's item that stands for the resource or the page of the type `id`, in place of the one
/// that it adds itself.
pub(super) fn own_item<U>(panel: &AnyPanel<U>, id: TypeId) -> Option<&NavigationItem<U>> {
    panel
        .navigation
        .items
        .iter()
        .find(|item| item.registered().is_some_and(|registered| registered.id == id))
}

/// The type of the resource `resource`.
pub(super) fn resource_type<U>(panel: &AnyPanel<U>, resource: &dyn Resource<U>) -> Option<TypeId> {
    panel
        .resource_slugs
        .iter()
        .find(|(_, slug)| *slug == resource.identity().slug())
        .map(|(id, _)| *id)
}

/// The item of `resource`, whose type is `id`, as `user` or a guest sees it: `None` when its policy's
/// `view_any` hides it from them.
async fn resource_entry<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: Option<&U>,
    resource: &dyn Resource<U>,
    id: Option<TypeId>,
) -> laravel::Result<Option<Entry>> {
    if !resource.authorization().can_view_any(user).await? {
        return Ok(None);
    }
    let url = resource_url(panel, resource);
    Ok(Some(Entry {
        group: resource.navigation().navigation_group(),
        target: id,
        parent: resource
            .navigation()
            .navigation_parent_item()
            .map(|parent| parent.registered().id),
        item: schema::NavigationItem {
            label: resource.navigation().navigation_label(),
            active_pattern: format!("{url}*"),
            url,
            icon: resource.navigation().navigation_icon(),
            active_icon: resource.navigation().navigation_active_icon(),
            sort: resource.navigation().navigation_sort(),
            ..schema::NavigationItem::default()
        },
    }))
}

/// The item of `page` as `user` sees it: `None` when the page has no item, or its policy hides it
/// from them, and for a guest, whom pages are closed to. The profile has none, since it leads the
/// user menu instead, and neither have the tenant's profile and the page that registers a tenant,
/// which the tenant menu links to.
async fn page_entry<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: Option<&U>,
    page: &dyn AnyPage<U>,
) -> laravel::Result<Option<Entry>> {
    let Some(user) = user else {
        return Ok(None);
    };
    let shown = !panel.is_profile(page.page_type()) && !panel.tenancy.is_tenant_page(page.page_type());
    let Some(navigation) = page.navigation().filter(|_| shown) else {
        return Ok(None);
    };
    if !can_open(panel, user, page).await? {
        return Ok(None);
    }
    let url = page_url(panel, page);
    Ok(Some(Entry {
        group: navigation.group,
        target: Some(page.page_type()),
        parent: navigation.parent.map(|parent| parent.registered().id),
        item: schema::NavigationItem {
            label: navigation.label.text(),
            // A cluster's item is active on each of its members' pages.
            active_pattern: match page.as_cluster() {
                Some(_) => format!("{url}/*"),
                None => url.clone(),
            },
            url,
            icon: navigation.icon,
            active_icon: navigation.active_icon,
            sort: navigation.sort,
            ..schema::NavigationItem::default()
        },
    }))
}

/// Whether `user` may open `page`, and a cluster's own page when they may open one of its members.
pub(super) async fn can_open<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    page: &dyn AnyPage<U>,
) -> laravel::Result<bool> {
    match page.as_cluster() {
        Some(cluster) => Ok(!crate::cluster::sub_navigation(panel, user, cluster.slug, None)
            .await?
            .is_empty()),
        None => page.can_access(user).await,
    }
}

/// `item` as `user` or a guest sees it, over the item of the resource or the page that it stands
/// for: `None` when its `visible`, or the policy of its resource or page, hides it from them, and
/// for a guest when its URL is built for a user.
async fn item_entry<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: Option<&U>,
    item: &NavigationItem<U>,
) -> laravel::Result<Option<Entry>> {
    if (user.is_none() && matches!(item.target, Target::Callback(_)))
        || !is_visible(item.visible.as_ref(), user).await?
    {
        return Ok(None);
    }
    let entry = match item.registered() {
        None if item.is_activity() => activity_entry(panel, user).await?,
        Some(registered) => match find(panel, registered.id) {
            Some(Found::Resource(resource)) => resource_entry(panel, user, resource, Some(registered.id)).await?,
            Some(Found::Page(page)) => page_entry(panel, user, page).await?,
            None => return Err(laravel::Error::msg(unregistered(registered))),
        },
        None => {
            let url = item.url_for(panel, user)?;
            Some(Entry {
                group: None,
                target: None,
                parent: None,
                item: schema::NavigationItem {
                    label: item.label.text(),
                    // Exact, since a custom URL such as `/` would otherwise be the prefix of every page.
                    active_pattern: url.clone(),
                    url,
                    ..schema::NavigationItem::default()
                },
            })
        }
    };
    Ok(entry.map(|mut entry| {
        entry.group = item.group.clone().or(entry.group);
        entry.parent = item.parent.map(|parent| parent.id).or(entry.parent);
        entry.item.icon = item.icon.or(entry.item.icon);
        entry.item.active_icon = item.active_icon.or(entry.item.active_icon);
        entry.item.sort = item.sort.or(entry.item.sort);
        entry.item.open_url_in_new_tab = item.new_tab;
        entry
    }))
}

/// The navigation as `user` may see it, or a guest when `user` is `None`, empty in a panel
/// `without_navigation`, and in a panel with tenants on a page outside any tenant, whose items would
/// lead into none: the one that the panel's [`navigation_with`](Panel::navigation_with)
/// builds for a user, or else, and for a guest, the panel's own,
/// where the items of the resources and pages come in the panel's order, each in place of the item
/// that the panel adds for it, then the panel's other items. The items without a group lead, in a
/// group without a label, then the declared groups in their order, then any other group in the order
/// its first item comes. In each group, the items with a sort come first, lowest first, then the
/// others in that order, and each child follows under its parent. A group without an item the user
/// may see is left out.
pub(crate) async fn navigation<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: Option<&U>,
) -> laravel::Result<Vec<schema::NavigationGroup>> {
    if panel.navigation.shell.without_navigation || panel.is_outside_tenant() {
        return Ok(Vec::new());
    }
    if let (Some(build), Some(user)) = (&panel.navigation.builder, user) {
        let builder = build(NavigationBuilder::new(), user);
        let mut entries = Vec::new();
        for (group, item) in &builder.items {
            if let Some(mut entry) = item_entry(panel, Some(user), item).await? {
                entry.group = group.clone();
                entries.push(entry);
            }
        }
        return Ok(group(&builder.groups, entries));
    }
    let mut entries = Vec::new();
    // The members of a cluster show in its sub-navigation rather than here.
    for resource in panel
        .resources
        .iter()
        .filter(|resource| resource.identity().cluster().is_none())
    {
        let id = resource_type(panel, &**resource);
        let entry = match id.and_then(|id| own_item(panel, id)) {
            Some(item) => item_entry(panel, user, item).await?,
            None if resource.navigation().should_register_navigation() => {
                resource_entry(panel, user, &**resource, id).await?
            }
            None => None,
        };
        entries.extend(entry);
    }
    for page in panel.pages.iter().filter(|page| page.cluster().is_none()) {
        let entry = match own_item(panel, page.page_type()) {
            Some(item) => item_entry(panel, user, item).await?,
            None => page_entry(panel, user, &**page).await?,
        };
        entries.extend(entry);
    }
    for item in panel.navigation.items.iter().filter(|item| item.registered().is_none()) {
        entries.extend(item_entry(panel, user, item).await?);
    }
    if !panel.navigation.items.iter().any(NavigationItem::is_activity) {
        entries.extend(activity_entry(panel, user).await?);
    }
    Ok(group(&panel.navigation.groups, entries))
}

/// The resources whose records `user` may create, in the panel's order, each with the URL that
/// creates one: its create page, or a simple resource's list with its create modal open. A nested
/// resource, whose records are created under a parent record, and a resource without a create page
/// have none, and outside a tenant, whose resources the panel has none of, there are none.
pub(crate) async fn creatable_resources<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
) -> laravel::Result<Vec<schema::CreatableResource>> {
    let mut creatable = Vec::new();
    if panel.is_outside_tenant() {
        return Ok(creatable);
    }
    for resource in &panel.resources {
        let simple = resource.identity().is_simple();
        if resource.identity().parent_model().is_some()
            || !(simple || resource.authorization().has_create_page())
            || !resource.authorization().can_create(user).await?
        {
            continue;
        }
        let list = resource_url(panel, &**resource);
        creatable.push(schema::CreatableResource {
            model_label: resource.identity().labels().model_label.text(),
            url: match simple {
                true => format!("{list}?create=1"),
                false => format!("{list}/create"),
            },
        });
    }
    Ok(creatable)
}

/// Whether the panel has an Activity page that `user` may open, or a guest when `user` is `None`,
/// whom it is closed to.
pub(super) async fn can_open_activity<U: PanelUser>(panel: &AnyPanel<U>, user: Option<&U>) -> laravel::Result<bool> {
    let (Some(ability), Some(user)) = (
        panel.features.activity_log.as_ref().and_then(|log| log.page.as_ref()),
        user,
    ) else {
        return Ok(false);
    };
    Ok(ability.check(user).await?.allowed())
}

/// The item of the panel's Activity page, for the users whom its ability allows.
async fn activity_entry<U: PanelUser>(panel: &AnyPanel<U>, user: Option<&U>) -> laravel::Result<Option<Entry>> {
    if !can_open_activity(panel, user).await? {
        return Ok(None);
    }
    let url = activity_url(panel);
    Ok(Some(Entry {
        group: None,
        target: None,
        parent: None,
        item: schema::NavigationItem {
            label: panel.trans("activity.title", &[]),
            active_pattern: url.clone(),
            url,
            icon: Some(Icon::Activity),
            ..schema::NavigationItem::default()
        },
    }))
}

/// The groups of `entries`, headed in the request's locale: the group without a label, then the
/// `declared` groups, then any other group in the order its first item comes, each matched by its
/// label's key.
pub(super) fn group(declared: &[NavigationGroup], mut entries: Vec<Entry>) -> Vec<schema::NavigationGroup> {
    entries.sort_by_key(|entry| (entry.item.sort.is_none(), entry.item.sort));
    let mut keys: Vec<Option<Label>> = vec![None];
    let mut groups: Vec<schema::NavigationGroup> = vec![schema::NavigationGroup::default()];
    for group in declared {
        keys.push(Some(group.label.clone()));
        groups.push(schema::NavigationGroup {
            label: Some(group.label.text()),
            icon: group.icon,
            collapsible: group.collapsible,
            collapsed: group.collapsed,
            items: Vec::new(),
        });
    }
    for Entry { group, item, .. } in nest(entries) {
        let index = match keys.iter().position(|known| same_group(known.as_ref(), group.as_ref())) {
            Some(index) => index,
            None => {
                groups.push(schema::NavigationGroup {
                    label: group.as_ref().map(Label::text),
                    ..schema::NavigationGroup::default()
                });
                keys.push(group);
                groups.len() - 1
            }
        };
        groups[index].items.push(item);
    }
    groups.retain(|group| !group.items.is_empty());
    groups
}

/// Whether two items' groups are one: both without a group, or both with the same label's key.
fn same_group(group: Option<&Label>, other: Option<&Label>) -> bool {
    match (group, other) {
        (None, None) => true,
        (Some(group), Some(other)) => group.matches(other),
        _ => false,
    }
}

/// `entries` with each child moved under its parent's item, after the parent's other children: a
/// child whose parent the user doesn't see in the child's group stays in its place.
fn nest(entries: Vec<Entry>) -> Vec<Entry> {
    let parents: Vec<Option<usize>> = entries
        .iter()
        .map(|entry| {
            let parent = entry.parent?;
            entries.iter().position(|other| {
                other.parent.is_none()
                    && other.target == Some(parent)
                    && same_group(other.group.as_ref(), entry.group.as_ref())
            })
        })
        .collect();
    let mut nested: Vec<Option<Entry>> = entries.into_iter().map(Some).collect();
    for (index, parent) in parents.into_iter().enumerate() {
        let Some(parent) = parent else { continue };
        // A parent names no parent of its own, so it is never taken as a child.
        if let Some(child) = nested[index].take()
            && let Some(parent) = nested[parent].as_mut()
        {
            parent.item.children.push(child.item);
        }
    }
    nested.into_iter().flatten().collect()
}

/// What keeps the panel's navigation from showing as set: a shell whose parts leave each other no
/// room, an item that names a resource, a page or a cluster that the panel doesn't register, or a
/// member of a cluster, which shows in the cluster's sub-navigation, two items that name one, an
/// Activity item of a panel without the page, or beside another (see [`Panel::navigation_item`]),
/// a parent, which an item, a resource or a page names, that the item can't nest under (see
/// [`parent_problem`]), and a cluster member's active icon, which its sub-navigation doesn't show.
pub(crate) fn problems<U: 'static>(panel: &AnyPanel<U>) -> Vec<String> {
    let mut problems = panel.navigation.shell.problems();
    let items = &panel.navigation.items;
    let activity_items = items.iter().filter(|item| item.is_activity()).count();
    if activity_items > 0
        && panel
            .features
            .activity_log
            .as_ref()
            .is_none_or(|log| log.page.is_none())
    {
        problems.push(
            "the navigation item `NavigationItem::activity()` leads to the Activity page, which the panel doesn't \
             have: open it with `activity_log_page`"
                .to_owned(),
        );
    }
    if activity_items > 1 {
        problems.push("two navigation items lead to the Activity page: keep one".to_owned());
    }
    let mut children = Vec::new();
    for (index, item) in items.iter().enumerate() {
        if let Some(registered) = item.registered() {
            match find(panel, registered.id) {
                None => problems.push(unregistered(registered)),
                Some(found) => {
                    if let Some(cluster) = member_cluster(&found) {
                        problems.push(format!(
                            "a navigation item names `{}`, which joins the cluster `{}` and shows in its \
                             sub-navigation: name the cluster with `NavigationItem::cluster::<{}>()`",
                            registered.name,
                            cluster.name(),
                            cluster.name(),
                        ));
                    }
                }
            }
            if items[..index]
                .iter()
                .any(|other| other.registered() == Some(registered))
            {
                problems.push(format!("two navigation items name `{}`: keep one", registered.name));
            }
        }
        let Some(parent) = item.parent else {
            continue;
        };
        children.push(Child {
            name: match item.registered() {
                Some(registered) => registered.name.to_owned(),
                None if item.is_activity() => "NavigationItem::activity()".to_owned(),
                None => item.label.text(),
            },
            id: item.registered().map(|registered| registered.id),
            group: group_of(panel, Some(item)),
            parent,
            cluster: None,
        });
    }
    children.extend(declared_children(panel));
    for child in &children {
        problems.extend(parent_problem(panel, child));
    }
    let resources = panel
        .resources
        .iter()
        .filter(|resource| resource.navigation().navigation_active_icon().is_some())
        .filter_map(|resource| Some((resource.identity().slug().to_owned(), resource.identity().cluster()?)));
    let pages = panel
        .pages
        .iter()
        .filter(|page| {
            page.navigation()
                .is_some_and(|navigation| navigation.active_icon.is_some())
        })
        .filter_map(|page| Some((page.slug().to_owned(), page.cluster()?)));
    for (name, cluster) in resources.chain(pages) {
        problems.push(format!(
            "the navigation item `{name}` joins the cluster `{}`, whose sub-navigation keeps its items' icons: \
             leave out its active icon",
            cluster.name()
        ));
    }
    problems
}

/// An item of the navigation that nests under a parent, as the boot checks it.
struct Child {
    /// What names the item in a problem: its resource's or page's type, or its label.
    name: String,
    /// The type of the resource or the page that the item stands for, if any.
    id: Option<TypeId>,
    group: Option<Label>,
    parent: Registered,
    /// The cluster that the item's resource or page joins, whose sub-navigation doesn't nest.
    cluster: Option<ClusterInfo>,
}

/// The items of the resources and pages that declare the parent they nest under, as
/// `navigation_parent_item = PostResource` does, but those whose item in the panel names its own.
fn declared_children<U: 'static>(panel: &AnyPanel<U>) -> Vec<Child> {
    let overrides = |id: Option<TypeId>| {
        id.and_then(|id| own_item(panel, id))
            .is_some_and(|item| item.parent.is_some())
    };
    let mut children = Vec::new();
    for resource in &panel.resources {
        let id = resource_type(panel, &**resource);
        let Some(parent) = resource.navigation().navigation_parent_item() else {
            continue;
        };
        if !resource.navigation().should_register_navigation() || overrides(id) {
            continue;
        }
        children.push(Child {
            name: resource.identity().slug().to_owned(),
            id,
            group: id
                .and_then(|id| own_item(panel, id))
                .and_then(|item| item.group.clone())
                .or_else(|| resource.navigation().navigation_group()),
            parent: parent.registered(),
            cluster: resource.identity().cluster(),
        });
    }
    for page in &panel.pages {
        let id = Some(page.page_type());
        let Some(navigation) = page.navigation() else {
            continue;
        };
        let Some(parent) = navigation.parent else {
            continue;
        };
        if overrides(id) {
            continue;
        }
        children.push(Child {
            name: page.slug().to_owned(),
            id,
            group: id
                .and_then(|id| own_item(panel, id))
                .and_then(|item| item.group.clone())
                .or(navigation.group),
            parent: parent.registered(),
            cluster: page.cluster(),
        });
    }
    children
}

/// Why `child` can't nest under its parent, if it can't: the parent is the child itself, or isn't a
/// resource or a page that the panel registers, either of them joins a cluster, whose sub-navigation
/// doesn't nest, the parent is in another group than the child, or is itself under another, since the
/// navigation nests one level.
fn parent_problem<U: 'static>(panel: &AnyPanel<U>, child: &Child) -> Option<String> {
    let Child {
        name, parent, cluster, ..
    } = child;
    if child.id == Some(parent.id) {
        return Some(format!("the navigation item `{name}` is its own parent"));
    }
    let Some(found) = find(panel, parent.id) else {
        return Some(format!(
            "the parent of the navigation item `{name}`, `{}`, isn't a resource or a page that the panel registers",
            parent.name
        ));
    };
    if let Some(cluster) = cluster {
        return Some(format!(
            "the navigation item `{name}` joins the cluster `{}`, whose sub-navigation doesn't nest: leave out its \
             parent `{}`",
            cluster.name(),
            parent.name
        ));
    }
    if let Some(cluster) = member_cluster(&found) {
        return Some(format!(
            "the parent of the navigation item `{name}`, `{}`, joins the cluster `{}` and shows in its \
             sub-navigation: nest the item under another",
            parent.name,
            cluster.name()
        ));
    }
    let parent_group = group_of(panel, own_item(panel, parent.id)).or_else(|| found_group(&found));
    if !same_group(child.group.as_ref(), parent_group.as_ref()) {
        return Some(format!(
            "the navigation item `{name}` is in another group than its parent `{}`: put it in its parent's group",
            parent.name
        ));
    }
    if parent_of(panel, parent.id).is_some() {
        return Some(format!(
            "the parent of the navigation item `{name}`, `{}`, is itself under another item: the navigation nests \
             one level",
            parent.name
        ));
    }
    None
}

/// The parent that the item of the resource or the page of the type `id` nests under in the panel's
/// own navigation: its panel item's, or else the one that it declares.
fn parent_of<U: 'static>(panel: &AnyPanel<U>, id: TypeId) -> Option<Registered> {
    own_item(panel, id)
        .and_then(|item| item.parent)
        .or_else(|| match find(panel, id)? {
            Found::Resource(resource) => resource
                .navigation()
                .navigation_parent_item()
                .map(NavigationParent::registered),
            Found::Page(page) => page.navigation()?.parent.map(NavigationParent::registered),
        })
}

/// The cluster that a resource or a page joins, if any.
fn member_cluster<U: 'static>(found: &Found<'_, U>) -> Option<ClusterInfo> {
    match found {
        Found::Resource(resource) => resource.identity().cluster(),
        Found::Page(page) => page.cluster(),
    }
}

/// What a navigation item that names `registered` says when the panel doesn't register it: a cluster
/// that none of its resources and pages joins, or a resource or a page that it doesn't add.
fn unregistered(registered: Registered) -> String {
    match registered.is_cluster {
        true => format!(
            "a navigation item names the cluster `{}`, which none of the panel's resources and pages joins: add one \
             with `cluster = {}`",
            registered.name, registered.name
        ),
        false => format!(
            "a navigation item names `{}`, which the panel doesn't register: add it with `resource` or `page`",
            registered.name
        ),
    }
}

/// The group of `item`, its own or else that of the resource or the page that it stands for.
fn group_of<U: 'static>(panel: &AnyPanel<U>, item: Option<&NavigationItem<U>>) -> Option<Label> {
    let item = item?;
    item.group.clone().or_else(|| {
        let registered = item.registered()?;
        found_group(&find(panel, registered.id)?)
    })
}

/// The group that a resource or a page puts its own item in.
fn found_group<U: 'static>(found: &Found<'_, U>) -> Option<Label> {
    match found {
        Found::Resource(resource) => resource.navigation().navigation_group(),
        Found::Page(page) => page.navigation()?.group,
    }
}

pub(super) fn resource_url<U: PanelUser>(panel: &AnyPanel<U>, resource: &dyn Resource<U>) -> String {
    format!("{}/{}", panel.base_path(), resource.identity().slug())
}

pub(super) fn page_url<U: PanelUser>(panel: &AnyPanel<U>, page: &dyn AnyPage<U>) -> String {
    format!("{}/{}", panel.base_path(), page.slug())
}

pub(super) fn activity_url<U: PanelUser>(panel: &AnyPanel<U>) -> String {
    format!("{}{ACTIVITY_PATH}", panel.base_path())
}
