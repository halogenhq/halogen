//! Keyboard shortcuts that run actions, typed as [`KeyBinding`]s, and the boot's check that no two
//! actions of one page share one.

use super::definition::ActionDefinition;
use crate::resource::PageHeaders;
use crate::schema::{self, ActionItem};
use crate::{Key, KeyBinding};

/// The panel's own shortcuts, which no action may take: the command palette's and the sheet that
/// lists the page's shortcuts, `?`, Shift with `/` on a US keyboard.
const PANEL_KEY_BINDINGS: [(KeyBinding, &str); 2] = [
    (KeyBinding::primary(Key::K), "opens the command palette"),
    (
        KeyBinding::new(Key::Slash).shift(),
        "opens the keyboard shortcuts sheet",
    ),
];

/// The shortcut of the create and edit pages' save, which no action of theirs may take.
const SAVE_KEY_BINDING: (KeyBinding, &str) = (KeyBinding::primary(Key::S), "saves the form");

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
    /// actions of one page share a binding, one takes the command palette's `mod+k` or `?`, or one holds
    /// Alt or Shift with a punctuation key, which the browser can't match yet.
    pub fn key_bindings(mut self, bindings: impl IntoIterator<Item = KeyBinding>) -> Self {
        self.key_bindings = bindings.into_iter().collect();
        self.key_bindings.sort();
        self.key_bindings.dedup();
        self
    }
}

/// What is wrong with the key bindings of a resource's pages, which `name` defines: the bindings of
/// the list's record and header actions that clash, those of its bulk actions, which no shortcut
/// runs, since they run on a selection, and those of each other page's header actions that clash,
/// the create and edit pages' taking their form's save among them.
pub(crate) fn resource_problems(name: &str, table: &schema::Table, headers: &PageHeaders) -> Vec<String> {
    let list = [&table.record_actions[..], &table.header_actions[..], &headers.index[..]];
    let mut problems = clashes(name, list, &[]);
    for action in actions(&table.toolbar_actions).filter(|action| !action.key_bindings.is_empty()) {
        problems.push(format!(
            "{name}'s bulk action `{}` has key bindings, which no shortcut runs: a bulk action runs on the selected \
             records, so remove them",
            action.name,
        ));
    }
    for (page, actions, taken) in [
        ("create page", &headers.create, &[SAVE_KEY_BINDING][..]),
        ("edit page", &headers.edit, &[SAVE_KEY_BINDING][..]),
        ("View page", &headers.view, &[][..]),
    ] {
        problems.extend(clashes(&format!("{name}'s {page}"), [&actions[..]], taken));
    }
    problems
}

/// What is wrong with the key bindings of the actions of one page, which `name` defines: two actions
/// that share one, one that the panel takes, Enter without ⌘, Ctrl or Alt, which would also press the
/// focused button, and a punctuation key with Alt or Shift, which the renderer can't match.
pub(crate) fn page_problems<'a>(name: &str, lists: impl IntoIterator<Item = &'a [ActionItem]>) -> Vec<String> {
    clashes(name, lists, &[])
}

/// What [`page_problems`] finds, where the page also takes the bindings of `taken`, with what each
/// does.
fn clashes<'a>(
    name: &str,
    lists: impl IntoIterator<Item = &'a [ActionItem]>,
    taken: &[(KeyBinding, &str)],
) -> Vec<String> {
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
            if is_unmatched(binding) {
                problems.push(format!(
                    "{name}'s action `{}` binds `{binding}`, which the browser can't match yet: UI SDK matches `,`, \
                     `.` and `/` only by the character they type, which Alt and Shift change \
                     (https://github.com/vercel-labs/ui/issues/1974): give it another key",
                    action.name,
                ));
            }
            if let Some((_, what)) = PANEL_KEY_BINDINGS
                .iter()
                .chain(taken)
                .find(|(other, _)| *other == binding)
            {
                problems.push(format!(
                    "{name}'s action `{}` binds `{binding}`, which {what}: give it another key",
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

/// Whether UI SDK's shortcuts can't match `binding` on every keyboard: they match a punctuation key
/// only by the character it types, which Alt changes on a Mac, as ⌥, types `≤`, and Shift changes on a
/// US layout, as Shift with `,` types `<` (vercel-labs/ui#1974). Shift with `/` is written `?`, the
/// character itself, which they match however the layout types it.
fn is_unmatched(binding: KeyBinding) -> bool {
    let key = binding.key();
    key.is_punctuation() && (binding.has_alt() || (binding.has_shift() && key != Key::Slash))
}

/// The actions of `items`, those of its groups included.
fn actions(items: &[ActionItem]) -> impl Iterator<Item = &schema::Action> {
    items.iter().flat_map(ActionItem::actions)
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
            json!("p mod+shift+p")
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
            group: vec![
                Action {
                    name: "feature".into(),
                    key_bindings: vec![KeyBinding::new(Key::A)],
                    ..Action::default()
                }
                .into(),
            ],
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
                "Settings's action `help` binds `?`, which opens the keyboard shortcuts sheet: give it another key",
                "Settings's action `save` binds `shift+enter`, which also presses the focused button: hold `mod` or \
                 `alt` with it, as in `KeyBinding::primary(Key::Enter)`",
            ]
        );
    }

    #[test]
    fn a_punctuation_key_with_alt_or_shift_is_refused_but_question_mark() {
        let refused = action(
            "refused",
            [
                KeyBinding::new(Key::Comma).alt(),
                KeyBinding::primary(Key::Period).shift(),
                KeyBinding::new(Key::Slash).alt().shift(),
            ],
        );
        let matched = action(
            "matched",
            [
                KeyBinding::primary(Key::Comma),
                KeyBinding::new(Key::Period),
                KeyBinding::primary(Key::Slash).shift(),
                KeyBinding::new(Key::P).alt().shift(),
                KeyBinding::new(Key::Digit1).alt(),
            ],
        );
        let problems = page_problems("Settings", [&[refused, matched][..]]);
        let refusal = |binding: &str| {
            format!(
                "Settings's action `refused` binds `{binding}`, which the browser can't match yet: UI SDK matches `,`, \
                 `.` and `/` only by the character they type, which Alt and Shift change \
                 (https://github.com/vercel-labs/ui/issues/1974): give it another key"
            )
        };
        assert_eq!(problems, [refusal("alt+,"), refusal("mod+shift+."), refusal("alt+?")]);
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
            resource_problems("PostResource", &table, &PageHeaders::default()),
            [
                "PostResource's bulk action `publish-selected` has key bindings, which no shortcut runs: a bulk action \
              runs on the selected records, so remove them"
            ]
        );
    }

    #[test]
    fn each_page_header_is_checked_with_what_the_page_shows() {
        let table = schema::Table {
            record_actions: vec![action("publish", [KeyBinding::primary(Key::P).shift()])],
            ..schema::Table::default()
        };
        let headers = PageHeaders {
            index: vec![action("import", [KeyBinding::primary(Key::P).shift()])],
            create: vec![action("draft", [KeyBinding::primary(Key::S)])],
            edit: vec![
                action("preview", [KeyBinding::new(Key::V)]),
                action("view", [KeyBinding::new(Key::V)]),
            ],
            view: vec![
                action("search", [KeyBinding::primary(Key::K)]),
                action("save", [KeyBinding::primary(Key::S)]),
            ],
        };
        assert_eq!(
            resource_problems("PostResource", &table, &headers),
            [
                "PostResource's actions `publish` and `import` both bind `mod+shift+p` on one page: give each its own",
                "PostResource's create page's action `draft` binds `mod+s`, which saves the form: give it another key",
                "PostResource's edit page's actions `preview` and `view` both bind `v` on one page: give each its own",
                "PostResource's View page's action `search` binds `mod+k`, which opens the command palette: give it \
                 another key",
            ]
        );
    }
}
