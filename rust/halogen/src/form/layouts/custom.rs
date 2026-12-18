use super::{Frame, LayoutChild, LayoutSpec, layout};
use crate::custom::HostProps;
use crate::form::IntoComponents;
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
pub struct HostLayout<C: LayoutChild + ?Sized> {
    spec: LayoutSpec<HostLayoutFrame, C::Spec>,
}

struct HostLayoutFrame {
    component: &'static str,
    props: HostProps,
    column_span: Responsive<ColumnSpan>,
    column_start: Responsive<u8>,
    column_order: Responsive<i16>,
}

impl<C: LayoutChild + ?Sized> std::fmt::Debug for HostLayout<C> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("HostLayout")
            .field("component", &self.spec.frame.component)
            .finish_non_exhaustive()
    }
}

impl<C: LayoutChild + ?Sized> HostLayout<C> {
    pub(crate) fn new(component: &'static str, props: HostProps) -> Self {
        Self {
            spec: LayoutSpec::new(HostLayoutFrame {
                component,
                props,
                column_span: Responsive::default(),
                column_start: Responsive::default(),
                column_order: Responsive::default(),
            }),
        }
    }

    /// Sets how many of its parent's grid columns the layout spans: a number at every container size,
    /// or [`Responsive`] of numbers or `ColumnSpan`s. It spans all of them unless set.
    pub fn column_span(mut self, span: impl Into<Responsive<ColumnSpan>>) -> Self {
        self.spec.frame.column_span = span.into();
        self
    }

    /// Spans every column of its parent's grid, on every screen.
    pub fn column_span_full(mut self) -> Self {
        self.spec.frame.column_span = Responsive::all(ColumnSpan::Full);
        self
    }

    /// Starts the layout at a column of its parent's grid: a number at every container size, or
    /// [`Responsive`] of them.
    pub fn column_start(mut self, start: impl Into<Responsive<u8>>) -> Self {
        self.spec.frame.column_start = start.into().map(|n| n.max(1));
        self
    }

    /// Places it in its grid's order at every size, before the components without one below zero and
    /// after them above it, or at each size of a [`Responsive`], as in
    /// `column_order(Responsive::new(-1).from(ContainerSize::Xl2, 0))`.
    pub fn column_order(mut self, order: impl Into<Responsive<i16>>) -> Self {
        self.spec.frame.column_order = order.into();
        self
    }

    /// Adds components after the ones the layout already has, one slot each, as
    /// [`Form::components`](crate::form::Form::components) does.
    pub fn schema(mut self, components: impl IntoComponents<C>) -> Self {
        self.spec.add(components.into_components());
        self
    }
}

layout!(HostLayout, "layout", infolist);

impl Frame for HostLayoutFrame {
    fn draw(&self, visibility: Visibility, children: Vec<schema::Component>) -> schema::Component {
        schema::CustomLayout {
            component: self.component.into(),
            column_span: self.column_span,
            column_start: self.column_start,
            column_order: self.column_order,
            visibility,
            custom: Custom::Layout,
            props: self.props.value(),
            children,
        }
        .into()
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Map, Value, json};

    use super::*;
    use crate::entries::{Infolist, TextEntry};
    use crate::form::{FieldAccess, Form, Operation, TextInput, Toggle, field};
    use crate::model_column::fixtures::Post;

    fn postcard<C: LayoutChild + ?Sized>() -> HostLayout<C> {
        HostLayout::new("Postcard", HostProps::new(json!({ "stamp": "Hà Nội" })))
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
        assert_eq!(form.spec.writable(Operation::Edit), ["published", "title"]);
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
            .spec
            .resolve(
                Operation::Create,
                Map::from_iter([("published".into(), json!(false)), ("title".into(), json!(""))]),
                None,
                &FieldAccess::default(),
                &[],
                &crate::form::Wording::english(),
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
        assert!(form.spec.writable(Operation::Create).is_empty());
        assert_eq!(form.spec.writable(Operation::Edit), ["title"]);

        let infolist = Infolist::<Post>::new().components((postcard().schema((TextEntry::new(Post::TITLE),)),));
        let schema = serde_json::to_value(infolist.to_schema()).unwrap();
        assert_eq!(schema["components"][0]["custom"], json!("layout"));
        assert_eq!(schema["components"][0]["children"][0]["component"], json!("TextEntry"));
    }
}
