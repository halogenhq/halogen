//! The log's entries as a viewer sees them: their changes narrowed, when read, to the fields of the
//! record's form that the viewer may see now, so that an entry never shows a value that its record's
//! pages would hide from them, whatever they could see when it was written.

use std::collections::BTreeMap;
use std::sync::Arc;

use laravel::inertia::{self, Props, ProvidesScrollMetadata, ScrollMetadata};
use serde::Serialize;
use serde_json::{Map, Value};

use super::page::ActivityUrl;
use super::store::{ActivityRecord, StoredActivity};
use crate::events::{FieldChange, MASKED, Origin};
use crate::form::FieldAccess;
use crate::http::middleware::panel_user;
use crate::panel::AnyPanel;
use crate::schema::{self, ActivityKind, ActivityOrigin, ActivityOriginKind};
use crate::{PanelUser, Resource};

/// The events of the writes that have no action, which name their own kinds, with their labels' keys.
pub(crate) const WRITES: [(&str, ActivityKind, &str); 3] = [
    ("created", ActivityKind::Created, "activity.event.created"),
    ("updated", ActivityKind::Updated, "activity.event.updated"),
    ("deleted", ActivityKind::Deleted, "activity.event.deleted"),
];

/// The events that the panel records without a record, which `halogen::events` dispatches, with their
/// labels' keys.
pub(crate) const SECURITY: [(&str, &str); 6] = [
    ("logged_in", "activity.event.logged_in"),
    ("logged_out", "activity.event.logged_out"),
    ("password_reset", "activity.event.password_reset"),
    ("authorization_denied", "activity.event.authorization_denied"),
    ("export_downloaded", "activity.event.export_downloaded"),
    ("import_started", "activity.event.import_started"),
];

/// The details of the security events, with their labels' keys.
const DETAILS: [(&str, &str); 5] = [
    ("ip", "activity.detail.ip"),
    ("method", "activity.detail.method"),
    ("path", "activity.detail.path"),
    ("file", "activity.detail.file"),
    ("rows", "activity.detail.rows"),
];

/// How many entries a page of a record's timeline holds.
const PER_PAGE: u64 = 20;

/// The query parameter of the timeline's cursor.
const CURSOR: &str = "activity";

/// A page of a record's timeline, which serializes as `{ data }` for an infinite scroll prop, whose
/// cursors it carries.
#[derive(Serialize)]
struct TimelinePage {
    data: Vec<schema::ActivityEntry>,
    #[serde(skip)]
    scroll: ScrollMetadata,
}

impl ProvidesScrollMetadata for TimelinePage {
    fn scroll_metadata(&self) -> ScrollMetadata {
        self.scroll.clone()
    }
}

/// `props` with the View page's timeline of the record whose route key is `route_key`, when the
/// panel keeps an activity log of the resource and the policy's `view_activity`, or else its `view`,
/// lets `user` see it: `hasActivity`, the optional prop `activity`, which the page asks for as its
/// section scrolls into view, a page at a time, and `activityUrl`, the panel's Activity page
/// filtered by the record, when the user may open it.
pub(crate) async fn record_props<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    resource: &Arc<dyn Resource<U>>,
    route_key: &str,
    props: Props,
) -> laravel::Result<Props> {
    let (Some(log), Some(timeline)) = (panel.features.activity_log.as_ref(), resource.activity_log()) else {
        return Ok(props);
    };
    let Some(key) = timeline.activity_subject(user, route_key).await? else {
        return Ok(props);
    };
    let url = match &log.page {
        Some(ability) if ability.check(user).await?.allowed() => {
            let query = ActivityUrl::<U>::new()
                .record(resource.identity().slug(), &key)
                .query()?;
            Some(panel.url(&format!("/activity?{query}")))
        }
        _ => None,
    };
    let (panel, user, resource, store) = (
        panel.clone(),
        user.clone(),
        Arc::clone(resource),
        Arc::clone(&log.store),
    );
    let activity = inertia::scroll_with(async move || {
        let record = ActivityRecord {
            panel: &panel.path,
            resource: resource.identity().slug(),
            key: &key,
        };
        let page = store.timeline(record, PER_PAGE, CURSOR).await?;
        let narrowing = Narrowing::of(&*resource, &user).await?;
        let data = page
            .entries
            .into_iter()
            .map(|stored| entry(&panel, stored, Some(&narrowing), None))
            .collect::<laravel::Result<_>>()?;
        Ok::<_, laravel::Error>(TimelinePage {
            data,
            scroll: page.scroll,
        })
    })
    .optional();
    let props = props.with("hasActivity", true).with("activity", activity);
    Ok(match url {
        Some(url) => props.with("activityUrl", url),
        None => props,
    })
}

/// What a viewer may see of one resource's entries: the fields of its form that they may see, in
/// order, what they may see within those fields' items, and its actions' labels.
pub(crate) struct Narrowing {
    model_label: String,
    fields: Vec<Shown>,
    access: FieldAccess,
    actions: BTreeMap<String, String>,
}

/// A field of the form that the viewer may see, with what formats its values.
struct Shown {
    name: String,
    label: String,
    component: schema::Component,
}

impl Narrowing {
    /// What `user` may see of `resource`'s entries now.
    pub(crate) async fn of<U: PanelUser>(resource: &dyn Resource<U>, user: &U) -> laravel::Result<Self> {
        let (form, access) = resource.schema().form_for(user).await?;
        let mut fields = Vec::new();
        for component in &form.components {
            shown_fields(component, &mut fields);
        }
        let schema = resource.schema().declared();
        let actions = [
            &schema.table.record_actions,
            &schema.table.toolbar_actions,
            &schema.table.header_actions,
        ]
        .into_iter()
        .flatten()
        .flat_map(schema::ActionItem::actions)
        .map(|action| (action.name.clone(), action.label.clone()))
        .collect();
        Ok(Self {
            model_label: schema.model_label,
            fields,
            access,
            actions,
        })
    }

    /// `changes`, narrowed to the fields that the viewer may see, in the form's order, without the
    /// values of the fields of a list's items that they may not see, a masked value showing only
    /// that it changed.
    fn changes(&self, changes: &[FieldChange]) -> Vec<schema::ActivityChange> {
        self.fields
            .iter()
            .filter_map(|shown| {
                let change = changes.iter().find(|change| change.field == shown.name)?;
                let masked = [&change.old, &change.new]
                    .into_iter()
                    .any(|value| value.as_str() == Some(MASKED));
                let value = |value: &Value| {
                    if masked {
                        Value::Null
                    } else {
                        self.access.shown_value(&shown.name, value.clone())
                    }
                };
                Some(schema::ActivityChange {
                    field: shown.name.clone(),
                    label: shown.label.clone(),
                    old: value(&change.old),
                    new: value(&change.new),
                    masked,
                    component: (!masked).then(|| shown.component.clone()),
                })
            })
            .collect()
    }
}

/// Adds the fields of a form component that the viewer sees to `fields`, and its children's when it
/// is a layout. A field's own children, such as a repeater's, are its items rather than fields of the
/// record.
fn shown_fields(component: &schema::Component, fields: &mut Vec<Shown>) {
    let props: &Map<String, Value> = &component.props;
    if let Some(Value::String(name)) = props.get("name") {
        let label = props.get("label").and_then(Value::as_str).unwrap_or(name);
        fields.push(Shown {
            name: name.clone(),
            label: label.to_owned(),
            component: component.clone(),
        });
        return;
    }
    for child in props.get("children").and_then(Value::as_array).into_iter().flatten() {
        if let Ok(child) = serde_json::from_value::<schema::Component>(child.clone()) {
            shown_fields(&child, fields);
        }
    }
}

/// `stored` as a viewer sees it: its changes narrowed by `narrowing`, its record's View page at
/// `record_url`, and its event in the panel's words.
pub(crate) fn entry<U: PanelUser>(
    panel: &AnyPanel<U>,
    stored: StoredActivity<U>,
    narrowing: Option<&Narrowing>,
    record_url: Option<String>,
) -> laravel::Result<schema::ActivityEntry> {
    let actor = match &stored.actor {
        Some(actor) => Some(panel_user(panel, actor, &serde_json::to_value(actor)?)?),
        None => None,
    };
    let security = SECURITY.iter().find(|(name, _)| *name == stored.event);
    let (kind, label) = if let Some((_, kind, key)) = WRITES.iter().find(|(name, ..)| *name == stored.event) {
        (*kind, panel.trans(key, &[]))
    } else if let Some((_, key)) = security.filter(|_| stored.record_key.is_none()) {
        (ActivityKind::Security, panel.trans(key, &[]))
    } else {
        let kind = match stored.batch {
            Some(_) => ActivityKind::BulkAction,
            None => ActivityKind::Action,
        };
        let label = narrowing
            .and_then(|narrowing| narrowing.actions.get(&stored.event))
            .cloned()
            .unwrap_or_else(|| headline(&stored.event));
        (kind, label)
    };
    let changes = match (narrowing, kind) {
        (Some(narrowing), _) => narrowing.changes(&stored.changes),
        (None, ActivityKind::Security) => details(panel, &stored.changes),
        (None, _) => Vec::new(),
    };
    Ok(schema::ActivityEntry {
        id: stored.id,
        kind,
        event: stored.event,
        label,
        actor,
        origin: origin(stored.origin),
        resource_label: narrowing.map(|narrowing| narrowing.model_label.clone()),
        resource: stored.resource,
        record_key: stored.record_key,
        record_url,
        batch_size: stored.batch_size.filter(|_| kind == ActivityKind::BulkAction),
        changes,
        created_at: stored.created_at,
    })
}

/// Where an entry comes from as the page shows it: nothing for the panel's own pages, and the client's
/// name, never its token, for a client.
fn origin(origin: Origin) -> Option<ActivityOrigin> {
    let (kind, client) = match origin {
        Origin::Mcp { client, .. } => (ActivityOriginKind::Mcp, Some(client)),
        Origin::Api { client, .. } => (ActivityOriginKind::Api, Some(client)),
        Origin::Assistant => (ActivityOriginKind::Assistant, None),
        Origin::Panel => return None,
    };
    Some(ActivityOrigin { kind, client })
}

/// The actor's name as the log reads it, with the client that acted as them: "Minh Nguyen via
/// Claude".
pub(crate) fn actor_name<U: PanelUser>(panel: &AnyPanel<U>, entry: &schema::ActivityEntry) -> Option<String> {
    let name = entry.actor.as_ref()?.name.clone();
    let Some(origin) = &entry.origin else {
        return Some(name);
    };
    Some(match (origin.kind, &origin.client) {
        (ActivityOriginKind::Mcp, Some(client)) => panel.trans("activity.via", &[("name", &name), ("client", client)]),
        (ActivityOriginKind::Mcp, None) => name,
        (ActivityOriginKind::Api, _) => panel.trans("activity.via_api", &[("name", &name)]),
        (ActivityOriginKind::Assistant, _) => panel.trans("activity.via_assistant", &[("name", &name)]),
    })
}

/// A security event's details, such as the address that a login came from, as changes from nothing.
fn details<U: PanelUser>(panel: &AnyPanel<U>, changes: &[FieldChange]) -> Vec<schema::ActivityChange> {
    changes
        .iter()
        .map(|change| schema::ActivityChange {
            field: change.field.clone(),
            label: DETAILS
                .iter()
                .find(|(field, _)| *field == change.field)
                .map_or_else(|| headline(&change.field), |(_, key)| panel.trans(key, &[])),
            old: Value::Null,
            new: change.new.clone(),
            masked: false,
            component: None,
        })
        .collect()
}

/// An action's wire name as a label, for an action that the resource no longer has: `send_reminder`
/// reads "Send reminder".
fn headline(name: &str) -> String {
    let words = name.replace(['_', '-'], " ");
    let mut chars = words.chars();
    chars
        .next()
        .map(|first| first.to_uppercase().chain(chars).collect())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn narrowing() -> Narrowing {
        let form: schema::Component = serde_json::from_value(json!({
            "component": "Section",
            "children": [
                { "component": "TextInput", "name": "title", "label": "Title" },
                { "component": "TextInput", "name": "password", "label": "Password" },
            ],
        }))
        .unwrap();
        let mut fields = Vec::new();
        shown_fields(&form, &mut fields);
        Narrowing {
            model_label: "post".into(),
            fields,
            access: FieldAccess::default(),
            actions: BTreeMap::new(),
        }
    }

    fn change(field: &str, old: Value, new: Value) -> FieldChange {
        FieldChange {
            field: field.into(),
            old,
            new,
        }
    }

    #[test]
    fn changes_are_narrowed_to_the_fields_the_viewer_sees_in_the_forms_order() {
        let changes = narrowing().changes(&[
            change("salary", json!(1), json!(2)),
            change("password", json!(MASKED), json!(MASKED)),
            change("title", json!("Draft"), json!("Final")),
        ]);
        let fields: Vec<_> = changes.iter().map(|change| change.field.as_str()).collect();
        assert_eq!(fields, ["title", "password"]);
        assert_eq!(changes[0].label, "Title");
        assert_eq!((&changes[0].old, &changes[0].new), (&json!("Draft"), &json!("Final")));
        assert_eq!(changes[0].component.as_ref().unwrap().component, "TextInput");
    }

    #[test]
    fn a_masked_change_shows_only_that_it_changed() {
        let changes = narrowing().changes(&[change("password", Value::Null, json!(MASKED))]);
        assert!(changes[0].masked);
        assert_eq!((&changes[0].old, &changes[0].new), (&Value::Null, &Value::Null));
        assert!(changes[0].component.is_none());
    }

    #[test]
    fn the_fields_of_list_items_that_the_viewer_may_not_see_leave_both_values() {
        let form: schema::Component = serde_json::from_value(json!({
            "component": "Section",
            "children": [
                { "component": "Repeater", "name": "members", "label": "Members" },
                { "component": "Builder", "name": "sections", "label": "Sections" },
            ],
        }))
        .unwrap();
        let mut fields = Vec::new();
        shown_fields(&form, &mut fields);
        let narrowing = Narrowing {
            model_label: "post".into(),
            fields,
            access: FieldAccess::hiding_item_fields(&["members", "sections.sponsor"], &["email", "fee"]),
            actions: BTreeMap::new(),
        };
        let changes = narrowing.changes(&[
            change(
                "members",
                json!([{ "name": "Ann", "email": "ann@example.com" }]),
                json!([{ "name": "Ann", "email": "ann@example.org" }, { "name": "Bo", "email": "bo@example.com" }]),
            ),
            change(
                "sections",
                json!([{ "type": "sponsor", "data": { "name": "Acme", "fee": 900 } }]),
                json!([
                    { "type": "sponsor", "data": { "name": "Acme", "fee": 1200 } },
                    { "type": "heading", "data": { "content": "News", "fee": "not a sponsor's" } },
                ]),
            ),
        ]);
        assert_eq!(changes[0].old, json!([{ "name": "Ann" }]));
        assert_eq!(changes[0].new, json!([{ "name": "Ann" }, { "name": "Bo" }]));
        assert_eq!(
            changes[1].old,
            json!([{ "type": "sponsor", "data": { "name": "Acme" } }])
        );
        assert_eq!(
            changes[1].new,
            json!([
                { "type": "sponsor", "data": { "name": "Acme" } },
                { "type": "heading", "data": { "content": "News", "fee": "not a sponsor's" } },
            ])
        );
    }

    #[test]
    fn a_missing_actions_name_reads_as_a_headline() {
        assert_eq!(headline("send_reminder"), "Send reminder");
    }
}
