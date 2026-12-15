//! The assertions on a view page's infolist: its entries and their states.

use serde::Serialize;
use serde_json::Value;

use super::AssertableHalogenPage;
use super::form::{nested, shown_components};
use crate::ModelResource;
use crate::testing::IntoEntryName;

impl<R: ModelResource> AssertableHalogenPage<R> {
    /// Assert that the infolist of a View page, or the form of another page, has the entry of `entry`:
    /// a column, as `Post::title`, a relationship's column, as `EntryName::relationship(Post::user,
    /// User::name)`, or a computed entry, as `EntryName::computed("word_count")`.
    #[track_caller]
    pub fn assert_infolist_entry_exists(&self, entry: impl IntoEntryName<R::Model>) -> &Self {
        self.entry(entry.into_entry_name().as_str());
        self
    }

    /// Assert that the page hides the entry of `entry`, so that it receives nothing of it: its or a
    /// layout's `visible_for` or `visible_with` leaves it out of the page's infolist, or its or a
    /// layout's `hidden_on` or `visible_on` out of the page's operation.
    #[track_caller]
    pub fn assert_infolist_entry_hidden(&self, entry: impl IntoEntryName<R::Model>) -> &Self {
        let entry = entry.into_entry_name();
        let name = entry.as_str();
        let mut components = Vec::new();
        shown_components(self.entry_components(), Some(self.operation()), &mut components);
        let shown: Vec<&str> = components
            .into_iter()
            .filter(|component| is_entry(component))
            .filter_map(|component| component["name"].as_str())
            .collect();
        self.check(!shown.contains(&name), || {
            format!("expected the page to hide the entry `{name}`, but it shows it among {shown:?}")
        })
    }

    /// Assert that the page shows the entry of `entry` with the state `expected`, as the record's
    /// value of the column or the entry's `computed` closure gives it. A lazy section's entries load
    /// once it shows, apart from the page: assert on the page that
    /// `reload_only(&["lazyEntries.activity"])` gives, at `lazyEntries.activity.values.<name>`.
    #[track_caller]
    pub fn assert_infolist_entry_state(&self, entry: impl IntoEntryName<R::Model>, expected: impl Serialize) -> &Self {
        let entry = entry.into_entry_name();
        let name = entry.as_str();
        if let (_, Some(section)) = self.entry(name) {
            self.fail(format!(
                "expected the state of the entry `{name}`, whose lazy section loads once it shows: assert on \
                 `lazyEntries.{section}.values.{name}` of `reload_only(&[\"lazyEntries.{section}\"])`"
            ));
        }
        self.check(!self.is_entry_hidden(name), || {
            format!("expected the page to show the entry `{name}`, but it hides it")
        });
        let expected = self.json(expected);
        let actual = self.page.prop(&format!("record.{name}"));
        self.check(actual == Some(&expected), || {
            format!(
                "expected the entry `{name}` to show {expected}, but it shows {}",
                actual.map_or_else(|| "nothing".to_owned(), Value::to_string)
            )
        })
    }
}

/// Whether `component` is an entry, which shows a value and writes nothing.
fn is_entry(component: &Value) -> bool {
    component["component"]
        .as_str()
        .is_some_and(|name| name.ends_with("Entry"))
}

/// The entry `name` among `components`, or among the children of a layout component, with the key
/// of the innermost lazy section around it, starting from `lazy`.
pub(super) fn find_entry<'a>(
    components: &'a Value,
    name: &str,
    lazy: Option<&'a str>,
) -> Option<(&'a Value, Option<&'a str>)> {
    components.as_array()?.iter().find_map(|component| {
        if component["name"] == name && is_entry(component) {
            Some((component, lazy))
        } else {
            find_entry(nested(component)?, name, component["lazy"].as_str().or(lazy))
        }
    })
}

pub(super) fn entry_names<'a>(components: &'a Value, names: &mut Vec<&'a str>) {
    for component in components.as_array().into_iter().flatten() {
        if is_entry(component) {
            names.extend(component["name"].as_str());
        }
        if let Some(children) = nested(component) {
            entry_names(children, names);
        }
    }
}
