use serde_json::Value;

use super::wizard::Step;
use super::{
    Layout, LayoutChild, Shown, bind_children, children_actions, children_entries, children_fields,
    children_restrictions, children_schema, children_steps, hide_children, infolist_entries, infolist_layouts,
    infolist_schema, infolist_schema_for, visibility,
};
use crate::action::form_action::FormActionEntry;
use crate::entries::{Entry, EntryRelation, InfolistAccess, InfolistComponent, InfolistEntry, InfolistLayout};
use crate::form::{Field, FieldAccess, FormComponent, IntoComponents, Restriction};
use crate::schema::{self, ColumnSpan, Custom, Responsive, Visibility};

/// The layout that [`CustomLayout::new`](crate::custom::CustomLayout::new) makes: a component of the
/// host's asset module that draws its children, each of which the panel renders in a slot that the
/// component places, as a [`Group`](crate::form::Group) holds them without chrome.
///
/// ```ignore
/// Postcard::new(PostcardProps { stamp: "Hà Nội".into() })
///     .column_span(2)
///     .visible_when(field(Meetup::online).is_false())
///     .schema((TextInput::new(Meetup::title), MapPicker::new(Meetup::location, MapPickerProps { zoom: 13 })))
/// ```
///
/// Its fields are the form's, validated and written as the form's own, and they hide wherever the
/// layout does: on the pages of its [`hidden_on`](Self::hidden_on), while its expressions hide it, and
/// from the users its [`visible_for`](Self::visible_for) denies.
pub struct HostLayout<C: ?Sized> {
    component: &'static str,
    props: Value,
    column_span: Responsive<ColumnSpan>,
    column_start: Responsive<u8>,
    column_order: Responsive<i16>,
    shown: Shown,
    components: Vec<Box<C>>,
}

impl<C: ?Sized> std::fmt::Debug for HostLayout<C> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("HostLayout")
            .field("component", &self.component)
            .finish_non_exhaustive()
    }
}

impl<C: ?Sized> HostLayout<C> {
    pub(crate) fn new(component: &'static str, props: Value) -> Self {
        Self {
            component,
            props,
            column_span: Responsive::default(),
            column_start: Responsive::default(),
            column_order: Responsive::default(),
            shown: Shown::default(),
            components: Vec::new(),
        }
    }

    /// Sets how many of its parent's grid columns the layout spans: a number at every container size,
    /// or [`Responsive`] of numbers or `ColumnSpan`s. It spans all of them unless set.
    pub fn column_span(mut self, span: impl Into<Responsive<ColumnSpan>>) -> Self {
        self.column_span = span.into();
        self
    }

    /// Spans every column of its parent's grid, on every screen.
    pub fn column_span_full(mut self) -> Self {
        self.column_span = Responsive::all(ColumnSpan::Full);
        self
    }

    /// Starts the layout at a column of its parent's grid: a number at every container size, or
    /// [`Responsive`] of them.
    pub fn column_start(mut self, start: impl Into<Responsive<u8>>) -> Self {
        self.column_start = start.into().map(|n| n.max(1));
        self
    }

    /// Places it in its grid's order at every size, before the components without one below zero and
    /// after them above it, or at each size of a [`Responsive`], as in
    /// `column_order(Responsive::new(-1).from(ContainerSize::Xl2, 0))`.
    pub fn column_order(mut self, order: impl Into<Responsive<i16>>) -> Self {
        self.column_order = order.into();
        self
    }

    fn to_builtin(&self, children: Vec<schema::Component>) -> schema::CustomLayout {
        schema::CustomLayout {
            component: self.component.into(),
            column_span: self.column_span,
            column_start: self.column_start,
            column_order: self.column_order,
            visibility: self.shown.visibility.clone(),
            custom: Custom::Layout,
            props: self.props.clone(),
            children,
        }
    }
}

impl<C: LayoutChild + ?Sized> HostLayout<C> {
    /// Adds components after the ones the layout already has, one slot each, as
    /// [`Form::components`](crate::form::Form::components) does.
    pub fn schema(mut self, components: impl IntoComponents<C>) -> Self {
        let mut components = components.into_components();
        hide_children(&mut components, &self.shown.visibility);
        self.components.extend(components);
        self
    }
}

impl<C: LayoutChild + ?Sized> Layout for HostLayout<C> {
    fn shown(&mut self) -> &mut Shown {
        &mut self.shown
    }

    fn hide_children(&mut self, layout: &Visibility) {
        hide_children(&mut self.components, layout);
    }
}

visibility!(HostLayout, "layout", infolist);

impl<M: 'static> FormComponent<M> for HostLayout<dyn FormComponent<M>> {
    fn to_schema(&self) -> schema::Component {
        self.to_builtin(children_schema(&self.components, &FieldAccess::default()).unwrap_or_default())
            .into()
    }

    fn to_schema_for(&self, access: &FieldAccess) -> Option<schema::Component> {
        if self.shown.is_denied(access) {
            return None;
        }
        children_schema(&self.components, access).map(|children| self.to_builtin(children).into())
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
        let own = self.shown.restriction(children_fields(&self.components));
        own.into_iter().chain(children_restrictions(&self.components)).collect()
    }

    fn steps(&self) -> Vec<&Step<dyn FormComponent<M>>> {
        children_steps(&self.components)
    }
}

impl<M: 'static> InfolistComponent<M> for HostLayout<dyn InfolistComponent<M>> {
    fn to_schema(&self) -> schema::Component {
        self.to_builtin(infolist_schema(&self.components)).into()
    }

    fn to_schema_for(&self, access: &InfolistAccess) -> Option<schema::Component> {
        infolist_schema_for(&self.shown, &self.components, access).map(|children| self.to_builtin(children).into())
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
    use serde_json::{Map, json};

    use super::*;
    use crate::entries::{Infolist, TextEntry};
    use crate::form::{Form, Operation, TextInput, Toggle, field};
    use crate::model_column::fixtures::Post;

    fn postcard<C: LayoutChild + ?Sized>() -> HostLayout<C> {
        HostLayout::new("Postcard", json!({ "stamp": "Hà Nội" }))
    }

    #[test]
    fn a_host_layout_holds_the_forms_fields_in_its_slots() {
        let form = Form::<Post>::new().components((
            Toggle::new(Post::PUBLISHED),
            postcard()
                .column_span(1)
                .visible_when(field(Post::PUBLISHED).is_true())
                .schema((TextInput::new(Post::TITLE).required(),)),
        ));
        assert_eq!(form.writable(Operation::Edit), ["published", "title"]);
        let schema = serde_json::to_value(form.to_schema()).unwrap();
        assert_eq!(
            schema["components"][1],
            json!({
                "component": "Postcard",
                "custom": "layout",
                "props": { "stamp": "Hà Nội" },
                "columnSpan": { "default": 1 },
                "visibleWhen": { "op": "isTrue", "field": "published" },
                "children": [{
                    "component": "TextInput",
                    "name": "title",
                    "label": "Title",
                    "required": true,
                    "visibleWhen": { "op": "isTrue", "field": "published" },
                }],
            })
        );
        let (_, written) = form
            .resolve(
                Operation::Create,
                Map::from_iter([("published".into(), json!(false)), ("title".into(), json!(""))]),
                None,
                &FieldAccess::default(),
                &[],
            )
            .unwrap();
        assert_eq!(
            Value::Object(written),
            json!({ "published": false }),
            "a field it hides submits nothing"
        );
    }

    #[test]
    fn a_host_layout_hides_its_fields_on_its_pages_and_holds_entries() {
        let form = Form::<Post>::new().components((postcard()
            .hidden_on(Operation::Create)
            .schema((TextInput::new(Post::TITLE),)),));
        assert!(form.writable(Operation::Create).is_empty());
        assert_eq!(form.writable(Operation::Edit), ["title"]);

        let infolist = Infolist::<Post>::new().components((postcard().schema((TextEntry::new(Post::TITLE),)),));
        let schema = serde_json::to_value(infolist.to_schema()).unwrap();
        assert_eq!(schema["components"][0]["custom"], json!("layout"));
        assert_eq!(schema["components"][0]["children"][0]["component"], json!("TextEntry"));
    }
}
