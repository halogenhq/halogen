use super::wizard::Step;
use super::{
    Layout, LayoutChild, Shown, bind_children, children_actions, children_entries, children_fields,
    children_restrictions, children_schema, children_steps, hide_children, infolist_entries, infolist_layouts,
    infolist_schema, infolist_schema_for, visibility,
};
use crate::action::form_action::FormActionEntry;
use crate::entries::{Entry, EntryRelation, InfolistAccess, InfolistComponent, InfolistEntry, InfolistLayout};
use crate::form::{Field, FieldAccess, FormComponent, IntoComponents, Restriction};
use crate::schema::{self, ColumnSpan, ContainerSize, Responsive, Visibility};

/// Lays out its components in a row, from the container size of [`from`](Self::from) up, and under
/// one another below it. In the row, a [`Section`](crate::form::Section) or a
/// [`Group`](crate::form::Group) set [`without_grow`](crate::form::Section::without_grow) keeps the
/// fixed width of an aside, and the others share the room that is left, as a main column and a
/// sidebar do.
///
/// ```ignore
/// Flex::new().from(ContainerSize::Lg).schema((
///     Group::new().schema((TextInput::new(Post::title), MarkdownEditor::new(Post::body))),
///     Group::new().without_grow().schema((
///         Section::new("Publishing").schema((Toggle::new(Post::published),)),
///         Section::new("SEO").schema((TextInput::new(Post::slug),)),
///     )),
/// ))
/// ```
///
/// It holds its components as boxed `C`s: [`dyn FormComponent<M>`](FormComponent) in a `Form<M>`,
/// and [`dyn InfolistComponent<M>`](InfolistComponent) in an `Infolist<M>`, which Rust infers from
/// where the row is.
pub struct Flex<C: ?Sized> {
    from: Option<ContainerSize>,
    column_span: Responsive<ColumnSpan>,
    column_start: Responsive<u8>,
    column_order: Responsive<i16>,
    shown: Shown,
    components: Vec<Box<C>>,
}

impl<C: ?Sized> std::fmt::Debug for Flex<C> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("Flex").finish_non_exhaustive()
    }
}

impl<C: ?Sized> Flex<C> {
    /// A row with no components, which keeps them in a row on every screen unless
    /// [`from`](Self::from) sets where the row starts.
    pub fn new() -> Self {
        Self {
            from: None,
            column_span: Responsive::default(),
            column_start: Responsive::default(),
            column_order: Responsive::default(),
            shown: Shown::default(),
            components: Vec::new(),
        }
    }

    /// Puts the components in a row once the container is `size` wide, and under one another below
    /// it, so that a main column and an aside sit side by side only where the region holds both.
    pub fn from(mut self, size: ContainerSize) -> Self {
        self.from = Some(size);
        self
    }

    /// Sets how many of its parent's grid columns the row spans: a number at every container
    /// size, or [`Responsive`] of numbers or `ColumnSpan`s. It spans all of them unless set.
    pub fn column_span(mut self, span: impl Into<Responsive<ColumnSpan>>) -> Self {
        self.column_span = span.into();
        self
    }

    /// Starts the row at a column of its parent's grid: a number at every container size, or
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
        schema::Flex {
            from: self.from,
            column_span: self.column_span,
            column_start: self.column_start,
            column_order: self.column_order,
            visibility: self.shown.visibility.clone(),
            children,
        }
        .into()
    }
}

impl<C: LayoutChild + ?Sized> Flex<C> {
    /// Adds components after the ones the row already has, as [`Form::components`](crate::form::Form::components) does.
    pub fn schema(mut self, components: impl IntoComponents<C>) -> Self {
        let mut components = components.into_components();
        hide_children(&mut components, &self.shown.visibility);
        self.components.extend(components);
        self
    }
}

impl<C: LayoutChild + ?Sized> Layout for Flex<C> {
    fn shown(&mut self) -> &mut Shown {
        &mut self.shown
    }

    fn hide_children(&mut self, layout: &Visibility) {
        hide_children(&mut self.components, layout);
    }
}

visibility!(Flex, "row", infolist);

impl<C: ?Sized> Default for Flex<C> {
    fn default() -> Self {
        Self::new()
    }
}

impl<M: 'static> FormComponent<M> for Flex<dyn FormComponent<M>> {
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

impl<M: 'static> InfolistComponent<M> for Flex<dyn InfolistComponent<M>> {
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
    use crate::form::{Form, Group, Operation, Section, TextInput, Toggle};
    use crate::model_column::fixtures::Post;

    #[test]
    fn a_flex_puts_a_main_column_beside_an_aside_from_its_size() {
        let form =
            Form::<Post>::new().components((Flex::new().from(ContainerSize::Lg).hidden_on(Operation::View).schema((
                Group::new().schema((TextInput::new(Post::TITLE),)),
                Section::new("Publishing")
                    .without_grow()
                    .schema((Toggle::new(Post::PUBLISHED),)),
            )),));
        assert_eq!(form.writable(Operation::Edit), ["title", "published"]);
        assert!(form.writable(Operation::View).is_empty());
        let schema = serde_json::to_value(form.to_schema()).unwrap();
        let flex = &schema["components"][0];
        assert_eq!(flex["component"], json!("Flex"));
        assert_eq!(flex["from"], json!("lg"));
        assert_eq!(flex["hiddenOn"], json!(["view"]));
        assert!(flex["children"][0].get("grow").is_none());
        assert_eq!(flex["children"][1]["grow"], json!(false));
        assert_eq!(flex["children"][1]["children"][0]["hiddenOn"], json!(["view"]));
    }
}
