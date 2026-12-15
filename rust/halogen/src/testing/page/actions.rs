//! The assertions on a page's actions: the records' abilities, and the record, bulk, header and
//! page actions with their states, labels, colors and URLs.

use std::fmt::Display;

use serde_json::Value;

use super::AssertableHalogenPage;
use crate::RecordAbility;
use crate::action::{ActionName, UrlAction};
use crate::schema::Color;

impl<R> AssertableHalogenPage<R> {
    /// Assert that the list lets the user `ability` the record whose route key is `key`, as its
    /// `can` prop tells the table: the policy allows it.
    #[track_caller]
    pub fn assert_record_allowed(&self, ability: RecordAbility, key: impl Display) -> &Self {
        let (key, ability, abilities) = self.record_abilities(ability, key);
        self.check(abilities.contains(&ability), || {
            format!("expected the user to be allowed to {ability} the record `{key}`, but they may {abilities:?}")
        })
    }

    /// Assert that the list doesn't let the user `ability` the record whose route key is `key`: the
    /// policy forbids it, so the request would be denied.
    #[track_caller]
    pub fn assert_record_forbidden(&self, ability: RecordAbility, key: impl Display) -> &Self {
        let (key, ability, abilities) = self.record_abilities(ability, key);
        self.check(!abilities.contains(&ability), || {
            format!("expected the user to be forbidden to {ability} the record `{key}`, but they may {abilities:?}")
        })
    }

    /// Assert that the record whose route key is `key` shows the action `A`, enabled or not: a row
    /// of the list, or the record of an edit or View page, whose header shows its actions.
    #[track_caller]
    pub fn assert_record_action_visible<A: ActionName>(&self, key: impl Display) -> &Self {
        let key = key.to_string();
        let actions = self.record_actions(&key);
        self.check(actions.contains_key(A::NAME), || {
            format!(
                "expected the record `{key}` to show the action `{}`, but it shows {:?}",
                A::NAME,
                actions.keys().collect::<Vec<_>>()
            )
        })
    }

    /// Assert that the record whose route key is `key` hides the action `A`: its `visible` closure,
    /// its policy or the user's authorization hides it.
    #[track_caller]
    pub fn assert_record_action_hidden<A: ActionName>(&self, key: impl Display) -> &Self {
        let key = key.to_string();
        let actions = self.record_actions(&key);
        self.check(!actions.contains_key(A::NAME), || {
            format!(
                "expected the record `{key}` to hide the action `{}`, but it shows it",
                A::NAME
            )
        })
    }

    /// Assert that the record whose route key is `key` shows the action `A` disabled, with `tooltip`
    /// on it, or none: its `disabled` closure disables it, or its policy does once
    /// `authorization_tooltip` shows the denial's message.
    #[track_caller]
    pub fn assert_record_action_disabled<A: ActionName>(&self, key: impl Display, tooltip: Option<&str>) -> &Self {
        let key = key.to_string();
        let state = self.record_action_state::<A>(&key);
        self.check(state["disabled"] == true, || {
            format!(
                "expected the record `{key}` to disable the action `{}`, but it doesn't",
                A::NAME
            )
        });
        let actual = state["tooltip"].as_str();
        self.check(actual == tooltip, || {
            format!(
                "expected the action `{}` of the record `{key}` to have the tooltip {tooltip:?}, but it has {actual:?}",
                A::NAME
            )
        })
    }

    /// Assert that the record whose route key is `key` shows the action `A` enabled.
    #[track_caller]
    pub fn assert_record_action_enabled<A: ActionName>(&self, key: impl Display) -> &Self {
        let key = key.to_string();
        let state = self.record_action_state::<A>(&key);
        self.check(state["disabled"] != true, || {
            format!(
                "expected the record `{key}` to enable the action `{}`, but it disables it",
                A::NAME
            )
        })
    }

    /// Assert that the record whose route key is `key` shows the URL action `action`, the resource's
    /// own, as `open_original()` gives it, opening `url`.
    #[track_caller]
    pub fn assert_record_action_has_url<M>(&self, action: &UrlAction<M>, key: impl Display, url: &str) -> &Self {
        let key = key.to_string();
        let actions = self.record_actions(&key);
        let actual = actions.get(&action.name).map(|state| &state["url"]);
        self.check(actual.and_then(Value::as_str) == Some(url), || match actual {
            Some(actual) => format!(
                "expected the action `{}` of the record `{key}` to open `{url}`, but it opens {actual}",
                action.name
            ),
            None => format!(
                "expected the record `{key}` to show the action `{}`, but it shows {:?}",
                action.name,
                actions.keys().collect::<Vec<_>>()
            ),
        })
    }

    /// Assert that the list offers the bulk action `A` on the selected records: its toolbar holds
    /// `A`, in a group or not, and a record of the page allows it.
    #[track_caller]
    pub fn assert_bulk_action_visible<A: ActionName>(&self) -> &Self {
        let (listed, allowed) = self.bulk_action::<A>();
        self.check(listed && allowed, || {
            if listed {
                format!(
                    "expected a record of the page to allow the bulk action `{}`, but none does",
                    A::NAME
                )
            } else {
                format!(
                    "expected the table's toolbar to hold the bulk action `{}`, but it holds {:?}",
                    A::NAME,
                    action_names(self.expect("resource.table.toolbarActions"))
                )
            }
        })
    }

    /// Assert that the list doesn't offer the bulk action `A`: no record of the page allows it.
    #[track_caller]
    pub fn assert_bulk_action_hidden<A: ActionName>(&self) -> &Self {
        let (listed, allowed) = self.bulk_action::<A>();
        self.check(!(listed && allowed), || {
            format!(
                "expected the list not to offer the bulk action `{}`, but a record allows it",
                A::NAME
            )
        })
    }

    /// Assert that the header of a resource's page shows the action `A`, such as `DeleteAction` on the
    /// edit page, or a resource action on the list: the policy lets the user run it, on the page's
    /// record when it has one.
    #[track_caller]
    pub fn assert_header_action_visible<A: ActionName>(&self) -> &Self {
        let shown = self.header_actions();
        self.check(shown.contains(&A::NAME), || {
            format!(
                "expected the page's header to show the action `{}`, but it shows {shown:?}",
                A::NAME
            )
        })
    }

    /// Assert that the header of a resource's page hides the action `A`.
    #[track_caller]
    pub fn assert_header_action_hidden<A: ActionName>(&self) -> &Self {
        let shown = self.header_actions();
        self.check(!shown.contains(&A::NAME), || {
            format!(
                "expected the page's header to hide the action `{}`, but it shows it",
                A::NAME
            )
        })
    }

    /// Assert that the header of a page, schema, custom or dashboard, shows its action `A`, a
    /// `PageAction` of the page that the user may run.
    #[track_caller]
    pub fn assert_page_action_visible<A: ActionName>(&self) -> &Self {
        let shown = self.page_actions();
        self.check(shown.contains(&A::NAME), || {
            format!(
                "expected the page's header to show the action `{}`, but it shows {shown:?}",
                A::NAME
            )
        })
    }

    /// Assert that the header of a page, schema, custom or dashboard, hides its action `A`: the action's
    /// `authorize` denies the user, or its `visible` hides it.
    #[track_caller]
    pub fn assert_page_action_hidden<A: ActionName>(&self) -> &Self {
        let shown = self.page_actions();
        self.check(!shown.contains(&A::NAME), || {
            format!(
                "expected the page's header to hide the action `{}`, but it shows it",
                A::NAME
            )
        })
    }

    /// Assert that the header of a page, schema, custom or dashboard, shows its action `A` disabled,
    /// with `tooltip` on it, or none: the action's `authorize` denies the user once
    /// `authorization_tooltip` shows the denial's message, or its `disabled` disables it.
    #[track_caller]
    pub fn assert_page_action_disabled<A: ActionName>(&self, tooltip: Option<&str>) -> &Self {
        let state = self.page_action_state::<A>();
        self.check(state["disabled"] == true, || {
            format!(
                "expected the page's header to disable the action `{}`, but it doesn't",
                A::NAME
            )
        });
        let actual = state["tooltip"].as_str();
        self.check(actual == tooltip, || {
            format!(
                "expected the page's action `{}` to have the tooltip {tooltip:?}, but it has {actual:?}",
                A::NAME
            )
        })
    }

    /// Assert that the header of a page, schema, custom or dashboard, shows its action `A` enabled.
    #[track_caller]
    pub fn assert_page_action_enabled<A: ActionName>(&self) -> &Self {
        let state = self.page_action_state::<A>();
        self.check(state["disabled"] != true, || {
            format!(
                "expected the page's header to enable the action `{}`, but it disables it",
                A::NAME
            )
        })
    }

    /// Assert the label of the action `A`, wherever the page shows it: the table's record or bulk
    /// actions, or the header's.
    #[track_caller]
    pub fn assert_action_has_label<A: ActionName>(&self, label: &str) -> &Self {
        let actual = self.action::<A>()["label"].as_str();
        self.check(actual == Some(label), || {
            format!(
                "expected the action `{}` to be labelled {label:?}, but it's {actual:?}",
                A::NAME
            )
        })
    }

    /// Assert the color of the action `A`, as [`assert_action_has_label`](Self::assert_action_has_label)
    /// finds it.
    #[track_caller]
    pub fn assert_action_has_color<A: ActionName>(&self, color: Color) -> &Self {
        let expected = self.json(color);
        let actual = &self.action::<A>()["color"];
        self.check(*actual == expected, || {
            format!("expected the action `{}` to be {expected}, but it's {actual}", A::NAME)
        })
    }
}

/// The actions of a list of action items, those of their groups included.
pub(super) fn flatten_actions<'a>(items: &'a Value, actions: &mut Vec<&'a Value>) {
    for item in items.as_array().into_iter().flatten() {
        match item.get("group") {
            Some(group) => flatten_actions(group, actions),
            None => actions.push(item),
        }
    }
}

/// The names of the actions of a list of action items, those of their groups included.
pub(super) fn action_names(items: &Value) -> Vec<&str> {
    let mut actions = Vec::new();
    flatten_actions(items, &mut actions);
    actions.iter().filter_map(|action| action["name"].as_str()).collect()
}
