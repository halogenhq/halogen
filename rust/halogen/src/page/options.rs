//! How one panel shows a page that several register: [`PageOptions`].

use std::sync::Arc;

use super::Navigation;
use crate::cluster::ClusterInfo;
use crate::i18n::Label;
use crate::navigation::Badge;
use crate::options::HasLabel;
use crate::resource::BoxFuture;

/// The badge of a page's sidebar item for a user, which [`PageOptions::navigation_badge_with`] sets.
type BoxBadge<U> = Arc<dyn for<'a> Fn(&'a U) -> BoxFuture<'a, Option<Badge>> + Send + Sync>;

/// How one panel shows a page that several register, which [`Panel::page_with`] and
/// [`Panel::custom_page_with`] configure: its slug, and its sidebar item's label, group, sort and
/// badge, each the page's own unless set. The page's form, actions and access check are the same in
/// every panel.
///
/// ```ignore
/// Panel::new(PortalPolicy::view_portal)
///     .id::<Write>()
///     .custom_page_with::<CalendarPage>(|page| page.slug("meetups").navigation_label("Meetups").navigation_sort(2))
/// ```
///
/// [`Panel::page_with`]: crate::Panel::page_with
/// [`Panel::custom_page_with`]: crate::Panel::custom_page_with
pub struct PageOptions<U> {
    slug: Option<String>,
    /// The cluster in place of the page's.
    cluster: Option<ClusterInfo>,
    /// The title in place of the page's.
    pub(super) title: Option<Label>,
    label: Option<Label>,
    /// The group in place of the page's, `Some(None)` for none.
    group: Option<Option<&'static (dyn HasLabel + Sync)>>,
    sort: Option<i32>,
    badge: Option<BoxBadge<U>>,
}

impl<U> std::fmt::Debug for PageOptions<U> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("PageOptions")
            .field("slug", &self.slug)
            .field("title", &self.title)
            .field("label", &self.label)
            .finish_non_exhaustive()
    }
}

impl<U> PageOptions<U> {
    pub(crate) fn new() -> Self {
        Self {
            slug: None,
            cluster: None,
            title: None,
            label: None,
            group: None,
            sort: None,
            badge: None,
        }
    }

    /// The page's path segment in this panel, under its cluster's when it joins one.
    pub fn slug(mut self, slug: impl Into<String>) -> Self {
        self.slug = Some(slug.into());
        self
    }

    /// Files the page in `cluster` in this panel, in place of its own, such as
    /// `ClusterInfo::of::<WebsiteCluster>()`: its path goes under the cluster's, as
    /// `/admin/website/check-link`, and its item into the cluster's sub-navigation. A plugin's page
    /// joins a cluster of the application's this way, which its own declaration can't name. A page in
    /// a cluster takes no navigation group, since the cluster's item has one.
    pub fn cluster(mut self, cluster: ClusterInfo) -> Self {
        self.cluster = Some(cluster);
        self
    }

    /// The page's heading and the title of its browser tab in this panel, in place of its own and
    /// of its heading for the user: words, or a key of a [`Catalog`](crate::i18n::Catalog).
    pub fn title(mut self, title: impl Into<Label>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// The label of its sidebar item in this panel: words, or a key of a
    /// [`Catalog`](crate::i18n::Catalog).
    pub fn navigation_label(mut self, label: impl Into<Label>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// The sidebar group of its item in this panel, such as `&Group::Events`.
    pub fn navigation_group(mut self, group: &'static (dyn HasLabel + Sync)) -> Self {
        self.group = Some(Some(group));
        self
    }

    /// Leaves its sidebar item in this panel out of the groups, among the items that lead the sidebar,
    /// when the page's `NAVIGATION_GROUP` names a group that this panel doesn't have.
    pub fn without_navigation_group(mut self) -> Self {
        self.group = Some(None);
        self
    }

    /// The place of its sidebar item in its group in this panel.
    pub fn navigation_sort(mut self, sort: i32) -> Self {
        self.sort = Some(sort);
        self
    }

    /// The badge of its sidebar item in this panel, for each user, in place of the page's own:
    ///
    /// ```ignore
    /// page.navigation_badge_with(|user: &User| Box::pin(async move { Ok(Some(Badge::new(open_meetups(user).await?))) }))
    /// ```
    pub fn navigation_badge_with<F>(mut self, badge: F) -> Self
    where
        F: for<'a> Fn(&'a U) -> BoxFuture<'a, Option<Badge>> + Send + Sync + 'static,
    {
        self.badge = Some(Arc::new(badge));
        self
    }

    /// The page's path under the panel: the options' slug or else `slug`, under the path of the
    /// options' cluster, or else of `cluster`, the page's own.
    pub(crate) fn path(&self, slug: &str, cluster: Option<ClusterInfo>) -> String {
        let slug = self.slug.as_deref().unwrap_or(slug);
        self.cluster_or(cluster)
            .map_or_else(|| slug.to_owned(), |cluster| cluster.path(slug))
    }

    /// The options' cluster, or else `cluster`, the page's own.
    pub(crate) fn cluster_or(&self, cluster: Option<ClusterInfo>) -> Option<ClusterInfo> {
        self.cluster.or(cluster)
    }

    /// What keeps the page `name` from booting in this panel: a cluster and a navigation group both
    /// set, since a member of a cluster shows in the cluster's sub-navigation.
    pub(crate) fn problem(&self, name: &str) -> Option<String> {
        let (Some(cluster), Some(Some(group))) = (self.cluster, self.group) else {
            return None;
        };
        Some(format!(
            "the page `{name}` joins the cluster `{}` and the navigation group `{}` in this panel: a member of a \
             cluster shows in the cluster's sub-navigation, and the cluster's item takes the group, so give the \
             group to the cluster instead",
            cluster.name(),
            group.label()
        ))
    }

    /// The options' title, or else the page's `title`.
    pub(crate) fn title_or(&self, title: fn() -> Label) -> Label {
        self.title.clone().unwrap_or_else(title)
    }

    /// `navigation`, with the options' label, group and sort in place of the page's.
    pub(crate) fn navigation(&self, navigation: Navigation) -> Navigation {
        Navigation {
            label: self.label.clone().unwrap_or(navigation.label),
            icon: navigation.icon,
            group: self.group.unwrap_or(navigation.group),
            sort: self.sort.or(navigation.sort),
            ..navigation
        }
    }

    /// The badge for `user` that the options set, if they set one.
    pub(crate) fn badge<'a>(&'a self, user: &'a U) -> Option<BoxFuture<'a, Option<Badge>>> {
        self.badge.as_ref().map(|badge| badge(user))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Events;

    impl HasLabel for Events {
        fn label(&self) -> String {
            "Events".to_owned()
        }
    }

    static EVENTS: Events = Events;

    fn group(options: &PageOptions<()>, page: Option<&'static (dyn HasLabel + Sync)>) -> Option<String> {
        let navigation = Navigation {
            label: "Calendar".into(),
            icon: None,
            group: page,
            sort: None,
            parent: None,
            active_icon: None,
        };
        options.navigation(navigation).group.map(HasLabel::label)
    }

    struct Website;

    impl crate::Cluster for Website {
        const SLUG: &'static str = "website";

        fn title() -> Label {
            "Website".into()
        }
    }

    #[test]
    fn a_registrations_cluster_takes_the_page_under_its_path_in_place_of_the_pages_own() {
        let website = ClusterInfo::of::<Website>();
        let filed = PageOptions::<()>::new().cluster(website);
        assert_eq!(filed.path("check-link", None), "website/check-link");
        assert_eq!(filed.slug("links").path("check-link", None), "website/links");
        assert_eq!(PageOptions::<()>::new().path("check-link", None), "check-link");
        assert_eq!(
            PageOptions::<()>::new().path("check-link", Some(website)),
            "website/check-link"
        );
        assert!(
            PageOptions::<()>::new()
                .cluster(website)
                .problem("CheckLinkPage")
                .is_none()
        );
        let grouped = PageOptions::<()>::new().cluster(website).navigation_group(&EVENTS);
        assert_eq!(
            grouped
                .problem("CheckLinkPage")
                .as_deref()
                .map(|problem| problem.split(':').next()),
            Some(Some(
                "the page `CheckLinkPage` joins the cluster `Website` and the navigation group `Events` in this panel"
            ))
        );
    }

    #[test]
    fn a_panel_keeps_sets_or_clears_a_pages_group() {
        assert_eq!(group(&PageOptions::new(), Some(&EVENTS)).as_deref(), Some("Events"));
        assert_eq!(
            group(&PageOptions::new().navigation_group(&EVENTS), None).as_deref(),
            Some("Events")
        );
        assert_eq!(
            group(&PageOptions::new().without_navigation_group(), Some(&EVENTS)),
            None
        );
    }
}
