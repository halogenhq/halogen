//! The defaults that a panel gives the fields of its forms.

use serde::{Deserialize, Serialize};

/// The request context's key of the defaults of the panel that serves the request.
const FORM_DEFAULTS: &str = "halogen.form_defaults";

/// The defaults that a panel gives the fields of its forms, which a field's own modifiers override,
/// set with [`Panel::form_defaults`](crate::Panel::form_defaults):
///
/// ```ignore
/// Panel::new(..).form_defaults(FormDefaults::new().without_seconds())
/// ```
///
/// Unless changed, a text field trims its value, a date and time picker shows its seconds, and a
/// field waits for the form's submit to be validated.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct FormDefaults {
    trim: bool,
    seconds: bool,
    live_validation: bool,
}

impl Default for FormDefaults {
    fn default() -> Self {
        Self::new()
    }
}

impl FormDefaults {
    /// The defaults that a panel has unless it sets others.
    pub fn new() -> Self {
        Self {
            trim: true,
            seconds: true,
            live_validation: false,
        }
    }

    /// Keeps the whitespace at the start and end of a text field's value, unless the field's
    /// `trim` trims it.
    pub fn without_trim(mut self) -> Self {
        self.trim = false;
        self
    }

    /// Leaves the seconds out of the date and time pickers, unless a picker's `seconds` shows them.
    pub fn without_seconds(mut self) -> Self {
        self.seconds = false;
        self
    }

    /// Validates each field on the server once the user leaves it after changing it, unless the
    /// field's `without_live_validation` says otherwise, as its `live_validation` does.
    pub fn live_validation(mut self) -> Self {
        self.live_validation = true;
        self
    }

    /// Whether a text field trims its value unless it says otherwise.
    pub(crate) fn is_trimmed(self) -> bool {
        self.trim
    }

    /// Whether a picker shows its seconds unless it says otherwise.
    pub(crate) fn has_seconds(self) -> bool {
        self.seconds
    }

    /// Whether a field validates on the server as the user leaves it unless it says otherwise.
    pub(crate) fn has_live_validation(self) -> bool {
        self.live_validation
    }

    /// Makes these the defaults of the forms that the current request builds.
    pub(crate) fn share(self) {
        laravel::context::add_hidden(FORM_DEFAULTS, self);
    }

    /// The defaults of the panel that serves the current request, or the ones a panel has unless it
    /// sets others, outside a request, such as when the panel boots.
    pub(crate) fn current() -> Self {
        laravel::context::Context::current()
            .and_then(|_| laravel::context::get_hidden(FORM_DEFAULTS))
            .unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_panel_trims_shows_seconds_and_validates_on_submit_unless_it_says_otherwise() {
        let defaults = FormDefaults::new();
        assert!(defaults.is_trimmed() && defaults.has_seconds() && !defaults.has_live_validation());
        let defaults = defaults.without_trim().without_seconds().live_validation();
        assert!(!defaults.is_trimmed() && !defaults.has_seconds() && defaults.has_live_validation());
        assert_eq!(FormDefaults::current(), FormDefaults::new());
    }
}
