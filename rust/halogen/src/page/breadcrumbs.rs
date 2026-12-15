//! The breadcrumbs of the pages under a record.

use crate::Resource;
use crate::http::PanelUser;
use crate::panel::AnyPanel;
use crate::resource::{ErasedRecord, key_segment};
use crate::schema;

/// The breadcrumbs of the page titled `page` of `record`, whose route key is `key`, under
/// `resource`'s: its cluster's, when it joins one, its list, the record, then the page.
pub(crate) fn record_breadcrumbs<U: PanelUser>(
    panel: &AnyPanel<U>,
    resource: &dyn Resource<U>,
    record: &ErasedRecord<'_>,
    key: &str,
    page: String,
) -> laravel::Result<Vec<schema::Breadcrumb>> {
    let schema = resource.schema().declared();
    let list = panel.url(&format!("/{}", schema.slug));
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
        url: Some(format!("{list}/{}", key_segment(key))),
    });
    breadcrumbs.push(schema::Breadcrumb { title: page, url: None });
    Ok(breadcrumbs)
}
