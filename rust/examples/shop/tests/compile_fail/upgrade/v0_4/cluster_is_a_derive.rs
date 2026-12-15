//#region upgrade/0-4/cluster-before
use halogen::Icon;

#[halogen::cluster(navigation_icon = Icon::Store, navigation_sort = 2)]
pub struct CatalogCluster;
//#endregion upgrade/0-4/cluster-before

fn main() {}
