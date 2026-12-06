use super::{
    LayoutChild, at_least_one, bind_children, children_entries, children_fields, children_schema, hide_children,
    hide_within, infolist_entries, infolist_schema,
};
use crate::entries::{Entry, EntryRelation, InfolistComponent, InfolistEntry};
use crate::form::{Condition, Field, FieldAccess, FormComponent, IntoComponents, Operation};
use crate::schema::{self, Breakpoints, ColumnSpan, Visibility};

/// Holds components without any chrome, to lay them out in its own columns, place them in its
/// parent's grid, or show and hide them together. It lays them out in one column unless
/// [`columns`](Self::columns) sets more.
///
/// ```ignore
/// Group::new()
///     .columns(2)
///     .visible_when(field(Post::published).is_true())
///     .schema((DateTimePicker::new(Post::published_at), Toggle::new(Post::featured)))
/// ```
///
/// Its fields are hidden wherever it is: on the pages of its [`hidden_on`](Self::hidden_on), and
/// while its conditions hide it. A field it hides submits nothing, so the server neither validates
/// nor writes it.
///
/// It holds its components as boxed `C`s: [`dyn FormComponent<M>`](FormComponent) in a `Form<M>`,
/// and [`dyn InfolistComponent<M>`](InfolistComponent) in an `Infolist<M>`, which Rust infers from
/// where the group is. Only a form's group has conditions, which read the form's live values.
pub struct Group<C: ?Sized> {
    columns: Breakpoints<u8>,
    column_span: Breakpoints<ColumnSpan>,
    column_start: Breakpoints<u8>,
    inline_label: bool,
    visibility: Visibility,
    components: Vec<Box<C>>,
}

impl<C: ?Sized> Group<C> {
    /// A group with no children.
    pub fn new() -> Self {
        Self {
            columns: Breakpoints::default(),
            column_span: Breakpoints::default(),
            column_start: Breakpoints::default(),
            inline_label: false,
            visibility: Visibility::default(),
            components: Vec::new(),
        }
    }

    /// Sets the number of columns: a number from the `sm` breakpoint up, or [`Breakpoints`] of
    /// them. Each is at least one.
    pub fn columns(mut self, columns: impl Into<Breakpoints<u8>>) -> Self {
        self.columns = at_least_one(columns.into());
        self
    }

    /// Sets how many of its parent's grid columns the group spans: a number from the `sm`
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

    /// Starts the group at a column of its parent's grid: a number from the `sm` breakpoint up, or
    /// [`Breakpoints`] of them.
    pub fn column_start(mut self, start: impl Into<Breakpoints<u8>>) -> Self {
        self.column_start = start.into();
        self
    }

    pub(super) fn to_builtin(&self, children: Vec<schema::Component>) -> schema::Group {
        schema::Group {
            columns: self.columns,
            column_span: self.column_span,
            column_start: self.column_start,
            inline_label: self.inline_label,
            visibility: self.visibility.clone(),
            children,
        }
    }
}

impl<C: LayoutChild + ?Sized> Group<C> {
    /// Adds components after the ones the group already has, as [`Form::components`](crate::form::Form::components) does.
    pub fn schema(mut self, components: impl IntoComponents<C>) -> Self {
        let mut components = components.into_components();
        hide_children(&mut components, &self.visibility);
        self.components.extend(components);
        self
    }

    /// Hides the group and its components on the create, edit or View page.
    pub fn hidden_on(self, operation: Operation) -> Self {
        self.hide(Visibility {
            hidden_on: vec![operation],
            ..Visibility::default()
        })
    }

    /// Hides the group, and the components it holds, wherever `layout` does.
    pub(super) fn hide(mut self, layout: Visibility) -> Self {
        self.add_visibility(&layout);
        self
    }

    fn add_visibility(&mut self, layout: &Visibility) {
        let visibility = &mut self.visibility;
        hide_within(
            &mut visibility.hidden_on,
            &mut visibility.visible_when,
            &mut visibility.hidden_when,
            layout,
        );
        hide_children(&mut self.components, layout);
    }
}

impl<C: ?Sized> Default for Group<C> {
    fn default() -> Self {
        Self::new()
    }
}

impl<M: 'static> Group<dyn FormComponent<M>> {
    /// Shows the group and its components only while `condition` holds over the form's live values,
    /// as a field's [`visible_when`](crate::form::TextInput::visible_when) does. Each call adds a
    /// condition that must hold.
    pub fn visible_when(self, condition: Condition<M>) -> Self {
        self.hide(Visibility {
            visible_when: Some(condition.into()),
            ..Visibility::default()
        })
    }

    /// Hides the group and its components while `condition` holds, as
    /// [`visible_when`](Self::visible_when) shows them. Each call adds a condition that hides them.
    pub fn hidden_when(self, condition: Condition<M>) -> Self {
        self.hide(Visibility {
            hidden_when: Some(condition.into()),
            ..Visibility::default()
        })
    }

    pub(super) fn children_schema(&self, access: &FieldAccess) -> Option<Vec<schema::Component>> {
        children_schema(&self.components, access)
    }

    pub(super) fn children_fields(&self) -> Vec<&Field> {
        children_fields(&self.components)
    }

    pub(super) fn children_entries(&self) -> Vec<&dyn Entry<M>> {
        children_entries(&self.components)
    }

    pub(super) fn children_actions(&self) -> Vec<&crate::action::form_action::FormActionEntry> {
        super::children_actions(&self.components)
    }
}

impl<M: 'static> FormComponent<M> for Group<dyn FormComponent<M>> {
    fn to_schema(&self) -> schema::Component {
        self.to_builtin(self.children_schema(&FieldAccess::default()).unwrap_or_default())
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
        self.add_visibility(layout);
    }

    fn entries(&self) -> Vec<&dyn Entry<M>> {
        self.children_entries()
    }

    fn form_actions(&self) -> Vec<&crate::action::form_action::FormActionEntry> {
        super::children_actions(&self.components)
    }
}

impl<M: 'static> Group<dyn InfolistComponent<M>> {
    pub(super) fn infolist_schema(&self) -> Vec<schema::Component> {
        infolist_schema(&self.components)
    }

    pub(super) fn infolist_entries(&self) -> Vec<InfolistEntry<'_, M>> {
        infolist_entries(&self.components)
    }
}

impl<M: 'static> InfolistComponent<M> for Group<dyn InfolistComponent<M>> {
    fn to_schema(&self) -> schema::Component {
        self.to_builtin(self.infolist_schema()).into()
    }

    fn hide_with(&mut self, layout: &Visibility) {
        self.add_visibility(layout);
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
    use crate::form::{Form, Section, TextInput, Toggle, field};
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
                "columns": { "sm": 2 },
                "columnSpan": { "sm": 1 },
                "children": [
                    { "component": "TextInput", "name": "title", "label": "Title", "required": true },
                    { "component": "Toggle", "name": "published", "label": "Published", "required": false, "default": false },
                ],
            })
        );
        let plain = serde_json::to_value(Group::<dyn FormComponent<Post>>::new().columns(0).to_schema()).unwrap();
        assert_eq!(plain["columns"], json!({ "sm": 1 }));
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
    fn a_group_adds_its_conditions_to_its_nested_fields() {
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
