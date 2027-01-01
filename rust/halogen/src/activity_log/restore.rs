// A restore writes an entry's old values through the resource's update as a program writes them, so the policy, the
// form's field access and rules, the hooks and the version check all hold.

use laravel::context::{self, Context};
use laravel::validation::InvalidInput;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::store::{StoredActivity, key_text};
use super::timeline::{self, Narrowing};
use super::{items, names};
use crate::events::{FieldChange, MASKED};
use crate::form::passwords::Passwords;
use crate::form::{Field, FieldStates, Operation, fields_of_page, format_states};
use crate::icon_nodes;
use crate::panel::AnyPanel;
use crate::records::{Interface, ResourceError, UserRecords};
use crate::resource::{PageReader, Seen};
use crate::schema::{self, ActivityKind};
use crate::version::{ExpectedVersion, VersionMissing, etag};
use crate::{PanelUser, Resource};

/// The event of a restore's entry, which names the entry that it restored from.
pub(crate) const EVENT: &str = "values_restored";

const RESTORING: &str = "halogen.activity.restoring";

// More names than any form has fields.
const MAX_FIELDS: usize = 200;

#[derive(Serialize, Deserialize)]
struct Restoring {
    resource: String,
    key: String,
    entry: String,
}

/// The entry that the update of the record of `resource` whose key is `key` restores from, while a restore writes it.
pub(crate) fn restoring(resource: &str, key: &Value) -> Option<String> {
    Context::current()?;
    let restoring: Restoring = context::get_hidden(RESTORING)?;
    (restoring.resource == resource && restoring.key == key_text(key)).then_some(restoring.entry)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Refusal {
    NotKept,
    Secret,
    File,
    Relation,
    Forbidden,
}

impl Refusal {
    fn message(self) -> &'static str {
        match self {
            Self::NotKept => "activity.restore.not_kept",
            Self::Secret => "activity.restore.secret",
            Self::File => "activity.restore.file",
            Self::Relation => "activity.restore.relation",
            Self::Forbidden => "activity.restore.forbidden",
        }
    }
}

struct Restorable {
    name: &'static str,
    label: String,
    refusal: Option<Refusal>,
    is_translatable: bool,
}

/// The old value that an entry kept of a field, as the field's form takes it back.
#[derive(Debug, Clone, PartialEq)]
struct Old {
    field: &'static str,
    locale: Option<String>,
    value: Value,
}

/// What the reader may restore of the record as it stands: each field of its form, with why they can't when they
/// can't.
pub(crate) struct Restorer {
    fields: Vec<Restorable>,
}

impl Restorer {
    /// Of `record`, as its edit page shows it to the reader, which the policy's `update` let them open.
    pub(crate) fn of<U: PanelUser>(resource: &dyn Resource<U>, record: &Seen<PageReader>) -> Self {
        let edit = resource.writes().and_then(|writes| writes.edit_form());
        let changed = edit.map(|edit| edit.writes.changed.as_slice()).unwrap_or_default();
        let empty = Map::new();
        let values = record.values().as_object().unwrap_or(&empty);
        let access = record.access();
        let fields = fields_of_page(resource.schema().form_fields(), Operation::Edit);
        let locked = |field: &Field| {
            !field.is_writable_on(Operation::Edit) || access.is_none_or(|access| access.is_locked(field.name()))
        };
        let shown: Vec<&Field> = fields
            .iter()
            .copied()
            .filter(|field| !field.is_hidden_on(Operation::Edit))
            .collect();
        let states = FieldStates::resolve(&shown, values, locked).ok();
        let fields = fields
            .iter()
            .map(|field| {
                let excluded = || {
                    locked(field)
                        || states
                            .as_ref()
                            .map_or(field.has_expressions(), |states| states.is_excluded(field.name()))
                };
                Restorable {
                    name: field.name(),
                    label: field.label(),
                    refusal: kept(field, changed).or_else(|| excluded().then_some(Refusal::Forbidden)),
                    is_translatable: field.is_translatable(),
                }
            })
            .collect();
        Self { fields }
    }

    // `name` as an entry's change names it: a field, or one locale of a translatable field, as `summary.vi`.
    fn field<'a>(&'a self, name: &'a str) -> Option<(&'a Restorable, Option<&'a str>)> {
        if let Some(field) = self.fields.iter().find(|field| field.name == name) {
            return Some((field, None));
        }
        let (name, part) = name.split_once('.')?;
        let field = self.fields.iter().find(|field| field.name == name)?;
        Some((field, Some(part)))
    }

    fn label(&self, name: &str) -> String {
        self.field(name)
            .map_or_else(|| name.to_owned(), |(field, _)| field.label.clone())
    }

    fn old(&self, name: &str, changes: &[FieldChange]) -> Result<Old, Refusal> {
        let (field, locale) = self.field(name).ok_or(Refusal::NotKept)?;
        if let Some(refusal) = field.refusal {
            return Err(refusal);
        }
        if locale.is_some() && !field.is_translatable {
            return Err(Refusal::NotKept);
        }
        let change = changes
            .iter()
            .find(|change| change.label.is_none() && change.field == field.name)
            .ok_or(Refusal::NotKept)?;
        if [&change.old, &change.new].into_iter().any(|value| value == MASKED) {
            return Err(Refusal::Secret);
        }
        let value = match locale {
            Some(locale) => change.old.get(locale).cloned().unwrap_or_default(),
            None => change.old.clone(),
        };
        Ok(Old {
            field: field.name,
            locale: locale.map(str::to_owned),
            value,
        })
    }

    /// Marks the changes of `entry`, as the reader sees it, whose old values `stored`, its changes as the log keeps
    /// them, lets them restore, and gives it the restore's URL when one is.
    pub(crate) fn mark(&self, entry: &mut schema::ActivityEntry, stored: &[FieldChange], url: impl FnOnce() -> String) {
        if !keeps_old_values(entry) {
            return;
        }
        for change in &mut entry.changes {
            change.restorable = change.component.is_some() && self.old(&change.field, stored).is_ok();
        }
        if entry.changes.iter().any(|change| change.restorable) {
            entry.restore_url = Some(url());
        }
    }
}

// What the log keeps of `field`'s value, when it keeps none that a restore can write back.
fn kept(field: &Field, changed: &[(&'static str, bool)]) -> Option<Refusal> {
    if field.is_current_password() || Passwords::are_recorded_in(field) {
        return Some(Refusal::Secret);
    }
    match changed.iter().find(|(name, _)| *name == field.name()) {
        Some((_, true)) => Some(Refusal::Secret),
        Some(_) if field.is_file_upload() => Some(Refusal::File),
        Some(_) => None,
        None if field.is_extra_input() => Some(Refusal::NotKept),
        // A relation's links, its records or a related value, none of them a column of the record.
        None => Some(Refusal::Relation),
    }
}

// A create has no old values, a delete leaves no record and a page's save has no record.
fn keeps_old_values(entry: &schema::ActivityEntry) -> bool {
    matches!(entry.event.as_str(), "updated" | EVENT)
        || matches!(entry.kind, ActivityKind::Action | ActivityKind::BulkAction)
}

/// What a restore does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Restored {
    Saved,
    // The record holds the old values already.
    Nothing,
}

/// A restore from one entry of a record's timeline, which its reader may update.
pub(crate) struct Restore<'a, U> {
    panel: &'a AnyPanel<U>,
    user: &'a U,
    resource: &'a dyn Resource<U>,
    key: &'a str,
    record: Seen<PageReader>,
    stored: StoredActivity<U>,
    shown: schema::ActivityEntry,
    narrowing: Narrowing<'a>,
    restorer: Restorer,
}

impl<'a, U: PanelUser> Restore<'a, U> {
    /// From the entry `id` of the record whose route key is `key`: a `404` when the resource isn't `restorable` or
    /// the entry isn't the record's, and a `403` when the policy lets the user see the record's timeline or update
    /// it not.
    pub(crate) async fn open(
        panel: &'a AnyPanel<U>,
        user: &'a U,
        resource: &'a dyn Resource<U>,
        key: &'a str,
        id: &str,
    ) -> laravel::Result<Self> {
        let (Some(log), Some(timeline)) = (panel.features.activity_log.as_ref(), resource.activity_log()) else {
            return Err(laravel::abort(404));
        };
        if !timeline.is_restorable() || id.len() > 26 {
            return Err(laravel::abort(404));
        }
        let record = resource.reads().edit_record(user, key).await?;
        let read = record.read();
        let subject = read
            .reading(Some(user), timeline.activity_subject(user, read.record()))
            .await?
            .ok_or_else(|| laravel::abort(403))?;
        let name = names::name_of(panel, resource);
        let stored = log
            .store
            .find(panel.rows_place().key(), &[id.to_owned()])
            .await?
            .into_iter()
            .find(|stored| stored.resource.as_ref() == Some(&name) && stored.record_key.as_deref() == Some(&subject))
            .ok_or_else(|| laravel::abort(404))?;
        let narrowing = Narrowing::of(panel, resource, user).await?;
        let restorer = Restorer::of(resource, &record);
        let mut shown = timeline::entry(panel, stored.clone(), Some(&narrowing), &[], None)?;
        restorer.mark(&mut shown, &stored.changes, String::new);
        let entry = items::Shown {
            stored: &stored.changes,
            tenant: stored.tenant.as_deref(),
            changes: &mut shown.changes,
        };
        narrowing.name(panel, user, &mut [entry]).await?;
        Ok(Self {
            panel,
            user,
            resource,
            key,
            record,
            stored,
            shown,
            narrowing,
            restorer,
        })
    }

    /// The changes of the entry that the user may restore.
    pub(crate) fn restorable(&self) -> Vec<String> {
        self.shown
            .changes
            .iter()
            .filter(|change| change.restorable)
            .map(|change| change.field.clone())
            .collect()
    }

    /// What restoring `fields` would write on the record as it stands, at its version now.
    pub(crate) async fn preview(&self, fields: &[String]) -> Result<schema::ActivityRestorePreview, ResourceError> {
        let values = self.values(fields)?;
        let version = self.resource.reads().record_version(self.record.record()).await?;
        let changes = self
            .records()
            .preview_update(self.key, ExpectedVersion::of_program(version.clone()), values)
            .await?;
        let changes = self.narrowing.named_changes(self.panel, self.user, &changes).await?;
        Ok(schema::ActivityRestorePreview {
            icon_nodes: icon_nodes::of(&changes),
            changes,
            version: version.map(|version| etag(self.key, &version)),
        })
    }

    /// Restores `fields`, unless a save since `version`, the one that the preview read, overtook it.
    pub(crate) async fn apply(&self, fields: &[String], version: ExpectedVersion) -> Result<Restored, ResourceError> {
        if version == ExpectedVersion::Missing && self.resource.schema().has_version_check() {
            return Err(VersionMissing::error().into());
        }
        let values = self.values(fields)?;
        let records = self.records();
        if records
            .preview_update(self.key, version.clone(), values.clone())
            .await?
            .is_empty()
        {
            return Ok(Restored::Nothing);
        }
        let (Some(resource), Some(key)) = (&self.stored.resource, &self.stored.record_key) else {
            return Err(laravel::abort(404).into());
        };
        let restoring = Restoring {
            resource: resource.clone(),
            key: key.clone(),
            entry: self.stored.id.clone(),
        };
        context::add_hidden(RESTORING, restoring);
        let updated = records.save(self.key, version, values).await;
        context::forget_hidden(RESTORING);
        updated.map(|_| Restored::Saved)
    }

    fn records(&self) -> UserRecords<'_, U> {
        UserRecords::through(self.panel, self.user, self.resource, Interface::Program)
    }

    // The form's values of `fields`, each refused for what keeps the user from restoring it.
    fn values(&self, fields: &[String]) -> Result<Map<String, Value>, ResourceError> {
        let mut invalid = InvalidInput::new();
        if fields.is_empty() || fields.len() > MAX_FIELDS {
            invalid.add("fields", self.panel.trans("activity.restore.none", &[]));
            return Err(invalid.into());
        }
        let mut values = Map::new();
        for name in fields {
            let shown = self
                .shown
                .changes
                .iter()
                .any(|change| change.restorable && change.field == *name);
            match self.restorer.old(name, &self.stored.changes) {
                Ok(old) if shown => put(&mut values, old),
                Ok(_) => self.refuse(&mut invalid, name, Refusal::NotKept),
                Err(refusal) => self.refuse(&mut invalid, name, refusal),
            }
        }
        if !invalid.is_empty() {
            return Err(invalid.into());
        }
        format_states(self.resource.schema().form_fields(), &mut values)?;
        Ok(values)
    }

    fn refuse(&self, invalid: &mut InvalidInput, name: &str, refusal: Refusal) {
        let label = self.restorer.label(name);
        invalid.add(
            name.to_owned(),
            self.panel.trans(refusal.message(), &[("label", &label)]),
        );
    }
}

// The locales of a translatable field that a restore writes share its map; the write keeps the others.
fn put(values: &mut Map<String, Value>, old: Old) {
    match old.locale {
        None => {
            values.insert(old.field.to_owned(), old.value);
        }
        Some(locale) => {
            let map = values.entry(old.field).or_insert_with(|| Value::Object(Map::new()));
            if let Value::Object(map) = map {
                map.insert(locale, old.value);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn restorer() -> Restorer {
        let field = |name, refusal, is_translatable| Restorable {
            name,
            label: name.to_uppercase(),
            refusal,
            is_translatable,
        };
        Restorer {
            fields: vec![
                field("title", None, false),
                field("summary", None, true),
                field("password", Some(Refusal::Secret), false),
                field("cover", Some(Refusal::File), false),
                field("tags", Some(Refusal::Relation), false),
                field("reviewer_id", Some(Refusal::Forbidden), false),
            ],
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
    fn a_field_restores_its_old_value_and_a_locale_its_own() {
        let changes = [
            change("title", json!("Draft"), json!("Final")),
            change(
                "summary",
                json!({ "en": "Soft", "vi": "Mềm" }),
                json!({ "en": "Soft", "vi": "Cứng" }),
            ),
        ];
        let restorer = restorer();
        assert_eq!(restorer.old("title", &changes).unwrap().value, json!("Draft"));
        let vi = restorer.old("summary.vi", &changes).unwrap();
        assert_eq!(
            (vi.field, vi.locale.as_deref(), &vi.value),
            ("summary", Some("vi"), &json!("Mềm"))
        );
        let mut values = Map::new();
        put(&mut values, vi);
        put(&mut values, restorer.old("title", &changes).unwrap());
        assert_eq!(
            Value::Object(values),
            json!({ "summary": { "vi": "Mềm" }, "title": "Draft" })
        );
    }

    #[test]
    fn what_the_log_kept_no_value_of_or_the_reader_may_not_write_is_refused() {
        let changes = [
            change("title", json!("Draft"), json!("Final")),
            change("tags", json!(["1"]), json!(["2"])),
            change("password", json!(MASKED), json!(MASKED)),
            FieldChange {
                label: Some("Fee".into()),
                ..change("fee", json!(1), json!(2))
            },
        ];
        let restorer = restorer();
        let refused = |name| restorer.old(name, &changes).unwrap_err();
        assert_eq!(refused("password"), Refusal::Secret);
        assert_eq!(refused("cover"), Refusal::File);
        assert_eq!(refused("tags"), Refusal::Relation);
        assert_eq!(refused("reviewer_id"), Refusal::Forbidden);
        assert_eq!(refused("summary"), Refusal::NotKept, "the entry didn't change it");
        assert_eq!(refused("fee"), Refusal::NotKept, "an action's own report is no field's");
        assert_eq!(
            refused("title.vi"),
            Refusal::NotKept,
            "no locale of a field that isn't translatable"
        );
        assert_eq!(restorer.label("reviewer_id"), "REVIEWER_ID");
    }

    #[test]
    fn a_masked_value_is_a_secret_whichever_field_held_it() {
        let changes = [change("title", Value::Null, json!(MASKED))];
        assert_eq!(restorer().old("title", &changes).unwrap_err(), Refusal::Secret);
    }

    #[test]
    fn only_an_update_or_an_actions_run_kept_old_values() {
        let entry = |event: &str, kind| schema::ActivityEntry {
            event: event.into(),
            kind,
            ..schema::ActivityEntry::default()
        };
        assert!(keeps_old_values(&entry("updated", ActivityKind::Updated)));
        assert!(keeps_old_values(&entry(EVENT, ActivityKind::Updated)));
        assert!(keeps_old_values(&entry("publish", ActivityKind::Action)));
        assert!(!keeps_old_values(&entry("created", ActivityKind::Created)));
        assert!(!keeps_old_values(&entry("deleted", ActivityKind::Deleted)));
        assert!(!keeps_old_values(&entry("page_saved", ActivityKind::Updated)));
    }
}
