// Changes are narrowed as they are read to the fields that the viewer may see now, so that an entry never shows a value
// that its record's pages would hide.

use std::collections::BTreeMap;
use std::sync::Arc;

use laravel::inertia::{self, Props, ProvidesScrollMetadata, ScrollMetadata};
use laravel::str::Str;
use serde::Serialize;
use serde_json::{Map, Value};

use super::PAGE_SAVED;
use super::items::{self, holds_same_items, in_form, item_keys};
use super::links::{self, ShownManager};
use super::names;
use super::page::ActivityUrl;
use super::restore::{self, Restorer};
use super::store::{ActivityRecord, StoredActivity, UserActivity};
use crate::action::form_action::FormActionEntry;
use crate::events::{FieldChange, MASKED, Origin};
use crate::form::passwords::Passwords;
use crate::form::{Field, FieldAccess, FormSpec, translatable};
use crate::http::middleware::panel_user;
use crate::i18n::{self, ACTIVITY_EVENT};
use crate::icon_nodes;
use crate::page::SubPage;
use crate::panel::AnyPanel;
use crate::resource::unseen::Unseen;
use crate::resource::{ErasedRecord, bound_slug, key_segment};
use crate::resource::{PageReader, Seen};
use crate::schema::props::OptionLabels;
use crate::schema::{self, ActivityKind, ActivityOrigin, ActivityOriginKind};
use crate::{PanelUser, Resource};

pub(crate) const WRITES: [(&str, ActivityKind, &str); 6] = [
    ("created", ActivityKind::Created, "activity.event.created"),
    ("updated", ActivityKind::Updated, "activity.event.updated"),
    (restore::EVENT, ActivityKind::Updated, "activity.event.values_restored"),
    ("deleted", ActivityKind::Deleted, "activity.event.deleted"),
    (
        "files_not_deleted",
        ActivityKind::Deleted,
        "activity.event.files_not_deleted",
    ),
    (PAGE_SAVED, ActivityKind::Updated, "activity.event.page_saved"),
];

pub(crate) const SECURITY: [(&str, &str); 30] = [
    ("logged_in", "activity.event.logged_in"),
    ("logged_out", "activity.event.logged_out"),
    ("logged_out_for_inactivity", "activity.event.logged_out_for_inactivity"),
    ("login_expired", "activity.event.login_expired"),
    ("password_reset", "activity.event.password_reset"),
    ("password_changed", "activity.event.password_changed"),
    ("other_devices_logged_out", "activity.event.other_devices_logged_out"),
    ("second_factor_failed", "activity.event.second_factor_failed"),
    ("second_factor_enabled", "activity.event.second_factor_enabled"),
    ("second_factor_disabled", "activity.event.second_factor_disabled"),
    (
        "recovery_codes_regenerated",
        "activity.event.recovery_codes_regenerated",
    ),
    ("passkey_added", "activity.event.passkey_added"),
    ("passkey_removed", "activity.event.passkey_removed"),
    ("email_change_requested", "activity.event.email_change_requested"),
    ("email_changed", "activity.event.email_changed"),
    ("email_change_reverted", "activity.event.email_change_reverted"),
    ("impersonation_started", "activity.event.impersonation_started"),
    ("impersonation_stopped", "activity.event.impersonation_stopped"),
    ("access_token_created", "activity.event.access_token_created"),
    ("access_token_revoked", "activity.event.access_token_revoked"),
    ("ai_client_authorized", "activity.event.ai_client_authorized"),
    ("ai_client_revoked", "activity.event.ai_client_revoked"),
    ("ai_scope_elevated", "activity.event.ai_scope_elevated"),
    ("account_deleted", "activity.event.account_deleted"),
    ("authorization_denied", "activity.event.authorization_denied"),
    ("export_downloaded", "activity.event.export_downloaded"),
    ("import_started", "activity.event.import_started"),
    ("import_finished", "activity.event.import_finished"),
    ("import_failed", "activity.event.import_failed"),
    ("import_cancelled", "activity.event.import_cancelled"),
];

const DETAILS: [(&str, &str); 14] = [
    ("ip", "activity.detail.ip"),
    ("account", "activity.detail.account"),
    ("factor", "activity.detail.factor"),
    ("token", "activity.detail.token"),
    ("scopes", "activity.detail.scopes"),
    ("client", "activity.detail.client"),
    ("client_id", "activity.detail.client_id"),
    ("issuer", "activity.detail.issuer"),
    ("method", "activity.detail.method"),
    ("path", "activity.detail.path"),
    ("file", "activity.detail.file"),
    ("rows", "activity.detail.rows"),
    ("written", "activity.detail.written"),
    ("refused", "activity.detail.refused"),
];

const FACTORS: [(&str, &str); 4] = [
    ("app", "auth.multi_factor.app.label"),
    ("email", "auth.multi_factor.email.label"),
    ("passkey", "auth.multi_factor.passkey.label"),
    ("recovery_code", "auth.multi_factor.recovery_code"),
];

const PER_PAGE: u64 = 20;

const CURSOR: &str = "activity";

#[derive(Serialize)]
struct TimelinePage {
    #[serde(flatten)]
    page: schema::ActivityPage,
    #[serde(skip)]
    scroll: ScrollMetadata,
}

impl ProvidesScrollMetadata for TimelinePage {
    fn scroll_metadata(&self) -> ScrollMetadata {
        self.scroll.clone()
    }
}

pub(crate) async fn record_props<U: PanelUser>(
    panel: &Arc<AnyPanel<U>>,
    user: &U,
    resource: &Arc<dyn Resource<U>>,
    owner: &Seen<PageReader>,
    route_key: &str,
    props: Props,
) -> laravel::Result<Props> {
    let (Some(log), Some(timeline)) = (panel.features.activity_log.as_ref(), resource.activity_log()) else {
        return Ok(props);
    };
    let restorable = timeline.is_restorable();
    let owner = owner.read();
    let subject = timeline.activity_subject(user, owner.record());
    let Some(key) = owner.reading(Some(user), subject).await? else {
        return Ok(props);
    };
    // The View page shows the record, which its user may view, and its sub-navigation asked about the pages already.
    let opened = owner
        .reading(Some(user), opened_pages(&**resource, user, owner.record()))
        .await?;
    let name = names::name_of(panel, &**resource);
    let url = match &log.page {
        Some(ability) if ability.check(user).await?.allowed() => {
            let query = ActivityUrl::<U>::new().record(&name, &key).query()?;
            Some(panel.url(&format!("/activity?{query}")))
        }
        _ => None,
    };
    let base = panel.url(&format!(
        "/{}/{}/activity",
        bound_slug(resource.identity().slug()),
        key_segment(route_key)
    ));
    let (panel, user, resource, store, route_key) = (
        Arc::clone(panel),
        user.clone(),
        Arc::clone(resource),
        Arc::clone(&log.store),
        route_key.to_owned(),
    );
    let activity = inertia::scroll_with(async move || {
        let place = panel.rows_place();
        let record = ActivityRecord {
            panel: place.key(),
            resource: &name,
            key: &key,
        };
        let page = store.timeline(record, PER_PAGE, CURSOR).await?;
        let narrowing = Narrowing::of(&panel, &*resource, &user).await?;
        let restorer = if restorable {
            restorer(&*resource, &user, &route_key).await?
        } else {
            None
        };
        let sources = restored_from(&*store, place.key(), &page.entries).await?;
        let mut data = Vec::new();
        for stored in &page.entries {
            let source = stored.restored_from.as_ref().and_then(|id| sources.get(id)).cloned();
            let mut entry = entry(&panel, stored.clone(), Some(&narrowing), &opened, None)?;
            entry.restored_from = source;
            if let Some(restorer) = &restorer {
                restorer.mark(&mut entry, &stored.changes, || format!("{base}/{}/restore", stored.id));
            }
            data.push(entry);
        }
        let mut named: Vec<_> = page
            .entries
            .iter()
            .zip(&mut data)
            .map(|(stored, entry)| items::Shown {
                stored: &stored.changes,
                tenant: stored.tenant.as_deref(),
                changes: &mut entry.changes,
            })
            .collect();
        narrowing.name(&panel, &user, &mut named).await?;
        Ok::<_, laravel::Error>(TimelinePage {
            page: schema::ActivityPage {
                icon_nodes: icon_nodes::of(&data),
                data,
            },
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

// What the viewer may restore of the record, when its policy lets them update it.
async fn restorer<U: PanelUser>(resource: &dyn Resource<U>, user: &U, key: &str) -> laravel::Result<Option<Restorer>> {
    match resource.reads().edit_record(user, key).await {
        Ok(record) => Ok(Some(Restorer::of(resource, &record))),
        Err(error) if error.status().is_client_error() => Ok(None),
        Err(error) => Err(error),
    }
}

// The entries that the restores of `entries` restored from, by ID, while the log keeps them.
async fn restored_from<U>(
    store: &dyn UserActivity<U>,
    panel: &str,
    entries: &[StoredActivity<U>],
) -> laravel::Result<BTreeMap<String, schema::ActivityRestoredFrom>> {
    let ids: Vec<String> = entries.iter().filter_map(|entry| entry.restored_from.clone()).collect();
    if ids.is_empty() {
        return Ok(BTreeMap::new());
    }
    Ok(store
        .find(panel, &ids)
        .await?
        .into_iter()
        .map(|source| {
            let from = schema::ActivityRestoredFrom {
                id: source.id.clone(),
                created_at: source.created_at,
            };
            (source.id, from)
        })
        .collect())
}

pub(crate) struct Narrowing<'a> {
    pub(super) model_label: String,
    // The fields that the form and the record's pages declare, whoever sees them.
    declared: Vec<&'a Field>,
    fields: Vec<Shown>,
    access: Arc<FieldAccess>,
    unseen: Unseen,
    actions: BTreeMap<String, RunLabel>,
    // The fields that a record page alone shows, each with the page's slug and the viewer's access to its form.
    page_fields: Vec<(String, Arc<FieldAccess>, Shown)>,
    // The fields whose passwords an entry of an earlier release may hold.
    passwords: Passwords,
    // The relation managers whose related records the viewer lists, by their props.
    managers: BTreeMap<String, ShownManager>,
    // The panel's content locales, a translatable field's change showing for each.
    locales: Vec<schema::ContentLocale>,
    shows_titles: bool,
}

/// What the log says of an action's runs: the label that the action gives them, or else what the catalogs call its event,
/// or else "Ran" with the trigger's label.
#[derive(Debug, Clone)]
pub(crate) struct RunLabel {
    label: String,
    past: Option<String>,
}

impl RunLabel {
    pub(crate) fn of(action: schema::Action) -> (String, Self) {
        let label = Self {
            label: action.label,
            past: action.past_label,
        };
        (action.name, label)
    }

    pub(crate) fn text<U: PanelUser>(self, panel: &AnyPanel<U>, event: &str) -> String {
        self.past
            .or_else(|| worded(panel, event))
            .unwrap_or_else(|| panel.trans("activity.ran", &[("label", &self.label)]))
    }
}

fn worded<U: PanelUser>(panel: &AnyPanel<U>, event: &str) -> Option<String> {
    let key = format!("{ACTIVITY_EVENT}{event}");
    let label = panel.localization.translator.lookup(&i18n::locale(), &key)?;
    (!label.is_empty()).then(|| label.into_owned())
}

struct Shown {
    name: String,
    label: String,
    component: schema::Component,
    // The fields of the related record that a layout edits.
    related: Option<Vec<Shown>>,
}

impl Shown {
    fn is_hidden_on_edit(&self) -> bool {
        let hidden = self.component.props.get("hiddenOn").and_then(Value::as_array);
        hidden.is_some_and(|operations| operations.iter().any(|operation| operation == "edit"))
    }
}

/// The slugs of the pages of `record` that `user`, whom the resource's policy lets view it, may open on it, with the props
/// of its relation managers whose `is_visible` shows them on it.
pub async fn opened_pages<U: PanelUser>(
    resource: &dyn Resource<U>,
    user: &U,
    record: &ErasedRecord<'_>,
) -> laravel::Result<Vec<String>> {
    let mut opened = links::visible_managers(resource, user, record).await?;
    for page in resource.navigation().sub_navigation() {
        if let SubPage::Page(page) = page.kind()
            && page.allows(user, record).await?
        {
            opened.push(page.slug().to_owned());
        }
    }
    Ok(opened)
}

impl<'a> Narrowing<'a> {
    pub(crate) async fn of<U: PanelUser>(
        panel: &AnyPanel<U>,
        resource: &'a dyn Resource<U>,
        user: &U,
    ) -> laravel::Result<Self> {
        let access = resource.schema().field_access(user).await?;
        let form = resource.schema().form_schema_for(&access);
        let mut fields = Vec::new();
        for component in &form.components {
            shown_fields(component, &mut fields);
        }
        let fields = one_for_each_column(fields);
        let schema = resource.schema().declared();
        let actions = action_labels(resource).into_iter().collect();
        let mut unseen = Unseen::of(panel, resource, user).await?;
        let mut passwords = Passwords::of(resource.schema().form_fields().iter().copied());
        // A field that one of the record's pages hides from the viewer stays out, whichever shows it.
        let mut page_fields: Vec<(String, Arc<FieldAccess>, Shown)> = Vec::new();
        for page in resource.navigation().sub_navigation() {
            let SubPage::Page(page) = page.kind() else {
                continue;
            };
            let (shown, page_access) = page.form().schema_for(user).await?;
            unseen.add(Unseen::between(&page.form().to_schema(), &shown)?);
            passwords.add(Passwords::of(page.form().fields()));
            let page_access = Arc::new(page_access);
            let mut own = Vec::new();
            for component in &shown.components {
                shown_fields(component, &mut own);
            }
            for field in own {
                let known = fields.iter().any(|shown| shown.name == field.name)
                    || page_fields.iter().any(|(_, _, shown)| shown.name == field.name);
                if !known {
                    page_fields.push((page.slug().to_owned(), Arc::clone(&page_access), field));
                }
            }
        }
        // A title that the resource computes may read any field, so one that is hidden hides it.
        let title = schema
            .record_title_attribute
            .filter(|_| !resource.identity().has_own_title());
        let shows_titles = match &title {
            Some(attribute) => !unseen.holds(attribute),
            None => unseen.is_empty(),
        };
        Ok(Self {
            model_label: schema.model_label,
            declared: items::fields_of(resource),
            fields,
            access,
            unseen,
            actions,
            page_fields,
            passwords,
            managers: links::shown_managers(panel, resource, user).await?,
            locales: content_locales(),
            shows_titles,
        })
    }

    pub(crate) async fn of_page<U: PanelUser>(
        title: String,
        form: &'a FormSpec,
        actions: Vec<(String, RunLabel)>,
        user: &U,
    ) -> laravel::Result<Self> {
        let (shown, access) = form.schema_for(user).await?;
        let mut fields = Vec::new();
        for component in &shown.components {
            shown_fields(component, &mut fields);
        }
        let fields = one_for_each_column(fields);
        Ok(Self {
            declared: form.fields().collect(),
            fields,
            unseen: Unseen::between(&form.to_schema(), &shown)?,
            access: Arc::new(access),
            passwords: Passwords::of(form.fields()),
            ..Self::of_actions(title, actions)
        })
    }

    // A page without a form has no changes to show, but the runs of its header actions.
    pub(crate) fn of_actions(title: String, actions: Vec<(String, RunLabel)>) -> Self {
        Self {
            model_label: title,
            declared: Vec::new(),
            fields: Vec::new(),
            unseen: Unseen::default(),
            access: Arc::default(),
            actions: actions.into_iter().collect(),
            page_fields: Vec::new(),
            passwords: Passwords::default(),
            managers: BTreeMap::new(),
            locales: content_locales(),
            shows_titles: false,
        }
    }

    /// Whether the viewer may see the titles that the entries keep of the records.
    pub(crate) fn shows_titles(&self) -> bool {
        self.shows_titles
    }

    /// Gives the changes of `entries` the titles of the records that they name.
    pub(crate) async fn name<U: PanelUser>(
        &self,
        panel: &AnyPanel<U>,
        user: &U,
        entries: &mut [items::Shown<'_>],
    ) -> laravel::Result<()> {
        items::name(panel, user, &self.declared, entries).await?;
        links::name(panel, user, &self.managers, entries).await
    }

    /// What the viewer sees of `changes`, which a write would make or an entry holds, with the titles of the records
    /// that they name.
    pub(crate) async fn named_changes<U: PanelUser>(
        &self,
        panel: &AnyPanel<U>,
        user: &U,
        changes: &[FieldChange],
    ) -> laravel::Result<Vec<schema::ActivityChange>> {
        let mut shown = self.changes(changes, &[]);
        let entry = items::Shown {
            stored: changes,
            tenant: None,
            changes: &mut shown,
        };
        self.name(panel, user, &mut [entry]).await?;
        Ok(shown)
    }

    // `opened` names the pages of the record that the viewer may open, whose own fields show, and its relation managers
    // that show by their own rule.
    pub(crate) fn changes(&self, changes: &[FieldChange], opened: &[String]) -> Vec<schema::ActivityChange> {
        let changes = &self.passwords.mask(changes.to_vec());
        let pages = self
            .page_fields
            .iter()
            .filter(|(page, ..)| opened.contains(page))
            .filter(|(_, _, shown)| !self.unseen.holds(&shown.name))
            .flat_map(|(_, access, shown)| self.field_changes(shown, access, changes));
        self.fields
            .iter()
            .filter(|shown| !self.unseen.holds(&shown.name))
            .flat_map(|shown| match &shown.related {
                Some(fields) => self.related_changes(shown, fields, changes),
                None => self.field_changes(shown, &self.access, changes),
            })
            .chain(pages)
            .chain(links::linked(&self.managers, changes, opened))
            .chain(reported(changes))
            .collect()
    }

    // A translatable field's change is one for each content locale whose value the write changed, named after the
    // locale, as `summary.vi`, and shown as a field of that locale alone. The field's rule on who sees it holds for
    // every locale.
    fn field_changes(
        &self,
        shown: &Shown,
        access: &FieldAccess,
        changes: &[FieldChange],
    ) -> Vec<schema::ActivityChange> {
        let Some(change) = self.change(shown, access, changes) else {
            return Vec::new();
        };
        let is_translatable = shown.component.props.get("translatable") == Some(&Value::Bool(true));
        if !is_translatable || change.masked || self.locales.is_empty() {
            return vec![change];
        }
        let mut component = shown.component.clone();
        component.props.remove("translatable");
        component.props.remove("requiredLocales");
        let value = |map: &Value, code: &str| map.get(code).cloned().unwrap_or(Value::Null);
        self.locales
            .iter()
            .map(|locale| schema::ActivityChange {
                field: format!("{}.{}", change.field, locale.code),
                label: format!("{} ({})", change.label, locale.label),
                old: value(&change.old, &locale.code),
                new: value(&change.new, &locale.code),
                masked: false,
                component: Some(component.clone()),
                item_keys: BTreeMap::new(),
                option_labels: OptionLabels::default(),
                restorable: false,
            })
            .filter(|change| change.old != change.new)
            .collect()
    }

    // The fields of a related record that a save of the form changed, each named after the relation.
    fn related_changes(
        &self,
        layout: &Shown,
        fields: &[Shown],
        changes: &[FieldChange],
    ) -> Vec<schema::ActivityChange> {
        let Some(change) = form_change(changes, &layout.name) else {
            return Vec::new();
        };
        let shown = |value: &Value| self.shown_value(&self.access, &layout.name, value);
        let (old, new) = (shown(&change.old), shown(&change.new));
        let value = |record: &Value, name: &str| record.get(name).cloned().unwrap_or_default();
        let declared = |name: &str| {
            let kinds = self.declared(&layout.name)?.items()?.kinds();
            kinds
                .into_iter()
                .flat_map(|kind| kind.form.fields())
                .find(|field| field.name() == name)
        };
        fields
            .iter()
            .filter_map(|field| {
                let (old, new) = (value(&old, &field.name), value(&new, &field.name));
                let masked = old == MASKED || new == MASKED;
                let declared = declared(&field.name);
                let shown = |value: Value| match declared {
                    _ if masked => Value::Null,
                    Some(declared) => in_form(&field.component, declared, &value),
                    None => value,
                };
                let (old, new) = (shown(old), shown(new));
                if !masked && (old == new || declared.is_some_and(|field| holds_same_items(field, &old, &new))) {
                    return None;
                }
                let path = format!("{}.{}", layout.name, field.name);
                Some(schema::ActivityChange {
                    label: format!("{}: {}", layout.label, field.label),
                    old,
                    new,
                    masked,
                    component: (!masked).then(|| field.component.clone()),
                    item_keys: declared
                        .filter(|_| !masked)
                        .map(|declared| item_keys(&field.component, declared, &path))
                        .unwrap_or_default(),
                    option_labels: OptionLabels::default(),
                    restorable: false,
                    field: path,
                })
            })
            .collect()
    }

    fn shown_value(&self, access: &FieldAccess, field: &str, value: &Value) -> Value {
        let value = access.unseen().left_out_of_field(field, value.clone());
        self.unseen.left_out_of_field(field, value)
    }

    fn change(&self, shown: &Shown, access: &FieldAccess, changes: &[FieldChange]) -> Option<schema::ActivityChange> {
        let change = form_change(changes, &shown.name)?;
        let masked = [&change.old, &change.new]
            .into_iter()
            .any(|value| value.as_str() == Some(MASKED));
        let field = self.declared(&shown.name).filter(|_| !masked);
        let value = |value: &Value| {
            if masked {
                return Value::Null;
            }
            let value = self.shown_value(access, &shown.name, value);
            field.map_or(value.clone(), |field| in_form(&shown.component, field, &value))
        };
        let (old, new) = (value(&change.old), value(&change.new));
        if field.is_some_and(|field| holds_same_items(field, &old, &new)) {
            return None;
        }
        Some(schema::ActivityChange {
            field: shown.name.clone(),
            label: shown.label.clone(),
            old,
            new,
            masked,
            component: (!masked).then(|| shown.component.clone()),
            item_keys: field
                .map(|field| item_keys(&shown.component, field, &shown.name))
                .unwrap_or_default(),
            option_labels: OptionLabels::default(),
            restorable: false,
        })
    }

    fn declared(&self, name: &str) -> Option<&'a Field> {
        self.declared.iter().find(|field| field.name() == name).copied()
    }
}

fn form_change<'a>(changes: &'a [FieldChange], field: &str) -> Option<&'a FieldChange> {
    changes
        .iter()
        .find(|change| change.label.is_none() && change.field == field)
}

// What an action reported that it changed beyond the record's columns, under the label that it gave each, which no
// field of the form shows.
fn reported(changes: &[FieldChange]) -> impl Iterator<Item = schema::ActivityChange> + '_ {
    changes.iter().filter_map(|change| {
        let label = change.label.clone()?;
        let masked = [&change.old, &change.new]
            .into_iter()
            .any(|value| value.as_str() == Some(MASKED));
        let value = |value: &Value| if masked { Value::Null } else { value.clone() };
        Some(schema::ActivityChange {
            field: change.field.clone(),
            label,
            old: value(&change.old),
            new: value(&change.new),
            masked,
            component: None,
            item_keys: BTreeMap::new(),
            option_labels: OptionLabels::default(),
            restorable: false,
        })
    })
}

fn content_locales() -> Vec<schema::ContentLocale> {
    translatable::current()
        .map(|locales| locales.available)
        .unwrap_or_default()
}

// Of two fields that write one column, each on a page of its own, the edit page's tells of its changes.
fn one_for_each_column(fields: Vec<Shown>) -> Vec<Shown> {
    let mut chosen: Vec<Shown> = Vec::new();
    for field in fields {
        match chosen.iter_mut().find(|other| other.name == field.name) {
            Some(other) if other.is_hidden_on_edit() => *other = field,
            Some(_) => {}
            None => chosen.push(field),
        }
    }
    chosen
}

// A repeater's children are its items, not fields of the record.
fn shown_fields(component: &schema::Component, fields: &mut Vec<Shown>) {
    let props: &Map<String, Value> = &component.props;
    if let Some(Value::String(name)) = props.get("name") {
        let label = props.get("label").and_then(Value::as_str).unwrap_or(name);
        fields.push(Shown {
            name: name.clone(),
            label: label.to_owned(),
            component: component.clone(),
            related: None,
        });
        return;
    }
    let mut children = Vec::new();
    for child in props.get("children").and_then(Value::as_array).into_iter().flatten() {
        if let Ok(child) = serde_json::from_value::<schema::Component>(child.clone()) {
            shown_fields(&child, &mut children);
        }
    }
    let relationship = props.get("relationship").cloned().map(serde_json::from_value);
    let Some(Ok(schema::LayoutRelationship { name, label, .. })) = relationship else {
        fields.append(&mut children);
        return;
    };
    fields.push(Shown {
        name,
        label,
        component: component.clone(),
        related: Some(one_for_each_column(children)),
    });
}

/// The name of each action of `resource`, in its list, its pages' headers and its form, and what the log says of its runs.
pub(super) fn action_labels<U: PanelUser>(resource: &dyn Resource<U>) -> Vec<(String, RunLabel)> {
    let table = resource.schema().declared().table;
    let headers = resource.schema().page_headers();
    [
        &table.record_actions,
        &table.toolbar_actions,
        &table.header_actions,
        &headers.index,
        &headers.create,
        &headers.edit,
        &headers.view,
    ]
    .into_iter()
    .chain(headers.others.iter().map(|(_, actions)| actions))
    .flatten()
    .flat_map(schema::ActionItem::actions)
    .map(|action| RunLabel::of(action.clone()))
    .chain(form_action_labels(resource.schema().form_actions()))
    .collect()
}

/// The name of each of `actions`, a form's, and what the log says of its runs.
pub(crate) fn form_action_labels<'a>(
    actions: impl IntoIterator<Item = &'a FormActionEntry>,
) -> impl Iterator<Item = (String, RunLabel)> {
    actions.into_iter().map(|entry| RunLabel::of(entry.to_schema().action))
}

/// Whether `stored` tells what happened beside a write: a login, an export or a refused request.
pub(crate) fn is_security<U>(stored: &StoredActivity<U>) -> bool {
    stored.record_key.is_none() && SECURITY.iter().any(|(name, _)| *name == stored.event)
}

pub(crate) fn entry<U: PanelUser>(
    panel: &AnyPanel<U>,
    stored: StoredActivity<U>,
    narrowing: Option<&Narrowing<'_>>,
    opened: &[String],
    record_url: Option<String>,
) -> laravel::Result<schema::ActivityEntry> {
    let shown = |user: &U| panel_user(panel, user, &serde_json::to_value(user)?);
    let actor = stored.actor.as_ref().map(shown).transpose()?;
    let impersonator = stored.impersonator.as_ref().map(shown).transpose()?;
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
            .and_then(|narrowing| narrowing.actions.get(&stored.event).cloned())
            .or_else(|| {
                panel
                    .own_action_labels()
                    .remove(&stored.event)
                    .filter(|_| stored.resource.is_none())
            })
            .map(|label| label.text(panel, &stored.event))
            .or_else(|| worded(panel, &stored.event))
            .unwrap_or_else(|| headline(&stored.event));
        (kind, label)
    };
    let changes = match (narrowing, kind) {
        (Some(narrowing), _) => narrowing.changes(&stored.changes, opened),
        (None, ActivityKind::Security) => details(panel, &stored.changes),
        (None, _) => Vec::new(),
    };
    Ok(schema::ActivityEntry {
        id: stored.id,
        kind,
        event: stored.event,
        label,
        actor,
        origin: origin(stored.origin, impersonator.map(|user| user.name)),
        resource: stored.resource,
        record_key: stored.record_key,
        record_url,
        batch_size: stored.batch_size.filter(|_| kind == ActivityKind::BulkAction),
        changes,
        created_at: stored.created_at,
        restore_url: None,
        restored_from: None,
    })
}

// A client shows by its name, never its token.
fn origin(origin: Origin, impersonator: Option<String>) -> Option<ActivityOrigin> {
    let (kind, client, conversation) = match origin {
        Origin::Mcp { client, .. } => (ActivityOriginKind::Mcp, Some(client), None),
        Origin::Api { client, .. } => (ActivityOriginKind::Api, Some(client), None),
        Origin::Assistant { conversation } => (ActivityOriginKind::Assistant, None, Some(conversation)),
        Origin::Impersonation { .. } => (ActivityOriginKind::Impersonation, None, None),
        Origin::Panel => return None,
    };
    Some(ActivityOrigin {
        kind,
        client,
        conversation,
        impersonator,
    })
}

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
        (ActivityOriginKind::Impersonation, _) => match &origin.impersonator {
            Some(impersonator) => panel.trans("activity.by", &[("name", &name), ("impersonator", impersonator)]),
            None => panel.trans("activity.by_someone_else", &[("name", &name)]),
        },
    })
}

fn worded_factor<U: PanelUser>(panel: &AnyPanel<U>, change: &FieldChange) -> Value {
    FACTORS
        .iter()
        .find(|(factor, _)| change.field == "factor" && change.new == *factor)
        .map_or_else(|| change.new.clone(), |(_, key)| Value::String(panel.trans(key, &[])))
}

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
            new: worded_factor(panel, change),
            masked: false,
            component: None,
            item_keys: BTreeMap::new(),
            option_labels: OptionLabels::default(),
            restorable: false,
        })
        .collect()
}

fn headline(name: &str) -> String {
    name.replace(['_', '-'], " ").upper_first()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn the_events_beside_a_write_and_their_details_are_the_vectors() {
        let vectors: Value =
            serde_json::from_str(include_str!("../../../../conformance/vectors/stored-names.json")).unwrap();
        assert_eq!(vectors["events"], json!(SECURITY.map(|(event, _)| event)));
        assert_eq!(vectors["details"], json!(DETAILS.map(|(detail, _)| detail)));
        for (name, key) in SECURITY {
            assert_eq!(key, format!("activity.event.{name}"));
        }
        for (name, key) in DETAILS {
            assert_eq!(key, format!("activity.detail.{name}"));
        }
    }

    fn narrowing() -> Narrowing<'static> {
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
            declared: Vec::new(),
            fields,
            access: Arc::default(),
            unseen: Unseen::default(),
            actions: BTreeMap::new(),
            page_fields: Vec::new(),
            passwords: Passwords::default(),
            managers: BTreeMap::new(),
            locales: Vec::new(),
            shows_titles: true,
        }
    }

    fn change(field: &str, old: Value, new: Value) -> FieldChange {
        FieldChange {
            label: None,
            field: field.into(),
            old,
            new,
            ..FieldChange::default()
        }
    }

    #[test]
    fn changes_are_narrowed_to_the_fields_the_viewer_sees_in_the_forms_order() {
        let changes = narrowing().changes(
            &[
                change("salary", json!(1), json!(2)),
                change("password", json!(MASKED), json!(MASKED)),
                change("title", json!("Draft"), json!("Final")),
            ],
            &[],
        );
        let fields: Vec<_> = changes.iter().map(|change| change.field.as_str()).collect();
        assert_eq!(fields, ["title", "password"]);
        assert_eq!(changes[0].label, "Title");
        assert_eq!((&changes[0].old, &changes[0].new), (&json!("Draft"), &json!("Final")));
        assert_eq!(changes[0].component.as_ref().unwrap().component, "TextInput");
    }

    #[test]
    fn an_actions_own_changes_follow_the_forms_under_their_labels() {
        let reported = |field: &str, label: &str, old, new| FieldChange {
            label: Some(label.into()),
            ..change(field, old, new)
        };
        let changes = narrowing().changes(
            &[
                reported("title", "Headline", json!("a"), json!("b")),
                change("title", json!("Draft"), json!("Final")),
                reported("token", "Token", json!(MASKED), json!(MASKED)),
            ],
            &[],
        );
        let shown: Vec<_> = changes
            .iter()
            .map(|change| (change.label.as_str(), change.component.is_some(), change.masked))
            .collect();
        assert_eq!(
            shown,
            [
                ("Title", true, false),
                ("Headline", false, false),
                ("Token", false, true)
            ]
        );
        assert_eq!((&changes[1].old, &changes[1].new), (&json!("a"), &json!("b")));
        assert_eq!((&changes[2].old, &changes[2].new), (&Value::Null, &Value::Null));
    }

    #[test]
    fn a_related_records_changes_are_its_fields_named_after_the_relation() {
        let form: schema::Component = serde_json::from_value(json!({
            "component": "Group",
            "relationship": { "name": "venue", "key": "id", "label": "Venue" },
            "children": [
                { "component": "TextInput", "name": "name", "label": "Name" },
                { "component": "TextInput", "name": "city", "label": "City" },
            ],
        }))
        .unwrap();
        let mut fields = Vec::new();
        shown_fields(&form, &mut fields);
        let narrowing = Narrowing { fields, ..narrowing() };
        let venue = |name: &str| json!({ "id": 4, "name": name, "city": "Hanoi", "door_code": name });
        let changes = narrowing.changes(&[change("venue", venue("Hall"), venue("Barn"))], &[]);
        let [name] = &changes[..] else {
            panic!("{} changes show", changes.len());
        };
        assert_eq!(
            (name.field.as_str(), name.label.as_str()),
            ("venue.name", "Venue: Name")
        );
        assert_eq!((&name.old, &name.new), (&json!("Hall"), &json!("Barn")));
        let secret = |name: &str| json!({ "name": name, "city": MASKED });
        let changes = narrowing.changes(&[change("venue", secret("Hall"), secret("Hall"))], &[]);
        assert_eq!((changes.len(), changes[0].field.as_str()), (1, "venue.city"));
        assert!(changes[0].masked && changes[0].new.is_null() && changes[0].component.is_none());
        let created = narrowing.changes(&[change("venue", Value::Null, venue("Hall"))], &[]);
        assert_eq!(created.len(), 2);
        assert_eq!((&created[1].old, &created[1].new), (&Value::Null, &json!("Hanoi")));
    }

    #[test]
    fn a_related_records_column_with_a_field_on_each_page_changes_once() {
        let form: schema::Component = serde_json::from_value(json!({
            "component": "Group",
            "relationship": { "name": "venue", "key": "id", "label": "Venue" },
            "children": [
                { "component": "TextInput", "name": "name", "label": "First name", "hiddenOn": ["edit"] },
                { "component": "TextInput", "name": "name", "label": "Name", "hiddenOn": ["create"] },
            ],
        }))
        .unwrap();
        let mut fields = Vec::new();
        shown_fields(&form, &mut fields);
        let narrowing = Narrowing { fields, ..narrowing() };
        let venue = |name: &str| json!({ "id": 4, "name": name });
        let changes = narrowing.changes(&[change("venue", venue("Hall"), venue("Barn"))], &[]);
        let labels: Vec<_> = changes.iter().map(|change| change.label.as_str()).collect();
        assert_eq!(labels, ["Venue: Name"]);
    }

    #[test]
    fn a_translatable_fields_change_is_one_for_each_locale_that_it_changed() {
        let locales = [("en", "English"), ("vi", "Vietnamese")].map(|(code, label)| schema::ContentLocale {
            code: code.into(),
            label: label.into(),
        });
        let form: schema::Component = serde_json::from_value(json!({
            "component": "TextInput", "name": "summary", "label": "Summary", "translatable": true, "maxLength": 160,
        }))
        .unwrap();
        let mut fields = Vec::new();
        shown_fields(&form, &mut fields);
        let narrowing = Narrowing {
            fields,
            locales: locales.into(),
            ..narrowing()
        };
        let changes = narrowing.changes(
            &[change(
                "summary",
                json!({ "en": "Soft linen", "vi": "Vải lanh" }),
                json!({ "en": "Soft linen", "vi": "Vải lanh mềm", "fr": "Lin" }),
            )],
            &[],
        );
        let [vi] = &changes[..] else {
            panic!("{} changes show", changes.len());
        };
        assert_eq!(
            (vi.field.as_str(), vi.label.as_str()),
            ("summary.vi", "Summary (Vietnamese)")
        );
        assert_eq!((&vi.old, &vi.new), (&json!("Vải lanh"), &json!("Vải lanh mềm")));
        let component = vi.component.as_ref().unwrap();
        assert_eq!(component.props.get("translatable"), None);
        assert_eq!(component.props.get("maxLength"), Some(&json!(160)));

        let created = narrowing.changes(&[change("summary", Value::Null, json!({ "en": "Soft linen" }))], &[]);
        let fields: Vec<_> = created.iter().map(|change| change.field.as_str()).collect();
        assert_eq!(fields, ["summary.en"]);
    }

    #[test]
    fn a_change_to_a_field_that_another_part_of_the_panel_hides_stays_out() {
        let entries = |names: &[&str]| -> Value { names.iter().map(|name| json!({ "name": name })).collect() };
        let narrowing = Narrowing {
            unseen: Unseen::between(&entries(&["title", "password"]), &entries(&["password"])).unwrap(),
            ..narrowing()
        };
        let changes = narrowing.changes(
            &[
                change("title", json!("Draft"), json!("Final")),
                change("password", json!(MASKED), json!(MASKED)),
            ],
            &[],
        );
        let fields: Vec<_> = changes.iter().map(|change| change.field.as_str()).collect();
        assert_eq!(fields, ["password"]);
    }

    #[test]
    fn a_masked_change_shows_only_that_it_changed() {
        let changes = narrowing().changes(&[change("password", Value::Null, json!(MASKED))], &[]);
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
            declared: Vec::new(),
            fields,
            access: Arc::new(FieldAccess::hiding_item_fields(
                &["members", "sections.sponsor"],
                &["email", "fee"],
            )),
            unseen: Unseen::default(),
            actions: BTreeMap::new(),
            page_fields: Vec::new(),
            passwords: Passwords::default(),
            managers: BTreeMap::new(),
            locales: Vec::new(),
            shows_titles: true,
        };
        let changes = narrowing.changes(
            &[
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
            ],
            &[],
        );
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
