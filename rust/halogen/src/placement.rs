use crate::cluster::{Cluster, ClusterInfo};
use crate::i18n::Label;
use crate::{PageOptions, ResourceConfiguration};

/// Where a plugin files its resources and pages in the application's panel: the application's
/// cluster, or else a sidebar group, the plugin's own until the application names another. A plugin
/// keeps one, its setters forward the application's choice to it, and it hands it to each resource
/// as its configuration and to each page with [`PageOptions::placement`]:
///
/// ```ignore
/// #[derive(Clone, Default)]
/// pub struct Operations {
///     placement: Placement,
/// }
///
/// impl Operations {
///     pub fn cluster<C: Cluster>(mut self) -> Self {
///         self.placement = self.placement.cluster::<C>();
///         self
///     }
/// }
///
/// // In `register`:
/// panel
///     .configured_resource(FailedJobResource::<U>::with_configuration(self.placement.clone()))
///     .page_with::<QueuesPage<U>>(|page| page.placement(&self.placement))
/// ```
///
/// A resource takes it with `#[halogen::resource(.., configuration = Placement)]`. In a cluster, its
/// items go to the cluster's sub-navigation and take no group.
#[derive(Clone, Debug, Default)]
pub struct Placement {
    cluster: Option<ClusterInfo>,
    navigation_group: Option<Label>,
}

impl Placement {
    /// Files them in the application's cluster `C`, under its path and in its sub-navigation.
    pub fn cluster<C: Cluster>(mut self) -> Self {
        self.cluster = Some(ClusterInfo::of::<C>());
        self
    }

    /// Files their items under the sidebar group `group` outside a cluster: words, a key of a
    /// [`Catalog`](crate::i18n::Catalog), or a value of the application's type of groups.
    pub fn navigation_group(mut self, group: impl Into<Label>) -> Self {
        self.navigation_group = Some(group.into());
        self
    }

    /// The sidebar group of an item that the plugin adds beside its resources and pages, such as a
    /// link: the cluster's own group in a cluster, whose sub-navigation holds no such item, or else
    /// the placement's.
    pub fn sidebar_group(&self) -> Option<Label> {
        match self.cluster {
            Some(cluster) => cluster.navigation_group(),
            None => self.navigation_group.clone(),
        }
    }
}

impl ResourceConfiguration for Placement {
    fn cluster(&self) -> Option<ClusterInfo> {
        self.cluster
    }

    fn navigation_group(&self) -> Option<Label> {
        match self.cluster {
            Some(_) => None,
            None => self.navigation_group.clone(),
        }
    }
}

impl<U> PageOptions<U> {
    /// Files the page where `placement` says, in the application's cluster or under a sidebar group.
    pub fn placement(self, placement: &Placement) -> Self {
        match (placement.cluster, &placement.navigation_group) {
            (Some(cluster), _) => self.cluster(cluster),
            (None, Some(group)) => self.navigation_group(group.clone()),
            (None, None) => self,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct WebsiteCluster;

    impl Cluster for WebsiteCluster {
        const SLUG: &'static str = "website";

        fn title() -> Label {
            "Website".into()
        }

        fn navigation_group() -> Option<Label> {
            Some("Administration".into())
        }
    }

    #[test]
    fn a_placement_files_a_resource_and_a_page_alike_and_drops_its_group_in_a_cluster() {
        let operations = Placement::default().navigation_group("Operations");
        assert_eq!(
            ResourceConfiguration::navigation_group(&operations).map(|group| group.text()),
            Some("Operations".to_owned())
        );
        assert!(ResourceConfiguration::cluster(&operations).is_none());
        assert_eq!(
            operations.sidebar_group().map(|group| group.text()),
            Some("Operations".to_owned())
        );

        let clustered = operations.cluster::<WebsiteCluster>();
        let page = PageOptions::<()>::new().placement(&clustered);
        assert_eq!(
            page.path("queues", None),
            ClusterInfo::of::<WebsiteCluster>().path("queues")
        );
        assert!(page.problem("QueuesPage").is_none());
        assert_eq!(
            ResourceConfiguration::cluster(&clustered).map(|cluster| cluster.slug),
            Some("website")
        );
        assert!(ResourceConfiguration::navigation_group(&clustered).is_none());
        assert_eq!(
            clustered.sidebar_group().map(|group| group.text()),
            Some("Administration".to_owned())
        );
    }
}
