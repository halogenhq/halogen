use std::marker::PhantomData;

use serde::Serialize;
use serde_json::Value;

use super::{EntryBase, EntryKind, entry, entry_component, form_entry};
use crate::model_column::{Boolean, ModelColumn};
use crate::schema::{self, Color, Icon, ValueColor, ValueIcon};

/// Shows the record's value of a column as an icon, as an [`IconColumn`](crate::table::IconColumn)
/// does. `V` is the column's value type: a `bool` column shows a check or a cross with
/// [`boolean`](Self::boolean), and any other column the icon that [`icons`](Self::icons) names for
/// its value.
///
/// ```ignore
/// IconEntry::new(Post::published).boolean()
/// IconEntry::new(Post::status).icons([("draft", Icon::Pencil), ("published", Icon::Check)])
/// ```
pub struct IconEntry<M, V> {
    entry: EntryBase<M>,
    builtin: schema::IconEntry,
    value: PhantomData<fn() -> V>,
}

impl<M, V> IconEntry<M, V> {
    /// An entry that shows `column`, labelled from the column's name unless `label` sets another.
    pub fn new<C: ModelColumn<M, Value = V>>(column: C) -> Self {
        Self {
            entry: EntryBase::new(column.name()),
            builtin: schema::IconEntry::default(),
            value: PhantomData,
        }
    }

    /// Shows `true` as a check in the success color and `false` as a cross in the danger color.
    pub fn boolean(mut self) -> Self
    where
        V: Boolean,
    {
        self.builtin.boolean = true;
        self
    }

    /// The icon of `true`, which also makes the entry [`boolean`](Self::boolean).
    pub fn true_icon(mut self, icon: Icon) -> Self
    where
        V: Boolean,
    {
        self.builtin.true_icon = Some(icon);
        self.boolean()
    }

    /// The icon of `false`, which also makes the entry [`boolean`](Self::boolean).
    pub fn false_icon(mut self, icon: Icon) -> Self
    where
        V: Boolean,
    {
        self.builtin.false_icon = Some(icon);
        self.boolean()
    }

    /// The color of `true`, which also makes the entry [`boolean`](Self::boolean).
    pub fn true_color(mut self, color: Color) -> Self
    where
        V: Boolean,
    {
        self.builtin.true_color = Some(color);
        self.boolean()
    }

    /// The color of `false`, which also makes the entry [`boolean`](Self::boolean).
    pub fn false_color(mut self, color: Color) -> Self
    where
        V: Boolean,
    {
        self.builtin.false_color = Some(color);
        self.boolean()
    }

    /// Shows each value as an icon, as in `[("draft", Icon::Pencil)]`. A value without one shows
    /// nothing. A later icon for the same value replaces the earlier one.
    ///
    /// # Panics
    ///
    /// When a value doesn't serialize to JSON, so that the panel fails to boot.
    #[track_caller]
    pub fn icons<K: Into<V>>(mut self, icons: impl IntoIterator<Item = (K, Icon)>) -> Self
    where
        V: Serialize,
    {
        for (value, icon) in icons {
            let value = self.json(value.into());
            self.builtin.icons.retain(|entry| entry.value != value);
            self.builtin.icons.push(ValueIcon { value, icon });
        }
        self
    }

    /// Colors each value's icon, as in `[("published", Color::Success)]`. A later color for the same
    /// value replaces the earlier one.
    ///
    /// # Panics
    ///
    /// When a value doesn't serialize to JSON, so that the panel fails to boot.
    #[track_caller]
    pub fn colors<K: Into<V>>(mut self, colors: impl IntoIterator<Item = (K, Color)>) -> Self
    where
        V: Serialize,
    {
        for (value, color) in colors {
            let value = self.json(value.into());
            self.builtin.colors.retain(|entry| entry.value != value);
            self.builtin.colors.push(ValueColor { value, color });
        }
        self
    }

    #[track_caller]
    fn json(&self, value: V) -> Value
    where
        V: Serialize,
    {
        serde_json::to_value(value).unwrap_or_else(|error| {
            panic!(
                "a value of the `{}` entry must serialize to JSON: {error}",
                self.entry.name()
            )
        })
    }
}

impl<M: 'static, V> EntryKind<M> for IconEntry<M, V> {
    fn base(&self) -> &EntryBase<M> {
        &self.entry
    }

    fn base_mut(&mut self) -> &mut EntryBase<M> {
        &mut self.entry
    }

    fn to_builtin(&self) -> schema::Component {
        schema::IconEntry {
            entry: self.entry.to_schema(),
            ..self.builtin.clone()
        }
        .into()
    }
}

entry!([V] IconEntry<M, V>);
entry_component!([V] IconEntry<M, V>);
form_entry!([V] IconEntry<M, V>);

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::entries::InfolistComponent;
    use crate::model_column::fixtures::Post;

    fn schema(entry: &impl InfolistComponent<Post>) -> Value {
        serde_json::to_value(entry.to_schema()).unwrap()
    }

    #[test]
    fn a_boolean_shows_a_check_or_a_cross() {
        let published = schema(
            &IconEntry::new(Post::PUBLISHED)
                .false_icon(Icon::EyeOff)
                .true_color(Color::Info)
                .label("Live"),
        );
        assert_eq!(
            published,
            json!({
                "component": "IconEntry",
                "name": "published",
                "label": "Live",
                "boolean": true,
                "falseIcon": "eye-off",
                "trueColor": "info",
            })
        );
    }

    #[test]
    fn a_value_shows_its_icon() {
        let title = schema(
            &IconEntry::new(Post::TITLE)
                .icons([("draft", Icon::Pencil), ("draft", Icon::Eye)])
                .colors([("draft", Color::Gray)]),
        );
        assert!(title.get("boolean").is_none());
        assert_eq!(title["icons"], json!([{ "value": "draft", "icon": "eye" }]));
        assert_eq!(title["colors"], json!([{ "value": "draft", "color": "gray" }]));
    }
}
