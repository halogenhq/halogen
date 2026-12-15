use super::definition::Words;
use crate::i18n::Label;
use crate::schema::{self, ActionSize, ActionView, ContainerSize, IconPosition};
use crate::{Badge, Color, Icon};

/// How an action's or a group's trigger shows: its label, icon and color, as a button, a link, an
/// icon or a badge, its tooltip, and the style of a panel's own triggers ([`trigger_style_methods`]).
#[derive(Default)]
pub(crate) struct Trigger {
    pub(crate) label: Option<Label>,
    pub(crate) icon: Option<Icon>,
    pub(crate) color: Option<Color>,
    pub(crate) view: Option<ActionView>,
    pub(crate) tooltip: Option<Label>,
    pub(crate) outlined: bool,
    pub(crate) size: Option<ActionSize>,
    pub(crate) icon_position: Option<IconPosition>,
    pub(crate) labeled_from: Option<ContainerSize>,
    pub(crate) badge: Option<Badge>,
}

impl Trigger {
    /// Sets the trigger's keys of an action's schema, with `label` as its label.
    pub(crate) fn apply(&self, action: &mut schema::Action, label: String) {
        action.label = label;
        action.icon = self.icon;
        action.color = self.color;
        action.view = self.view;
        action.tooltip = self.tooltip.as_ref().map(Label::text);
        action.outlined = self.outlined;
        action.size = self.size;
        action.icon_position = self.icon_position;
        action.labeled_from = self.labeled_from;
        action.badge = self.badge.clone().map(Badge::into_schema);
    }

    /// The trigger's label and tooltip, which each request words in its locale.
    pub(crate) fn words(&self) -> Words {
        Words {
            label: self.label.clone(),
            tooltip: self.tooltip.clone(),
            ..Words::default()
        }
    }

    /// The schema of a group whose trigger this is, with no actions yet.
    pub(crate) fn to_group(&self) -> schema::ActionGroup {
        schema::ActionGroup {
            label: self.label.as_ref().map(Label::text),
            icon: self.icon,
            color: self.color,
            view: self.view,
            tooltip: self.tooltip.as_ref().map(Label::text),
            outlined: self.outlined,
            size: self.size,
            icon_position: self.icon_position,
            labeled_from: self.labeled_from,
            badge: self.badge.clone().map(Badge::into_schema),
            ..schema::ActionGroup::default()
        }
    }
}

/// The builder methods of a trigger, on a builder whose `trigger` field holds it.
macro_rules! trigger_methods {
    () => {
        /// The trigger's label, which names it for assistive technology when it shows only its
        /// icon.
        pub fn label(mut self, label: impl Into<$crate::i18n::Label>) -> Self {
            self.trigger.label = Some(label.into());
            self
        }

        /// The trigger's icon, before its label or in its place.
        pub fn icon(mut self, icon: $crate::Icon) -> Self {
            self.trigger.icon = Some(icon);
            self
        }

        /// The trigger's color, through the panel's tokens: a button is filled with it, or outlined
        /// in it when the trigger is `outlined`, a link and an icon take it as their text's, and a
        /// badge as its tint.
        pub fn color(mut self, color: $crate::Color) -> Self {
            self.trigger.color = Some(color);
            self
        }

        /// Shows the trigger as a button, as a page's header shows its actions.
        pub fn button(mut self) -> Self {
            self.trigger.view = Some($crate::schema::ActionView::Button);
            self
        }

        /// Shows the trigger as a link, as a table's rows show their actions.
        pub fn link(mut self) -> Self {
            self.trigger.view = Some($crate::schema::ActionView::Link);
            self
        }

        /// Shows only the trigger's icon. Its label still names it, for assistive technology, and
        /// shows as its tooltip unless [`tooltip`](Self::tooltip) sets another.
        pub fn icon_button(mut self) -> Self {
            self.trigger.view = Some($crate::schema::ActionView::IconButton);
            self
        }

        /// The text that shows when the pointer or the focus rests on the trigger, words or a
        /// catalog's key.
        pub fn tooltip(mut self, tooltip: impl Into<$crate::i18n::Label>) -> Self {
            self.trigger.tooltip = Some(tooltip.into());
            self
        }
    };
}

/// The builder methods that style a trigger of the panel's own pages, beside [`trigger_methods`].
macro_rules! trigger_style_methods {
    () => {
        /// Shows the trigger as a badge, tinted with its color, as a status that the user can act on.
        pub fn badge(mut self) -> Self {
            self.trigger.view = Some($crate::schema::ActionView::Badge);
            self
        }

        /// Shows a button's color as an outline on the card, rather than filled, which makes it less
        /// prominent than a filled one beside it.
        pub fn outlined(mut self) -> Self {
            self.trigger.outlined = true;
            self
        }

        /// The trigger's size, which defaults to [`ActionSize::Small`](crate::schema::ActionSize),
        /// the size of a table row's controls.
        pub fn size(mut self, size: $crate::schema::ActionSize) -> Self {
            self.trigger.size = Some(size);
            self
        }

        /// Where the trigger's icon sits beside its label, which defaults to before it.
        pub fn icon_position(mut self, position: $crate::schema::IconPosition) -> Self {
            self.trigger.icon_position = Some(position);
            self
        }

        /// Shows the trigger's label once its container is `size` wide, and only its icon below,
        /// named by the label for assistive technology, as a narrow region has room for.
        pub fn labeled_from(mut self, size: $crate::schema::ContainerSize) -> Self {
            self.trigger.labeled_from = Some(size);
            self
        }

        /// Shows `badge` on the trigger's corner, such as a count.
        pub fn count_badge(mut self, badge: $crate::Badge) -> Self {
            self.trigger.badge = Some(badge);
            self
        }
    };
}

pub(crate) use {trigger_methods, trigger_style_methods};
