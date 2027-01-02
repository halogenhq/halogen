// What a relation manager attached to its owner's record through a join table and detached from it, which the owner's
// entries keep under the manager's prop, by the related records' keys.

use std::collections::{BTreeMap, HashMap, HashSet};

use laravel::event::Event;
use serde_json::Value;

use super::items::Shown;
use super::store::key_text;
use crate::events::{FieldChange, Origin};
use crate::macro_support::{dispatch_write, written_by};
use crate::model_type::ModelType;
use crate::panel::AnyPanel;
use crate::relation_manager::prop_name;
use crate::resource::ErasedRecord;
use crate::resource::engine::managers::ManagesRelation;
use crate::schema::props::{OptionLabel, OptionLabels};
use crate::schema::{self, SelectOption};
use crate::{PanelUser, Resource, tenancy};

/// The owner's entry of what its relation manager linked, for the panel's own log alone.
#[derive(Debug, Clone, Event)]
pub(crate) struct LinksChanged {
    pub(crate) panel: String,
    pub(crate) resource: String,
    pub(crate) key: Value,
    pub(crate) title: Option<String>,
    pub(crate) actor: Value,
    pub(crate) origin: Origin,
    pub(crate) changes: Vec<FieldChange>,
}

/// What a relation manager linked to its owner's record and unlinked.
#[derive(Debug, Default)]
pub struct Links {
    /// The keys of the records that it attached.
    pub attached: Vec<Value>,
    /// The keys of the records that it detached.
    pub detached: Vec<Value>,
}

/// Tells the timeline of `owner`, whose key is `key`, what `user` linked and unlinked in the manager of `relation`.
pub async fn tell_links<U: PanelUser>(
    user: &U,
    (owner, key): (&ErasedRecord<'_>, Value),
    relation: &str,
    related: &dyn Resource<U>,
    Links { attached, detached }: Links,
) -> laravel::Result<()> {
    let current = crate::panel::current::<U>().await?;
    if current.features.activity_log.is_none() || attached.is_empty() && detached.is_empty() {
        return Ok(());
    }
    let title = match current.registered(owner.resource())?.writes() {
        Some(writes) => writes.title(owner)?,
        None => None,
    };
    let field = prop_name(relation);
    let titles = related
        .reads()
        .reported_titles(user, &[&*attached, &*detached].concat())
        .await?;
    let texts = |keys: &[Value]| keys.iter().map(key_text).collect::<Value>();
    let change = FieldChange {
        old: texts(&detached),
        new: texts(&attached),
        labels: (!titles.is_empty())
            .then(|| (field.clone(), titles))
            .into_iter()
            .collect(),
        field,
        label: None,
    };
    let (panel, actor, origin) = written_by(user)?;
    dispatch_write(LinksChanged {
        panel,
        resource: owner.resource().to_owned(),
        key,
        title,
        actor,
        origin,
        changes: vec![change],
    })
    .await
}

/// A relation manager whose related records the viewer lists.
pub(super) struct ShownManager {
    label: String,
    related: ModelType,
    has_visibility: bool,
}

/// The relation managers of `resource` whose related records `user` lists, by their props.
pub(super) async fn shown_managers<U: PanelUser>(
    panel: &AnyPanel<U>,
    resource: &dyn Resource<U>,
    user: &U,
) -> laravel::Result<BTreeMap<String, ShownManager>> {
    let mut shown = BTreeMap::new();
    for registered in resource.schema().relation_managers() {
        let manager = registered.manager();
        let Some(related) = panel.resource_of(manager.related_model()) else {
            continue;
        };
        if !manager.lists_nested_resource() && related.authorization().can_view_any(Some(user)).await? {
            let manager = ShownManager {
                label: manager.title(),
                related: manager.related_model(),
                has_visibility: manager.has_visibility(),
            };
            shown.insert(prop_name(registered.manager().relationship()), manager);
        }
    }
    Ok(shown)
}

/// The props of the managers with an `is_visible` of their own that show to `user` on `record`.
pub(super) async fn visible_managers<U: PanelUser>(
    resource: &dyn Resource<U>,
    user: &U,
    record: &ErasedRecord<'_>,
) -> laravel::Result<Vec<String>> {
    let managers = resource.schema().relation_managers();
    if !managers
        .iter()
        .any(|registered| depends_on_record(registered.manager()))
    {
        return Ok(Vec::new());
    }
    let panel = crate::panel::current::<U>().await?;
    let mut visible = Vec::new();
    for registered in managers {
        let manager = registered.manager();
        if depends_on_record(manager)
            && let Some(related) = panel.managed_resource_of(manager.related_model())
            && manager.bind(record, related)?.is_visible(user)
        {
            visible.push(prop_name(manager.relationship()));
        }
    }
    Ok(visible)
}

fn depends_on_record<U: PanelUser>(manager: &dyn ManagesRelation<U>) -> bool {
    manager.has_visibility() && !manager.lists_nested_resource()
}

/// What the managers linked among `changes`, for those that show: `opened` names the ones that show on the record.
pub(super) fn linked<'c>(
    managers: &'c BTreeMap<String, ShownManager>,
    changes: &'c [FieldChange],
    opened: &'c [String],
) -> impl Iterator<Item = schema::ActivityChange> + 'c {
    changes
        .iter()
        .filter(|change| change.label.is_none())
        .filter_map(|change| {
            let manager = managers.get(&change.field)?;
            if manager.has_visibility && !opened.contains(&change.field) {
                return None;
            }
            Some(schema::ActivityChange {
                field: change.field.clone(),
                label: manager.label.clone(),
                old: change.old.clone(),
                new: change.new.clone(),
                masked: false,
                component: None,
                item_keys: BTreeMap::new(),
                option_labels: OptionLabels::default(),
                restorable: false,
            })
        })
}

/// Gives the changes of `entries` that `managers` linked the titles of their records, in a query or two for each manager.
/// The title of a record that `user` may not list stays out, so its key shows.
pub(super) async fn name<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    managers: &BTreeMap<String, ShownManager>,
    entries: &mut [Shown<'_>],
) -> laravel::Result<()> {
    let tenant = tenancy::current_key();
    for (field, manager) in managers {
        let mut keys = Vec::new();
        for change in entries.iter().flat_map(|entry| entry.changes.iter()) {
            if change.field == *field {
                keys.extend(keys_of(change));
            }
        }
        keys.sort_unstable();
        keys.dedup();
        let Some(related) = panel.resource_of(manager.related).filter(|_| !keys.is_empty()) else {
            continue;
        };
        let keys: Vec<Value> = keys.into_iter().map(Value::String).collect();
        let options = related.reads().reported_titles(user, &keys).await?;
        let titles: HashMap<String, String> = options.into_iter().map(|one| (one.value, one.label)).collect();
        let untitled = |key: &&Value| key.as_str().is_some_and(|key| !titles.contains_key(key));
        let untitled: Vec<Value> = keys.iter().filter(untitled).cloned().collect();
        // Of a resource that narrows its query, nobody can tell whether the user could see the record.
        let gone: HashSet<String> = if untitled.is_empty() || related.identity().narrows_query() {
            HashSet::new()
        } else {
            related.reads().missing_keys(&untitled).await?.into_iter().collect()
        };
        for entry in entries.iter_mut() {
            let is_of_tenant = entry.tenant == tenant.as_deref();
            let kept: HashMap<&str, &str> = entry
                .stored
                .iter()
                .filter_map(|change| change.labels.get(field))
                .flatten()
                .map(|option| (&*option.value, &*option.label))
                .collect();
            for change in entry.changes.iter_mut().filter(|change| change.field == *field) {
                let title = |key: &str| match titles.get(key) {
                    Some(title) => Some(title.clone()),
                    None if is_of_tenant && gone.contains(key) => kept.get(key).map(|title| (*title).to_owned()),
                    None => None,
                };
                let options: Vec<SelectOption> = keys_of(change)
                    .filter_map(|key| Some(SelectOption::new(key.clone(), title(&key)?)))
                    .collect();
                if !options.is_empty() {
                    let labels = &mut change.option_labels.0;
                    labels.insert(field.clone(), OptionLabel::Options(options));
                }
            }
        }
    }
    Ok(())
}

// The keys that a change holds, those of its earlier value first.
fn keys_of(change: &schema::ActivityChange) -> impl Iterator<Item = String> + '_ {
    [&change.old, &change.new]
        .into_iter()
        .filter_map(Value::as_array)
        .flatten()
        .map(key_text)
}
