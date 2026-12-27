use serde_json::{Map, Value};

use crate::http::precognition::Precognition;

/// What a page, a program or a job has a resource save. Its kind decides what sets one apart from
/// another, and its check whether it saves, so nothing about it travels in the request's context.
#[derive(Debug, Clone)]
pub struct Write {
    pub(crate) kind: WriteKind,
    /// The form's values, by field.
    pub(crate) values: Map<String, Value>,
    /// The version of the record that the writer read. Without one, no version is compared.
    pub(crate) version: Option<Value>,
    /// What a Precognition request asks to validate, in place of a save.
    pub(crate) check: Option<Precognition>,
    /// The name of the save button that sent the form, in place of its own save.
    pub(crate) button: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum WriteKind {
    /// The whole form of a page or of a modal.
    Form,
    /// A section of the edit page, which saves alone.
    Section,
    /// The editable cell of a list's column.
    Cell(String),
    /// The HTTP API's or an AI client's.
    Program,
    /// The values that an undo puts back.
    Undo,
    /// A row of an import's file.
    Import,
    /// The values of the record that `ReplicateAction` copies.
    Replica,
}

impl Write {
    pub(crate) fn new(kind: WriteKind, values: Map<String, Value>, version: Option<Value>) -> Self {
        Self {
            kind,
            values,
            version: version.filter(|version| !version.is_null()),
            check: None,
            button: None,
        }
    }

    /// The write that a page's form sends, whose `version` is beside its fields, with `check`, what
    /// its request's Precognition headers ask, which the handler reads.
    pub(crate) fn sent(kind: WriteKind, values: Map<String, Value>, check: Option<Precognition>) -> Self {
        let version = values.get("version").cloned();
        Self {
            check,
            ..Self::new(kind, values, version)
        }
    }

    /// The write as the save button that the request's `_button` names sends it.
    pub(crate) fn by(self, button: Option<String>) -> Self {
        Self {
            button: button.filter(|name| !name.is_empty()),
            ..self
        }
    }

    /// The write of `values` that checks them as the write would, and writes nothing.
    pub(crate) fn checking(kind: WriteKind, values: Map<String, Value>, version: Option<Value>) -> Self {
        Self {
            check: Some(Precognition::whole()),
            ..Self::new(kind, values, version)
        }
    }

    /// The fields that an update writes, when the record keeps the rest.
    pub(crate) fn part(&self) -> Option<Vec<String>> {
        (!matches!(self.kind, WriteKind::Form | WriteKind::Replica)).then(|| self.values.keys().cloned().collect())
    }

    /// The columns that an import writes even where the page locks their fields, as one that only an
    /// import sets.
    pub(crate) fn imported(&self) -> Vec<String> {
        match self.kind {
            WriteKind::Import => self.values.keys().cloned().collect(),
            _ => Vec::new(),
        }
    }
}

impl WriteKind {
    /// Whether the write that an action declares replaces the model's, as `EditAction::save_with`
    /// does.
    pub(crate) fn is_replaceable(&self) -> bool {
        !matches!(self, Self::Import | Self::Replica)
    }

    /// The span of the write that a page's `action` names.
    pub(crate) fn traced(&self, action: &'static str) -> &'static str {
        match self {
            Self::Import => "import",
            _ => action,
        }
    }
}
