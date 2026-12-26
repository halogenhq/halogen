// The panel's pages that open an action's modal from their address, where the user of a client that takes no form
// confirms its run. Core's `actionLink` reads what an address names.

use crate::action::version_text;
use crate::panel::AnyPanel;
use crate::panel::ai::OpenAction;
use crate::records::{ExposedAction, RunTarget};
use crate::resource::{RunsOn, key_segment};
use crate::{PanelUser, Resource, ResourcePage};

// An address holds so many records' keys.
const LINKED_RECORDS: usize = 100;

// The page that opens `action` on the records of `keys`, or on none. None for an action that no page shows there, and
// for more records than an address holds.
pub(super) fn of_run<U: PanelUser>(
    panel: &AnyPanel<U>,
    resource: &dyn Resource<U>,
    action: &ExposedAction,
    run: &RunTarget,
    keys: &[String],
) -> Option<String> {
    let (on, names) = match run {
        RunTarget::Record { key, version } => {
            let version = version
                .as_ref()
                .map(|version| ("version".to_owned(), version_text(version)));
            let names = std::iter::once(("record".to_owned(), key.clone())).chain(version);
            (RunsOn::Record(key), names.collect())
        }
        RunTarget::Records { versions, .. } => {
            if !(1..=LINKED_RECORDS).contains(&keys.len()) {
                return None;
            }
            let records = keys.iter().map(|key| ("records[]".to_owned(), key.clone()));
            let versions = keys
                .iter()
                .filter(|_| action.requires_version)
                .filter_map(|key| Some((format!("versions[{key}]"), version_text(versions.get(key)?))));
            (RunsOn::Selection, records.chain(versions).collect())
        }
        RunTarget::Resource => (RunsOn::NoRecord, Vec::new()),
    };
    on_resource(panel, resource, on, &action.name, names)
}

// The page that opens the action named `action` on the record of `key`.
pub(super) fn of_record<U: PanelUser>(
    panel: &AnyPanel<U>,
    resource: &dyn Resource<U>,
    action: &str,
    key: &str,
) -> Option<String> {
    let names = vec![("record".to_owned(), key.to_owned())];
    on_resource(panel, resource, RunsOn::Record(key), action, names)
}

// The page whose header holds an action that runs on no record of a resource. None for the panel's own, which no page
// shows.
pub(super) fn of_page<U: PanelUser>(panel: &AnyPanel<U>, open: &OpenAction<'_, U>, action: &str) -> Option<String> {
    let page = open.page(panel).filter(|_| shows_pages(panel))?;
    let url = panel.url(&format!("/{}", page.slug()));
    Some(address(url.trim_end_matches('/'), action, Vec::new()))
}

fn on_resource<U: PanelUser>(
    panel: &AnyPanel<U>,
    resource: &dyn Resource<U>,
    on: RunsOn<'_>,
    action: &str,
    names: Vec<(String, String)>,
) -> Option<String> {
    let page = resource.actions().action_page(on, action);
    let path = match page.filter(|_| shows_pages(panel))? {
        ResourcePage::Index => String::new(),
        ResourcePage::Create => "/create".to_owned(),
        ResourcePage::Edit(key) => format!("/{}/edit", key_segment(key)),
        ResourcePage::View(key) => format!("/{}", key_segment(key)),
    };
    let url = panel.url(&format!("/{}{path}", resource.identity().slug()));
    Some(address(&url, action, names))
}

// A panel without UI has no page, and one with tenants none outside them.
pub(super) fn shows_pages<U: PanelUser>(panel: &AnyPanel<U>) -> bool {
    panel.has_ui && !panel.is_outside_tenant()
}

fn address(url: &str, action: &str, names: Vec<(String, String)>) -> String {
    let query = form_urlencoded::Serializer::new(String::new())
        .append_pair("action", action)
        .extend_pairs(names)
        .finish();
    format!("{url}?{query}")
}
