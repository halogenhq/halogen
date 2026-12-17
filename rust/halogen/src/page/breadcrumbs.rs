use crate::panel::AnyPanel;
use crate::resource::{ErasedRecord, key_segment};
use crate::schema;
use crate::{PanelUser, Resource};

pub(crate) fn record_breadcrumbs<U: PanelUser>(
    panel: &AnyPanel<U>,
    resource: &dyn Resource<U>,
    record: &ErasedRecord<'_>,
    key: &str,
    page: String,
) -> laravel::Result<Vec<schema::Breadcrumb>> {
    let schema = resource.schema().declared();
    let list = panel.link(&format!("/{}", schema.slug));
    let mut breadcrumbs: Vec<_> = resource
        .identity()
        .cluster()
        .map(|cluster| cluster.breadcrumb(panel))
        .into_iter()
        .chain(schema.breadcrumbs)
        .collect();
    breadcrumbs.push(schema::Breadcrumb {
        title: schema.navigation_label,
        url: Some(list.clone()),
    });
    breadcrumbs.push(schema::Breadcrumb {
        title: resource.identity().record_title(record)?,
        url: resource
            .authorization()
            .has_view_page()
            .then(|| format!("{list}/{}", key_segment(key))),
    });
    breadcrumbs.push(schema::Breadcrumb { title: page, url: None });
    Ok(breadcrumbs)
}
