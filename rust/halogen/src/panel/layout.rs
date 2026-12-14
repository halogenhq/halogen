//! The panel's layout: its density, the widths of its pages, its forms' defaults and the alert on
//! leaving unsaved changes.

use laravel::auth::Authenticatable;
use serde::Serialize;

use super::Panel;
use crate::form::FormDefaults;
use crate::panel_id::PanelId;
use crate::schema::{Density, Width};

#[derive(Clone, Copy, Default)]
pub(crate) struct Layout {
    /// How much room the controls, rows and sections take, or else a theme preset's
    /// ([`AnyPanel::applied_density`](super::AnyPanel::applied_density)).
    pub(crate) density: Option<Density>,
    pub(crate) form_defaults: FormDefaults,
    pub(crate) max_content_width: Option<Width>,
    /// How wide the login pages' content is at most.
    pub(crate) simple_page_max_content_width: Option<Width>,
    pub(crate) unsaved_changes_alerts: bool,
}

impl<U: Authenticatable + Serialize, I: PanelId> Panel<U, I> {
    /// Asks before leaving a form with unsaved changes, for a visit to another page as for closing
    /// or reloading the tab.
    pub fn unsaved_changes_alerts(mut self) -> Self {
        self.layout.unsaved_changes_alerts = true;
        self
    }

    /// Sets how much room the panel's controls, rows and sections take: [`Density::Comfortable`]
    /// unless set or a [`theme_preset`](Self::theme_preset) sets another, or [`Density::Compact`] for a
    /// team that works through long lists and forms, which then show more at once. On a touch screen
    /// every control keeps a hit area of at least 44px whatever the density.
    pub fn density(mut self, density: Density) -> Self {
        self.checks.sets("density");
        self.layout.density = Some(density);
        self
    }

    /// Sets the defaults of the fields of the panel's forms, which a field's own modifiers override,
    /// as in `form_defaults(FormDefaults::new().without_seconds())` for pickers without seconds.
    pub fn form_defaults(mut self, defaults: FormDefaults) -> Self {
        self.checks.sets("form_defaults");
        self.layout.form_defaults = defaults;
        self
    }

    /// How wide the pages' content is at most, as in `max_content_width(Width::Full)` for no bound.
    /// It defaults to 80rem, 1280 px ([`Width::SevenExtraLarge`]): on a wider screen the content keeps
    /// to the middle, while the top bar spans the window. A resource sets its own with
    /// `#[halogen::resource(max_content_width = Width::Full)]`, a schema page with the same argument
    /// of `#[halogen::page]`, and a custom page with
    /// [`CustomPage::MAX_CONTENT_WIDTH`](crate::custom::CustomPage::MAX_CONTENT_WIDTH).
    pub fn max_content_width(mut self, width: Width) -> Self {
        self.checks.sets("max_content_width");
        self.layout.max_content_width = Some(width);
        self
    }

    /// How wide the login pages' content is at most: the login, the password reset and the email
    /// verification prompt. It defaults to 24rem ([`Width::Small`]).
    pub fn simple_page_max_content_width(mut self, width: Width) -> Self {
        self.checks.sets("simple_page_max_content_width");
        self.layout.simple_page_max_content_width = Some(width);
        self
    }
}
