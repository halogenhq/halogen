use std::collections::BTreeMap;
use std::sync::Arc;

use serde_json::Value;

use super::{PageAnswer, PageForm, PageReader, Seen, option_labels};
use crate::form::{FieldAccess, download_urls, file_details, file_urls, hydrate_extra_inputs};
use crate::panel::AnyPanel;
use crate::schema::{self, IconNodes, Operation};
use crate::{PanelUser, Resource};

pub(crate) async fn member_record_view<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    resource: &Arc<dyn Resource<U>>,
    key: &str,
) -> laravel::Result<schema::props::RecordView> {
    if !resource.authorization().has_view_page() {
        return Err(laravel::abort(404));
    }
    let related = panel.entry_resources(&**resource);
    let seen = resource.reads().view_record(Some(user), key, &related).await?;
    record_view_of(panel, Some(user), resource, key, &related, seen).await
}

// A guest reads the infolist, or else the form read-only, without the fields that a guest may not see.
pub(crate) async fn guest_record_view<U: PanelUser>(
    panel: &AnyPanel<U>,
    resource: &Arc<dyn Resource<U>>,
    key: &str,
) -> laravel::Result<schema::props::RecordView> {
    if !resource.authorization().has_view_page() {
        return Err(laravel::abort(404));
    }
    let related = panel.entry_resources(&**resource);
    let seen = resource.reads().view_record(None, key, &related).await?;
    record_view_of(panel, None, resource, key, &related, seen).await
}

// The View page's record as JSON: the infolist with its lazy sections, or else the form read-only.
async fn record_view_of<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: Option<&U>,
    resource: &Arc<dyn Resource<U>>,
    key: &str,
    related: &[(&str, &dyn Resource<U>)],
    mut seen: Seen<PageReader>,
) -> laravel::Result<schema::props::RecordView> {
    let (mut record, entry_urls) = (seen.take_values(), seen.take_entry_urls());
    if user.is_some() {
        hydrate_extra_inputs(&resource.schema().form_fields(), &mut record)?;
    }
    let mut view = schema::props::RecordView {
        entry_urls,
        ..schema::props::RecordView::default()
    };
    if seen.infolist().is_some() {
        let sections = seen.lazy_sections().to_vec();
        view.lazy_entries = all_lazy_entries(resource, user, key, sections, related).await?;
    } else {
        let labels = option_labels(panel, user, &**resource, &record, Operation::View).await?;
        let fields = resource.schema().form_fields();
        view.option_labels = Some(serde_json::from_value(Value::Object(labels))?);
        view.file_urls = Some(file_urls(fields.iter().copied(), &record, seen.can_view()).await?);
        view.download_urls = Some(download_urls(fields.iter().copied(), &record, seen.can_view()).await?);
        view.file_details = file_details(fields, &record, seen.can_view()).await?;
    }
    let nodes = value_icons(&**resource, &seen, &record);
    view.record = serde_json::from_value(record)?;
    let form = schema_form(&**resource, user, &seen).await?;
    let answer = PageAnswer::of(&**resource, user, form, seen.infolist().cloned()).await?;
    view.resource = answer.drawn_schema(&**resource);
    view.resource.icon_nodes.extend(nodes);
    Ok(view)
}

// The drawings of the icons that the values of the infolist's icon entries name, when the page shows it.
pub(crate) fn value_icons<U: PanelUser>(
    resource: &dyn Resource<U>,
    seen: &Seen<PageReader>,
    record: &Value,
) -> IconNodes {
    let infolist = resource.schema().infolist().filter(|_| seen.infolist().is_some());
    match (infolist, record.as_object()) {
        (Some(infolist), Some(values)) => infolist.value_icons(values),
        _ => IconNodes::new(),
    }
}

// The form of a record page's schema: the one that shows the record, or beside a member's infolist, the resource's form
// as the user sees it.
pub(crate) async fn schema_form<U: PanelUser>(
    resource: &dyn Resource<U>,
    user: Option<&U>,
    seen: &Seen<PageReader>,
) -> laravel::Result<Option<PageForm>> {
    match (seen.form(), user) {
        (Some(form), _) => Ok(Some(form.clone())),
        (None, Some(user)) => {
            let access = resource.schema().form_access(user).await?;
            Ok(Some(PageForm::Seen(Box::new(FieldAccess::clone(&access)))))
        }
        (None, None) => Ok(None),
    }
}

async fn all_lazy_entries<U: PanelUser>(
    resource: &Arc<dyn Resource<U>>,
    user: Option<&U>,
    key: &str,
    sections: Vec<String>,
    related: &[(&str, &dyn Resource<U>)],
) -> laravel::Result<Option<BTreeMap<String, schema::EntryStates>>> {
    let mut lazy_entries = BTreeMap::new();
    for section in sections {
        let entries = resource.reads().lazy_entries(user, key, &section, related).await?;
        lazy_entries.insert(section, entries);
    }
    Ok((!lazy_entries.is_empty()).then_some(lazy_entries))
}
