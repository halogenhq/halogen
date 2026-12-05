use crate::i18n::Label;
use crate::schema::ActionView;
use crate::{Color, Icon};

/// How an action's or a group's trigger shows: its label, icon and color, as a button, a link or an
/// icon, and its tooltip.
#[derive(Default)]
pub(crate) struct Trigger {
    pub(crate) label: Option<Label>,
    pub(crate) icon: Option<Icon>,
    pub(crate) color: Option<Color>,
    pub(crate) view: Option<ActionView>,
    pub(crate) tooltip: Option<String>,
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

        /// The trigger's color.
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

        /// The text that shows when the pointer or the focus rests on the trigger.
        pub fn tooltip(mut self, tooltip: impl Into<String>) -> Self {
            self.trigger.tooltip = Some(tooltip.into());
            self
        }
    };
}

pub(crate) use trigger_methods;
