use std::any::{Any, TypeId};

use laravel::rate_limit::Limit;

use super::modal::{Modal, RecordModal};
use super::trigger::{Trigger, trigger_methods};
use super::url::UrlFn;
use super::{Action, Footer, FooterAction, RecordAction};
use crate::ModelResource;
use crate::form::{Form, FormComponent, IntoComponents, Step, Wizard};
use crate::schema::{self, KeyBinding};

/// A closure that decides something about a record, such as whether it shows the action.
pub(super) type RecordFn<M> = dyn Fn(&M) -> bool + Send + Sync;

/// The input for a record and a user, `None` for a user of another type than the fill's.
pub(super) type AnyUserFill<M, I> = dyn Fn(&M, &dyn Any) -> Option<I> + Send + Sync;

/// The input that an action's modal opens with on a record, for a user of the type that `user` names.
pub(super) struct Fill<M, I> {
    pub(super) user: TypeId,
    pub(super) user_type: &'static str,
    pub(super) fill: Box<AnyUserFill<M, I>>,
}

/// An action of [`extra_footer_action`](ActionDefinition::extra_footer_action), as the [`Footer`]
/// of its resource, which the parent's resource takes back by type.
pub(super) struct FooterEntry {
    pub(super) name: &'static str,
    pub(super) footer: Box<dyn Any + Send + Sync>,
}

/// How an action shows, and on which records of the model `M`. `I` is the action's input, whose
/// fields [`schema`](Self::schema) lays out in the action's modal.
///
/// ```ignore
/// definition
///     .label("Publish")
///     .icon(Icon::Send)
///     .requires_confirmation()
///     .modal_description("Readers see the post at once.")
///     .visible(|post: &Post| !post.published)
/// ```
pub struct ActionDefinition<M, I = ()> {
    trigger: Trigger,
    requires_confirmation: bool,
    pub(super) modal: Modal,
    pub(super) record_modal: RecordModal<M>,
    pub(super) form: Option<Form<I>>,
    has_steps: bool,
    pub(super) fill: Option<Fill<M, I>>,
    pub(super) footers: Vec<FooterEntry>,
    pub(super) visible: Option<Box<RecordFn<M>>>,
    pub(super) disabled: Option<Box<RecordFn<M>>>,
    pub(super) authorization_tooltip: bool,
    deselect_records_after_completion: bool,
    pub(super) in_modal: bool,
    pub(super) rate_limit: Option<Limit>,
    /// The page that a built-in action, such as `EditAction`, opens for a record instead of running.
    pub(super) url: Option<Box<UrlFn<M>>>,
    pub(super) key_bindings: Vec<KeyBinding>,
}

impl<M: 'static, I: 'static> ActionDefinition<M, I> {
    /// The definition that an action's `definition` builds on.
    pub(super) fn new() -> Self {
        Self {
            trigger: Trigger::default(),
            requires_confirmation: false,
            modal: Modal::default(),
            record_modal: RecordModal::default(),
            form: None,
            has_steps: false,
            fill: None,
            footers: Vec::new(),
            visible: None,
            disabled: None,
            authorization_tooltip: false,
            deselect_records_after_completion: false,
            in_modal: false,
            rate_limit: None,
            url: None,
            key_bindings: Vec::new(),
        }
    }

    trigger_methods!();

    /// Asks the user to confirm before the action runs.
    pub fn requires_confirmation(mut self) -> Self {
        self.requires_confirmation = true;
        self
    }

    /// Adds fields to the modal that collects the action's input before it runs, bound to the
    /// input's typed keys, as in `TextInput::new(PublishInput::note)`. Pass a tuple of up to 32 to
    /// mix field types. The input is validated by the fields' rules, as a create form's.
    ///
    /// A relationship select, such as `Select::relationship(ChangeAuthorInput::user_id, User::name)`,
    /// chooses among the records that the resource's form offers on the column of the same name and
    /// title, so that the related resource's query scope and policy bound both alike. The panel
    /// fails to boot when the form has no such select.
    ///
    /// # Panics
    ///
    /// When the modal is a wizard of [`steps`](Self::steps).
    pub fn schema(mut self, components: impl IntoComponents<dyn FormComponent<I>>) -> Self {
        assert!(!self.has_steps, "an action's modal takes either `schema` or `steps`");
        self.form = Some(self.form.take().unwrap_or_default().components(components));
        self
    }

    /// Lays the modal's fields out in `steps`, a wizard that the user goes through one step at a
    /// time: "Next" opens the next step once the server finds the step's fields valid, over the
    /// Precognition protocol on the action's own endpoint, which runs nothing, and the last step
    /// runs the action. The modal keeps the open step to itself, out of the page's URL.
    ///
    /// ```ignore
    /// definition.steps([
    ///     Step::new("Event").schema((TextInput::new(ScheduleMeetupInput::title).required(),)),
    ///     Step::new("Time").schema((DateTimePicker::new(ScheduleMeetupInput::starts_at).required(),)),
    /// ])
    /// ```
    ///
    /// # Panics
    ///
    /// When the modal already has fields of [`schema`](Self::schema), or steps.
    pub fn steps(mut self, steps: impl IntoIterator<Item = Step<dyn FormComponent<I>>>) -> Self {
        assert!(
            self.form.is_none(),
            "an action's modal takes either `schema` or `steps`"
        );
        let wizard = steps.into_iter().fold(Wizard::new(), Wizard::step);
        self.form = Some(Form::new().components((wizard,)));
        self.has_steps = true;
        self
    }

    /// Opens the modal of a record action with the input that `fill` gives for the record and the
    /// user, such as the post's current author, in place of its fields' defaults. The page loads it
    /// when the modal opens, under the run's authorization, without the fields that the user may not
    /// see.
    ///
    /// ```ignore
    /// definition.fill(|post, _: &User| ChangeAuthorInput { user_id: post.user_id })
    /// ```
    ///
    /// The panel fails to boot when `U` isn't the resource's user, or when the action isn't a record
    /// action, since a bulk action has no one record to fill from.
    pub fn fill<U: 'static>(mut self, fill: impl Fn(&M, &U) -> I + Send + Sync + 'static) -> Self {
        self.fill = Some(Fill {
            user: TypeId::of::<U>(),
            user_type: std::any::type_name::<U>(),
            fill: Box::new(move |record, user| user.downcast_ref::<U>().map(|user| fill(record, user))),
        });
        self
    }

    /// Offers the action `A` beside the modal's submit button, such as "Schedule instead" in
    /// Publish's modal. It validates this modal's input first, as a run would, then opens `A`'s
    /// modal over this one, filled from that input by [`FooterAction::fill`]. When `A` runs, both
    /// modals close, since it ran instead; when its modal closes, this one is as the user left it,
    /// with the focus back on `A`'s button.
    ///
    /// `A` runs at its parent's endpoint, as `{action}.{footer}`, under its own `authorize`, and may
    /// offer footer actions of its own.
    ///
    /// # Panics
    ///
    /// When the modal offers an action of the same name already.
    pub fn extra_footer_action<A>(mut self) -> Self
    where
        A: FooterAction<I> + Action<A::Resource>,
        A::Resource: ModelResource<Model = M>,
    {
        assert!(
            self.footers.iter().all(|footer| footer.name != A::NAME),
            "the footer action `{}` is added twice",
            A::NAME,
        );
        let mut action = RecordAction::<A::Resource>::new::<A>(|definition| definition);
        action.schema.has_record_modal = true;
        self.footers.push(FooterEntry {
            name: A::NAME,
            footer: Box::new(Footer::<A::Resource, I> {
                action,
                fill: |record, user, parent| Ok(serde_json::to_value(A::fill(record, user, parent))?),
            }),
        });
        self
    }

    /// Shows the action only on the records for which `visible` is true. A request that runs it on
    /// another record is a `403`.
    pub fn visible(mut self, visible: impl Fn(&M) -> bool + Send + Sync + 'static) -> Self {
        self.visible = Some(Box::new(visible));
        self
    }

    /// Disables the action on the records for which `disabled` is true. A request that runs it on
    /// one is a `403`.
    pub fn disabled(mut self, disabled: impl Fn(&M) -> bool + Send + Sync + 'static) -> Self {
        self.disabled = Some(Box::new(disabled));
        self
    }

    /// Shows the action disabled, with the message of `authorize`'s denial as its tooltip, on the
    /// records that the user may not run it on, instead of hiding it there.
    pub fn authorization_tooltip(mut self) -> Self {
        self.authorization_tooltip = true;
        self
    }

    /// Clears the table's selection once the bulk action has run, as a bulk delete does. The
    /// selection stays by default, so that another bulk action can run on the same records.
    pub fn deselect_records_after_completion(mut self) -> Self {
        self.deselect_records_after_completion = true;
        self
    }

    /// Shows the record's View page in a modal over the current page instead of going to it, for the
    /// built-in `ViewAction`: `actions.add_with::<ViewAction>(|definition| definition.in_modal())`.
    pub fn in_modal(mut self) -> Self {
        self.in_modal = true;
        self
    }

    /// Lets each user run the action `attempts` times a minute, on each record for a record action,
    /// counted by the framework's rate limiter in the default cache store. A run over the limit is a
    /// `429`, with a toast that tells when to try again, and the action doesn't run.
    ///
    /// # Panics
    ///
    /// When `attempts` is zero.
    #[track_caller]
    pub fn rate_limit(mut self, attempts: u32) -> Self {
        self.rate_limit = Some(Limit::per_minute(attempts));
        self
    }

    /// Opens `url`'s page for a record instead of running the action, as the built-in `EditAction`
    /// opens the edit page. A request that runs the action anyway still runs its `handle`.
    pub(super) fn url(mut self, url: impl Fn(&M) -> Option<String> + Send + Sync + 'static) -> Self {
        self.url = Some(Box::new(url));
        self
    }

    /// The action's schema, named `name`, as every record shows it.
    ///
    /// # Panics
    ///
    /// When the definition fills its modal from a record, words it or shows content per record, or
    /// offers footer actions, which only a record action has: a record action takes them out first.
    pub(super) fn to_schema(&self, name: &str) -> schema::Action {
        assert!(
            self.fill.is_none() && !self.record_modal.is_set() && self.footers.is_empty(),
            "the action `{name}` has no one record for `fill`, `content`, `modal_heading_with`, \
             `modal_description_with` or `extra_footer_action`: only a record action has one",
        );
        let mut action = schema::Action {
            name: name.to_owned(),
            label: self
                .trigger
                .label
                .as_ref()
                .map_or_else(|| default_label(name), crate::i18n::Label::text),
            icon: self.trigger.icon,
            color: self.trigger.color,
            view: self.trigger.view,
            tooltip: self.trigger.tooltip.clone(),
            requires_confirmation: self.requires_confirmation,
            schema: self.form.as_ref().map(|form| form.to_schema().components),
            deselect_records_after_completion: self.deselect_records_after_completion,
            in_modal: self.in_modal,
            key_bindings: self.key_bindings.clone(),
            ..schema::Action::default()
        };
        self.modal.apply(&mut action);
        action
    }
}

/// A kebab-case name as a sentence, as Filament labels an action by its name: `publish-selected`
/// is "Publish selected".
fn default_label(name: &str) -> String {
    let words = name.replace('-', " ");
    let mut chars = words.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::{Color, Icon};

    #[test]
    fn the_label_defaults_to_the_name_as_a_sentence() {
        assert_eq!(default_label("publish"), "Publish");
        assert_eq!(default_label("publish-selected"), "Publish selected");
        assert_eq!(default_label(""), "");
    }

    #[test]
    fn an_action_carries_its_label_icon_color_and_confirmation() {
        let definition = ActionDefinition::<(), ()>::new()
            .label("Send it")
            .icon(Icon::Send)
            .color(Color::Success)
            .requires_confirmation();
        assert_eq!(
            serde_json::to_value(definition.to_schema("publish")).unwrap(),
            json!({
                "name": "publish",
                "label": "Send it",
                "icon": "send",
                "color": "success",
                "requiresConfirmation": true,
            })
        );
    }

    #[test]
    #[should_panic(expected = "a rate limit must allow at least one attempt")]
    fn a_rate_limit_allows_an_attempt() {
        let _ = ActionDefinition::<(), ()>::new().rate_limit(0);
    }

    #[test]
    fn an_action_shows_as_a_button_a_link_or_an_icon() {
        let view = |definition: ActionDefinition<()>| serde_json::to_value(definition.to_schema("publish")).unwrap();
        assert_eq!(view(ActionDefinition::new().button())["view"], json!("button"));
        assert_eq!(view(ActionDefinition::new().link())["view"], json!("link"));
        let icon = view(
            ActionDefinition::new()
                .icon(Icon::Send)
                .icon_button()
                .tooltip("Publish now"),
        );
        assert_eq!(icon["view"], json!("iconButton"));
        assert_eq!(icon["label"], json!("Publish"));
        assert_eq!(icon["tooltip"], json!("Publish now"));
    }
}
