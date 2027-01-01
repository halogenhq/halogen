use std::marker::PhantomData;

use laravel::db::Json;

use crate::form::List;
use crate::model_column::{ModelColumn, Searchable};
use crate::schema;
use crate::table::{Column, ColumnSpec, TableColumn, column};

/// Shows a column's value, a CSS color such as `#2563eb`, as a swatch beside the color's text, or a
/// swatch for each color of a list. `V` is the column's value type, a [`Colors`].
///
/// ```ignore
/// ColorColumn::new(Category::color).copyable()
/// ColorColumn::new(Theme::palette).wrap()
/// ```
pub struct ColorColumn<M, V> {
    spec: ColorColumnSpec,
    model: PhantomData<fn() -> (M, V)>,
}

struct ColorColumnSpec {
    column: Column,
    builtin: schema::ColorColumn,
}

impl<M, V> std::fmt::Debug for ColorColumn<M, V> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("ColorColumn").finish_non_exhaustive()
    }
}

/// A column type that holds CSS colors as text, which a [`ColorColumn`] and a `ColorEntry` show: a `String`, or a
/// list of them such as `Json<Vec<String>>`, or an `Option` of either.
#[diagnostic::on_unimplemented(
    message = "a color column or entry can't show a column of type `{Self}`",
    label = "this column doesn't hold colors as text",
    note = "`ColorColumn::new` and `ColorEntry::new` take a `String` or `Json<Vec<String>>` column, or an `Option` of one, holding CSS colors such as `#2563eb`"
)]
pub trait Colors {}

impl Colors for String {}
impl Colors for Vec<String> {}
impl Colors for Json<Vec<String>> {}
impl<T: Colors> Colors for Option<T> {}

impl<M, V: Colors> ColorColumn<M, V> {
    /// A column of swatches that shows `column`, headed by the column's name unless `label` sets
    /// another.
    #[track_caller]
    pub fn new<C: ModelColumn<M, Value = V>>(column: C) -> Self {
        Self {
            spec: ColorColumnSpec {
                column: Column::new(column.name()),
                builtin: schema::ColorColumn::default(),
            },
            model: PhantomData,
        }
    }
}

impl<M, V> ColorColumn<M, V> {
    /// Lets users sort the table by this column.
    pub fn sortable(mut self) -> Self {
        self.spec.column.set_sortable();
        self
    }

    /// Lets users find records by this column's text in the table's search.
    pub fn searchable(mut self) -> Self
    where
        V: Searchable,
    {
        self.spec.column.set_searchable();
        self
    }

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

column!(ColorColumn<V>);

impl ColumnSpec for ColorColumnSpec {
    fn to_schema(&self) -> schema::Column {
        schema::ColorColumn {
            column: self.column.base(),
            ..self.builtin.clone()
        }
        .into()
    }

    fn column(&self) -> &Column {
        &self.column
    }

    fn column_mut(&mut self) -> &mut Column {
        &mut self.column
    }
}

impl<M: 'static, V: 'static> TableColumn<M> for ColorColumn<M, V> {
    fn into_spec(self: Box<Self>) -> Box<dyn ColumnSpec> {
        Box::new(self.spec)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;
    use crate::model_column::fixtures::Post;

    fn schema<V: 'static>(column: ColorColumn<Post, V>) -> Value {
        serde_json::to_value(column.spec.to_schema()).unwrap()
    }

    #[test]
    fn a_color_shows_as_a_swatch_that_copies() {
        let color = schema(ColorColumn::new(Post::TITLE).copyable().sortable().searchable());
        assert_eq!(color["component"], json!("ColorColumn"));
        assert_eq!(
            [&color["copyable"], &color["sortable"], &color["searchable"]],
            [&json!(true); 3]
        );
        assert!(color.get("wrap").is_none());
    }

    #[test]
    fn a_list_of_colors_wraps() {
        let palette = schema(ColorColumn::new(Post::TAGS).wrap());
        assert_eq!(palette["wrap"], json!(true));
    }
}
