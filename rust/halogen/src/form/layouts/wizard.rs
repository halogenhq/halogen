use super::{
    Layout, LayoutChild, Shown, children_actions, children_entries, children_fields, children_restrictions,
    children_schema, hide_children, visibility,
};
use crate::action::form_action::FormActionEntry;
use crate::entries::Entry;
use crate::form::{Field, FieldAccess, FormComponent, IntoComponents, Operation, Restriction};
use crate::schema::{self, ColumnSpan, Icon, Responsive, Visibility, names};

/// A form filled in one step at a time, which submits on its last step.
///
/// "Next" opens the next step only once the server has validated the step's fields against the
/// form's rules, over the Precognition protocol on the form's own `store` or `update` route (D29):
/// the request is authorized as a save is, and writes nothing. The page keeps the open step in the
/// `step` query string, by its label's key, the label in kebab case by the contract's naming rule,
/// and a save whose errors are on an earlier step goes back to it. On the View page every step opens
/// from the list of steps.
///
/// ```ignore
/// Wizard::new()
///     .skippable_on(Operation::Edit)
///     .submit_label("Schedule the issue")
///     .step(Step::new("Account").schema((TextInput::new(User::email).email().required(),)))
///     .step(Step::new("Profile").schema((TextInput::new(User::name).required(),)))
/// ```
///
/// It holds its steps' components as boxed `C`s: [`dyn FormComponent<M>`](FormComponent) in a
/// `Form<M>`, which Rust infers from the form, so that another kind of schema can reuse it with its
/// own trait.
pub struct Wizard<C: ?Sized> {
    skippable_on: Vec<Operation>,
    start_on_step: Option<usize>,
    submit_label: Option<String>,
    completed_icon: Option<Icon>,
    column_span: Responsive<ColumnSpan>,
    column_start: Responsive<u8>,
    column_order: Responsive<i16>,
    shown: Shown,
    steps: Vec<Step<C>>,
}

impl<C: ?Sized> std::fmt::Debug for Wizard<C> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Wizard")
            .field("start_on_step", &self.start_on_step)
            .field("submit_label", &self.submit_label)
            .finish_non_exhaustive()
    }
}

impl<C: ?Sized> Wizard<C> {
    /// A wizard with no steps.
    pub fn new() -> Self {
        Self {
            skippable_on: Vec::new(),
            start_on_step: None,
            submit_label: None,
            completed_icon: None,
            column_span: Responsive::default(),
            column_start: Responsive::default(),
            column_order: Responsive::default(),
            shown: Shown::default(),
            steps: Vec::new(),
        }
    }

    /// Lets the user open any step from the list of steps on the create and edit pages, without
    /// validating the steps before it. The save still validates every field.
    pub fn skippable(self) -> Self {
        self.skippable_on(Operation::Create).skippable_on(Operation::Edit)
    }

    /// Lets the user open any step from the list of steps on `operation`'s page, as in
    /// `skippable_on(Operation::Edit)` for a record whose steps were all filled in once.
    pub fn skippable_on(mut self, operation: Operation) -> Self {
        if !self.skippable_on.contains(&operation) {
            self.skippable_on.push(operation);
        }
        self
    }

    /// Opens the step at `position`, counted from one, when the URL names none, as in
    /// `start_on_step(2)` for the second. It opens the first otherwise, and when no step is at
    /// `position` or the user may not see it.
    pub fn start_on_step(mut self, position: usize) -> Self {
        self.start_on_step = Some(position);
        self
    }

    /// Writes `label` on the button that submits the form on the last step, rather than the page's
    /// own, as in "Schedule the issue".
    pub fn submit_label(mut self, label: impl Into<String>) -> Self {
        self.submit_label = Some(label.into());
        self
    }

    /// Shows `icon` on each step that the user has completed, rather than a check.
    pub fn completed_icon(mut self, icon: Icon) -> Self {
        self.completed_icon = Some(icon);
        self
    }

    /// Sets how many of its parent's grid columns the wizard spans: a number at every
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

    /// Starts the wizard at a column of its parent's grid: a number at every container size,
    /// or [`Responsive`] of them.
    pub fn column_start(mut self, start: impl Into<Responsive<u8>>) -> Self {
        self.column_start = start.into();
        self
    }

    /// Places it in its grid's order at every size, before the components without one below zero and
    /// after them above it, or at each size of a [`Responsive`](crate::schema::Responsive), as in
    /// `column_order(Responsive::new(-1).at(ContainerSize::Xl2, 0))`.
    pub fn column_order(mut self, order: impl Into<Responsive<i16>>) -> Self {
        self.column_order = order.into();
        self
    }

    /// The schema, with `steps` being the steps as the user sees them, by their position.
    fn with_children(&self, steps: Vec<(usize, schema::Step)>) -> schema::Component {
        let start = self.start_on_step.and_then(|position| {
            steps
                .iter()
                .find(|(index, _)| index + 1 == position)
                .map(|(_, step)| step.key.clone())
        });
        schema::Wizard {
            skippable_on: self.skippable_on.clone(),
            start_step: start,
            submit_label: self.submit_label.clone(),
            completed_icon: self.completed_icon,
            column_span: self.column_span,
            column_start: self.column_start,
            column_order: self.column_order,
            visibility: self.shown.visibility.clone(),
            children: steps.into_iter().map(|(_, step)| step.into()).collect(),
        }
        .into()
    }
}

impl<C: LayoutChild + ?Sized> Wizard<C> {
    /// Adds a step after the ones the wizard already has.
    pub fn step(mut self, mut step: Step<C>) -> Self {
        step.hide_children(&self.shown.visibility);
        self.steps.push(step);
        self
    }
}

impl<C: LayoutChild + ?Sized> Layout for Wizard<C> {
    fn shown(&mut self) -> &mut Shown {
        &mut self.shown
    }

    fn hide_children(&mut self, layout: &Visibility) {
        for step in &mut self.steps {
            step.hide_children(layout);
        }
    }
}

visibility!(Wizard, "wizard");

impl<C: ?Sized> Default for Wizard<C> {
    fn default() -> Self {
        Self::new()
    }
}

/// One step of a [`Wizard`], whose components are laid out in the form's columns unless it sets
/// its own. A step that its expressions hide is skipped.
pub struct Step<C: ?Sized> {
    label: String,
    description: Option<String>,
    icon: Option<Icon>,
    columns: Responsive<u8>,
    shown: Shown,
    components: Vec<Box<C>>,
}

impl<C: ?Sized> std::fmt::Debug for Step<C> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Step")
            .field("label", &self.label)
            .field("description", &self.description)
            .finish_non_exhaustive()
    }
}

impl<C: ?Sized> Step<C> {
    /// A step labelled `label`, whose key in the `step` query string is the label in kebab
    /// case, as `Event details` is `event-details`.
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            description: None,
            icon: None,
            columns: Responsive::default(),
            shown: Shown::default(),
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

    /// Lays the step's components out in columns of its own: a number, of which the container
    /// shows as many as keep 14rem each, or [`Responsive`] of them, each at least one. Each component
    /// then spans one column unless it sets its `column_span`.
    pub fn columns(mut self, columns: impl Into<crate::schema::Columns>) -> Self {
        self.columns = columns.into().into_responsive();
        self
    }
}

impl<C: LayoutChild + ?Sized> Step<C> {
    /// Adds components after the ones the step already has, as [`Form::components`](crate::form::Form::components) does.
    pub fn schema(mut self, components: impl IntoComponents<C>) -> Self {
        let mut components = components.into_components();
        hide_children(&mut components, &self.shown.visibility);
        self.components.extend(components);
        self
    }
}

impl<C: LayoutChild + ?Sized> Layout for Step<C> {
    fn shown(&mut self) -> &mut Shown {
        &mut self.shown
    }

    fn hide_children(&mut self, layout: &Visibility) {
        hide_children(&mut self.components, layout);
    }
}

visibility!(Step, "step");

impl<M: 'static> Step<dyn FormComponent<M>> {
    /// The step as one user may see it, by their `access`. `None` when it hides the step or every
    /// component of it, so that no empty step is shown.
    fn to_schema_for(&self, access: &FieldAccess) -> Option<schema::Step> {
        if self.shown.is_denied(access) {
            return None;
        }
        let children = children_schema(&self.components, access)?;
        Some(schema::Step {
            key: names::kebab(&self.label),
            label: self.label.clone(),
            description: self.description.clone(),
            icon: self.icon,
            columns: self.columns,
            visibility: self.shown.visibility.clone(),
            children,
        })
    }

    fn restrictions(&self) -> Vec<Restriction<'_>> {
        let own = self.shown.restriction(children_fields(&self.components));
        own.into_iter().chain(children_restrictions(&self.components)).collect()
    }
}

impl<M: 'static> FormComponent<M> for Wizard<dyn FormComponent<M>> {
    fn to_schema(&self) -> schema::Component {
        self.to_schema_for(&FieldAccess::default())
            .unwrap_or_else(|| self.with_children(Vec::new()))
    }

    /// The wizard without the steps that the user's `access` hides. `None` when it hides every step,
    /// or the wizard itself.
    fn to_schema_for(&self, access: &FieldAccess) -> Option<schema::Component> {
        if self.shown.is_denied(access) {
            return None;
        }
        let steps: Vec<_> = self
            .steps
            .iter()
            .enumerate()
            .filter_map(|(index, step)| step.to_schema_for(access).map(|step| (index, step)))
            .collect();
        (!steps.is_empty() || self.steps.is_empty()).then(|| self.with_children(steps))
    }

    fn fields(&self) -> Vec<&Field> {
        self.steps
            .iter()
            .flat_map(|step| children_fields(&step.components))
            .collect()
    }

    fn hide_with(&mut self, layout: &Visibility) {
        self.hide(layout);
    }

    fn entries(&self) -> Vec<&dyn Entry<M>> {
        self.steps
            .iter()
            .flat_map(|step| children_entries(&step.components))
            .collect()
    }

    fn form_actions(&self) -> Vec<&FormActionEntry> {
        self.steps
            .iter()
            .flat_map(|step| children_actions(&step.components))
            .collect()
    }

    fn restrictions(&self) -> Vec<Restriction<'_>> {
        let own = self.shown.restriction(self.fields());
        own.into_iter()
            .chain(self.steps.iter().flat_map(Step::restrictions))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::form::{Form, TextInput, Textarea, Toggle, field};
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
        assert_eq!(wizard["columnStart"], json!({ "default": 2 }));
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
        let step = Step::<dyn FormComponent<Post>>::new("Link your GitHub").schema((Toggle::new(Post::PUBLISHED),));
        let access = FieldAccess::default();
        assert_eq!(step.to_schema_for(&access).unwrap().key, "link-your-git-hub");
        assert_eq!(
            serde_json::to_value(Wizard::<dyn FormComponent<Post>>::new().to_schema()).unwrap(),
            json!({ "component": "Wizard", "children": [] })
        );
    }

    #[test]
    fn a_wizard_takes_its_options_and_each_step_its_columns_and_visibility() {
        let wizard = Wizard::<dyn FormComponent<Post>>::new()
            .skippable_on(Operation::Edit)
            .skippable_on(Operation::Edit)
            .start_on_step(2)
            .submit_label("Publish the post")
            .completed_icon(Icon::CircleCheck)
            .step(Step::new("Write").schema((TextInput::new(Post::TITLE),)))
            .step(
                Step::new("Schedule")
                    .columns(2)
                    .hidden_when(field(Post::PUBLISHED).is_true())
                    .schema((Toggle::new(Post::PUBLISHED),)),
            );
        let schema = serde_json::to_value(wizard.to_schema()).unwrap();
        assert_eq!(schema["skippableOn"], json!(["edit"]));
        assert_eq!(schema["startStep"], json!("schedule"));
        assert_eq!(schema["submitLabel"], json!("Publish the post"));
        assert_eq!(schema["completedIcon"], json!("circle-check"));
        let step = &schema["children"][1];
        assert_eq!(step["columns"], json!({ "default": 1, "md": 2 }));
        assert_eq!(step["hiddenWhen"], json!({ "op": "isTrue", "field": "published" }));
        assert_eq!(
            step["children"][0]["hiddenWhen"],
            json!({ "op": "isTrue", "field": "published" })
        );
        let skippable = Wizard::<dyn FormComponent<Post>>::new().skippable().to_schema();
        assert_eq!(
            serde_json::to_value(skippable).unwrap()["skippableOn"],
            json!(["create", "edit"])
        );
    }
}
