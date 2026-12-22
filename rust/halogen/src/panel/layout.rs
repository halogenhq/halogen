use super::Panel;
use super::environment::BoxEnvironmentIndicator;
use crate::PanelUser;
use crate::form::FormDefaults;
use crate::panel_id::PanelId;
use crate::schema::{Density, Width};

#[derive(Clone, Default)]
pub(crate) struct Layout {
    pub(crate) density: Option<Density>,
    pub(crate) environment_indicator: Option<BoxEnvironmentIndicator>,
    pub(crate) form_defaults: FormDefaults,
    pub(crate) max_content_width: Option<Width>,
    pub(crate) simple_page_max_content_width: Option<Width>,
    pub(crate) without_unsaved_changes_alerts: bool,
}

impl<U: PanelUser, I: PanelId> Panel<U, I> {
    /// Leaves a form with unsaved changes without asking first. Unless set, the panel asks before a visit to
    /// another page, before the tab closes or reloads and before a modal closes.
    pub fn without_unsaved_changes_alerts(mut self) -> Self {
        self.layout.without_unsaved_changes_alerts = true;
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
