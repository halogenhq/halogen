use super::wizard::Step;
use super::{
    Layout, LayoutChild, Shown, children_actions, children_entries, children_fields, children_restrictions,
    children_schema, children_steps, hide_children, visibility,
};
use crate::action::form_action::FormActionEntry;
use crate::entries::Entry;
use crate::form::{Field, FieldAccess, FormComponent, IntoComponents, Restriction};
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
pub struct FusedGroup<C: ?Sized> {
    label: String,
    columns: Responsive<u8>,
    column_span: Responsive<ColumnSpan>,
    column_start: Responsive<u8>,
    column_order: Responsive<i16>,
    shown: Shown,
    components: Vec<Box<C>>,
}

impl<C: ?Sized> std::fmt::Debug for FusedGroup<C> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("FusedGroup")
            .field("label", &self.label)
            .finish_non_exhaustive()
    }
}

impl<C: ?Sized> FusedGroup<C> {
    /// Fields fused under `label`, which share one row in a column each unless
    /// [`columns`](Self::columns) sets more columns for them.
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            columns: Responsive::default(),
            column_span: Responsive::default(),
            column_start: Responsive::default(),
            column_order: Responsive::default(),
            shown: Shown::default(),
            components: Vec::new(),
        }
    }

    /// Sets the columns of the fields' row, at least one, which every width keeps: a fused control
    /// never steps down with its container. Each field spans one of them unless it sets its
    /// `column_span`, as the city's `column_span(2)` beside a postal code in three columns.
    pub fn columns(mut self, columns: u8) -> Self {
        // The schema carries a count as every grid's does, in its container steps, of which the
        // renderer draws the widest on the group's one row.
        self.columns = crate::schema::Columns::from(columns).into_responsive();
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

    fn with_children(&self, children: Vec<schema::Component>) -> schema::Component {
        schema::FusedGroup {
            label: self.label.clone(),
            columns: self.columns,
            column_span: self.column_span,
            column_start: self.column_start,
            column_order: self.column_order,
            visibility: self.shown.visibility.clone(),
            children,
        }
        .into()
    }
}

impl<C: LayoutChild + ?Sized> FusedGroup<C> {
    /// Adds fields after the ones the group already has.
    pub fn schema(mut self, components: impl IntoComponents<C>) -> Self {
        let mut components = components.into_components();
        hide_children(&mut components, &self.shown.visibility);
        self.components.extend(components);
        self
    }
}

impl<C: LayoutChild + ?Sized> Layout for FusedGroup<C> {
    fn shown(&mut self) -> &mut Shown {
        &mut self.shown
    }

    fn hide_children(&mut self, layout: &Visibility) {
        hide_children(&mut self.components, layout);
    }
}

visibility!(FusedGroup, "group");

impl<M: 'static> FormComponent<M> for FusedGroup<dyn FormComponent<M>> {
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
        assert_eq!(form.writable(Operation::Edit), ["title", "body"]);
        let schema = serde_json::to_value(form.to_schema()).unwrap();
        let group = &schema["components"][0];
        assert_eq!(group["component"], json!("FusedGroup"));
        assert_eq!(group["label"], json!("Title and slug"));
        assert_eq!(group["columns"], json!({ "default": 1, "md": 2, "2xl": 3 }));
        assert_eq!(group["children"][1]["name"], json!("body"));
    }
}
