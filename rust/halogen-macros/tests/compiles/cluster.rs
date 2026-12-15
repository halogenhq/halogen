use halogen::Cluster;
use halogen::cluster::ClusterInfo;

/// What keeps the website working, under one item of the navigation.
#[derive(halogen::Cluster)]
#[cluster(
    slug = "website",
    title = "Website",
    breadcrumb = "Site",
    navigation_icon = halogen::Icon::Globe,
    navigation_sort = 2
)]
pub struct WebsiteCluster;

/// A cluster that takes its slug and title from its name.
#[derive(halogen::Cluster)]
pub struct SiteSettingsCluster;

const _: &str = <WebsiteCluster as halogen::Cluster>::SLUG;
const WEBSITE: ClusterInfo = ClusterInfo::of::<WebsiteCluster>();

#[test]
fn a_cluster_names_itself() {
    assert_eq!(WebsiteCluster::title().text(), "Website");
    assert_eq!(WebsiteCluster::navigation_label().text(), "Website");
    assert_eq!(WebsiteCluster::breadcrumb().text(), "Site");
    assert_eq!(WebsiteCluster::NAVIGATION_SORT, Some(2));
    assert_eq!(<SiteSettingsCluster as Cluster>::SLUG, "site-settings");
    assert_eq!(SiteSettingsCluster::title().text(), "Site Settings");
    assert!(format!("{WEBSITE:?}").contains("website"));
}
