use laravel::model::SyncChanges;
use serde_json::Value;

use crate::events::FieldChange;
use crate::form::{FormSpec, has_uploads};
use crate::resource::WriteKind;

/// Whether the panel of the request or the job wraps its resources' writes in a database
/// transaction, as [`Panel::database_transactions`](crate::Panel::database_transactions) sets it,
/// unless `declared`, the resource's `database_transactions = ..`, overrides it. False where the
/// application has no panel of the users `U`.
pub async fn database_transactions<U: Send + Sync + 'static>(declared: Option<bool>) -> bool {
    match declared {
        Some(enabled) => enabled,
        None => crate::panel::current::<U>()
            .await
            .is_ok_and(|panel| panel.writes.database_transactions),
    }
}

/// What a model resource's save writes beside its record's columns, which runs it in a transaction
/// whatever the panel's setting: a sync or a related record that fails rolls the whole save back,
/// and the locks of a check last only until the transaction ends.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct SaveTransactions {
    /// The form has a tree, whose check that the record doesn't nest under itself locks rows.
    pub(crate) has_tree: bool,
    /// The form has a related value, such as the links of a `#[belongs_to_many]` field.
    pub(crate) has_related_values: bool,
    /// The form has a has-many repeater, whose related records a save writes.
    pub(crate) has_children: bool,
    /// The resource has `form_locked`, which an update checks again on the locked row.
    pub(crate) has_form_locked: bool,
    /// The save may store or replace files (see `takes_files`), whose copies end as its transaction does.
    pub(crate) has_files: bool,
}

/// Whether a save through `form` may store or replace files. An import's file holds no uploads.
pub(crate) fn takes_files(form: &FormSpec, kind: &WriteKind) -> bool {
    *kind != WriteKind::Import && has_uploads(form)
}

/// The change of the `#[belongs_to_many]` field `field`, whose relation linked the keys `before`, or
/// none on a create, until the save `synced` it.
pub(crate) fn linked_change<K: ToString>(
    field: &str,
    before: Option<Vec<String>>,
    synced: &SyncChanges<K>,
) -> Option<FieldChange> {
    let detached: Vec<String> = synced.detached.iter().map(K::to_string).collect();
    let after = before
        .iter()
        .flatten()
        .filter(|key| !detached.contains(key))
        .cloned()
        .chain(synced.attached.iter().map(K::to_string))
        .collect();
    let old = before.map_or(Value::Null, sorted_keys);
    let new = sorted_keys(after);
    (old != new).then(|| FieldChange {
        field: field.to_owned(),
        label: None,
        old,
        new,
    })
}

// As the database orders the keys: integers by their value, other keys by their text.
fn sorted_keys(mut keys: Vec<String>) -> Value {
    keys.sort_by_cached_key(|key| (key.parse::<i128>().ok(), key.clone()));
    Value::from(keys)
}

impl SaveTransactions {
    /// Whether a create runs in a transaction, where `enabled` tells whether the resource's writes do.
    pub(crate) const fn create(self, enabled: bool) -> bool {
        enabled || self.has_related_values || self.has_children || self.has_files
    }

    /// Whether an update runs in a transaction, where `enabled` tells whether the resource's writes do,
    /// and `sends_version` whether it carries the version that the edit page read, whose check locks
    /// the row: without a transaction, two saves from the same version could both pass it.
    pub(crate) const fn update(self, enabled: bool, sends_version: bool) -> bool {
        self.create(enabled) || sends_version || self.has_tree || self.has_form_locked
    }
}

#[cfg(test)]
mod tests {
    use laravel::model::SyncChanges;
    use serde_json::json;

    use super::{SaveTransactions, linked_change};

    #[test]
    fn a_linked_fields_change_lists_its_keys_before_and_after_the_sync() {
        let synced = |attached: &[i64], detached: &[i64]| SyncChanges {
            attached: attached.to_vec(),
            detached: detached.to_vec(),
            updated: Vec::new(),
        };
        let synced_slugs = |attached: &[&str], detached: &[&str]| SyncChanges {
            attached: attached.iter().map(|slug| slug.to_string()).collect(),
            detached: detached.iter().map(|slug| slug.to_string()).collect(),
            updated: Vec::new(),
        };
        let before = || Some(vec!["10".to_owned(), "9".to_owned()]);
        let change = linked_change("tags", before(), &synced(&[12, 2], &[9])).expect("the tags changed");
        assert_eq!(
            (change.field.as_str(), change.old, change.new),
            ("tags", json!(["9", "10"]), json!(["2", "10", "12"]))
        );
        assert_eq!(linked_change("tags", before(), &synced(&[], &[])), None);
        let created = linked_change("tags", None, &synced(&[], &[])).expect("a create sets its tags");
        assert_eq!((created.old, created.new), (json!(null), json!([])));
        // A link to a record that the relation doesn't reach, as a trashed one, changes nothing that the field shows.
        assert_eq!(linked_change("tags", before(), &synced(&[], &[7])), None);
        let slugs = linked_change(
            "tags",
            Some(vec!["rust".to_owned()]),
            &synced_slugs(&["go", "async"], &[]),
        );
        assert_eq!(slugs.map(|change| change.new), Some(json!(["async", "go", "rust"])));
    }

    #[test]
    fn a_save_follows_the_resources_writes_unless_what_it_writes_needs_a_transaction() {
        let plain = SaveTransactions::default();
        assert!(plain.create(true));
        assert!(plain.update(true, false));
        assert!(!plain.create(false));
        assert!(!plain.update(false, false));
        assert!(plain.update(false, true), "a version check locks the row");

        let tree = SaveTransactions {
            has_tree: true,
            ..plain
        };
        assert!(!tree.create(false));
        assert!(tree.update(false, false));

        let locked = SaveTransactions {
            has_form_locked: true,
            ..plain
        };
        assert!(!locked.create(false));
        assert!(locked.update(false, false));

        let links = SaveTransactions {
            has_related_values: true,
            ..plain
        };
        let children = SaveTransactions {
            has_children: true,
            ..plain
        };
        let files = SaveTransactions {
            has_files: true,
            ..plain
        };
        for related in [links, children, files] {
            assert!(related.create(false));
            assert!(related.update(false, false));
        }
    }
}
