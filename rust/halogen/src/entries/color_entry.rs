use std::marker::PhantomData;

use super::{EntryBase, EntrySpec, entry, entry_component, form_entry};
use crate::form::List;
use crate::model_column::ModelColumn;
use crate::schema;
use crate::table::Colors;

/// Shows the record's value of a column, a CSS color such as `#2563eb`, as a swatch beside the
/// color's text, or a swatch for each color of a list, as a [`ColorColumn`](crate::table::ColorColumn)
/// does. `V` is the column's value type, a [`Colors`].
///
/// ```ignore
/// ColorEntry::new(Category::color).copyable()
/// ```
pub struct ColorEntry<M, V> {
    spec: ColorEntrySpec,
    model: PhantomData<fn() -> (M, V)>,
}

struct ColorEntrySpec {
    entry: EntryBase,
    builtin: schema::ColorEntry,
}

impl<M, V> std::fmt::Debug for ColorEntry<M, V> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("ColorEntry").finish_non_exhaustive()
    }
}

impl<M, V: Colors> ColorEntry<M, V> {
    /// An entry that shows `column`, labelled from the column's name unless `label` sets another.
    #[track_caller]
    pub fn new<C: ModelColumn<M, Value = V>>(column: C) -> Self {
        Self {
            spec: ColorEntrySpec {
                entry: EntryBase::new(column.name()),
                builtin: schema::ColorEntry::default(),
            },
            model: PhantomData,
        }
    }
}

impl<M, V> ColorEntry<M, V> {
    /// Adds a button that copies the color to the clipboard.
    pub fn copyable(mut self) -> Self {
        self.spec.builtin.copyable = true;
        self
    }

    /// Wraps the swatches of a list onto more lines, rather than keeping them on one.
    pub fn wrap(mut self) -> Self
    where
        V: List,
    {
        self.spec.builtin.wrap = true;
        self
    }
}

impl EntrySpec for ColorEntrySpec {
    fn base(&self) -> &EntryBase {
        &self.entry
    }

    fn base_mut(&mut self) -> &mut EntryBase {
        &mut self.entry
    }

    fn to_builtin(&self) -> schema::Component {
        schema::ColorEntry {
            entry: self.entry.to_schema(),
            ..self.builtin.clone()
        }
        .into()
    }
}

entry!([V] ColorEntry<M, V>);
entry_component!([V] ColorEntry<M, V>);
form_entry!([V] ColorEntry<M, V>);

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::model_column::fixtures::Post;

    #[test]
    fn a_color_shows_as_a_swatch() {
        let color = ColorEntry::new(Post::TITLE).copyable().label("Accent");
        assert_eq!(
            serde_json::to_value(color.spec.to_builtin()).unwrap(),
            json!({ "component": "ColorEntry", "name": "title", "label": "Accent", "copyable": true })
        );
        let palette = serde_json::to_value(ColorEntry::new(Post::TAGS).wrap().spec.to_builtin()).unwrap();
        assert_eq!(palette["wrap"], json!(true));
    }
}
