use std::collections::{BTreeMap, BTreeSet};

use laravel::crypt::Encrypter;
use laravel::validation::InvalidInput;
use serde_json::{Map, Value};

use super::fields::repeater::{ItemKind, Items};
use super::{Field, FieldAccess, Wording, with_attribute};
use crate::hash::keyed_hash;
use crate::macro_support::JOIN_ROW;

/// The member of a list's item that names the stored item which a read left the passwords out of. A save that sends it
/// back with a blank password keeps the stored one.
pub(crate) const ITEM_KEY: &str = "_key";

type Record = Map<String, Value>;

/// The lists of a form whose items take a password. An item in a column has no key of its own, and the user may move
/// it, so its key is a hash of what the column holds of it.
pub(crate) struct ItemPasswords<'a> {
    lists: Vec<&'a Field>,
    encrypter: Encrypter,
}

/// Leaves the passwords in the lists of `fields` out of `shown`, which no save sends back.
pub(crate) fn leave_item_passwords_out<'a>(fields: impl IntoIterator<Item = &'a Field>, shown: &mut Record) {
    hide(fields.into_iter(), "", shown, None, None);
}

impl<'a> ItemPasswords<'a> {
    /// The passwords of the lists of `fields`, or `None` when no list's item takes one.
    pub(crate) fn of(fields: impl IntoIterator<Item = &'a Field>) -> laravel::Result<Option<Self>> {
        let lists: Vec<_> = fields.into_iter().filter(|field| takes_item_password(field)).collect();
        if lists.is_empty() {
            return Ok(None);
        }
        let encrypter = Encrypter::from_config(&laravel::config().app)?;
        Ok(Some(Self { lists, encrypter }))
    }

    /// Leaves the passwords out of `shown`. Each item takes the key of the one at its place in `stored`, which holds
    /// the lists as the record does.
    pub(crate) fn hide(&self, shown: &mut Record, stored: &Record) {
        hide(
            self.lists.iter().copied(),
            "",
            shown,
            Some(stored),
            Some(&self.encrypter),
        );
    }

    /// Fills the passwords that the items of `sent`, a save's values, leave blank with those of `stored`, by the items'
    /// keys. The errors are of the items that would lose one: whose item changed since the page showed it, or which a
    /// program sent without the key.
    pub(crate) fn keep(
        &self,
        sent: &mut Record,
        stored: &Record,
        access: &FieldAccess,
        wording: &Wording,
    ) -> InvalidInput {
        let mut held = Stored::default();
        held.add(self.lists.iter().copied(), "", stored, &self.encrypter);
        held.fill(self.lists.iter().copied(), "", None, sent, Some(stored));
        let mut errors = InvalidInput::new();
        for unknown in held.unknown.iter().filter(|unknown| held.loses(unknown)) {
            let (list, position) = unknown.at;
            let name = list.name();
            if access.is_hidden(name) || access.is_read_only(name) || errors.errors().contains_key(name) {
                continue;
            }
            let attribute = list.field_rules().attribute(&list.label());
            let message = with_attribute(&wording.message("validation.item"), &attribute);
            errors.add(name, message.replace(":position", &(position + 1).to_string()));
        }
        errors
    }
}

// The items that hold a password in a record's lists, by their path and key.
#[derive(Default)]
struct Stored<'a> {
    items: BTreeMap<(String, String), &'a Record>,
    taken: BTreeSet<(String, String)>,
    unknown: Vec<Unknown<'a>>,
}

// An item that leaves passwords out and that no stored one answers for, `at` a place of the form's own list.
struct Unknown<'a> {
    at: (&'a Field, usize),
    path: String,
    passwords: Vec<&'static str>,
}

impl<'a> Stored<'a> {
    fn add(&mut self, fields: impl Iterator<Item = &'a Field>, path: &str, stored: &'a Record, encrypter: &Encrypter) {
        for (list, items) in lists(fields) {
            let Some(value) = stored.get(list.name()) else {
                continue;
            };
            for item in items.entries(value) {
                let Some((kind, values)) = items.kind_of(item) else {
                    continue;
                };
                let path = path_of(path, list, &kind);
                if keeps_passwords(list, items, &kind) && !items.is_one() {
                    self.items
                        .insert((path.clone(), key_of(encrypter, &path, values)), values);
                }
                self.add(kind.form.fields(), &format!("{path}."), values, encrypter);
            }
        }
    }

    fn fill(
        &mut self,
        fields: impl Iterator<Item = &'a Field>,
        path: &str,
        at: Option<(&'a Field, usize)>,
        sent: &mut Record,
        stored: Option<&'a Record>,
    ) {
        for (list, items) in lists(fields) {
            let Some(value) = sent.get_mut(list.name()) else {
                continue;
            };
            let held = stored.and_then(|stored| stored.get(list.name()));
            let one = held.filter(|_| items.is_one()).and_then(Value::as_object);
            for (index, item) in items.entries_mut(value).iter_mut().enumerate() {
                let Some((kind, values)) = items.kind_of_mut(item) else {
                    continue;
                };
                let path = path_of(path, list, &kind);
                let at = at.unwrap_or((list, index));
                if keeps_passwords(list, items, &kind) {
                    self.fill_item(&kind, &path, at, values, one, items.is_one());
                }
                self.fill(kind.form.fields(), &format!("{path}."), Some(at), values, one);
            }
        }
    }

    fn fill_item(
        &mut self,
        kind: &ItemKind<'a>,
        path: &str,
        at: (&'a Field, usize),
        sent: &mut Record,
        one: Option<&'a Record>,
        is_one: bool,
    ) {
        let key = sent.remove(ITEM_KEY);
        let id = key
            .as_ref()
            .and_then(Value::as_str)
            .map(|key| (path.to_owned(), key.to_owned()));
        let stored = one.or_else(|| self.items.get(id.as_ref()?).copied());
        if let (Some(_), Some(id)) = (stored, id) {
            self.taken.insert(id);
        }
        let mut passwords = Vec::new();
        for name in password_names(kind) {
            if !is_blank(sent.get(name)) {
                continue;
            }
            match stored {
                Some(stored) => {
                    if let Some(password) = stored.get(name).filter(|password| !is_blank(Some(password))) {
                        sent.insert(name.to_owned(), password.clone());
                    }
                }
                None if !is_one && (key.is_some() || !sent.contains_key(name)) => passwords.push(name),
                None => {}
            }
        }
        if !passwords.is_empty() {
            let path = path.to_owned();
            self.unknown.push(Unknown { at, path, passwords });
        }
    }

    // Whether the list holds a password for one of `unknown`'s that no item took.
    fn loses(&self, unknown: &Unknown<'_>) -> bool {
        self.items.iter().any(|(id, stored)| {
            id.0 == unknown.path
                && !self.taken.contains(id)
                && unknown.passwords.iter().any(|name| !is_blank(stored.get(*name)))
        })
    }
}

fn hide<'a>(
    fields: impl Iterator<Item = &'a Field>,
    path: &str,
    shown: &mut Record,
    stored: Option<&Record>,
    encrypter: Option<&Encrypter>,
) {
    for (list, items) in lists(fields) {
        let Some(value) = shown.get_mut(list.name()) else {
            continue;
        };
        let held = stored.and_then(|stored| stored.get(list.name()));
        let held = held.map_or(&[][..], |held| items.entries(held));
        let shown = items.entries_mut(value);
        let is_paired = held.len() == shown.len();
        for (index, item) in shown.iter_mut().enumerate() {
            let Some((kind, values)) = items.kind_of_mut(item) else {
                continue;
            };
            let path = path_of(path, list, &kind);
            let stored = held
                .get(index)
                .filter(|_| is_paired)
                .and_then(|held| items.kind_of(held));
            let stored = stored
                .filter(|(of, _)| of.block == kind.block)
                .map(|(_, values)| values);
            if keeps_passwords(list, items, &kind) {
                for name in password_names(&kind) {
                    values.remove(name);
                }
                if let (Some(encrypter), Some(stored), false) = (encrypter, stored, items.is_one()) {
                    values.insert(ITEM_KEY.to_owned(), key_of(encrypter, &path, stored).into());
                }
            }
            hide(kind.form.fields(), &format!("{path}."), values, stored, encrypter);
        }
    }
}

fn lists<'a>(fields: impl Iterator<Item = &'a Field>) -> impl Iterator<Item = (&'a Field, &'a Items)> {
    fields
        .filter(|field| takes_item_password(field))
        .filter_map(|field| Some((field, field.items()?)))
}

fn takes_item_password(field: &Field) -> bool {
    field.items().is_some_and(|items| {
        items
            .kinds()
            .iter()
            .any(|kind| keeps_passwords(field, items, kind) || kind.form.fields().any(takes_item_password))
    })
}

// A related record finds its own password by its key.
fn keeps_passwords(list: &Field, items: &Items, kind: &ItemKind<'_>) -> bool {
    (items.has_many().is_none() || list.name() == JOIN_ROW) && password_names(kind).next().is_some()
}

fn password_names<'a>(kind: &ItemKind<'a>) -> impl Iterator<Item = &'static str> + use<'a> {
    let form = kind.form;
    form.fields().filter(|field| field.is_password()).map(Field::name)
}

fn path_of(path: &str, list: &Field, kind: &ItemKind<'_>) -> String {
    match kind.block {
        Some(block) => format!("{path}{}.{block}", list.name()),
        None => format!("{path}{}", list.name()),
    }
}

fn key_of(encrypter: &Encrypter, path: &str, item: &Record) -> String {
    keyed_hash(encrypter, format!("{path}\n{}", Value::Object(item.clone())))
}

fn is_blank(value: Option<&Value>) -> bool {
    match value {
        None | Some(Value::Null) => true,
        Some(Value::String(text)) => text.trim().is_empty(),
        Some(_) => false,
    }
}

#[cfg(test)]
mod tests {
    use laravel::crypt::Cipher;
    use laravel::db::Json;
    use serde::{Deserialize, Serialize};
    use serde_json::json;

    use super::*;
    use crate::ModelColumn;
    use crate::action::{Input, InputField};
    use crate::form::{Block, Blocks, Builder, Form, FormSpec, FormValue, Repeater, TextInput};
    use crate::model_column::fixtures::Post;

    macro_rules! input {
        ($($ty:ident),*) => {$(
            impl Input for $ty {}

            impl FormValue for $ty {
                type Input = Self;

                fn decode(value: Value) -> Option<Self> {
                    serde_json::from_value(value).ok()
                }

                fn encode(input: Self) -> Value {
                    serde_json::to_value(input).unwrap()
                }
            }
        )*};
    }

    #[derive(Serialize, Deserialize)]
    struct Hook {
        url: String,
        token: Option<String>,
    }

    #[derive(Serialize, Deserialize)]
    struct Server {
        name: String,
        hooks: Json<Vec<Hook>>,
    }

    #[derive(Serialize, Deserialize)]
    struct Note {
        body: String,
    }

    #[derive(Serialize, Deserialize)]
    #[serde(tag = "type", content = "data", rename_all = "snake_case")]
    enum Part {
        Key(Hook),
        Text(Note),
    }

    impl Blocks for Part {}

    impl FormValue for Part {
        type Input = Self;

        fn decode(value: Value) -> Option<Self> {
            serde_json::from_value(value).ok()
        }

        fn encode(input: Self) -> Value {
            serde_json::to_value(input).unwrap()
        }
    }

    input!(Hook, Server, Note);

    const URL: InputField<Hook, String> = InputField::new("url");
    const TOKEN: InputField<Hook, Option<String>> = InputField::new("token");
    const NAME: InputField<Server, String> = InputField::new("name");
    const HOOKS: InputField<Server, Json<Vec<Hook>>> = InputField::new("hooks");
    const BODY: InputField<Note, String> = InputField::new("body");
    const KEY: Block<Part, Hook> = Block::new("key", "Key");
    const TEXT: Block<Part, Note> = Block::new("text", "Text");

    struct Servers;

    impl ModelColumn<Post> for Servers {
        type Value = Json<Vec<Server>>;

        fn name(&self) -> &'static str {
            "servers"
        }
    }

    struct Parts;

    impl ModelColumn<Post> for Parts {
        type Value = Json<Vec<Part>>;

        fn name(&self) -> &'static str {
            "parts"
        }
    }

    fn record(value: Value) -> Record {
        let Value::Object(record) = value else { unreachable!() };
        record
    }

    #[test]
    fn the_items_of_nested_lists_and_blocks_keep_their_passwords() {
        let hook = |form: Form<Hook>| form.components((TextInput::new(URL), TextInput::new(TOKEN).password()));
        let form: FormSpec = Form::<Post>::new()
            .components((
                Repeater::new(Servers)
                    .schema(|server| server.components((TextInput::new(NAME), Repeater::new(HOOKS).schema(hook)))),
                Builder::new(Parts)
                    .block(KEY, hook)
                    .block(TEXT, |note| note.components((TextInput::new(BODY),))),
            ))
            .into();
        let passwords = ItemPasswords {
            lists: form.fields().collect(),
            encrypter: Encrypter::new([7; 32], Cipher::Aes256Cbc).unwrap(),
        };
        let stored = record(json!({
            "servers": [
                { "name": "a", "hooks": [{ "url": "/1", "token": "s1" }, { "url": "/2", "token": "s2" }] },
                { "name": "b", "hooks": [] },
            ],
            "parts": [
                { "type": "text", "data": { "body": "token" } },
                { "type": "key", "data": { "url": "/3", "token": "s3" } },
            ],
        }));
        let mut shown = stored.clone();
        passwords.hide(&mut shown, &stored);
        assert!(shown["servers"][0]["hooks"][0].get("token").is_none());
        assert!(shown["parts"][1]["data"].get("token").is_none());

        // The first server's hooks move to the other, and change places.
        let mut moved = shown.clone();
        let mut hooks = moved["servers"][0]["hooks"].take();
        hooks.as_array_mut().unwrap().reverse();
        moved["servers"][0]["hooks"] = json!([]);
        moved["servers"][1]["hooks"] = hooks;
        let (access, wording) = (FieldAccess::default(), Wording::english());
        assert!(
            passwords
                .keep(&mut moved, &stored, &access, &wording)
                .errors()
                .is_empty()
        );
        assert_eq!(
            Value::Object(moved),
            json!({
                "servers": [
                    { "name": "a", "hooks": [] },
                    { "name": "b", "hooks": [{ "url": "/2", "token": "s2" }, { "url": "/1", "token": "s1" }] },
                ],
                "parts": stored["parts"],
            })
        );

        let mut without_key = record(json!({ "parts": [{ "type": "key", "data": { "url": "/3" } }] }));
        let lost = passwords.keep(&mut without_key, &stored, &access, &wording);
        assert!(lost.errors().contains_key("parts"));
    }
}
