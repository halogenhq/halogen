use super::{
    Layout, LayoutChild, Shown, at_least_one, children_actions, children_entries, children_fields,
    children_restrictions, children_schema, hide_children, visibility,
};
use crate::action::form_action::FormActionEntry;
use crate::entries::Entry;
use crate::form::{Field, FieldAccess, FormComponent, IntoComponents, Restriction};
use crate::schema::{self, Breakpoints, ColumnSpan, Visibility};

/// Fields fused into one control under one label, such as a postal code and a city: they sit side
/// by side in one box, each named by its own label for assistive technology alone, and their
/// errors show under the box together. Each field is still validated and written on its own.
///
/// ```ignore
/// FusedGroup::new("Postal code and city")
///     .columns(3)
///     .schema((TextInput::new(Venue::postal_code), TextInput::new(Venue::city).column_span(2)))
/// ```
pub struct FusedGroup<C: ?Sized> {
    label: String,
    columns: Breakpoints<u8>,
    column_span: Breakpoints<ColumnSpan>,
    column_start: Breakpoints<u8>,
    shown: Shown,
    components: Vec<Box<C>>,
}

impl<C: ?Sized> FusedGroup<C> {
    /// Fields fused under `label`, which share one row unless [`columns`](Self::columns) sets
    /// columns for them.
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            columns: Breakpoints::default(),
            column_span: Breakpoints::default(),
            column_start: Breakpoints::default(),
            shown: Shown::default(),
            components: Vec::new(),
        }
    }

    /// Sets the columns that the fields share: a number from the `sm` breakpoint up, or
    /// [`Breakpoints`] of them, each at least one. Each field then spans one of them unless it sets
    /// its `column_span`.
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

    /// Starts the group at a column of its parent's grid: a number from the `sm` breakpoint up, or
    /// [`Breakpoints`] of them.
    pub fn column_start(mut self, start: impl Into<Breakpoints<u8>>) -> Self {
        self.column_start = start.into();
        self
    }

    fn with_children(&self, children: Vec<schema::Component>) -> schema::Component {
        schema::FusedGroup {
            label: self.label.clone(),
            columns: self.columns,
            column_span: self.column_span,
            column_start: self.column_start,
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
        assert_eq!(group["columns"], json!({ "sm": 3 }));
        assert_eq!(group["children"][1]["name"], json!("body"));
    }
}
