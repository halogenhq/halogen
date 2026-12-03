use serde::Serialize;
use serde_json::Value;

use super::{EntryBase, entry};
use crate::model_column::ModelColumn;
use crate::schema;

/// Read-only text under a label: the record's value of a column, or a state computed from the
/// record. It writes nothing, so it is never validated or dehydrated. An instant shows in the
/// viewer's locale and time zone.
///
/// ```ignore
/// TextEntry::new(Post::created_at).label("Created").hidden_on(Operation::Create)
/// TextEntry::state("words", |post: &Post| post.body.as_deref().unwrap_or("").split_whitespace().count())
/// ```
///
/// The create page has no record, so an entry shows its [`placeholder`](Self::placeholder) there.
pub struct TextEntry<M> {
    entry: EntryBase<M>,
}

impl<M> TextEntry<M> {
    /// Shows the record's value of `column`, as its model serializes it.
    pub fn new<C: ModelColumn<M>>(column: C) -> Self {
        Self {
            entry: EntryBase::new(column.name()),
        }
    }

    /// Shows what `state` computes from the record, under `name`, which also gives the default label.
    /// Name it apart from the form's fields.
    pub fn state<S: Serialize>(name: &'static str, state: impl Fn(&M) -> S + Send + Sync + 'static) -> Self {
        // A state that doesn't serialize, such as a map with non-string keys, shows nothing.
        Self {
            entry: EntryBase::computed(
                name,
                Box::new(move |record| serde_json::to_value(state(record)).unwrap_or(Value::Null)),
            ),
        }
    }

    fn to_builtin(&self) -> schema::TextEntry {
        schema::TextEntry {
            entry: self.entry.to_schema(),
        }
    }
}

entry!(TextEntry);

#[cfg(test)]
mod tests {
    use serde_json::{Map, json};

    use super::*;
    use crate::entries::{Alignment, Entry};
    use crate::form::{Form, FormComponent, Operation, TextInput};
    use crate::model_column::fixtures::Post;

    fn schema(entry: &TextEntry<Post>) -> Value {
        serde_json::to_value(FormComponent::to_schema(entry)).unwrap()
    }

    #[test]
    fn an_entry_is_labelled_after_its_name() {
        let created = TextEntry::<Post>::new(Post::CREATED_AT)
            .hidden_on(Operation::Create)
            .placeholder("Not saved yet")
            .column_span_full()
            .column_start(2);
        assert_eq!(
            schema(&created),
            json!({
                "component": "TextEntry",
                "name": "created_at",
                "label": "Created at",
                "hiddenOn": ["create"],
                "placeholder": "Not saved yet",
                "columnSpan": { "default": "full" },
                "columnStart": { "sm": 2 },
            })
        );
        let words = TextEntry::<Post>::state("word_count", |_| 3).label("Words");
        assert_eq!(schema(&words)["label"], json!("Words"));
    }

    #[test]
    fn an_entry_carries_its_label_tooltip_alignment_and_link_target() {
        let title = TextEntry::<Post>::new(Post::TITLE)
            .hidden_label()
            .inline_label()
            .helper_text("As readers see it.")
            .tooltip("The post's title")
            .alignment(Alignment::Center)
            .url(|_| "https://example.com".to_owned())
            .open_url_in_new_tab()
            .visible_on(Operation::View)
            .visible_on(Operation::Edit);
        assert_eq!(
            schema(&title),
            json!({
                "component": "TextEntry",
                "name": "title",
                "label": "Title",
                "hiddenLabel": true,
                "inlineLabel": true,
                "hiddenOn": ["create"],
                "helperText": "As readers see it.",
                "tooltip": "The post's title",
                "alignment": "center",
                "shouldOpenUrlInNewTab": true,
            })
        );
    }

    #[test]
    fn an_entry_links_only_to_a_relative_url_or_an_allowed_scheme() {
        let link =
            |url: &'static str| Entry::url(&TextEntry::<Post>::new(Post::TITLE).url(move |_| url.to_owned()), &Post);
        assert_eq!(link("/posts/1").as_deref(), Some("/posts/1"));
        assert_eq!(
            link("mailto:ann@example.com").as_deref(),
            Some("mailto:ann@example.com")
        );
        assert_eq!(link("javascript:alert(1)"), None);
        assert_eq!(link("data:text/html,x"), None);
        let none = TextEntry::<Post>::new(Post::TITLE).url(|_| None::<String>);
        assert_eq!(Entry::url(&none, &Post), None);
        assert_eq!(Entry::url(&TextEntry::<Post>::new(Post::TITLE), &Post), None);
    }

    #[test]
    fn an_entry_writes_nothing_and_shows_the_record() {
        let form = Form::<Post>::new().components((
            TextEntry::new(Post::CREATED_AT),
            TextInput::new(Post::TITLE),
            TextEntry::state("greeting", |_: &Post| "Hello").url(|_: &Post| "/hello".to_owned()),
            TextEntry::state("hidden", |_: &Post| 1)
                .hidden_on(Operation::Edit)
                .url(|_: &Post| "/hidden".to_owned()),
        ));
        assert_eq!(form.writable(Operation::Edit), ["title"]);
        let Value::Object(attributes) = json!({ "title": "Post", "created_at": "2026-12-02T10:00:00Z" }) else {
            unreachable!()
        };
        let states = form.entry_states(Operation::Edit, &Post, &attributes);
        assert_eq!(
            Value::Object(states.values),
            json!({ "created_at": "2026-12-02T10:00:00Z", "greeting": "Hello" })
        );
        assert_eq!(states.urls, [("greeting".to_owned(), "/hello".to_owned())].into());
        let shown = form.entry_states(Operation::Create, &Post, &Map::new());
        assert_eq!(shown.values["hidden"], json!(1));
    }
}
