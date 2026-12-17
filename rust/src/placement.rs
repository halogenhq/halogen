use halogen::ResourceConfiguration;
use halogen::cluster::ClusterInfo;
use halogen::i18n::Label;

/// Where the panel files the plugin's lists: the application's cluster, or else a sidebar group.
#[derive(Clone, Default)]
pub struct Placement {
    pub(crate) cluster: Option<ClusterInfo>,
    pub(crate) group: Option<Label>,
}

impl ResourceConfiguration for Placement {
    fn cluster(&self) -> Option<ClusterInfo> {
        self.cluster
    }

    fn navigation_group(&self) -> Option<Label> {
        self.group.clone()
    }
}
