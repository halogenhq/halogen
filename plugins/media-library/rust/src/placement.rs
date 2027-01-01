use halogen::ResourceConfiguration;
use halogen::cluster::ClusterInfo;
use halogen::i18n::Label;

pub(crate) const SLUG: &str = "media-library";

/// Where the panel files the Media page: the application's cluster, or else a sidebar group, under its label. Its URL
/// segment is `media-library`, since an application may have a resource of its own at `media`. It also says whether
/// the page's files have texts, and its images an alternative text.
#[derive(Clone, Default)]
pub struct Placement {
    pub(crate) cluster: Option<ClusterInfo>,
    pub(crate) group: Option<Label>,
    pub(crate) label: Option<Label>,
    pub(crate) has_texts: bool,
    pub(crate) has_alternative_text: bool,
}

impl ResourceConfiguration for Placement {
    fn slug(&self) -> Option<&str> {
        Some(SLUG)
    }

    fn navigation_label(&self) -> Option<Label> {
        self.label.clone()
    }

    fn cluster(&self) -> Option<ClusterInfo> {
        self.cluster
    }

    fn navigation_group(&self) -> Option<Label> {
        self.group.clone()
    }
}
