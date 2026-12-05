use super::trigger::{Trigger, trigger_methods};
use super::{Action, Definition, RecordAction, UrlAction, assert_new};
use crate::resource::ModelResource;
use crate::schema;

/// Record actions shown together in one dropdown menu, such as the row's "…" menu, whose trigger is
/// an icon button unless [`button`](Self::button) or [`link`](Self::link) shows it otherwise.
///
/// ```ignore
/// actions.add::<Publish>().group(ActionGroup::new().add::<ChangeAuthor>().add_url(UrlAction::new("View on blog")..))
/// ```
pub struct ActionGroup<R: ModelResource> {
    trigger: Trigger,
    pub(super) actions: Vec<RecordAction<R>>,
}

impl<R: ModelResource> ActionGroup<R> {
    /// A group with no actions.
    pub fn new() -> Self {
        Self {
            trigger: Trigger::default(),
            actions: Vec::new(),
        }
    }

    trigger_methods!();

    /// Adds the action `A` to the menu.
    ///
    /// # Panics
    ///
    /// As [`Actions::add`](super::Actions::add) does.
    pub fn add<A: Action<R>>(self) -> Self {
        self.add_with::<A>(|definition| definition)
    }

    /// Adds the action `A` to the menu, with its definition as `configure` changes it.
    ///
    /// # Panics
    ///
    /// As [`Actions::add_with`](super::Actions::add_with) does.
    pub fn add_with<A: Action<R>>(mut self, configure: impl FnOnce(Definition<A, R>) -> Definition<A, R>) -> Self {
        assert_new(self.actions.iter().map(RecordAction::name), A::NAME);
        self.actions.push(RecordAction::new::<A>(configure));
        self
    }

    /// Adds the URL action `action` to the menu.
    ///
    /// # Panics
    ///
    /// As [`Actions::add_url`](super::Actions::add_url) does.
    pub fn add_url(mut self, action: UrlAction<R::Model>) -> Self {
        assert_new(self.actions.iter().map(RecordAction::name), &action.name);
        self.actions.push(RecordAction::from_url(action));
        self
    }

    pub(super) fn to_schema(&self) -> schema::ActionGroup {
        schema::ActionGroup {
            group: self.actions.iter().map(|action| action.schema.clone()).collect(),
            label: self.trigger.label.as_ref().map(crate::i18n::Label::text),
            icon: self.trigger.icon,
            color: self.trigger.color,
            view: self.trigger.view,
            tooltip: self.trigger.tooltip.clone(),
        }
    }
}

impl<R: ModelResource> Default for ActionGroup<R> {
    fn default() -> Self {
        Self::new()
    }
}
