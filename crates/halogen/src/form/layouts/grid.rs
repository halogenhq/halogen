use super::{
    Layout, LayoutChild, Shown, at_least_one, bind_children, children_actions, children_entries, children_fields,
    children_restrictions, children_schema, hide_children, infolist_entries, infolist_schema, visibility,
};
use crate::action::form_action::FormActionEntry;
use crate::entries::{Entry, EntryRelation, InfolistComponent, InfolistEntry};
use crate::form::{Field, FieldAccess, FormComponent, IntoComponents, Restriction};
use crate::schema::{self, Breakpoints, ColumnSpan, Visibility};

/// Lays out its components in columns: two from the `sm` breakpoint up unless set with
/// [`columns`](Self::columns), and one below the first breakpoint that sets them. Each component
/// spans one column unless it sets its `column_span`.
///
/// ```ignore
/// Grid::new()
///     .columns(Breakpoints { md: Some(2), xl: Some(3), ..Breakpoints::default() })
///     .schema((
///         TextInput::new(Post::title).column_span(Breakpoints { xl: Some(2), ..Breakpoints::default() }),
///         Select::new(Post::status),
///     ))
/// ```
///
/// It holds its components as boxed `C`s: [`dyn FormComponent<M>`](FormComponent) in a `Form<M>`,
/// and [`dyn InfolistComponent<M>`](InfolistComponent) in an `Infolist<M>`, which Rust infers from
/// where the grid is.
pub struct Grid<C: ?Sized> {
    columns: Breakpoints<u8>,
    column_span: Breakpoints<ColumnSpan>,
    column_start: Breakpoints<u8>,
    inline_label: bool,
    shown: Shown,
    components: Vec<Box<C>>,
}

impl<C: ?Sized> Grid<C> {
    /// A grid with no children.
    pub fn new() -> Self {
        Self {
            columns: 2.into(),
            column_span: Breakpoints::default(),
            column_start: Breakpoints::default(),
            inline_label: false,
            shown: Shown::default(),
            components: Vec::new(),
        }
    }

    /// Sets the number of columns: a number from the `sm` breakpoint up, or [`Breakpoints`] of
    /// them. Each is at least one.
    pub fn columns(mut self, columns: impl Into<Breakpoints<u8>>) -> Self {
        self.columns = at_least_one(columns.into());
        self
    }

    /// Sets how many of its parent's grid columns the grid spans: a number from the `sm`
    /// breakpoint up, or [`Breakpoints`] of numbers or `ColumnSpan`s.
    pub fn column_span(mut self, span: impl Into<Breakpoints<ColumnSpan>>) -> Self {
        self.column_span = span.into();
        self
    }

    /// Spans every column of its parent's grid, on every screen.
    pub fn column_span_full(mut self) -> Self {
        self.column_span = Breakpoints::all(ColumnSpan::Full);
        self
    }

    /// Puts the labels of the fields inside beside their inputs rather than above them, from the
    /// `sm` breakpoint up, as each field's own `inline_label` does.
    pub fn inline_label(mut self) -> Self {
        self.inline_label = true;
        self
    }

    /// Starts the grid at a column of its parent's grid: a number from the `sm` breakpoint up, or
    /// [`Breakpoints`] of them.
    pub fn column_start(mut self, start: impl Into<Breakpoints<u8>>) -> Self {
        self.column_start = start.into();
        self
    }

    fn with_children(&self, children: Vec<schema::Component>) -> schema::Component {
        schema::Grid {
            columns: self.columns,
            column_span: self.column_span,
            column_start: self.column_start,
            visibility: self.shown.visibility.clone(),
            inline_label: self.inline_label,
            children,
        }
        .into()
    }
}

impl<C: LayoutChild + ?Sized> Grid<C> {
    /// Adds components after the ones the grid already has, as [`Form::components`](crate::form::Form::components) does.
    pub fn schema(mut self, components: impl IntoComponents<C>) -> Self {
        let mut components = components.into_components();
        hide_children(&mut components, &self.shown.visibility);
        self.components.extend(components);
        self
    }
}

impl<C: LayoutChild + ?Sized> Layout for Grid<C> {
    fn shown(&mut self) -> &mut Shown {
        &mut self.shown
    }

    fn hide_children(&mut self, layout: &Visibility) {
        hide_children(&mut self.components, layout);
    }
}

visibility!(Grid, "grid");

impl<C: ?Sized> Default for Grid<C> {
    fn default() -> Self {
        Self::new()
    }
}

impl<M: 'static> FormComponent<M> for Grid<dyn FormComponent<M>> {
    fn to_schema(&self) -> schema::Component {
        self.with_children(children_schema(&self.components, &FieldAccess::default()).unwrap_or_default())
    }

    fn to_schema_for(&self, access: &FieldAccess) -> Option<schema::Component> {
        if self.shown.is_denied(access) {
            return None;
        }
        children_schema(&self.components, access).map(|children| self.with_children(children))
    }

    fn fields(&self) -> Vec<&Field> {
        children_fields(&self.components)
    }

    fn hide_with(&mut self, layout: &Visibility) {
        self.hide(layout);
    }

    fn entries(&self) -> Vec<&dyn Entry<M>> {
        children_entries(&self.components)
    }

    fn form_actions(&self) -> Vec<&FormActionEntry> {
        children_actions(&self.components)
    }

    fn restrictions(&self) -> Vec<Restriction<'_>> {
        let own = self.shown.restriction(self.fields());
        own.into_iter().chain(children_restrictions(&self.components)).collect()
    }
}

impl<M: 'static> InfolistComponent<M> for Grid<dyn InfolistComponent<M>> {
    fn to_schema(&self) -> schema::Component {
        self.with_children(infolist_schema(&self.components))
    }

    fn hide_with(&mut self, layout: &Visibility) {
        self.hide(layout);
    }

    fn bind_relations(&mut self, relations: &[EntryRelation<M>]) {
        bind_children(&mut self.components, relations);
    }

    fn entries(&self) -> Vec<InfolistEntry<'_, M>> {
        infolist_entries(&self.components)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::form::layouts::section::Section;
    use crate::form::{Form, Operation, TextInput, Textarea, Toggle, field};
    use crate::model_column::fixtures::Post;

    type PostGrid = Grid<dyn FormComponent<Post>>;

    #[test]
    fn a_grid_lays_out_nested_components_in_its_columns() {
        let form = Form::<Post>::new().components((Grid::new().columns(3).schema((
            TextInput::new(Post::TITLE).required().column_span(2),
            Toggle::new(Post::PUBLISHED).column_start(Breakpoints {
                lg: Some(3),
                ..Breakpoints::default()
            }),
            Section::new("More").schema([Textarea::new(Post::BODY)]),
        )),));
        assert_eq!(form.writable(Operation::Edit), ["title", "published", "body"]);
        assert!(form.fields().next().unwrap().is_required());

        let schema = serde_json::to_value(form.to_schema()).unwrap();
        let grid = &schema["components"][0];
        assert_eq!(grid["component"], json!("Grid"));
        assert_eq!(grid["columns"], json!({ "sm": 3 }));
        assert!(grid.get("columnSpan").is_none() && grid.get("columnStart").is_none());
        assert_eq!(grid["children"][0]["columnSpan"], json!({ "sm": 2 }));
        assert_eq!(grid["children"][1]["columnStart"], json!({ "lg": 3 }));
        assert_eq!(grid["children"][2]["children"][0]["name"], json!("body"));
    }

    #[test]
    fn a_grid_has_two_columns_from_sm_unless_set_and_at_least_one() {
        let schema = |grid: PostGrid| serde_json::to_value(grid.to_schema()).unwrap();
        assert_eq!(schema(Grid::new())["columns"], json!({ "sm": 2 }));
        assert_eq!(schema(Grid::new().columns(0))["columns"], json!({ "sm": 1 }));
        let responsive = Grid::new().columns(Breakpoints {
            md: Some(2),
            xl: Some(0),
            ..Breakpoints::default()
        });
        assert_eq!(schema(responsive)["columns"], json!({ "md": 2, "xl": 1 }));
    }

    #[test]
    fn a_grid_spans_and_starts_at_its_parents_columns_by_breakpoint() {
        let schema = |grid: PostGrid| serde_json::to_value(grid.to_schema()).unwrap();
        assert_eq!(
            schema(Grid::new().column_span_full())["columnSpan"],
            json!({ "default": "full" })
        );
        let placed = Grid::new()
            .column_span(Breakpoints {
                md: Some(ColumnSpan::Columns(2)),
                lg: Some(ColumnSpan::Full),
                ..Breakpoints::default()
            })
            .column_start(2);
        assert_eq!(schema(placed)["columnSpan"], json!({ "md": 2, "lg": "full" }));
        let numbers = Grid::new().column_span(Breakpoints {
            md: Some(2),
            ..Breakpoints::default()
        });
        assert_eq!(schema(numbers)["columnSpan"], json!({ "md": 2 }));
        assert_eq!(schema(Grid::new().column_start(2))["columnStart"], json!({ "sm": 2 }));
    }

    #[test]
    fn a_grid_hides_its_fields_with_it() {
        let form = Form::<Post>::new().components((
            Toggle::new(Post::PUBLISHED),
            Grid::new()
                .hidden_when(field(Post::PUBLISHED).is_true())
                .schema((TextInput::new(Post::TITLE),)),
        ));
        let schema = serde_json::to_value(form.to_schema()).unwrap();
        let grid = &schema["components"][1];
        assert_eq!(grid["hiddenWhen"], json!({ "op": "isTrue", "field": "published" }));
        assert_eq!(
            grid["children"][0]["hiddenWhen"],
            json!({ "op": "isTrue", "field": "published" })
        );
    }
}
