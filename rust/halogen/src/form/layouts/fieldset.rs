use super::group::Group;
use super::wizard::Step;
use super::{Layout, LayoutChild, Shown, visibility};
use crate::entries::{Entry, EntryRelation, InfolistAccess, InfolistComponent, InfolistEntry, InfolistLayout};
use crate::form::{Field, FieldAccess, FormComponent, IntoComponents, Restriction};
use crate::schema::{self, ColumnSpan, Responsive, Visibility};

/// A [`Group`] with a legend, in a border: it lays out its components in as many of two columns as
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
pub struct Fieldset<C: ?Sized> {
    label: String,
    contained: bool,
    group: Group<C>,
}

impl<C: ?Sized> std::fmt::Debug for Fieldset<C> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Fieldset")
            .field("label", &self.label)
            .field("contained", &self.contained)
            .finish_non_exhaustive()
    }
}

impl<C: ?Sized> Fieldset<C> {
    /// A fieldset whose legend is `label`.
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            contained: true,
            group: Group::new().columns(2),
        }
    }

    /// Leaves the border out, as Filament's `contained(false)` does. The legend still heads the
    /// components.
    pub fn without_border(mut self) -> Self {
        self.contained = false;
        self
    }

    /// Sets the number of columns: a number, of which the container shows as many as keep 14rem each,
    /// or [`Responsive`] of them. Each is at least one.
    pub fn columns(mut self, columns: impl Into<crate::schema::Columns>) -> Self {
        self.group = self.group.columns(columns);
        self
    }

    /// Sets how many of its parent's grid columns the fieldset spans: a number at every
    /// container size, or [`Responsive`] of numbers or `ColumnSpan`s.
    pub fn column_span(mut self, span: impl Into<Responsive<ColumnSpan>>) -> Self {
        self.group = self.group.column_span(span);
        self
    }

    /// Spans every column of its parent's grid, on every screen.
    pub fn column_span_full(mut self) -> Self {
        self.group = self.group.column_span_full();
        self
    }

    /// Puts the labels of the fields inside beside their inputs rather than above them, from the
    /// `sm` container size up, as each field's own `inline_label` does.
    pub fn inline_label(mut self) -> Self {
        self.group = self.group.inline_label();
        self
    }

    /// Starts the fieldset at a column of its parent's grid: a number at every container size,
    /// or [`Responsive`] of them.
    pub fn column_start(mut self, start: impl Into<Responsive<u8>>) -> Self {
        self.group = self.group.column_start(start);
        self
    }

    /// Places it in its grid's order at every size, before the components without one below zero and
    /// after them above it, or at each size of a [`Responsive`](crate::schema::Responsive), as in
    /// `column_order(Responsive::new(-1).from(ContainerSize::Xl2, 0))`.
    pub fn column_order(mut self, order: impl Into<Responsive<i16>>) -> Self {
        self.group = self.group.column_order(order);
        self
    }

    fn to_builtin(&self, children: Vec<schema::Component>) -> schema::Component {
        let group = self.group.to_builtin(children);
        schema::Fieldset {
            label: self.label.clone(),
            columns: group.columns,
            contained: self.contained,
            column_span: group.column_span,
            column_start: group.column_start,
            column_order: group.column_order,
            inline_label: group.inline_label,
            visibility: group.visibility,
            children: group.children,
        }
        .into()
    }
}

impl<C: LayoutChild + ?Sized> Fieldset<C> {
    /// Adds components after the ones the fieldset already has, as [`Form::components`](crate::form::Form::components) does.
    pub fn schema(mut self, components: impl IntoComponents<C>) -> Self {
        self.group = self.group.schema(components);
        self
    }
}

impl<C: LayoutChild + ?Sized> Layout for Fieldset<C> {
    fn shown(&mut self) -> &mut Shown {
        self.group.shown()
    }

    fn hide_children(&mut self, layout: &Visibility) {
        self.group.hide_children(layout);
    }
}

visibility!(Fieldset, "fieldset", infolist);

impl<M: 'static> FormComponent<M> for Fieldset<dyn FormComponent<M>> {
    fn to_schema(&self) -> schema::Component {
        self.to_builtin(self.group.children_schema(&FieldAccess::default()).unwrap_or_default())
    }

    fn to_schema_for(&self, access: &FieldAccess) -> Option<schema::Component> {
        self.group
            .children_schema(access)
            .map(|children| self.to_builtin(children))
    }

    fn fields(&self) -> Vec<&Field> {
        self.group.children_fields()
    }

    fn hide_with(&mut self, layout: &Visibility) {
        self.group.hide_with(layout);
    }

    fn entries(&self) -> Vec<&dyn Entry<M>> {
        self.group.children_entries()
    }

    fn form_actions(&self) -> Vec<&crate::action::form_action::FormActionEntry> {
        self.group.children_actions()
    }

    fn restrictions(&self) -> Vec<Restriction<'_>> {
        self.group.children_restrictions()
    }

    fn steps(&self) -> Vec<&Step<dyn FormComponent<M>>> {
        FormComponent::steps(&self.group)
    }
}

impl<M: 'static> InfolistComponent<M> for Fieldset<dyn InfolistComponent<M>> {
    fn to_schema(&self) -> schema::Component {
        self.to_builtin(self.group.infolist_schema())
    }

    fn to_schema_for(&self, access: &InfolistAccess) -> Option<schema::Component> {
        self.group
            .infolist_schema_for(access)
            .map(|children| self.to_builtin(children))
    }

    fn layouts(&self) -> Vec<InfolistLayout<'_, M>> {
        self.group.infolist_layouts()
    }

    fn hide_with(&mut self, layout: &Visibility) {
        InfolistComponent::hide_with(&mut self.group, layout);
    }

    fn bind_relations(&mut self, relations: &[EntryRelation<M>]) {
        InfolistComponent::bind_relations(&mut self.group, relations);
    }

    fn entries(&self) -> Vec<InfolistEntry<'_, M>> {
        self.group.infolist_entries()
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::form::{Form, Operation, TextInput, Toggle, field};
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
        assert_eq!(form.writable(Operation::Create), ["published"]);
        assert_eq!(form.writable(Operation::Edit), ["published", "views", "rating"]);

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
            serde_json::to_value(plain.to_schema()).unwrap(),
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
