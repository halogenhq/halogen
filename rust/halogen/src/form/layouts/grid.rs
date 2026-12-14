use super::wizard::Step;
use super::{
    Layout, LayoutChild, Shown, bind_children, children_actions, children_entries, children_fields,
    children_restrictions, children_schema, children_steps, hide_children, infolist_entries, infolist_layouts,
    infolist_schema, infolist_schema_for, visibility,
};
use crate::action::form_action::FormActionEntry;
use crate::entries::{Entry, EntryRelation, InfolistAccess, InfolistComponent, InfolistEntry, InfolistLayout};
use crate::form::{Field, FieldAccess, FormComponent, IntoComponents, Restriction};
use crate::schema::{self, ColumnSpan, Responsive, Visibility};

/// Lays out its components in columns: as many of two as keep 14rem each in its container, unless
/// [`columns`](Self::columns) sets them. Each component spans one column unless it sets its
/// `column_span`.
///
/// ```ignore
/// Grid::new()
///     .columns(Responsive::default().from(ContainerSize::Md, 2).from(ContainerSize::Xl, 3))
///     .schema((
///         TextInput::new(Post::title).column_span(Responsive::default().from(ContainerSize::Xl, 2)),
///         Select::new(Post::status),
///     ))
/// ```
///
/// It holds its components as boxed `C`s: [`dyn FormComponent<M>`](FormComponent) in a `Form<M>`,
/// and [`dyn InfolistComponent<M>`](InfolistComponent) in an `Infolist<M>`, which Rust infers from
/// where the grid is.
pub struct Grid<C: ?Sized> {
    columns: Responsive<u8>,
    column_span: Responsive<ColumnSpan>,
    column_start: Responsive<u8>,
    column_order: Responsive<i16>,
    inline_label: bool,
    shown: Shown,
    components: Vec<Box<C>>,
}

impl<C: ?Sized> std::fmt::Debug for Grid<C> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Grid")
            .field("inline_label", &self.inline_label)
            .finish_non_exhaustive()
    }
}

impl<C: ?Sized> Grid<C> {
    /// A grid with no children.
    pub fn new() -> Self {
        Self {
            columns: schema::Columns::from(2).into_responsive(),
            column_span: Responsive::default(),
            column_start: Responsive::default(),
            column_order: Responsive::default(),
            inline_label: false,
            shown: Shown::default(),
            components: Vec::new(),
        }
    }

    /// Sets the number of columns: a number, of which the container shows as many as keep 14rem each,
    /// or [`Responsive`] of them. Each is at least one.
    pub fn columns(mut self, columns: impl Into<crate::schema::Columns>) -> Self {
        self.columns = columns.into().into_responsive();
        self
    }

    /// Sets how many of its parent's grid columns the grid spans: a number at every
    /// container size, or [`Responsive`] of numbers or `ColumnSpan`s.
    pub fn column_span(mut self, span: impl Into<Responsive<ColumnSpan>>) -> Self {
        self.column_span = span.into();
        self
    }

    /// Spans every column of its parent's grid, on every screen.
    pub fn column_span_full(mut self) -> Self {
        self.column_span = Responsive::all(ColumnSpan::Full);
        self
    }

    /// Puts the labels of the fields inside beside their inputs rather than above them, from the
    /// `sm` container size up, as each field's own `inline_label` does.
    pub fn inline_label(mut self) -> Self {
        self.inline_label = true;
        self
    }

    /// Starts the grid at a column of its parent's grid: a number at every container size, or
    /// [`Responsive`] of them.
    pub fn column_start(mut self, start: impl Into<Responsive<u8>>) -> Self {
        self.column_start = start.into().map(|n| n.max(1));
        self
    }

    /// Places it in its grid's order at every size, before the components without one below zero and
    /// after them above it, or at each size of a [`Responsive`](crate::schema::Responsive), as in
    /// `column_order(Responsive::new(-1).from(ContainerSize::Xl2, 0))`.
    pub fn column_order(mut self, order: impl Into<Responsive<i16>>) -> Self {
        self.column_order = order.into();
        self
    }

    fn with_children(&self, children: Vec<schema::Component>) -> schema::Component {
        schema::Grid {
            columns: self.columns,
            column_span: self.column_span,
            column_start: self.column_start,
            column_order: self.column_order,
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

visibility!(Grid, "grid", infolist);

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

    fn steps(&self) -> Vec<&Step<dyn FormComponent<M>>> {
        children_steps(&self.components)
    }
}

impl<M: 'static> InfolistComponent<M> for Grid<dyn InfolistComponent<M>> {
    fn to_schema(&self) -> schema::Component {
        self.with_children(infolist_schema(&self.components))
    }

    fn to_schema_for(&self, access: &InfolistAccess) -> Option<schema::Component> {
        infolist_schema_for(&self.shown, &self.components, access).map(|children| self.with_children(children))
    }

    fn layouts(&self) -> Vec<InfolistLayout<'_, M>> {
        infolist_layouts(&self.shown, &self.components, None)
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
    use crate::schema::ContainerSize;

    type PostGrid = Grid<dyn FormComponent<Post>>;

    #[test]
    fn a_grid_lays_out_nested_components_in_its_columns() {
        let form = Form::<Post>::new().components((Grid::new().columns(3).schema((
            TextInput::new(Post::TITLE).required().column_span(2),
            Toggle::new(Post::PUBLISHED).column_start(Responsive::default().from(ContainerSize::Lg, 3)),
            Section::new("More").schema([Textarea::new(Post::BODY)]),
        )),));
        assert_eq!(form.writable(Operation::Edit), ["title", "published", "body"]);
        assert!(form.fields().next().unwrap().is_required());

        let schema = serde_json::to_value(form.to_schema()).unwrap();
        let grid = &schema["components"][0];
        assert_eq!(grid["component"], json!("Grid"));
        assert_eq!(grid["columns"], json!({ "default": 1, "md": 2, "2xl": 3 }));
        assert!(grid.get("columnSpan").is_none() && grid.get("columnStart").is_none());
        assert_eq!(grid["children"][0]["columnSpan"], json!({ "default": 2 }));
        assert_eq!(grid["children"][1]["columnStart"], json!({ "lg": 3 }));
        assert_eq!(grid["children"][2]["children"][0]["name"], json!("body"));
    }

    #[test]
    fn a_grid_has_as_many_of_two_columns_as_fit_unless_set() {
        let schema = |grid: PostGrid| serde_json::to_value(grid.to_schema()).unwrap();
        assert_eq!(schema(Grid::new())["columns"], json!({ "default": 1, "md": 2 }));
        assert_eq!(schema(Grid::new().columns(0))["columns"], json!({ "default": 1 }));
        let responsive = Grid::new().columns(
            Responsive::default()
                .from(ContainerSize::Md, 2)
                .from(ContainerSize::Xl, 0),
        );
        assert_eq!(schema(responsive)["columns"], json!({ "md": 2, "xl": 1 }));
    }

    #[test]
    fn a_grid_spans_and_starts_at_its_parents_columns_by_size() {
        let schema = |grid: PostGrid| serde_json::to_value(grid.to_schema()).unwrap();
        assert_eq!(
            schema(Grid::new().column_span_full())["columnSpan"],
            json!({ "default": "full" })
        );
        let placed = Grid::new()
            .column_span(
                Responsive::default()
                    .from(ContainerSize::Md, ColumnSpan::Columns(2))
                    .from(ContainerSize::Lg, ColumnSpan::Full),
            )
            .column_start(2);
        assert_eq!(schema(placed)["columnSpan"], json!({ "md": 2, "lg": "full" }));
        let numbers = Grid::new().column_span(Responsive::default().from(ContainerSize::Md, 2));
        assert_eq!(schema(numbers)["columnSpan"], json!({ "md": 2 }));
        let first = schema(
            Grid::new()
                .column_span(0)
                .column_start(Responsive::new(0).from(ContainerSize::Md, 2)),
        );
        assert_eq!(first["columnSpan"], json!({ "default": 1 }));
        assert_eq!(first["columnStart"], json!({ "default": 1, "md": 2 }));
        assert_eq!(
            schema(Grid::new().column_start(2))["columnStart"],
            json!({ "default": 2 })
        );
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
