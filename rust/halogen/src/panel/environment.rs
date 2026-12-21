use std::sync::Arc;

use laravel::config::app::Environment;

use super::Panel;
use crate::i18n::Label;
use crate::panel_id::PanelId;
use crate::schema::{self, names};
use crate::{Color, PanelUser};

pub(crate) type BoxEnvironmentIndicator = Arc<dyn Fn(&Environment) -> Option<EnvironmentIndicator> + Send + Sync>;

/// The mark of the environment that a panel runs in, which a closure of
/// [`Panel::environment_indicator_with`] returns: a badge with its label, and a line of its color along the
/// top of the window.
#[derive(Debug, Clone)]
pub struct EnvironmentIndicator {
    label: Label,
    color: Color,
}

impl EnvironmentIndicator {
    /// An indicator that names the environment `label`: words, or a key of a
    /// [`Catalog`](crate::i18n::Catalog) in the request's locale.
    pub fn new(label: impl Into<Label>) -> Self {
        Self {
            label: label.into(),
            color: Color::Info,
        }
    }

    /// The indicator of `environment`: its name, such as "Staging", in red for production, amber for staging
    /// and blue for any other.
    pub fn of(environment: &Environment) -> Self {
        Self::new(names::headline(environment.as_str())).color(match environment {
            Environment::Production => Color::Danger,
            Environment::Staging => Color::Warning,
            _ => Color::Info,
        })
    }

    /// The color of the badge and of the line, `Color::Info` unless set.
    pub fn color(mut self, color: Color) -> Self {
        self.color = color;
        self
    }

    pub(crate) fn to_schema(&self) -> schema::EnvironmentIndicator {
        schema::EnvironmentIndicator {
            label: self.label.text(),
            color: self.color,
        }
    }
}

impl<U: PanelUser, I: PanelId> Panel<U, I> {
    /// Names the application's environment, `APP_ENV`, on every page: a badge such as "Staging" in the top
    /// bar, and a line of its color along the top of the window. Staging is amber and any other environment
    /// blue. Production shows nothing, which [`environment_indicator_with`](Self::environment_indicator_with)
    /// can change.
    pub fn environment_indicator(self) -> Self {
        self.environment_indicator_with(|environment| {
            (!environment.is_production()).then(|| EnvironmentIndicator::of(environment))
        })
    }

    /// Marks the environments that `indicator` returns an [`EnvironmentIndicator`] for, production
    /// included, with its label and color:
    ///
    /// ```ignore
    /// panel.environment_indicator_with(|environment| match environment {
    ///     Environment::Local => None,
    ///     Environment::Production => Some(EnvironmentIndicator::new("Live").color(Color::Danger)),
    ///     _ => Some(EnvironmentIndicator::of(environment)),
    /// })
    /// ```
    pub fn environment_indicator_with(
        mut self,
        indicator: impl Fn(&Environment) -> Option<EnvironmentIndicator> + Send + Sync + 'static,
    ) -> Self {
        self.checks.sets("environment_indicator");
        self.layout.environment_indicator = Some(Arc::new(indicator));
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::panel::any_user;
    use crate::panel::tests::User;

    #[test]
    fn a_panel_marks_every_environment_but_production() {
        let panel: Panel<User> = Panel::new(any_user::<User>).environment_indicator();
        let indicator = panel.layout.environment_indicator.as_ref().unwrap();
        assert!(indicator(&Environment::Production).is_none());
        assert_eq!(indicator(&Environment::Staging).unwrap().to_schema().label, "Staging");
    }

    #[test]
    fn an_environment_has_its_name_and_its_color() {
        for (name, label, color) in [
            ("local", "Local", Color::Info),
            ("testing", "Testing", Color::Info),
            ("staging", "Staging", Color::Warning),
            ("production", "Production", Color::Danger),
            ("pre-release", "Pre Release", Color::Info),
        ] {
            let shown = EnvironmentIndicator::of(&name.parse().unwrap()).to_schema();
            let label = label.into();
            assert_eq!(shown, schema::EnvironmentIndicator { label, color }, "{name}");
        }
    }
}
