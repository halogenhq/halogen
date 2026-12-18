use super::related::related;
use super::{Frame, LayoutChild, LayoutSpec, layout};
use crate::form::{Field, IntoComponents};
use crate::i18n::Label;
use crate::schema::{self, ColumnSpan, Responsive, Visibility};

/// A [`Group`](crate::form::Group) with a legend, in a border: it lays out its components in as many of two columns as
/// keep 14rem each in its container, unless [`columns`](Self::columns) sets them.
///
/// ```ignore
/// Fieldset::new("Address")
///     .columns(3)
///     .schema((TextInput::new(User::street).column_span(2), TextInput::new(User::city)))
/// ```
///
/// Like a group, it hides its fields wherever it is hidden, and its legend heads the fields in a
/// border, or above them without one.
pub struct Fieldset<C: LayoutChild + ?Sized> {
    spec: LayoutSpec<FieldsetFrame, C::Spec>,
}

struct FieldsetFrame {
    label: Label,
    contained: bool,
    columns: Responsive<u8>,
    column_span: Responsive<ColumnSpan>,
    column_start: Responsive<u8>,
    column_order: Responsive<i16>,
    inline_label: bool,
}

impl<C: LayoutChild + ?Sized> std::fmt::Debug for Fieldset<C> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Fieldset")
            .field("label", &self.spec.frame.label)
            .field("contained", &self.spec.frame.contained)
            .finish_non_exhaustive()
    }
}

impl<C: LayoutChild + ?Sized> Fieldset<C> {
    /// A fieldset whose legend is `label`: words, or a catalog's key, which reads in the request's locale.
    pub fn new(label: impl Into<Label>) -> Self {
        Self {
            spec: LayoutSpec::new(FieldsetFrame {
                label: label.into(),
                contained: true,
                columns: schema::Columns::from(2).into_responsive(),
                column_span: Responsive::default(),
                column_start: Responsive::default(),
                column_order: Responsive::default(),
                inline_label: false,
            }),
        }
    }

    /// Leaves the border out, as Filament's `contained(false)` does. The legend still heads the
    /// components.
    pub fn without_border(mut self) -> Self {
        self.spec.frame.contained = false;
        self
    }

    /// Sets the number of columns: a number, of which the container shows as many as keep 14rem each,
    /// or [`Responsive`] of them. Each is at least one.
    pub fn columns(mut self, columns: impl Into<crate::schema::Columns>) -> Self {
        self.spec.frame.columns = columns.into().into_responsive();
        self
    }

    /// Sets how many of its parent's grid columns the fieldset spans: a number at every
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

    /// Starts the fieldset at a column of its parent's grid: a number at every container size,
    /// or [`Responsive`] of them.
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

    /// Adds components after the ones the fieldset already has, as [`Form::components`](crate::form::Form::components) does.
    pub fn schema(mut self, components: impl IntoComponents<C>) -> Self {
        self.spec.add(components.into_components());
        self
    }
}

layout!(Fieldset, "fieldset", infolist);
related!(Fieldset, "fieldset", Fieldset::new(""));

impl Frame for FieldsetFrame {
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

impl FieldsetFrame {
    // The legend is the related record's label.
    fn name(&mut self, related: &Field) {
        self.label = related.label_spec();
    }

    fn to_builtin(
        &self,
        visibility: Visibility,
        children: Vec<schema::Component>,
        relationship: Option<schema::LayoutRelationship>,
    ) -> schema::Fieldset {
        schema::Fieldset {
            label: self.label.text(),
            columns: self.columns,
            contained: self.contained,
            column_span: self.column_span,
            column_start: self.column_start,
            column_order: self.column_order,
            inline_label: self.inline_label,
            visibility,
            children,
            relationship,
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::form::{Form, FormComponent, FormComponentSpec, Operation, TextInput, Toggle, field};
    use crate::model_column::fixtures::Post;

    #[test]
    fn a_fieldset_has_a_legend_and_two_columns_unless_set() {
        let form = Form::<Post>::new().components((
            Toggle::new(Post::PUBLISHED),
            Fieldset::new("Stats")
                .hidden_on(Operation::Create)
                .schema((TextInput::new(Post::VIEWS), TextInput::new(Post::RATING)))
                .visible_when(field(Post::PUBLISHED).is_true()),
        ));
        assert_eq!(form.spec.writable(Operation::Create), ["published"]);
        assert_eq!(form.spec.writable(Operation::Edit), ["published", "views", "rating"]);

        let schema = serde_json::to_value(form.to_schema()).unwrap();
        let fieldset = &schema["components"][1];
        assert_eq!(fieldset["component"], json!("Fieldset"));
        assert_eq!(fieldset["label"], json!("Stats"));
        assert_eq!(fieldset["columns"], json!({ "default": 1, "md": 2 }));
        assert_eq!(fieldset["hiddenOn"], json!(["create"]));
        assert!(fieldset.get("contained").is_none());
        for child in fieldset["children"].as_array().unwrap() {
            assert_eq!(child["hiddenOn"], json!(["create"]));
            assert_eq!(child["visibleWhen"], json!({ "op": "isTrue", "field": "published" }));
        }

        let plain = Fieldset::<dyn FormComponent<Post>>::new("Plain")
            .without_border()
            .columns(3)
            .column_span_full();
        assert_eq!(
            serde_json::to_value(plain.spec.to_schema()).unwrap(),
            json!({
                "component": "Fieldset",
                "label": "Plain",
                "columns": { "default": 1, "md": 2, "2xl": 3 },
                "contained": false,
                "columnSpan": { "default": "full" },
                "children": [],
            })
        );
    }
}
