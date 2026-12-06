use super::LayoutChild;
use super::group::Group;
use crate::entries::{Entry, EntryRelation, InfolistComponent, InfolistEntry};
use crate::form::{Condition, Field, FieldAccess, FormComponent, IntoComponents, Operation};
use crate::schema::{self, Breakpoints, ColumnSpan, Visibility};

/// A [`Group`] with a legend, in a border: it lays out its components in two columns from the `sm`
/// breakpoint up unless [`columns`](Self::columns) sets them, and one below.
///
/// ```ignore
/// Fieldset::new("Address")
///     .columns(3)
///     .schema((TextInput::new(User::street).column_span(2), TextInput::new(User::city)))
/// ```
///
/// Like a group, it hides its fields wherever it is hidden.
pub struct Fieldset<C: ?Sized> {
    label: String,
    contained: bool,
    group: Group<C>,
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

    /// Sets the number of columns: a number from the `sm` breakpoint up, or [`Breakpoints`] of
    /// them. Each is at least one.
    pub fn columns(mut self, columns: impl Into<Breakpoints<u8>>) -> Self {
        self.group = self.group.columns(columns);
        self
    }

    /// Sets how many of its parent's grid columns the fieldset spans: a number from the `sm`
    /// breakpoint up, or [`Breakpoints`] of numbers or `ColumnSpan`s.
    pub fn column_span(mut self, span: impl Into<Breakpoints<ColumnSpan>>) -> Self {
        self.group = self.group.column_span(span);
        self
    }

    /// Spans every column of its parent's grid, on every screen.
    pub fn column_span_full(mut self) -> Self {
        self.group = self.group.column_span_full();
        self
    }

    /// Puts the labels of the fields inside beside their inputs rather than above them, from the
    /// `sm` breakpoint up, as each field's own `inline_label` does.
    pub fn inline_label(mut self) -> Self {
        self.group = self.group.inline_label();
        self
    }

    /// Starts the fieldset at a column of its parent's grid: a number from the `sm` breakpoint up,
    /// or [`Breakpoints`] of them.
    pub fn column_start(mut self, start: impl Into<Breakpoints<u8>>) -> Self {
        self.group = self.group.column_start(start);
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

    /// Hides the fieldset and its components on the create, edit or View page.
    pub fn hidden_on(mut self, operation: Operation) -> Self {
        self.group = self.group.hidden_on(operation);
        self
    }
}

impl<M: 'static> Fieldset<dyn FormComponent<M>> {
    /// Shows the fieldset and its components only while `condition` holds, as
    /// [`Group::visible_when`] does.
    pub fn visible_when(mut self, condition: Condition<M>) -> Self {
        self.group = self.group.visible_when(condition);
        self
    }

    /// Hides the fieldset and its components while `condition` holds, as [`Group::hidden_when`]
    /// does.
    pub fn hidden_when(mut self, condition: Condition<M>) -> Self {
        self.group = self.group.hidden_when(condition);
        self
    }
}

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
}

impl<M: 'static> InfolistComponent<M> for Fieldset<dyn InfolistComponent<M>> {
    fn to_schema(&self) -> schema::Component {
        self.to_builtin(self.group.infolist_schema())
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
    use crate::form::{Form, TextInput, Toggle, field};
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
        assert_eq!(fieldset["columns"], json!({ "sm": 2 }));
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
                "columns": { "sm": 3 },
                "contained": false,
                "columnSpan": { "default": "full" },
                "children": [],
            })
        );
    }
}
