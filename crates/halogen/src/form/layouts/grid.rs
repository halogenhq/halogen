use super::{children_entries, children_fields, children_schema};
use crate::entries::Entry;
use crate::form::{Field, FormComponent, IntoComponents};
use crate::schema::{self, ColumnSpan};

/// Lays out its components in columns, two unless set with [`columns`](Self::columns), on screens
/// wide enough for them. Each component spans one column unless it sets its `column_span`.
///
/// ```ignore
/// Grid::new().columns(3).schema((
///     TextInput::new(Post::title).column_span(2),
///     Select::new(Post::status),
/// ))
/// ```
pub struct Grid<M> {
    columns: u8,
    column_span: Option<ColumnSpan>,
    components: Vec<Box<dyn FormComponent<M>>>,
}

impl<M: 'static> Grid<M> {
    pub fn new() -> Self {
        Self {
            columns: 2,
            column_span: None,
            components: Vec::new(),
        }
    }

    /// Adds components after the ones the grid already has, as [`Form::components`](crate::form::Form::components) does.
    pub fn schema<K>(mut self, components: impl IntoComponents<M, K>) -> Self {
        self.components.extend(components.into_components());
        self
    }

    /// Sets the number of columns, at least one.
    pub fn columns(mut self, columns: u8) -> Self {
        self.columns = columns.max(1);
        self
    }

    /// Sets how many of its parent's grid columns the grid spans.
    pub fn column_span(mut self, span: u8) -> Self {
        self.column_span = Some(ColumnSpan::Columns(span));
        self
    }

    /// Spans every column of its parent's grid.
    pub fn column_span_full(mut self) -> Self {
        self.column_span = Some(ColumnSpan::Full);
        self
    }
}

impl<M: 'static> Default for Grid<M> {
    fn default() -> Self {
        Self::new()
    }
}

impl<M: 'static> FormComponent<M> for Grid<M> {
    fn to_schema(&self) -> schema::Component {
        schema::Grid {
            columns: self.columns,
            column_span: self.column_span,
            children: children_schema(&self.components),
        }
        .into()
    }

    fn fields(&self) -> Vec<&Field> {
        children_fields(&self.components)
    }

    fn entries(&self) -> Vec<&dyn Entry<M>> {
        children_entries(&self.components)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::form::layouts::section::Section;
    use crate::form::{Form, Operation, TextInput, Textarea, Toggle};
    use crate::model_column::fixtures::Post;

    #[test]
    fn a_grid_lays_out_nested_components_in_its_columns() {
        let form = Form::<Post>::new().components((Grid::new().columns(3).schema((
            TextInput::new(Post::TITLE).required().column_span(2),
            Toggle::new(Post::PUBLISHED),
            Section::new("More").schema([Textarea::new(Post::BODY)]),
        )),));
        assert_eq!(form.writable(Operation::Edit), ["title", "published", "body"]);
        assert!(form.fields().next().unwrap().is_required());

        let schema = serde_json::to_value(form.to_schema()).unwrap();
        let grid = &schema["components"][0];
        assert_eq!(grid["component"], json!("Grid"));
        assert_eq!(grid["columns"], json!(3));
        assert!(grid.get("columnSpan").is_none());
        assert_eq!(grid["children"][0]["columnSpan"], json!(2));
        assert_eq!(grid["children"][2]["children"][0]["name"], json!("body"));
    }

    #[test]
    fn a_grid_has_two_columns_unless_set_and_at_least_one() {
        let columns = |grid: Grid<Post>| serde_json::to_value(grid.to_schema()).unwrap()["columns"].clone();
        assert_eq!(columns(Grid::new()), json!(2));
        assert_eq!(columns(Grid::new().columns(0)), json!(1));
        assert_eq!(
            serde_json::to_value(Grid::<Post>::new().column_span_full().to_schema()).unwrap()["columnSpan"],
            json!("full")
        );
    }
}
