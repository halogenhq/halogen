use std::marker::PhantomData;

use serde::Serialize;

use crate::model_column::{DateTime, ModelColumn, Searchable};
use crate::schema::{self, Color, DateFormat, ValueColor};
use crate::table::{Column, column};

/// Shows a column's value as text, or as a badge. `V` is the column's value type, which decides
/// whether the column is searchable, what its [`colors`](Self::colors) are keyed by, and whether
/// it can show as a date.
///
/// ```ignore
/// TextColumn::new(Post::status).badge().colors([("draft", Color::Gray), ("published", Color::Success)])
/// TextColumn::new(Post::created_at).date_time().sortable()
/// ```
pub struct TextColumn<M, V> {
    column: Column,
    builtin: schema::TextColumn,
    model: PhantomData<fn() -> (M, V)>,
}

impl<M, V> TextColumn<M, V> {
    pub fn new<C: ModelColumn<M, Value = V>>(column: C) -> Self {
        Self {
            column: Column::new(column.name()),
            builtin: schema::TextColumn::default(),
            model: PhantomData,
        }
    }

    /// Includes this column in the table's search.
    pub fn searchable(mut self) -> Self
    where
        V: Searchable,
    {
        self.column.set_searchable();
        self
    }

    /// Cuts the text after `characters` characters and shows the rest on hover.
    pub fn limit(mut self, characters: u32) -> Self {
        self.builtin.limit = Some(characters);
        self
    }

    /// Adds a button that copies the value to the clipboard.
    pub fn copyable(mut self) -> Self {
        self.builtin.copyable = true;
        self
    }

    /// Shows the value as a badge, gray unless [`color`](Self::color) or [`colors`](Self::colors)
    /// says otherwise.
    pub fn badge(mut self) -> Self {
        self.builtin.badge = true;
        self
    }

    /// The color of the values that [`colors`](Self::colors) doesn't name.
    pub fn color(mut self, color: Color) -> Self {
        self.builtin.color = Some(color);
        self
    }

    /// Colors each value, as in `[(Status::Draft, Color::Gray), (Status::Published, Color::Success)]`
    /// or `[(true, Color::Success)]`. A later color for the same value replaces the earlier one.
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
            let value = self.column.value(value.into());
            self.builtin.colors.retain(|entry| entry.value != value);
            self.builtin.colors.push(ValueColor { value, color });
        }
        self
    }

    /// Shows the date without the time, as in "Mar 4, 2026", in the viewer's locale and time zone.
    pub fn date(self) -> Self
    where
        V: DateTime,
    {
        self.format(DateFormat::DateOnly)
    }

    /// Shows the date and the time, as in "Mar 4, 2026, 2:30 PM", in the viewer's locale and time
    /// zone.
    pub fn date_time(self) -> Self
    where
        V: DateTime,
    {
        self.format(DateFormat::DateAndTime)
    }

    /// Shows the time without the date, as in "2:30 PM", in the viewer's locale and time zone.
    pub fn time(self) -> Self
    where
        V: DateTime,
    {
        self.format(DateFormat::TimeOnly)
    }

    /// Shows how long ago the moment was, or how far ahead it is, as in "3 days ago", with the date
    /// and time on hover.
    pub fn since(self) -> Self
    where
        V: DateTime,
    {
        self.format(DateFormat::Since)
    }

    fn format(mut self, format: DateFormat) -> Self {
        self.builtin.format = Some(format);
        self
    }

    fn to_builtin(&self) -> schema::TextColumn {
        schema::TextColumn {
            column: self.column.base(),
            ..self.builtin.clone()
        }
    }
}

column!(TextColumn);

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;
    use crate::model_column::fixtures::Post;
    use crate::table::TableColumn;

    fn schema<V: 'static>(column: TextColumn<Post, V>) -> Value {
        serde_json::to_value(column.to_schema()).unwrap()
    }

    #[test]
    fn limit_and_copyable_are_props() {
        let title = schema(TextColumn::new(Post::TITLE).limit(40).copyable());
        assert_eq!(title["component"], json!("TextColumn"));
        assert_eq!((&title["limit"], &title["copyable"]), (&json!(40), &json!(true)));
    }

    #[test]
    fn a_plain_column_has_only_the_base_props() {
        assert_eq!(
            schema(TextColumn::new(Post::ID)),
            json!({
                "component": "TextColumn",
                "name": "id",
                "label": "Id",
                "sortable": false,
                "searchable": false,
                "toggleable": false,
            })
        );
    }

    #[test]
    fn colors_are_keyed_by_the_columns_values() {
        let title = schema(
            TextColumn::new(Post::TITLE)
                .badge()
                .color(Color::Primary)
                .colors([("draft", Color::Gray), ("published", Color::Success)])
                .colors([("draft", Color::Warning)]),
        );
        assert_eq!(title["badge"], json!(true));
        assert_eq!(title["color"], json!("primary"));
        assert_eq!(
            title["colors"],
            json!([{ "value": "published", "color": "success" }, { "value": "draft", "color": "warning" }])
        );
        let published = schema(TextColumn::new(Post::PUBLISHED).colors([(true, Color::Success)]));
        assert_eq!(published["colors"], json!([{ "value": true, "color": "success" }]));
        assert!(published.get("badge").is_none());
    }

    #[test]
    fn the_last_date_format_wins() {
        fn format<V: 'static>(column: TextColumn<Post, V>) -> Option<Value> {
            schema(column).get("format").cloned()
        }
        assert_eq!(format(TextColumn::new(Post::CREATED_AT)), None);
        assert_eq!(format(TextColumn::new(Post::CREATED_AT).date()), Some(json!("date")));
        assert_eq!(
            format(TextColumn::new(Post::CREATED_AT).since().date_time()),
            Some(json!("dateTime"))
        );
        assert_eq!(format(TextColumn::new(Post::CREATED_AT).since()), Some(json!("since")));
        assert_eq!(format(TextColumn::new(Post::PUBLISHED_AT).time()), Some(json!("time")));
        assert_eq!(format(TextColumn::new(Post::EXPIRES_ON).date()), Some(json!("date")));
    }
}
