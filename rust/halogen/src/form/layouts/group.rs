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
/// It holds its components as boxed `C`s: [`dyn FormComponent<M>`](FormComponent) in a `Form<M>`,
/// and [`dyn InfolistComponent<M>`](InfolistComponent) in an `Infolist<M>`, which Rust infers from
/// where the group is. Only a form's group has expressions, which read the form's live values.
pub struct Group<C: ?Sized> {
    columns: Responsive<u8>,
    column_span: Responsive<ColumnSpan>,
    column_start: Responsive<u8>,
    column_order: Responsive<i16>,
    inline_label: bool,
    grow: Option<bool>,
    shown: Shown,
    components: Vec<Box<C>>,
}

impl<C: ?Sized> std::fmt::Debug for Group<C> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Group")
            .field("inline_label", &self.inline_label)
            .field("grow", &self.grow)
            .finish_non_exhaustive()
    }
}

impl<C: ?Sized> Group<C> {
    /// A group with no children.
    pub fn new() -> Self {
        Self {
            columns: Responsive::default(),
            column_span: Responsive::default(),
            column_start: Responsive::default(),
            column_order: Responsive::default(),
            inline_label: false,
            grow: None,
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

    /// Sets how many of its parent's grid columns the group spans: a number at every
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

    /// Starts the group at a column of its parent's grid: a number at every container size, or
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

    /// Keeps the group at the fixed width of an aside in its [`Flex`](crate::form::Flex) row,
    /// rather than taking the room that the row leaves.
    pub fn without_grow(mut self) -> Self {
        self.grow = Some(false);
        self
    }

    pub(super) fn to_builtin(&self, children: Vec<schema::Component>) -> schema::Group {
        schema::Group {
            columns: self.columns,
            column_span: self.column_span,
            column_start: self.column_start,
            column_order: self.column_order,
            inline_label: self.inline_label,
            visibility: self.shown.visibility.clone(),
            grow: self.grow,
            children,
        }
    }
}

impl<C: LayoutChild + ?Sized> Group<C> {
    /// Adds components after the ones the group already has, as [`Form::components`](crate::form::Form::components) does.
    pub fn schema(mut self, components: impl IntoComponents<C>) -> Self {
        let mut components = components.into_components();
        hide_children(&mut components, &self.shown.visibility);
        self.components.extend(components);
        self
    }
}

impl<C: LayoutChild + ?Sized> Layout for Group<C> {
    fn shown(&mut self) -> &mut Shown {
        &mut self.shown
    }

    fn hide_children(&mut self, layout: &Visibility) {
        hide_children(&mut self.components, layout);
    }
}

visibility!(Group, "group", infolist);

impl<C: ?Sized> Default for Group<C> {
    fn default() -> Self {
        Self::new()
    }
}

impl<M: 'static> Group<dyn FormComponent<M>> {
    /// The group's components as one user may see them, or `None` when the user may see neither the
    /// group nor any of them.
    pub(super) fn children_schema(&self, access: &FieldAccess) -> Option<Vec<schema::Component>> {
        if self.shown.is_denied(access) {
            return None;
        }
        children_schema(&self.components, access)
    }

    pub(super) fn children_fields(&self) -> Vec<&Field> {
        children_fields(&self.components)
    }

    pub(super) fn children_entries(&self) -> Vec<&dyn Entry<M>> {
        children_entries(&self.components)
    }

    pub(super) fn children_actions(&self) -> Vec<&FormActionEntry> {
        children_actions(&self.components)
    }

    pub(super) fn children_restrictions(&self) -> Vec<Restriction<'_>> {
        let own = self.shown.restriction(self.children_fields());
        own.into_iter().chain(children_restrictions(&self.components)).collect()
    }
}

impl<M: 'static> FormComponent<M> for Group<dyn FormComponent<M>> {
    fn to_schema(&self) -> schema::Component {
        self.to_builtin(children_schema(&self.components, &FieldAccess::default()).unwrap_or_default())
            .into()
    }

    fn to_schema_for(&self, access: &FieldAccess) -> Option<schema::Component> {
        self.children_schema(access)
            .map(|children| self.to_builtin(children).into())
    }

    fn fields(&self) -> Vec<&Field> {
        self.children_fields()
    }

    fn hide_with(&mut self, layout: &Visibility) {
        self.hide(layout);
    }

    fn entries(&self) -> Vec<&dyn Entry<M>> {
        self.children_entries()
    }

    fn form_actions(&self) -> Vec<&FormActionEntry> {
        self.children_actions()
    }

    fn restrictions(&self) -> Vec<Restriction<'_>> {
        self.children_restrictions()
    }

    fn steps(&self) -> Vec<&Step<dyn FormComponent<M>>> {
        children_steps(&self.components)
    }
}

impl<M: 'static> Group<dyn InfolistComponent<M>> {
    pub(super) fn infolist_schema(&self) -> Vec<schema::Component> {
        infolist_schema(&self.components)
    }

    pub(super) fn infolist_schema_for(&self, access: &InfolistAccess) -> Option<Vec<schema::Component>> {
        infolist_schema_for(&self.shown, &self.components, access)
    }

    pub(super) fn infolist_entries(&self) -> Vec<InfolistEntry<'_, M>> {
        infolist_entries(&self.components)
    }

    pub(super) fn infolist_layouts(&self) -> Vec<InfolistLayout<'_, M>> {
        infolist_layouts(&self.shown, &self.components, None)
    }
}

impl<M: 'static> InfolistComponent<M> for Group<dyn InfolistComponent<M>> {
    fn to_schema(&self) -> schema::Component {
        self.to_builtin(self.infolist_schema()).into()
    }

    fn to_schema_for(&self, access: &InfolistAccess) -> Option<schema::Component> {
        self.infolist_schema_for(access)
            .map(|children| self.to_builtin(children).into())
    }

    fn layouts(&self) -> Vec<InfolistLayout<'_, M>> {
        self.infolist_layouts()
    }

    fn hide_with(&mut self, layout: &Visibility) {
        self.hide(layout);
    }

    fn bind_relations(&mut self, relations: &[EntryRelation<M>]) {
        bind_children(&mut self.components, relations);
    }

    fn entries(&self) -> Vec<InfolistEntry<'_, M>> {
        self.infolist_entries()
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Map, Value, json};

    use super::*;
    use crate::form::{Form, Operation, Section, TextInput, Toggle, field};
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
        assert_eq!(form.writable(Operation::Edit), ["title", "published"]);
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
        let plain = serde_json::to_value(plain.to_schema()).unwrap();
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
            assert_eq!(form.writable(Operation::Create), ["published"]);
            assert_eq!(form.writable(Operation::Edit), ["title", "published"]);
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
                .resolve(Operation::Create, object(input), None, &FieldAccess::default(), &[])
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
