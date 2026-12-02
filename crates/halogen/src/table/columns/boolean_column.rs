use std::marker::PhantomData;

use crate::model_column::{Boolean, ModelColumn};
use crate::table::columns::Color;
use crate::table::{Column, column};

/// Shows a `bool` column as an icon: a check for `true` and a cross for `false`.
pub struct BooleanColumn<M> {
    column: Column,
    model: PhantomData<fn() -> M>,
}

impl<M> BooleanColumn<M> {
    pub fn new<C>(column: C) -> Self
    where
        C: ModelColumn<M>,
        C::Value: Boolean,
    {
        Self {
            column: Column::new(column.name()),
            model: PhantomData,
        }
    }

    /// The color of the `true` icon. It defaults to success.
    pub fn true_color(mut self, color: Color) -> Self {
        self.column.prop("trueColor", color.as_str());
        self
    }

    /// The color of the `false` icon. It defaults to danger.
    pub fn false_color(mut self, color: Color) -> Self {
        self.column.prop("falseColor", color.as_str());
        self
    }
}

column!(BooleanColumn, "BooleanColumn");

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::model_column::fixtures::Post;
    use crate::table::TableColumn;

    #[test]
    fn icon_colors_are_props() {
        let schema = BooleanColumn::new(Post::PUBLISHED)
            .true_color(Color::Info)
            .false_color(Color::Gray)
            .to_schema();
        assert_eq!(schema.props["trueColor"], json!("info"));
        assert_eq!(schema.props["falseColor"], json!("gray"));
    }
}
