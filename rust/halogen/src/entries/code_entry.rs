use std::marker::PhantomData;

use super::{EntryBase, EntrySpec, entry, entry_component, form_entry};
use crate::model_column::ModelColumn;
use crate::schema::{self, Language};

/// Shows the record's value of a column as code, highlighted in its [`language`](Self::language),
/// in the panel's monospace font: a text column's text, or a JSON column's value, indented.
///
/// ```ignore
/// CodeEntry::new(Page::structured_data).language(Language::Json).copyable()
/// ```
///
/// The highlighter loads on the first View page that shows code, so a panel without a code entry
/// never downloads it.
pub struct CodeEntry<M> {
    spec: CodeEntrySpec,
    model: PhantomData<fn() -> M>,
}

struct CodeEntrySpec {
    entry: EntryBase,
    builtin: schema::CodeEntry,
}

impl<M> std::fmt::Debug for CodeEntry<M> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("CodeEntry").finish_non_exhaustive()
    }
}

impl<M> CodeEntry<M> {
    /// An entry that shows `column`, labelled from the column's name unless `label` sets another.
    #[track_caller]
    pub fn new<C: ModelColumn<M>>(column: C) -> Self {
        Self {
            spec: CodeEntrySpec {
                entry: EntryBase::new(column.name()),
                builtin: schema::CodeEntry::default(),
            },
            model: PhantomData,
        }
    }

    /// Highlights the code as `language`, as in `Language::Json`. It shows as plain text without one.
    pub fn language(mut self, language: Language) -> Self {
        self.spec.builtin.language = Some(language);
        self
    }

    /// Adds a button that copies the code to the clipboard.
    pub fn copyable(mut self) -> Self {
        self.spec.builtin.copyable = true;
        self
    }
}

impl EntrySpec for CodeEntrySpec {
    fn base(&self) -> &EntryBase {
        &self.entry
    }

    fn base_mut(&mut self) -> &mut EntryBase {
        &mut self.entry
    }

    fn to_builtin(&self) -> schema::Component {
        schema::CodeEntry {
            entry: self.entry.to_schema(),
            ..self.builtin.clone()
        }
        .into()
    }
}

entry!([] CodeEntry<M>);
entry_component!([] CodeEntry<M>);
form_entry!([] CodeEntry<M>);

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::model_column::fixtures::Post;

    #[test]
    fn code_carries_its_language() {
        let schema = CodeEntry::new(Post::SCHEMA).language(Language::Json).copyable();
        assert_eq!(
            serde_json::to_value(schema.spec.to_builtin()).unwrap(),
            json!({
                "component": "CodeEntry",
                "name": "schema",
                "label": "Schema",
                "language": "json",
                "copyable": true,
            })
        );
    }
}
