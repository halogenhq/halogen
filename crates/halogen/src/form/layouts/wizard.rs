use laravel::str::Str;

use super::{children_entries, children_fields, children_schema, hide_children};
use crate::entries::Entry;
use crate::form::{Field, FieldAccess, FormComponent, IntoComponents};
use crate::schema::{self, Breakpoints, ColumnSpan, Icon, Visibility};

/// A form filled in one step at a time, which submits on its last step.
///
/// "Next" opens the next step only once the server has validated the step's fields against the
/// form's rules, over the Precognition protocol on the form's own `store` or `update` route (D29):
/// the request is authorized as a save is, and writes nothing. The page keeps the open step in the
/// `step` query string, by the slug of its label, and a save whose errors are on an earlier step
/// goes back to it.
///
/// ```ignore
/// Wizard::new()
///     .step(Step::new("Account").schema((TextInput::new(User::email).email().required(),)))
///     .step(Step::new("Profile").schema((TextInput::new(User::name).required(),)))
/// ```
///
/// It holds its steps' components as boxed `C`s: [`dyn FormComponent<M>`](FormComponent) in a
/// `Form<M>`, which Rust infers from the form, so that another kind of schema can reuse it with its
/// own trait.
pub struct Wizard<C: ?Sized> {
    column_span: Breakpoints<ColumnSpan>,
    column_start: Breakpoints<u8>,
    steps: Vec<Step<C>>,
}

impl<C: ?Sized> Wizard<C> {
    /// A wizard with no steps.
    pub fn new() -> Self {
        Self {
            column_span: Breakpoints::default(),
            column_start: Breakpoints::default(),
            steps: Vec::new(),
        }
    }

    /// Adds a step after the ones the wizard already has.
    pub fn step(mut self, step: Step<C>) -> Self {
        self.steps.push(step);
        self
    }

    /// Sets how many of its parent's grid columns the wizard spans: a number from the `sm`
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

    /// Starts the wizard at a column of its parent's grid: a number from the `sm` breakpoint up,
    /// or [`Breakpoints`] of them.
    pub fn column_start(mut self, start: impl Into<Breakpoints<u8>>) -> Self {
        self.column_start = start.into();
        self
    }

    fn with_children(&self, children: Vec<schema::Component>) -> schema::Component {
        schema::Wizard {
            column_span: self.column_span,
            column_start: self.column_start,
            children,
        }
        .into()
    }
}

impl<C: ?Sized> Default for Wizard<C> {
    fn default() -> Self {
        Self::new()
    }
}

/// One step of a [`Wizard`], whose components are laid out in the form's columns.
pub struct Step<C: ?Sized> {
    label: String,
    description: Option<String>,
    icon: Option<Icon>,
    components: Vec<Box<C>>,
}

impl<C: ?Sized> Step<C> {
    /// A step labelled `label`, whose key in the `step` query string is the label's slug.
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            description: None,
            icon: None,
            components: Vec::new(),
        }
    }

    /// Shows `description` below the label.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Shows `icon` in place of the step's number.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Adds components after the ones the step already has, as [`Form::components`](crate::form::Form::components) does.
    pub fn schema(mut self, components: impl IntoComponents<C>) -> Self {
        self.components.extend(components.into_components());
        self
    }
}

impl<M: 'static> Step<dyn FormComponent<M>> {
    /// The step as one user may see it, by their `access`. `None` when it hides every component of
    /// the step, so that no empty step is shown.
    fn to_schema_for(&self, access: &FieldAccess) -> Option<schema::Component> {
        let children = children_schema(&self.components, access)?;
        Some(
            schema::Step {
                key: self.label.slug(),
                label: self.label.clone(),
                description: self.description.clone(),
                icon: self.icon,
                children,
            }
            .into(),
        )
    }
}

impl<M: 'static> FormComponent<M> for Wizard<dyn FormComponent<M>> {
    fn to_schema(&self) -> schema::Component {
        self.to_schema_for(&FieldAccess::default())
            .unwrap_or_else(|| self.with_children(Vec::new()))
    }

    /// The wizard without the steps whose every component the user's `access` hides. `None` when it
    /// hides every step.
    fn to_schema_for(&self, access: &FieldAccess) -> Option<schema::Component> {
        let children: Vec<_> = self
            .steps
            .iter()
            .filter_map(|step| step.to_schema_for(access))
            .collect();
        (!children.is_empty() || self.steps.is_empty()).then(|| self.with_children(children))
    }

    fn fields(&self) -> Vec<&Field> {
        self.steps
            .iter()
            .flat_map(|step| children_fields(&step.components))
            .collect()
    }

    fn hide_with(&mut self, layout: &Visibility) {
        for step in &mut self.steps {
            hide_children(&mut step.components, layout);
        }
    }

    fn entries(&self) -> Vec<&dyn Entry<M>> {
        self.steps
            .iter()
            .flat_map(|step| children_entries(&step.components))
            .collect()
    }

    fn form_actions(&self) -> Vec<&crate::action::form_action::FormActionEntry> {
        self.steps
            .iter()
            .flat_map(|step| super::children_actions(&step.components))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::form::{Form, Operation, TextInput, Textarea, Toggle};
    use crate::model_column::fixtures::Post;

    #[test]
    fn a_wizards_steps_hold_fields_that_the_form_writes() {
        let form = Form::<Post>::new().components((Wizard::new()
            .column_start(2)
            .step(
                Step::new("Write it")
                    .description("What readers see.")
                    .icon(Icon::Pencil)
                    .schema((TextInput::new(Post::TITLE).required(), Textarea::new(Post::BODY))),
            )
            .step(Step::new("Publish").schema((Toggle::new(Post::PUBLISHED),))),));
        assert_eq!(form.writable(Operation::Create), ["title", "body", "published"]);

        let schema = serde_json::to_value(form.to_schema()).unwrap();
        let wizard = &schema["components"][0];
        assert_eq!(wizard["component"], json!("Wizard"));
        assert_eq!(wizard["columnStart"], json!({ "sm": 2 }));
        assert_eq!(
            wizard["children"][0],
            json!({
                "component": "Step",
                "key": "write-it",
                "label": "Write it",
                "description": "What readers see.",
                "icon": "pencil",
                "children": [
                    { "component": "TextInput", "name": "title", "label": "Title", "required": true },
                    { "component": "Textarea", "name": "body", "label": "Body", "required": false, "nullable": true },
                ],
            })
        );
        assert_eq!(wizard["children"][1]["key"], json!("publish"));
        assert_eq!(
            serde_json::to_value(Wizard::<dyn FormComponent<Post>>::new().to_schema()).unwrap(),
            json!({ "component": "Wizard", "children": [] })
        );
    }
}
