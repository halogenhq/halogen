use super::definition::ActionDefinition;
use crate::resource::PageHeaders;
use crate::schema::{self, ActionItem};
use crate::{Key, KeyBinding};

const PANEL_KEY_BINDINGS: [(KeyBinding, &str); 4] = [
    (KeyBinding::primary(Key::K), "opens the command palette"),
    (KeyBinding::primary(Key::J), "opens the assistant"),
    (KeyBinding::primary(Key::B), "shows or hides the sidebar"),
    (
        KeyBinding::new(Key::Slash).shift(),
        "opens the keyboard shortcuts sheet",
    ),
];

const SAVE_KEY_BINDING: (KeyBinding, &str) = (KeyBinding::primary(Key::S), "saves the form");

const RECORD_KEY_BINDINGS: [(KeyBinding, &str); 2] = [
    (KeyBinding::new(Key::J), "opens the next record"),
    (KeyBinding::new(Key::K), "opens the previous record"),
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
        self.spec.key_bindings = bindings.into_iter().collect();
        self.spec.key_bindings.sort();
        self.spec.key_bindings.dedup();
        self
    }
}

// No shortcut runs a bulk action, which needs a selection.
pub(crate) fn resource_problems(
    name: &str,
    table: &schema::Table,
    headers: &PageHeaders,
    has_record_navigation: bool,
) -> Vec<String> {
    let list = [&table.record_actions[..], &table.header_actions[..], &headers.index[..]];
    let mut problems = clashes(name, list, &[]);
    for action in actions(&table.toolbar_actions).filter(|action| !action.key_bindings.is_empty()) {
        problems.push(format!(
            "{name}'s bulk action `{}` has key bindings, which no shortcut runs: a bulk action runs on the selected \
             records, so remove them",
            action.name,
        ));
    }
    let neighbours = if has_record_navigation {
        &RECORD_KEY_BINDINGS[..]
    } else {
        &[]
    };
    for (page, actions, taken) in [
        ("create page", &headers.create, vec![SAVE_KEY_BINDING]),
        ("edit page", &headers.edit, [&[SAVE_KEY_BINDING], neighbours].concat()),
        ("View page", &headers.view, neighbours.to_vec()),
    ] {
        problems.extend(clashes(&format!("{name}'s {page}"), [&actions[..]], &taken));
    }
    problems
}

// Enter without ⌘, Ctrl or Alt would also press the focused button.
pub(crate) fn page_problems<'a>(name: &str, lists: impl IntoIterator<Item = &'a [ActionItem]>) -> Vec<String> {
    clashes(name, lists, &[])
}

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
            serde_json::to_value(definition.spec.to_schema("publish")).unwrap()["keyBindings"],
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
        let assistant = action("ask", [KeyBinding::primary(Key::J)]);
        let sidebar = action("bold", [KeyBinding::primary(Key::B)]);
        let enter = action(
            "save",
            [KeyBinding::new(Key::Enter).shift(), KeyBinding::primary(Key::Enter)],
        );
        assert_eq!(
            page_problems("Settings", [&[palette, sheet, assistant, sidebar, enter][..]]),
            [
                "Settings's action `search` binds `mod+k`, which opens the command palette: give it another key",
                "Settings's action `help` binds `?`, which opens the keyboard shortcuts sheet: give it another key",
                "Settings's action `ask` binds `mod+j`, which opens the assistant: give it another key",
                "Settings's action `bold` binds `mod+b`, which shows or hides the sidebar: give it another key",
                "Settings's action `save` binds `shift+enter`, which also presses the focused button: hold `mod` or \
                 `alt` with it, as in `KeyBinding::primary(Key::Enter)`",
            ]
        );
    }

    #[test]
    fn a_punctuation_key_with_alt_or_shift_is_a_binding_like_any_other() {
        let punctuation = action(
            "punctuation",
            [
                KeyBinding::new(Key::Comma).alt(),
                KeyBinding::primary(Key::Period).shift(),
                KeyBinding::new(Key::Slash).alt().shift(),
                KeyBinding::new(Key::Period).shift(),
            ],
        );
        assert!(page_problems("Settings", [&[punctuation][..]]).is_empty());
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
            resource_problems("PostResource", &table, &PageHeaders::default(), true),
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
                action("judge", [KeyBinding::new(Key::J)]),
            ],
            view: vec![
                action("search", [KeyBinding::primary(Key::K)]),
                action("save", [KeyBinding::primary(Key::S)]),
            ],
        };
        assert_eq!(
            resource_problems("PostResource", &table, &headers, true),
            [
                "PostResource's actions `publish` and `import` both bind `mod+shift+p` on one page: give each its own",
                "PostResource's create page's action `draft` binds `mod+s`, which saves the form: give it another key",
                "PostResource's edit page's actions `preview` and `view` both bind `v` on one page: give each its own",
                "PostResource's edit page's action `judge` binds `j`, which opens the next record: give it another key",
                "PostResource's View page's action `search` binds `mod+k`, which opens the command palette: give it \
                 another key",
            ]
        );
        assert!(
            !resource_problems("PostResource", &table, &headers, false)
                .iter()
                .any(|problem| problem.contains("`judge`")),
            "a resource without record navigation leaves its keys to the actions"
        );
    }
}
