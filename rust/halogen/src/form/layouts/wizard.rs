use std::collections::BTreeSet;

use super::{
    Layout, LayoutChild, LayoutChildSpec, Shown, children_actions, children_entries, children_fields,
    children_restrictions, children_schema, children_steps, children_visibilities, hide_children, lock_children,
    visibility,
};
use crate::action::form_action::FormActionEntry;
use crate::entries::EntrySpec;
use crate::form::state::{Reach, StateHook, StateUpdated};
use crate::form::{Field, FieldAccess, FormComponent, FormComponentSpec, IntoComponents, Lock, Operation, Restriction};
use crate::i18n::Label;
use crate::schema::{self, ColumnSpan, Icon, Responsive, Visibility, names};

/// A form filled in one step at a time, which submits on its last step.
///
/// "Next" opens the next step only once the server has validated the step's fields against the
/// form's rules, over the Precognition protocol on the form's own `store` or `update` route (D29):
/// the request is authorized as a save is, and writes nothing, and a step's
/// [`after_validation`](Step::after_validation) runs once it passes. The page keeps the open step in the
/// `step` query string, by its label's key, the label in kebab case by the contract's naming rule,
/// and a save whose errors are on an earlier step goes back to it. On the View page every step opens
/// from the list of steps.
///
/// ```ignore
/// Wizard::new()
///     .skippable_on(Operation::Edit)
///     .submit_label("Schedule the issue")
///     .step(Step::new("Account").schema([TextInput::new(User::email).email().required()]))
///     .step(Step::new("Profile").schema([TextInput::new(User::name).required()]))
/// ```
///
/// It holds its steps' components as boxed `C`s: [`dyn FormComponent<M>`](crate::form::FormComponent) in a
/// `Form<M>`, which Rust infers from the form, so that another kind of schema can reuse it with its
/// own trait.
pub struct Wizard<C: LayoutChild + ?Sized> {
    spec: WizardSpec<C::Spec>,
}

pub(super) struct WizardSpec<C: LayoutChildSpec + ?Sized> {
    skippable_on: Vec<Operation>,
    start_on_step: Option<usize>,
    submit_label: Option<Label>,
    completed_icon: Option<Icon>,
    column_span: Responsive<ColumnSpan>,
    column_start: Responsive<u8>,
    column_order: Responsive<i16>,
    shown: Shown,
    steps: Vec<StepSpec<C>>,
}

impl<C: LayoutChild + ?Sized> std::fmt::Debug for Wizard<C> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Wizard")
            .field("start_on_step", &self.spec.start_on_step)
            .field("submit_label", &self.spec.submit_label)
            .finish_non_exhaustive()
    }
}

impl<C: LayoutChild + ?Sized> Wizard<C> {
    /// A wizard with no steps.
    pub fn new() -> Self {
        Self {
            spec: WizardSpec {
                skippable_on: Vec::new(),
                start_on_step: None,
                submit_label: None,
                completed_icon: None,
                column_span: Responsive::default(),
                column_start: Responsive::default(),
                column_order: Responsive::default(),
                shown: Shown::default(),
                steps: Vec::new(),
            },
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
        if !self.spec.skippable_on.contains(&operation) {
            self.spec.skippable_on.push(operation);
        }
        self
    }

    /// Opens the step at `position`, counted from one, when the URL names none, as in
    /// `start_on_step(2)` for the second. It opens the first otherwise, and when no step is at
    /// `position` or the user may not see it.
    pub fn start_on_step(mut self, position: usize) -> Self {
        self.spec.start_on_step = Some(position);
        self
    }

    /// Writes `label` on the button that submits the form on the last step, rather than the page's
    /// own, as in "Schedule the issue".
    pub fn submit_label(mut self, label: impl Into<Label>) -> Self {
        self.spec.submit_label = Some(label.into());
        self
    }

    /// Shows `icon` on each step that the user has completed, rather than a check.
    pub fn completed_icon(mut self, icon: Icon) -> Self {
        self.spec.completed_icon = Some(icon);
        self
    }

    /// Sets how many of its parent's grid columns the wizard spans: a number at every
    /// container size, or [`Responsive`] of numbers or `ColumnSpan`s.
    pub fn column_span(mut self, span: impl Into<Responsive<ColumnSpan>>) -> Self {
        self.spec.column_span = span.into();
        self
    }

    /// Spans every column of its parent's grid, on every screen.
    pub fn column_span_full(mut self) -> Self {
        self.spec.column_span = Responsive::all(ColumnSpan::Full);
        self
    }

    /// Starts the wizard at a column of its parent's grid: a number at every container size,
    /// or [`Responsive`] of them.
    pub fn column_start(mut self, start: impl Into<Responsive<u8>>) -> Self {
        self.spec.column_start = start.into().map(|n| n.max(1));
        self
    }

    /// Places it in its grid's order at every size, before the components without one below zero and
    /// after them above it, or at each size of a [`Responsive`](crate::schema::Responsive), as in
    /// `column_order(Responsive::new(-1).from(ContainerSize::Xl2, 0))`.
    pub fn column_order(mut self, order: impl Into<Responsive<i16>>) -> Self {
        self.spec.column_order = order.into();
        self
    }
}

impl<C: LayoutChild + ?Sized> Wizard<C> {
    /// Adds a step after the ones the wizard already has.
    pub fn step(mut self, mut step: Step<C>) -> Self {
        step.spec.hide_children(&self.spec.shown.visibility);
        step.spec.lock_children(&self.spec.shown.lock);
        self.spec.steps.push(step.spec);
        self
    }
}

impl<C: LayoutChildSpec + ?Sized> Layout for WizardSpec<C> {
    fn shown(&mut self) -> &mut Shown {
        &mut self.shown
    }

    fn hide_children(&mut self, layout: &Visibility) {
        for step in &mut self.steps {
            step.hide_children(layout);
        }
    }

    fn lock_children(&mut self, layout: &Lock) {
        for step in &mut self.steps {
            step.lock_children(layout);
        }
    }
}

visibility!(Wizard, "wizard");

impl<C: LayoutChildSpec + ?Sized> WizardSpec<C> {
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
            submit_label: self.submit_label.as_ref().map(Label::text),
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

impl<C: LayoutChild + ?Sized> Default for Wizard<C> {
    fn default() -> Self {
        Self::new()
    }
}

/// One step of a [`Wizard`], whose components are laid out in the form's columns unless it sets
/// its own. A step that its expressions hide is skipped.
pub struct Step<C: LayoutChild + ?Sized> {
    spec: StepSpec<C::Spec>,
}

/// What the wizard reads of a [`Step`].
pub struct StepSpec<C: LayoutChildSpec + ?Sized = dyn FormComponentSpec> {
    label: Label,
    // The label in `en`, which keys it in the query string.
    name: String,
    description: Option<Label>,
    icon: Option<Icon>,
    columns: Responsive<u8>,
    shown: Shown,
    components: Vec<Box<C>>,
    after_validation: Option<StateHook>,
}

impl<C: LayoutChildSpec + ?Sized> std::fmt::Debug for StepSpec<C> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("StepSpec")
            .field("label", &self.label)
            .field("description", &self.description)
            .finish_non_exhaustive()
    }
}

impl<C: LayoutChild + ?Sized> std::fmt::Debug for Step<C> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_tuple("Step").field(&self.spec).finish()
    }
}

impl<C: LayoutChild + ?Sized> Step<C> {
    /// A step labelled `label`, which reads in the request's locale. Its
    /// key in the `step` query string is the label in `en` in kebab case, as `Event details` is
    /// `event-details`.
    pub fn new(label: impl Into<Label>) -> Self {
        let label = label.into();
        Self {
            spec: StepSpec {
                name: label.english(),
                label,
                description: None,
                icon: None,
                columns: Responsive::default(),
                shown: Shown::default(),
                components: Vec::new(),
                after_validation: None,
            },
        }
    }

    /// Shows `description` below the label.
    pub fn description(mut self, description: impl Into<Label>) -> Self {
        self.spec.description = Some(description.into());
        self
    }

    /// Shows `icon` in place of the step's number.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.spec.icon = Some(icon);
        self
    }

    /// Lays the step's components out in columns of its own: a number, of which the container
    /// shows as many as keep 14rem each, or [`Responsive`] of them, each at least one. Each component
    /// then spans one column unless it sets its `column_span`.
    pub fn columns(mut self, columns: impl Into<crate::schema::Columns>) -> Self {
        self.spec.columns = columns.into().into_responsive();
        self
    }
}

impl<C: LayoutChild + ?Sized> Step<C> {
    /// Adds components after the ones the step already has, as [`Form::components`](crate::form::Form::components) does.
    pub fn schema(mut self, components: impl IntoComponents<C>) -> Self {
        let mut components = components.into_components();
        self.spec.shown.cover(&mut components);
        self.spec.components.extend(components);
        self
    }
}

impl<C: LayoutChildSpec + ?Sized> Layout for StepSpec<C> {
    fn shown(&mut self) -> &mut Shown {
        &mut self.shown
    }

    fn hide_children(&mut self, layout: &Visibility) {
        hide_children(&mut self.components, layout);
    }

    fn lock_children(&mut self, layout: &Lock) {
        lock_children(&mut self.components, layout);
    }
}

visibility!(Step, "step");

impl<M: 'static> Step<dyn FormComponent<M>> {
    /// Runs `hook` on the server once "Next" finds the step's fields valid, before the wizard opens
    /// the next step, with the step's values as they validated and the user, without writing the
    /// record. `hook` fails the step with an
    /// [`InvalidInput`](laravel::validation::InvalidInput) on its fields, which the step shows as it
    /// shows their rules' errors, or sets the values of the next steps' fields and changes how the
    /// page shows them (see [`FormState`](crate::form::FormState)), which the page takes before it
    /// opens the next step.
    ///
    /// ```ignore
    /// Step::new("Venue")
    ///     .schema([Select::relationship(Meetup::venue_id, Venue::name).required()])
    ///     .after_validation(async |state: &mut FormState<Meetup>, _: &User| {
    ///         if let Some(venue) = state.get(Meetup::venue_id).flatten() {
    ///             let venue = Venue::find_or_fail(venue).await?;
    ///             state.set(Meetup::capacity, venue.capacity);
    ///         }
    ///         Ok(())
    ///     })
    /// ```
    ///
    /// It runs on the Precognition request that validates exactly the step's fields that the page
    /// shows the user, which "Next" sends: a step of one field that validates as the user leaves it
    /// runs it then too. `hook` sets only the fields that the user may change, and the save
    /// validates every field again. The create and edit forms of a resource and of a relation manager, an
    /// action's modal and the form of a page that submits run it: the panel refuses to boot with it
    /// anywhere else. A user of another type than `hook` takes is a server error.
    pub fn after_validation<U, F>(mut self, hook: F) -> Self
    where
        U: Send + Sync + 'static,
        F: for<'s> StateUpdated<'s, M, U> + Send + Sync + 'static,
    {
        let owner = format!("the step `{}`'s `after_validation`", self.spec.name);
        self.spec.after_validation = Some(StateHook::new(owner, hook));
        self
    }
}

impl StepSpec {
    fn restrictions(&self) -> Vec<Restriction<'_>> {
        let own = self
            .shown
            .restriction(children_fields(&self.components), children_entries(&self.components));
        own.into_iter().chain(children_restrictions(&self.components)).collect()
    }

    fn to_schema_for(&self, access: &FieldAccess) -> Option<schema::Step> {
        if self.shown.is_denied(access) {
            return None;
        }
        let children = children_schema(&self.components, access)?;
        Some(schema::Step {
            key: names::kebab(&self.name),
            label: self.label.text(),
            description: self.description.as_ref().map(Label::text),
            icon: self.icon,
            columns: self.columns,
            visibility: self.shown.visibility.clone(),
            children,
        })
    }

    pub(crate) fn is_validated_by(&self, reach: &Reach<'_>, only: &[String]) -> bool {
        let shown: BTreeSet<&str> = children_fields(&self.components)
            .into_iter()
            .map(Field::name)
            .filter(|name| reach.is_shown(name))
            .collect();
        !shown.is_empty() && shown == only.iter().map(String::as_str).collect()
    }

    pub(crate) fn label(&self) -> &str {
        &self.name
    }

    pub(crate) fn after_validation_hook(&self) -> Option<&StateHook> {
        self.after_validation.as_ref()
    }
}

impl<M: 'static> FormComponent<M> for Wizard<dyn FormComponent<M>> {
    fn into_spec(self: Box<Self>) -> Box<dyn FormComponentSpec> {
        Box::new(self.spec)
    }
}

impl FormComponentSpec for WizardSpec<dyn FormComponentSpec> {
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

    fn lock_with(&mut self, layout: &Lock) {
        self.lock(layout);
    }

    fn entries(&self) -> Vec<&dyn EntrySpec> {
        self.steps
            .iter()
            .flat_map(|step| children_entries(&step.components))
            .collect()
    }

    fn visibilities(&self) -> Vec<&Visibility> {
        let steps = self.steps.iter().flat_map(|step| {
            let own = &step.shown.visibility;
            [own].into_iter().chain(children_visibilities(&step.components))
        });
        [&self.shown.visibility].into_iter().chain(steps).collect()
    }

    fn form_actions(&self) -> Vec<&FormActionEntry> {
        self.steps
            .iter()
            .flat_map(|step| children_actions(&step.components))
            .collect()
    }

    fn restrictions(&self) -> Vec<Restriction<'_>> {
        let own = self.shown.restriction(self.fields(), self.entries());
        own.into_iter()
            .chain(self.steps.iter().flat_map(StepSpec::restrictions))
            .collect()
    }

    fn steps(&self) -> Vec<&StepSpec> {
        self.steps
            .iter()
            .flat_map(|step| std::iter::once(step).chain(children_steps(&step.components)))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::form::{FieldAccess, Form, FormState, Section, TextInput, Textarea, Toggle, field};
    use crate::model_column::fixtures::Post;

    async fn note(_: &mut FormState<Post>, _: &()) -> laravel::Result<()> {
        Ok(())
    }

    #[test]
    fn a_form_finds_its_steps_inside_layouts_and_the_one_a_request_validates() {
        let form = Form::<Post>::new().components((Section::new("Post").schema((Wizard::new()
            .step(
                Step::new("Write")
                    .schema((
                        TextInput::new(Post::TITLE),
                        TextInput::new(Post::BODY).hidden_on(Operation::Edit),
                    ))
                    .after_validation(note),
            )
            .step(Step::new("Publish").schema((Toggle::new(Post::PUBLISHED),))),)),));
        assert_eq!(
            form.spec.steps().map(StepSpec::label).collect::<Vec<_>>(),
            ["Write", "Publish"]
        );

        let fields: Vec<&Field> = form.fields().collect();
        let access = FieldAccess::default();
        let only = |names: &[&str]| names.iter().map(|name| (*name).to_owned()).collect::<Vec<_>>();
        let validated = |operation, names: &[&str]| {
            let reach = Reach::new(&fields, &access, operation);
            form.spec
                .steps()
                .filter(|step| step.is_validated_by(&reach, &only(names)))
                .map(StepSpec::label)
                .collect::<Vec<_>>()
        };
        assert_eq!(validated(Operation::Create, &["title", "body"]), ["Write"]);
        assert_eq!(validated(Operation::Edit, &["title"]), ["Write"]);
        assert!(validated(Operation::Create, &["title"]).is_empty());
        assert_eq!(validated(Operation::Edit, &["published"]), ["Publish"]);
        assert!(form.spec.steps().next().unwrap().after_validation_hook().is_some());
    }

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
        assert_eq!(form.spec.writable(Operation::Create), ["title", "body", "published"]);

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
        assert_eq!(step.spec.to_schema_for(&access).unwrap().key, "link-your-git-hub");
        assert_eq!(
            serde_json::to_value(Wizard::<dyn FormComponent<Post>>::new().spec.to_schema()).unwrap(),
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
        let schema = serde_json::to_value(wizard.spec.to_schema()).unwrap();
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
        let skippable = Wizard::<dyn FormComponent<Post>>::new().skippable().spec.to_schema();
        assert_eq!(
            serde_json::to_value(skippable).unwrap()["skippableOn"],
            json!(["create", "edit"])
        );
    }
}
