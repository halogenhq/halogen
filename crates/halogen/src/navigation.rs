//! The panel's sidebar, with its groups, the resources' and pages' items and the panel's own, and the
//! resources' badges, the user menu's items, and the breadcrumbs.

use std::collections::BTreeMap;
use std::fmt::Display;

use laravel::auth::Ability;

use crate::http::PanelUser;
use crate::resource::BoxAbility;
use crate::schema::{self, Color, Icon};
use crate::{Panel, Resource};

/// How the panel's shell shows around its pages, besides its branding.
#[derive(Debug, Clone, Default)]
pub(crate) struct Shell {
    pub(crate) without_breadcrumbs: bool,
}

impl<U: PanelUser> Panel<U> {
    /// Leaves out the breadcrumbs above the pages' headings, as Filament's `breadcrumbs(false)` does.
    pub fn without_breadcrumbs(mut self) -> Self {
        self.shell.without_breadcrumbs = true;
        self
    }
}

/// A group of the sidebar, which a resource joins with `#[halogen::resource(navigation_group = "Shop")]`
/// and a [`NavigationItem`] with [`group`](NavigationItem::group). The groups that
/// [`Panel::navigation_groups`] declares come in its order, and give the group its icon:
///
/// ```ignore
/// Panel::new(AdminPolicy::view_panel).navigation_groups([
///     NavigationGroup::new("Shop").icon(Icon::ShoppingCart).collapsible(),
///     NavigationGroup::new("Blog"),
/// ])
/// ```
#[derive(Debug, Clone)]
pub struct NavigationGroup {
    label: &'static str,
    icon: Option<Icon>,
    collapsible: bool,
}

impl NavigationGroup {
    /// A group headed `label`.
    pub fn new(label: &'static str) -> Self {
        Self {
            label,
            icon: None,
            collapsible: false,
        }
    }

    /// The icon beside the group's heading.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Lets the user collapse the group to its label.
    pub fn collapsible(mut self) -> Self {
        self.collapsible = true;
        self
    }
}

/// A link of the sidebar besides the resources', such as to a page of the application:
///
/// ```ignore
/// Panel::new(AdminPolicy::view_panel).navigation_item(
///     NavigationItem::new("Reports")
///         .url("/reports")
///         .icon(Icon::ChartBar)
///         .group("Shop")
///         .visible(AdminPolicy::view_reports),
/// )
/// ```
pub struct NavigationItem<U> {
    label: &'static str,
    url: Option<&'static str>,
    icon: Option<Icon>,
    group: Option<&'static str>,
    sort: Option<i32>,
    visible: Option<BoxAbility<U>>,
}

impl<U: PanelUser> NavigationItem<U> {
    /// An item that the panel needs a [`url`](Self::url) for.
    pub fn new(label: &'static str) -> Self {
        Self {
            label,
            url: None,
            icon: None,
            group: None,
            sort: None,
            visible: None,
        }
    }

    /// Where the item leads, such as `/reports` or another site's `https://` URL.
    pub fn url(mut self, url: &'static str) -> Self {
        self.url = Some(url);
        self
    }

    /// The icon before the item's label.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// The [`NavigationGroup`] that the item is in, by label. Without one, the item is in the first
    /// group, which has no label.
    pub fn group(mut self, group: &'static str) -> Self {
        self.group = Some(group);
        self
    }

    /// The item's place in its group, lowest first. The items without one follow.
    pub fn sort(mut self, sort: i32) -> Self {
        self.sort = Some(sort);
        self
    }

    /// Shows the item only to the users whom `ability`, a policy method without a record such as
    /// `AdminPolicy::view_reports`, allows.
    pub fn visible<F, M>(mut self, ability: F) -> Self
    where
        F: Ability<U, (), M> + 'static,
        M: 'static,
    {
        self.visible = Some(BoxAbility::new(ability));
        self
    }

    /// The item's URL, which the panel requires.
    pub(crate) fn has_url(&self) -> bool {
        self.url.is_some()
    }
}

impl<U> Clone for NavigationItem<U> {
    fn clone(&self) -> Self {
        Self {
            label: self.label,
            url: self.url,
            icon: self.icon,
            group: self.group,
            sort: self.sort,
            visible: self.visible.clone(),
        }
    }
}

/// A short text, such as a count, beside a resource's navigation item, which its
/// `navigation_badge` function returns:
///
/// ```ignore
/// async fn navigation_badge(user: &User) -> laravel::Result<Option<Badge>> {
///     let drafts = Post::query().filter(Post::published.eq(false)).count().await?;
///     Ok((drafts > 0).then(|| Badge::new(drafts).color(Color::Warning)))
/// }
/// ```
///
/// The badges load after the page, so that counting doesn't hold up a visit.
#[derive(Debug, Clone, PartialEq)]
pub struct Badge(schema::NavigationBadge);

impl Badge {
    /// A badge that shows `label`.
    pub fn new(label: impl Display) -> Self {
        Self(schema::NavigationBadge {
            label: label.to_string(),
            color: None,
        })
    }

    /// The badge's color, `Color::Primary` unless set.
    pub fn color(mut self, color: Color) -> Self {
        self.0.color = Some(color);
        self
    }
}

/// A link of the user menu, above its appearance choice, such as to the user's profile:
///
/// ```ignore
/// Panel::new(AdminPolicy::view_panel).user_menu_items([
///     MenuItem::new("Profile").url("/profile").icon(Icon::CircleUser),
///     MenuItem::new("Billing").url("/billing").visible(AdminPolicy::view_billing),
/// ])
/// ```
pub struct MenuItem<U> {
    label: &'static str,
    url: Option<&'static str>,
    icon: Option<Icon>,
    visible: Option<BoxAbility<U>>,
}

impl<U: PanelUser> MenuItem<U> {
    /// An item that the panel needs a [`url`](Self::url) for.
    pub fn new(label: &'static str) -> Self {
        Self {
            label,
            url: None,
            icon: None,
            visible: None,
        }
    }

    /// Where the item leads, such as `/profile` or another site's `https://` URL.
    pub fn url(mut self, url: &'static str) -> Self {
        self.url = Some(url);
        self
    }

    /// The icon before the item's label.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Shows the item only to the users whom `ability`, a policy method without a record such as
    /// `AdminPolicy::view_billing`, allows.
    pub fn visible<F, M>(mut self, ability: F) -> Self
    where
        F: Ability<U, (), M> + 'static,
        M: 'static,
    {
        self.visible = Some(BoxAbility::new(ability));
        self
    }

    /// The item's URL, which the panel requires.
    pub(crate) fn has_url(&self) -> bool {
        self.url.is_some()
    }
}

impl<U> Clone for MenuItem<U> {
    fn clone(&self) -> Self {
        Self {
            label: self.label,
            url: self.url,
            icon: self.icon,
            visible: self.visible.clone(),
        }
    }
}

/// The user menu's items that `user` may see: the user's [`profile`](Panel::profile) first, then the
/// panel's items.
pub(crate) async fn user_menu<U: PanelUser>(panel: &Panel<U>, user: &U) -> laravel::Result<Vec<schema::MenuItem>> {
    let mut items = Vec::new();
    if let Some(profile) = panel.profile
        && let Some(page) = panel.pages.iter().find(|page| page.page_type() == profile.page)
        && page.can_access(user).await?
    {
        items.push(schema::MenuItem {
            label: profile.label.to_owned(),
            url: format!("{}/{}", panel.path, page.slug()),
            icon: Some(profile.icon),
        });
    }
    for item in &panel.user_menu_items {
        if is_visible(item.visible.as_ref(), user).await? {
            items.push(schema::MenuItem {
                label: item.label.into(),
                url: item.url.unwrap_or_default().into(),
                icon: item.icon,
            });
        }
    }
    Ok(items)
}

/// Whether `ability`, an item's visibility, allows `user`: an item without one shows to everyone.
async fn is_visible<U: PanelUser>(ability: Option<&BoxAbility<U>>, user: &U) -> laravel::Result<bool> {
    Ok(match ability {
        Some(ability) => ability.check(user).await?.allowed(),
        None => true,
    })
}

/// An item of the sidebar before it joins its group.
struct Entry {
    group: Option<&'static str>,
    item: schema::NavigationItem,
}

/// The sidebar as `user` may see it: the items without a group, in a group without a label, then
/// the declared groups in the panel's order, then any other group in the order its first item
/// comes. In each group, the items with a sort come first, lowest first, then the others in the
/// panel's order. A group without an item the user may see is left out.
pub(crate) async fn navigation<U: PanelUser>(
    panel: &Panel<U>,
    user: &U,
) -> laravel::Result<Vec<schema::NavigationGroup>> {
    let mut entries = Vec::new();
    for resource in &panel.resources {
        if resource.should_register_navigation() && resource.can_view_any(user).await? {
            let url = resource_url(panel, &**resource);
            entries.push(Entry {
                group: resource.navigation_group(),
                item: schema::NavigationItem {
                    label: resource.navigation_label().into(),
                    active_pattern: format!("{url}*"),
                    url,
                    icon: resource.navigation_icon(),
                    sort: resource.navigation_sort(),
                    ..schema::NavigationItem::default()
                },
            });
        }
    }
    for page in &panel.pages {
        // The profile leads the user menu instead.
        let Some(navigation) = page.navigation().filter(|_| !panel.is_profile(page.page_type())) else {
            continue;
        };
        if page.can_access(user).await? {
            let url = format!("{}/{}", panel.path, page.slug());
            entries.push(Entry {
                group: navigation.group,
                item: schema::NavigationItem {
                    label: navigation.label.into(),
                    active_pattern: url.clone(),
                    url,
                    icon: navigation.icon,
                    sort: navigation.sort,
                    ..schema::NavigationItem::default()
                },
            });
        }
    }
    for item in &panel.navigation_items {
        if !is_visible(item.visible.as_ref(), user).await? {
            continue;
        }
        let url = item.url.unwrap_or_default();
        entries.push(Entry {
            group: item.group,
            item: schema::NavigationItem {
                label: item.label.into(),
                url: url.into(),
                // Exact, since a custom URL such as `/` would otherwise be the prefix of every page.
                active_pattern: url.into(),
                icon: item.icon,
                sort: item.sort,
                ..schema::NavigationItem::default()
            },
        });
    }
    Ok(group(&panel.navigation_groups, entries))
}

fn group(declared: &[NavigationGroup], mut entries: Vec<Entry>) -> Vec<schema::NavigationGroup> {
    entries.sort_by_key(|entry| (entry.item.sort.is_none(), entry.item.sort));
    let mut groups: Vec<schema::NavigationGroup> = vec![schema::NavigationGroup::default()];
    groups.extend(declared.iter().map(|group| schema::NavigationGroup {
        label: Some(group.label.into()),
        icon: group.icon,
        collapsible: group.collapsible,
        items: Vec::new(),
    }));
    for Entry { group, item } in entries {
        let index = match groups.iter().position(|known| known.label.as_deref() == group) {
            Some(index) => index,
            None => {
                groups.push(schema::NavigationGroup {
                    label: group.map(Into::into),
                    ..schema::NavigationGroup::default()
                });
                groups.len() - 1
            }
        };
        groups[index].items.push(item);
    }
    groups.retain(|group| !group.items.is_empty());
    groups
}

/// The badges of the resources' items that `user` may see, by the items' URLs.
pub(crate) async fn badges<U: PanelUser>(
    panel: &Panel<U>,
    user: &U,
) -> laravel::Result<BTreeMap<String, schema::NavigationBadge>> {
    let mut badges = BTreeMap::new();
    for resource in &panel.resources {
        if !resource.should_register_navigation() {
            continue;
        }
        let Some(badge) = resource.navigation_badge(user) else {
            continue;
        };
        if resource.can_view_any(user).await?
            && let Some(Badge(badge)) = badge.await?
        {
            badges.insert(resource_url(panel, &**resource), badge);
        }
    }
    Ok(badges)
}

/// Whether a resource of the panel has a badge, which the pages then load.
pub(crate) fn has_badges<U: PanelUser>(panel: &Panel<U>, user: &U) -> bool {
    panel
        .resources
        .iter()
        .any(|resource| resource.should_register_navigation() && resource.navigation_badge(user).is_some())
}

fn resource_url<U>(panel: &Panel<U>, resource: &dyn Resource<U>) -> String {
    format!("{}/{}", panel.path, resource.slug())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(group: Option<&'static str>, label: &str, sort: Option<i32>) -> Entry {
        Entry {
            group,
            item: schema::NavigationItem {
                label: label.into(),
                sort,
                ..schema::NavigationItem::default()
            },
        }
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
            NavigationGroup::new("Shop").icon(Icon::ShoppingCart).collapsible(),
            NavigationGroup::new("Empty"),
            NavigationGroup::new("Blog"),
        ];
        let entries = vec![
            entry(Some("Settings"), "Roles", None),
            entry(Some("Blog"), "Posts", None),
            entry(None, "Users", None),
            entry(Some("Shop"), "Orders", None),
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
        assert!(groups[1].collapsible && !groups[2].collapsible);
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
}
