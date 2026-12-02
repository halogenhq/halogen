use std::marker::PhantomData;

use serde_json::{Map, Value};

use crate::model_column::{ModelColumn, Searchable};
use crate::table::columns::Color;
use crate::table::{Column, column};

/// Shows a column's value as a badge, colored by value. `V` is the column's value type, which
/// decides whether the column is searchable.
///
/// ```ignore
/// BadgeColumn::new(Post::status).colors([("draft", Color::Gray), ("published", Color::Success)])
/// ```
pub struct BadgeColumn<M, V> {
    column: Column,
    colors: Map<String, Value>,
    model: PhantomData<fn() -> (M, V)>,
}

impl<M, V> BadgeColumn<M, V> {
    pub fn new<C: ModelColumn<M, Value = V>>(column: C) -> Self {
        Self {
            column: Column::new(column.name()),
            colors: Map::new(),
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

    /// The color of values that [`colors`](Self::colors) doesn't name. It defaults to gray.
    pub fn color(mut self, color: Color) -> Self {
        self.column.prop("color", color.as_str());
        self
    }

    /// Colors each value's badge, as in `("published", Color::Success)`. The value is matched as
    /// it reads in the table, so `true` and `42` are written as `"true"` and `"42"`.
    pub fn colors<K: Into<String>>(mut self, colors: impl IntoIterator<Item = (K, Color)>) -> Self {
        self.colors.extend(
            colors
                .into_iter()
                .map(|(value, color)| (value.into(), color.as_str().into())),
        );
        self.column.prop("colors", self.colors.clone());
        self
    }
}

column!(BadgeColumn<V>, "BadgeColumn");

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::model_column::fixtures::Post;
    use crate::table::TableColumn;

    #[test]
    fn colors_map_values() {
        let schema = BadgeColumn::new(Post::TITLE)
            .color(Color::Primary)
            .colors([("draft", Color::Gray)])
            .colors([
                ("published".to_owned(), Color::Success),
                ("draft".to_owned(), Color::Warning),
            ])
            .to_schema();
        assert_eq!(schema.props["color"], json!("primary"));
        assert_eq!(
            schema.props["colors"],
            json!({ "draft": "warning", "published": "success" })
        );
    }

    #[test]
    fn a_plain_badge_has_no_props() {
        assert!(BadgeColumn::new(Post::BODY).to_schema().props.is_empty());
    }
}
