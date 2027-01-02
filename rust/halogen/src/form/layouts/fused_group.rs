use super::{Frame, LayoutChild, LayoutSpec, layout};
use crate::form::IntoComponents;
use crate::i18n::Label;
use crate::schema::{self, ColumnSpan, Responsive, Visibility};

/// Fields fused into one control under one label, such as a postal code and a city: they sit side
/// by side in one box on one row, each named by its own label for assistive technology alone, and
/// their errors show under the box together. Where one row can't hold them, they stack as separate
/// fields. Each field is still validated and written on its own.
///
/// ```ignore
/// FusedGroup::new("Postal code and city")
///     .columns(3)
///     .schema((TextInput::new(Venue::postal_code), TextInput::new(Venue::city).column_span(2)))
/// ```
pub struct FusedGroup<C: LayoutChild + ?Sized> {
    spec: LayoutSpec<FusedGroupFrame, C::Spec>,
}

struct FusedGroupFrame {
    label: Label,
    columns: Responsive<u8>,
    column_span: Responsive<ColumnSpan>,
    column_start: Responsive<u8>,
    column_order: Responsive<i16>,
}

impl<C: LayoutChild + ?Sized> std::fmt::Debug for FusedGroup<C> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("FusedGroup")
            .field("label", &self.spec.frame.label)
            .finish_non_exhaustive()
    }
}

impl<C: LayoutChild + ?Sized> FusedGroup<C> {
    /// Fields fused under `label`, which share one row in a column each unless
    /// [`columns`](Self::columns) sets more columns for them.
    pub fn new(label: impl Into<Label>) -> Self {
        Self {
            spec: LayoutSpec::new(FusedGroupFrame {
                label: label.into(),
                columns: Responsive::default(),
                column_span: Responsive::default(),
                column_start: Responsive::default(),
                column_order: Responsive::default(),
            }),
        }
    }

    /// Sets the columns of the fields' row, at least one, which every width keeps: a fused control
    /// never steps down with its container. Each field spans one of them unless it sets its
    /// `column_span`, as the city's `column_span(2)` beside a postal code in three columns.
    pub fn columns(mut self, columns: u8) -> Self {
        // The schema carries a count as every grid's does, in its container steps, of which the
        // renderer draws the widest on the group's one row.
        self.spec.frame.columns = crate::schema::Columns::from(columns).into_responsive();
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
}

impl<C: LayoutChild + ?Sized> FusedGroup<C> {
    /// Adds fields after the ones the group already has.
    pub fn schema(mut self, components: impl IntoComponents<C>) -> Self {
        self.spec.add(components.into_components());
        self
    }
}

layout!(FusedGroup, "group");

impl Frame for FusedGroupFrame {
    fn draw(&self, visibility: Visibility, children: Vec<schema::Component>) -> schema::Component {
        schema::FusedGroup {
            label: self.label.text(),
            columns: self.columns,
            column_span: self.column_span,
            column_start: self.column_start,
            column_order: self.column_order,
            visibility,
            children,
            ..schema::FusedGroup::default()
        }
        .into()
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::form::{Form, Operation, TextInput};
    use crate::model_column::fixtures::Post;

    #[test]
    fn a_fused_group_writes_each_of_its_fields() {
        let form = Form::<Post>::new().components((FusedGroup::new("Title and slug")
            .columns(3)
            .schema((TextInput::new(Post::TITLE).column_span(2), TextInput::new(Post::BODY))),));
        assert_eq!(form.spec.writable(Operation::Edit), ["title", "body"]);
        let schema = serde_json::to_value(form.to_schema()).unwrap();
        let group = &schema["components"][0];
        assert_eq!(group["component"], json!("FusedGroup"));
        assert_eq!(group["label"], json!("Title and slug"));
        assert_eq!(group["columns"], json!({ "default": 1, "md": 2, "2xl": 3 }));
        assert_eq!(group["children"][1]["name"], json!("body"));
    }
}
