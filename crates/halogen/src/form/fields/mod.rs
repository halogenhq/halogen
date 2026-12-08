//! Form fields, one module per field type.

pub(super) mod builder;
pub(super) mod checkbox;
pub(super) mod checkbox_list;
pub(super) mod code_editor;
pub(super) mod color_picker;
pub(super) mod date_range_picker;
pub(super) mod date_time_picker;
pub(super) mod file_upload;
pub(super) mod hidden;
pub(super) mod key_value;
pub(super) mod markdown_editor;
pub(super) mod one_time_code_input;
pub(super) mod radio;
pub(crate) mod relation;
pub(super) mod repeater;
pub(super) mod repeater_relationship;
pub(crate) mod rich_editor;
pub(super) mod select;
pub(super) mod slider;
pub(super) mod tags_input;
pub(super) mod text_input;
pub(super) mod textarea;
pub(super) mod time_picker;
pub(super) mod toggle;
pub(super) mod toggle_buttons;
pub(super) mod tree_select;

/// Gives a field whose input has a box, as a text input's has, the actions before and after its
/// input, as [`field!`](super::field::field) gives every field its hint's.
macro_rules! affix_actions {
    ($ty:ident $(<$($v:ident),+>)?) => {
        impl<M $($(, $v)+)?> $ty<M $($(, $v)+)?> {
            /// Shows the form action `A` before the input, inside its box (see
            /// [`FormAction`](crate::action::FormAction)). It shows while the field does.
            pub fn prefix_action<A>(mut self) -> Self
            where
                A: $crate::action::FormAction<M>,
                M: Send + Sync + 'static,
            {
                let action = $crate::macro_support::FormActionEntry::server::<A, M>(Some(self.field.name()));
                self.field.add_action($crate::form::field::ActionPlace::Prefix, action);
                self
            }

            /// Shows the form action `A` after the input, inside its box, as in
            /// `TextInput::new(User::api_token).suffix_action::<RegenerateApiToken>()`.
            pub fn suffix_action<A>(mut self) -> Self
            where
                A: $crate::action::FormAction<M>,
                M: Send + Sync + 'static,
            {
                let action = $crate::macro_support::FormActionEntry::server::<A, M>(Some(self.field.name()));
                self.field.add_action($crate::form::field::ActionPlace::Suffix, action);
                self
            }

            /// Shows `action`, which the browser runs alone, before the input (see
            /// [`ClientAction`](crate::action::ClientAction)).
            pub fn prefix_client_action(mut self, action: $crate::action::ClientAction<M>) -> Self {
                let action = $crate::macro_support::FormActionEntry::client(&action);
                self.field.add_action($crate::form::field::ActionPlace::Prefix, action);
                self
            }

            /// Shows `action`, which the browser runs alone, after the input, as in
            /// `suffix_client_action(ClientAction::copy("Copy", User::api_token))`.
            pub fn suffix_client_action(mut self, action: $crate::action::ClientAction<M>) -> Self {
                let action = $crate::macro_support::FormActionEntry::client(&action);
                self.field.add_action($crate::form::field::ActionPlace::Suffix, action);
                self
            }
        }
    };
}

pub(crate) use affix_actions;
