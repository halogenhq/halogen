use std::marker::PhantomData;

use super::actions::{Entry, assert_new};
use super::trigger::{Trigger, trigger_methods, trigger_style_methods};
use super::{Action, Definition, RecordAction, UrlAction};
use crate::Width;
use crate::panel::AbilityList;
use crate::resource::ModelResource;
use crate::schema::{self, DropdownPlacement};

/// Record actions shown together in one dropdown menu, such as the row's "…" menu, whose trigger is
/// an icon button unless [`button`](Self::button) or [`link`](Self::link) shows it otherwise. A
/// group added to the group with [`group`](Self::group) is a section of the menu, set apart from
/// the others by a divider, and [`button_group`](Self::button_group) shows the actions as one row of
/// joined buttons instead.
///
/// ```ignore
/// actions.add::<Publish>().group(
///     ActionGroup::new()
///         .add::<ChangeAuthor>()
///         .add_url(UrlAction::new("View on blog")..)
///         .group(ActionGroup::new().add::<EditAction>().add::<DeleteAction>()),
/// )
/// ```
pub struct ActionGroup<R: ModelResource> {
    pub(super) spec: ActionGroupSpec<R::User>,
    resource: PhantomData<fn() -> R>,
}

pub(super) struct ActionGroupSpec<U> {
    trigger: Trigger,
    dropdown_placement: Option<DropdownPlacement>,
    dropdown_width: Option<Width>,
    max_height: Option<u32>,
    button_group: bool,
    entries: Vec<Entry<U>>,
}

impl<R: ModelResource> std::fmt::Debug for ActionGroup<R> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ActionGroup")
            .field("max_height", &self.spec.max_height)
            .field("button_group", &self.spec.button_group)
            .finish_non_exhaustive()
    }
}

impl<R: ModelResource> ActionGroup<R> {
    /// A group with no actions.
    pub fn new() -> Self {
        Self {
            spec: ActionGroupSpec {
                trigger: Trigger::default(),
                dropdown_placement: None,
                dropdown_width: None,
                max_height: None,
                button_group: false,
                entries: Vec::new(),
            },
            resource: PhantomData,
        }
    }

    trigger_methods!(spec.trigger);

    trigger_style_methods!(spec.trigger);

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
        let action = RecordAction::new::<A, R>(configure);
        self.spec.add(Entry::Action(Box::new(action)));
        self
    }

    /// Adds the URL action `action` to the menu.
    ///
    /// # Panics
    ///
    /// As [`Actions::add_url`](super::Actions::add_url) does.
    pub fn add_url(mut self, action: UrlAction<R::Model>) -> Self {
        let action = RecordAction::from_url(action.into_spec());
        self.spec.add(Entry::Action(Box::new(action)));
        self
    }

    /// Adds `section`'s actions to the menu as a section of their own, set apart from the actions
    /// around them by a divider, under its label when it has one. In a
    /// [`button_group`](Self::button_group), `section` is a menu of its own at the end of the row.
    ///
    /// # Panics
    ///
    /// When the group has an action of the same name as one of the section's.
    pub fn group(mut self, section: ActionGroup<R>) -> Self {
        self.spec.add(Entry::Group(Box::new(section.spec)));
        self
    }

    /// Where the menu opens beside its trigger, such as [`DropdownPlacement::TopStart`] for a
    /// trigger at the foot of the page. It opens below the trigger, up to its end, by default.
    pub fn dropdown_placement(mut self, placement: DropdownPlacement) -> Self {
        self.spec.dropdown_placement = Some(placement);
        self
    }

    /// How wide the menu is, which defaults to its longest label.
    pub fn dropdown_width(mut self, width: Width) -> Self {
        self.spec.dropdown_width = Some(width);
        self
    }

    /// How tall the menu grows, in pixels, before it scrolls, which defaults to the room that the
    /// page leaves it.
    pub fn max_height(mut self, pixels: u32) -> Self {
        self.spec.max_height = Some(pixels);
        self
    }

    /// Shows the actions as one row of joined buttons rather than in a menu, as a segmented control
    /// of related actions.
    pub fn button_group(mut self) -> Self {
        self.spec.button_group = true;
        self
    }
}

impl<U: Send + Sync + 'static> ActionGroupSpec<U> {
    pub(super) fn list_abilities<'p>(&'p self, list: &mut AbilityList<'p, U>) {
        for entry in &self.entries {
            entry.list_abilities(list);
        }
    }

    fn add(&mut self, entry: Entry<U>) {
        for id in entry.ids() {
            assert_new("action", self.entries.iter().flat_map(Entry::ids), id);
        }
        self.entries.push(entry);
    }

    pub(super) fn actions(&self) -> Vec<&RecordAction<U>> {
        self.entries.iter().flat_map(Entry::actions).collect()
    }

    pub(super) fn to_schema(&self) -> schema::ActionGroup {
        schema::ActionGroup {
            group: self.entries.iter().map(Entry::to_schema).collect(),
            dropdown_placement: self.dropdown_placement,
            dropdown_width: self.dropdown_width,
            max_height: self.max_height,
            button_group: self.button_group,
            ..self.trigger.to_group()
        }
    }
}

impl<R: ModelResource> Default for ActionGroup<R> {
    fn default() -> Self {
        Self::new()
    }
}
