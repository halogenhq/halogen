//! Keyboard shortcuts that run actions, typed as [`KeyBinding`]s, and the boot's check that no two
//! actions of one page share one.

use super::definition::ActionDefinition;
use crate::schema::{self, ActionItem};
use crate::{Key, KeyBinding};

/// The panel's own shortcuts, which no action may take: the command palette's and the sheet that
/// lists the page's shortcuts, `?` on a US keyboard.
const PANEL_KEY_BINDINGS: [(KeyBinding, &str); 2] = [
    (KeyBinding::primary(Key::K), "the command palette"),
    (KeyBinding::new(Key::Slash).shift(), "the keyboard shortcuts sheet"),
];

impl<M, I: 'static> ActionDefinition<M, I> {
    /// Runs the action when one of `bindings` is pressed on a page that shows it, as its trigger
    /// would: in a page's header, or on the table row that has the focus. The page's shortcut sheet,
    /// which `?` opens, lists them, and the command palette offers the header's.
    ///
    /// ```ignore
    /// definition.key_bindings([KeyBinding::primary(Key::P).shift()])
    /// ```
    ///
    /// A shortcut of a character key alone, such as `KeyBinding::new(Key::A)`, doesn't run while the
    /// focus is in a field, and each user can turn such shortcuts off. The panel fails to boot when two
    /// actions of one page share a binding, or one takes the command palette's `mod+k` or `?`.
    pub fn key_bindings(mut self, bindings: impl IntoIterator<Item = KeyBinding>) -> Self {
        self.key_bindings = bindings.into_iter().collect();
        self.key_bindings.sort();
        self.key_bindings.dedup();
        self
    }
}

/// What is wrong with the key bindings of a resource's list page, which `name` defines: the bindings
/// of its record and header actions that clash, and those of its bulk actions, which no shortcut
/// runs, since they run on a selection.
pub(crate) fn resource_problems(name: &str, table: &schema::Table) -> Vec<String> {
    let mut problems = page_problems(name, [&table.record_actions[..], &table.header_actions[..]]);
    for action in actions(&table.toolbar_actions).filter(|action| !action.key_bindings.is_empty()) {
        problems.push(format!(
            "{name}'s bulk action `{}` has key bindings, which no shortcut runs: a bulk action runs on the selected \
             records, so remove them",
            action.name,
        ));
    }
    problems
}

/// What is wrong with the key bindings of the actions of one page, which `name` defines: two actions
/// that share one, one that the panel takes, and Enter without ⌘, Ctrl or Alt, which would also
/// press the focused button.
pub(crate) fn page_problems<'a>(name: &str, lists: impl IntoIterator<Item = &'a [ActionItem]>) -> Vec<String> {
    let mut bound: Vec<(KeyBinding, &str)> = Vec::new();
    let mut problems = Vec::new();
    for action in lists.into_iter().flat_map(actions) {
        for &binding in &action.key_bindings {
            if binding.key() == Key::Enter && !binding.has_modifier() {
                problems.push(format!(
                    "{name}'s action `{}` binds `{binding}`, which also presses the focused button: hold `mod` or \
                     `alt` with it, as in `KeyBinding::primary(Key::Enter)`",
                    action.name,
                ));
            }
            if let Some((_, owner)) = PANEL_KEY_BINDINGS.iter().find(|(taken, _)| *taken == binding) {
                problems.push(format!(
                    "{name}'s action `{}` binds `{binding}`, which opens {owner}: give it another key",
                    action.name,
                ));
            }
            match bound.iter().find(|(other, _)| *other == binding) {
                Some((_, other)) => problems.push(format!(
                    "{name}'s actions `{other}` and `{}` both bind `{binding}` on one page: give each its own",
                    action.name,
                )),
                None => bound.push((binding, &action.name)),
            }
        }
    }
    problems
}

/// The actions of `items`, those of its groups included.
fn actions(items: &[ActionItem]) -> impl Iterator<Item = &schema::Action> {
    items.iter().flat_map(|item| match item {
        ActionItem::Action(action) => std::slice::from_ref(&**action),
        ActionItem::Group(group) => &group.group[..],
    })
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::schema::{Action, ActionGroup};

    fn action(name: &str, bindings: impl IntoIterator<Item = KeyBinding>) -> ActionItem {
        Action {
            name: name.into(),
            label: name.into(),
            key_bindings: bindings.into_iter().collect(),
            ..Action::default()
        }
        .into()
    }

    #[test]
    fn an_action_serializes_its_bindings_once_each() {
        let definition = ActionDefinition::<(), ()>::new().key_bindings([
            KeyBinding::primary(Key::P).shift(),
            KeyBinding::new(Key::P),
            KeyBinding::primary(Key::P).shift(),
        ]);
        assert_eq!(
            serde_json::to_value(definition.to_schema("publish")).unwrap()["keyBindings"],
            json!(["p", "mod+shift+p"])
        );
    }

    #[test]
    fn two_actions_of_one_page_may_not_share_a_binding() {
        let publish = action("publish", [KeyBinding::primary(Key::P).shift()]);
        let archive = action(
            "archive",
            [KeyBinding::new(Key::A), KeyBinding::primary(Key::P).shift()],
        );
        let grouped = ActionItem::Group(ActionGroup {
            group: vec![Action {
                name: "feature".into(),
                key_bindings: vec![KeyBinding::new(Key::A)],
                ..Action::default()
            }],
            ..ActionGroup::default()
        });
        assert_eq!(
            page_problems("PostResource", [&[publish, archive][..], &[grouped][..]]),
            [
                "PostResource's actions `publish` and `archive` both bind `mod+shift+p` on one page: give each its own",
                "PostResource's actions `archive` and `feature` both bind `a` on one page: give each its own",
            ]
        );
    }

    #[test]
    fn an_action_may_not_take_the_panels_shortcuts_or_enter_alone() {
        let palette = action("search", [KeyBinding::primary(Key::K)]);
        let sheet = action("help", [KeyBinding::new(Key::Slash).shift()]);
        let enter = action(
            "save",
            [KeyBinding::new(Key::Enter).shift(), KeyBinding::primary(Key::Enter)],
        );
        assert_eq!(
            page_problems("Settings", [&[palette, sheet, enter][..]]),
            [
                "Settings's action `search` binds `mod+k`, which opens the command palette: give it another key",
                "Settings's action `help` binds `shift+/`, which opens the keyboard shortcuts sheet: give it another key",
                "Settings's action `save` binds `shift+enter`, which also presses the focused button: hold `mod` or \
                 `alt` with it, as in `KeyBinding::primary(Key::Enter)`",
            ]
        );
    }

    #[test]
    fn a_bulk_action_takes_no_binding() {
        let table = schema::Table {
            record_actions: vec![action("publish", [KeyBinding::primary(Key::P).shift()])],
            toolbar_actions: vec![
                action("publish-selected", [KeyBinding::primary(Key::P).shift()]),
                action("delete", []),
            ],
            ..schema::Table::default()
        };
        assert_eq!(
            resource_problems("PostResource", &table),
            [
                "PostResource's bulk action `publish-selected` has key bindings, which no shortcut runs: a bulk action \
              runs on the selected records, so remove them"
            ]
        );
    }
}
