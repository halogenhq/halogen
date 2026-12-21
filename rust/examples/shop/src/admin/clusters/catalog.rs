//#region panels/navigation/clusters-1
use halogen::Icon;

/// The catalog: the products, their categories, and what runs low.
#[derive(halogen::Cluster)]
#[cluster(navigation_icon = Icon::Store, navigation_sort = 2)]
pub struct CatalogCluster;
//#endregion panels/navigation/clusters-1
