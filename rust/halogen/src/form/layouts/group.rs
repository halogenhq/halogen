use super::related::{Related, related};
use super::{Frame, LayoutChild, LayoutSpec, layout};
use crate::form::{Field, FormComponent, FormSpec, IntoComponents};
use crate::schema::{self, ColumnSpan, Responsive, Visibility};

/// Holds components without any chrome, to lay them out in its own columns, place them in its
/// parent's grid or [`Flex`](crate::form::Flex) row, or show and hide them together. It lays them
/// out in one column unless [`columns`](Self::columns) sets more.
///
/// ```ignore
/// Group::new()
///     .columns(2)
///     .visible_when(field(Post::published).is_true())
///     .schema((DateTimePicker::new(Post::published_at), Toggle::new(Post::featured)))
/// ```
///
/// Its fields are hidden wherever it is: on the pages of its [`hidden_on`](Self::hidden_on), while
/// its expressions hide it, and from the users its [`visible_for`](Self::visible_for) denies. A field
/// it hides submits nothing, so the server neither validates nor writes it.
///
/// It holds its components as boxed `C`s: [`dyn FormComponent<M>`](crate::form::FormComponent) in a `Form<M>`,
/// and [`dyn InfolistComponent<M>`](crate::entries::InfolistComponent) in an `Infolist<M>`, which Rust infers from
/// where the group is. Only a form's group has expressions, which read the form's live values.
pub struct Group<C: LayoutChild + ?Sized> {
    spec: LayoutSpec<GroupFrame, C::Spec>,
}

struct GroupFrame {
    columns: Responsive<u8>,
    column_span: Responsive<ColumnSpan>,
    column_start: Responsive<u8>,
    column_order: Responsive<i16>,
    inline_label: bool,
    grow: Option<bool>,
}

impl<C: LayoutChild + ?Sized> std::fmt::Debug for Group<C> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Group")
            .field("inline_label", &self.spec.frame.inline_label)
            .field("grow", &self.spec.frame.grow)
            .finish_non_exhaustive()
    }
}

impl<C: LayoutChild + ?Sized> Group<C> {
    /// A group with no children.
    pub fn new() -> Self {
        Self {
            spec: LayoutSpec::new(GroupFrame {
                columns: Responsive::default(),
                column_span: Responsive::default(),
                column_start: Responsive::default(),
                column_order: Responsive::default(),
                inline_label: false,
                grow: None,
            }),
        }
    }

    /// Sets the number of columns: a number, of which the container shows as many as keep 14rem each,
    /// or [`Responsive`] of them. Each is at least one.
    pub fn columns(mut self, columns: impl Into<crate::schema::Columns>) -> Self {
        self.spec.frame.columns = columns.into().into_responsive();
        self
    }

    /// Sets how many of its parent's grid columns the group spans: a number at every
    /// container size, or [`Responsive`] of numbers or `ColumnSpan`s.
    pub fn column_span(mut self, span: impl Into<Responsive<ColumnSpan>>) -> Self {
        self.spec.frame.column_span = span.into();
        self
    }

    /// Spans every column of its parent's grid, on every screen.
    pub fn column_span_full(mut self) -> Self {
        self.spec.frame.column_span = Responsive::all(ColumnSpan::Full);
        self
    }

    /// Puts the labels of the fields inside beside their inputs rather than above them, from the
    /// `sm` container size up, as each field's own `inline_label` does.
    pub fn inline_label(mut self) -> Self {
        self.spec.frame.inline_label = true;
        self
    }

    /// Starts the group at a column of its parent's grid: a number at every container size, or
    /// [`Responsive`] of them.
    pub fn column_start(mut self, start: impl Into<Responsive<u8>>) -> Self {
        self.spec.frame.column_start = start.into().map(|n| n.max(1));
        self
    }

    /// Places it in its grid's order at every size, before the components without one below zero and
    /// after them above it, or at each size of a [`Responsive`](crate::schema::Responsive), as in
    /// `column_order(Responsive::new(-1).from(ContainerSize::Xl2, 0))`.
    pub fn column_order(mut self, order: impl Into<Responsive<i16>>) -> Self {
        self.spec.frame.column_order = order.into();
        self
    }

    /// Keeps the group at the fixed width of an aside in its [`Flex`](crate::form::Flex) row,
    /// rather than taking the room that the row leaves.
    pub fn without_grow(mut self) -> Self {
        self.spec.frame.grow = Some(false);
        self
    }

    /// Adds components after the ones the group already has, as [`Form::components`](crate::form::Form::components) does.
    pub fn schema(mut self, components: impl IntoComponents<C>) -> Self {
        self.spec.add(components.into_components());
        self
    }
}

layout!(Group, "group", infolist);

impl FormSpec {
    /// Adds a group of `form`'s fields, a relation manager's `join_row_form`, which edits the join row of the
    /// manager's record under [`JOIN_ROW`](crate::macro_support::JOIN_ROW), on its edit and View modals. `J` is the join
    /// row's type.
    pub fn add_join_row<J: 'static>(&mut self, form: FormSpec, label: String) {
        let mut layout = Group::<dyn FormComponent<()>>::new().hidden_on(schema::Operation::Create);
        layout.spec.frame.columns = form.columns;
        // A join row has no key of its own: the owner and the related record name it.
        let mut related = Related::new::<J>(crate::macro_support::JOIN_ROW, "", Some(label.into()), form);
        related.field.mark_join_row();
        layout.spec.frame.name(&related.field);
        layout.spec.related = Some(related);
        self.add(IntoComponents::<dyn FormComponent<()>>::into_components((layout,)));
    }
}

related!(Group, "group", Group::new());

impl Frame for GroupFrame {
    fn draw(&self, visibility: Visibility, children: Vec<schema::Component>) -> schema::Component {
        self.to_builtin(visibility, children, None).into()
    }

    fn draw_related(
        &self,
        visibility: Visibility,
        children: Vec<schema::Component>,
        relationship: schema::LayoutRelationship,
    ) -> schema::Component {
        self.to_builtin(visibility, children, Some(relationship)).into()
    }
}

impl GroupFrame {
    fn name(&mut self, _related: &Field) {}

    fn to_builtin(
        &self,
        visibility: Visibility,
        children: Vec<schema::Component>,
        relationship: Option<schema::LayoutRelationship>,
    ) -> schema::Group {
        schema::Group {
            columns: self.columns,
            column_span: self.column_span,
            column_start: self.column_start,
            column_order: self.column_order,
            inline_label: self.inline_label,
            visibility,
            grow: self.grow,
            children,
            relationship,
        }
    }
}

impl<C: LayoutChild + ?Sized> Default for Group<C> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Map, Value, json};

    use super::*;
    use crate::form::{
        FieldAccess, Form, FormComponent, FormComponentSpec, Operation, Section, TextInput, Toggle, field,
    };
    use crate::model_column::fixtures::Post;

    fn object(value: Value) -> Map<String, Value> {
        let Value::Object(map) = value else { unreachable!() };
        map
    }

    #[test]
    fn a_group_lays_out_its_components_without_chrome() {
        let form = Form::<Post>::new().components((Group::new()
            .columns(2)
            .column_span(1)
            .schema((TextInput::new(Post::TITLE).required(), Toggle::new(Post::PUBLISHED))),));
        assert_eq!(form.spec.writable(Operation::Edit), ["title", "published"]);
        let schema = serde_json::to_value(form.to_schema()).unwrap();
        assert_eq!(
            schema["components"][0],
            json!({
                "component": "Group",
                "columns": { "default": 1, "md": 2 },
                "columnSpan": { "default": 1 },
                "children": [
                    { "component": "TextInput", "name": "title", "label": "Title", "required": true },
                    { "component": "Toggle", "name": "published", "label": "Published", "required": false, "default": false },
                ],
            })
        );
        let plain = Group::<dyn FormComponent<Post>>::new().columns(0).without_grow();
        let plain = serde_json::to_value(plain.spec.to_schema()).unwrap();
        assert_eq!(plain["columns"], json!({ "default": 1 }));
        assert_eq!(plain["grow"], json!(false));
    }

    #[test]
    fn a_group_hides_its_fields_on_its_pages_whenever_it_is_set() {
        let before = Group::new()
            .hidden_on(Operation::Create)
            .schema((TextInput::new(Post::TITLE),));
        let after = Group::new()
            .schema((TextInput::new(Post::TITLE),))
            .hidden_on(Operation::Create);
        for group in [before, after] {
            let form = Form::<Post>::new().components((group, Toggle::new(Post::PUBLISHED)));
            assert_eq!(form.spec.writable(Operation::Create), ["published"]);
            assert_eq!(form.spec.writable(Operation::Edit), ["title", "published"]);
            let schema = serde_json::to_value(form.to_schema()).unwrap();
            assert_eq!(schema["components"][0]["hiddenOn"], json!(["create"]));
            assert_eq!(schema["components"][0]["children"][0]["hiddenOn"], json!(["create"]));
        }
    }

    #[test]
    fn a_group_adds_its_expressions_to_its_nested_fields() {
        let form = Form::<Post>::new().components((
            Toggle::new(Post::PUBLISHED),
            Group::new()
                .visible_when(field(Post::PUBLISHED).is_true())
                .schema((
                    TextInput::new(Post::TITLE)
                        .required()
                        .visible_when(field(Post::BODY).filled()),
                    Section::new("More").schema((TextInput::new(Post::VIEWS).hidden_when(field(Post::BODY).eq("x")),)),
                ))
                .hidden_when(field(Post::SECRET).filled()),
        ));
        let schema = serde_json::to_value(form.to_schema()).unwrap();
        let group = &schema["components"][1];
        assert_eq!(group["visibleWhen"], json!({ "op": "isTrue", "field": "published" }));
        assert_eq!(group["hiddenWhen"], json!({ "op": "filled", "field": "secret" }));
        assert_eq!(
            group["children"][0]["visibleWhen"],
            json!({ "op": "and", "exprs": [
                { "op": "filled", "field": "body" },
                { "op": "isTrue", "field": "published" },
            ] })
        );
        assert_eq!(
            group["children"][0]["hiddenWhen"],
            json!({ "op": "filled", "field": "secret" })
        );
        assert_eq!(
            group["children"][1]["children"][0]["hiddenWhen"],
            json!({ "op": "or", "exprs": [
                { "op": "eq", "field": "body", "value": "x" },
                { "op": "filled", "field": "secret" },
            ] })
        );

        let form = Form::<Post>::new().components((
            Toggle::new(Post::PUBLISHED),
            Group::new()
                .visible_when(field(Post::PUBLISHED).is_true())
                .schema((TextInput::new(Post::TITLE).required(),)),
        ));
        let resolve = |input| {
            let (_, written) = form
                .spec
                .resolve(
                    Operation::Create,
                    object(input),
                    None,
                    &FieldAccess::default(),
                    &[],
                    &crate::form::Wording::english(),
                )
                .unwrap();
            Value::Object(written)
        };
        assert_eq!(
            resolve(json!({ "published": false, "title": "" })),
            json!({ "published": false }),
            "a field the group hides submits nothing"
        );
        assert_eq!(
            resolve(json!({ "published": true, "title": "A" })),
            json!({ "published": true, "title": "A" })
        );
    }
}
