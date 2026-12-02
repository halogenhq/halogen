use serde::Serialize;
use serde_json::{Map, Value};

use super::Entry;
use crate::form::{Field, FormComponent, hide_within};
use crate::model_column::{ModelColumn, label_for};
use crate::schema::{self, Breakpoints, ColumnSpan, Operation, Visibility};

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
    name: &'static str,
    label: Option<String>,
    hidden_on: Vec<Operation>,
    placeholder: Option<String>,
    helper_text: Option<String>,
    column_span: Breakpoints<ColumnSpan>,
    column_start: Breakpoints<u8>,
    state: Option<State<M>>,
}

/// What a state entry computes from the record, as JSON.
type State<M> = Box<dyn Fn(&M) -> Value + Send + Sync>;

impl<M> TextEntry<M> {
    /// Shows the record's value of `column`, as its model serializes it.
    pub fn new<C: ModelColumn<M>>(column: C) -> Self {
        Self::named(column.name(), None)
    }

    /// Shows what `state` computes from the record, under `name`, which also gives the default label.
    /// Name it apart from the form's fields.
    pub fn state<S: Serialize>(name: &'static str, state: impl Fn(&M) -> S + Send + Sync + 'static) -> Self {
        // A state that doesn't serialize, such as a map with non-string keys, shows nothing.
        Self::named(
            name,
            Some(Box::new(move |record| {
                serde_json::to_value(state(record)).unwrap_or(Value::Null)
            })),
        )
    }

    fn named(name: &'static str, state: Option<State<M>>) -> Self {
        Self {
            name,
            label: None,
            hidden_on: Vec::new(),
            placeholder: None,
            helper_text: None,
            column_span: Breakpoints::default(),
            column_start: Breakpoints::default(),
            state,
        }
    }

    /// Sets the label. It defaults to the name, as in "Created at".
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Hides the entry on the create or edit page.
    pub fn hidden_on(mut self, operation: Operation) -> Self {
        if !self.hidden_on.contains(&operation) {
            self.hidden_on.push(operation);
        }
        self
    }

    /// Sets the text shown when the entry has no value, as on the create page.
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    /// Shows a hint below the text.
    pub fn helper_text(mut self, text: impl Into<String>) -> Self {
        self.helper_text = Some(text.into());
        self
    }

    /// Sets how many grid columns the entry spans: a number from the `sm` breakpoint up, or
    /// [`Breakpoints`] of numbers or `ColumnSpan`s.
    pub fn column_span(mut self, span: impl Into<Breakpoints<ColumnSpan>>) -> Self {
        self.column_span = span.into();
        self
    }

    /// Spans every grid column, on every screen.
    pub fn column_span_full(mut self) -> Self {
        self.column_span = Breakpoints::all(ColumnSpan::Full);
        self
    }

    /// Starts the entry at a grid column: a number from the `sm` breakpoint up, or [`Breakpoints`]
    /// of them.
    pub fn column_start(mut self, start: impl Into<Breakpoints<u8>>) -> Self {
        self.column_start = start.into();
        self
    }
}

impl<M: 'static> Entry<M> for TextEntry<M> {
    fn name(&self) -> &'static str {
        self.name
    }

    fn is_hidden_on(&self, operation: Operation) -> bool {
        self.hidden_on.contains(&operation)
    }

    fn state(&self, record: &M, attributes: &Map<String, Value>) -> Value {
        match &self.state {
            Some(state) => state(record),
            None => attributes.get(self.name).cloned().unwrap_or(Value::Null),
        }
    }
}

impl<M: 'static> FormComponent<M> for TextEntry<M> {
    fn to_schema(&self) -> schema::Component {
        schema::TextEntry {
            name: self.name.into(),
            label: self.label.clone().unwrap_or_else(|| label_for(self.name)),
            hidden_on: self.hidden_on.clone(),
            placeholder: self.placeholder.clone(),
            helper_text: self.helper_text.clone(),
            column_span: self.column_span,
            column_start: self.column_start,
        }
        .into()
    }

    fn fields(&self) -> Vec<&Field> {
        Vec::new()
    }

    /// An entry writes nothing, so only the layout's pages matter: the page hides the layout itself
    /// while its conditions hide it.
    fn hide_with(&mut self, layout: &Visibility) {
        hide_within(&mut self.hidden_on, &mut None, &mut None, layout);
    }

    fn entries(&self) -> Vec<&dyn Entry<M>> {
        vec![self]
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::form::{Form, TextInput};
    use crate::model_column::fixtures::Post;

    #[test]
    fn an_entry_is_labelled_after_its_name() {
        let created = TextEntry::<Post>::new(Post::CREATED_AT)
            .hidden_on(Operation::Create)
            .placeholder("Not saved yet")
            .column_span_full()
            .column_start(2);
        assert_eq!(
            serde_json::to_value(created.to_schema()).unwrap(),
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
        assert_eq!(
            serde_json::to_value(words.to_schema()).unwrap()["label"],
            json!("Words")
        );
    }

    #[test]
    fn an_entry_writes_nothing_and_shows_the_record() {
        let form = Form::<Post>::new().components((
            TextEntry::new(Post::CREATED_AT),
            TextInput::new(Post::TITLE),
            TextEntry::state("greeting", |_: &Post| "Hello"),
            TextEntry::state("hidden", |_: &Post| 1).hidden_on(Operation::Edit),
        ));
        assert_eq!(form.writable(Operation::Edit), ["title"]);
        let attributes = json!({ "title": "Post", "created_at": "2026-12-02T10:00:00Z" });
        let Value::Object(attributes) = attributes else {
            unreachable!()
        };
        assert_eq!(
            Value::Object(form.entry_states(Operation::Edit, &Post, &attributes)),
            json!({ "created_at": "2026-12-02T10:00:00Z", "greeting": "Hello" })
        );
    }
}
