//! Entries: components that show a value of the record and write nothing. A form shows them beside
//! its fields; they are never validated, dehydrated or written.

use serde_json::{Map, Value};

use crate::schema::Operation;

mod text_entry;

pub use text_entry::TextEntry;

/// A component that shows a value of the record of the model `M`. The page receives the value in
/// the record, under the entry's name.
pub trait Entry<M>: Send + Sync {
    /// The key of the entry's value in the record. It must differ from the form's fields' names,
    /// whose values the entry would otherwise replace.
    fn name(&self) -> &'static str;

    /// Whether the entry is hidden on `operation`'s page, which then receives no value of it.
    fn is_hidden_on(&self, operation: Operation) -> bool;

    /// The value the entry shows of `record`, whose `attributes` are the record as its model
    /// serializes it.
    fn state(&self, record: &M, attributes: &Map<String, Value>) -> Value;
}
