use std::marker::PhantomData;

use halogen::i18n::Catalog;
use halogen::widgets::{Context, EmptyState, Stat, StatsOverviewWidget, Widget};
use halogen::{Color, Icon, Page, PanelId};
use spatie_health::{CheckResult, Status};

use crate::runs::{latest, problems};
use crate::text::{HealthText, check_label, check_message, check_summary};
use crate::{HealthPage, HealthUser};

/// A card for each check, with its last result and what it found.
#[derive(Widget)]
pub struct HealthChecks<U>(PhantomData<fn() -> U>);

impl<U: HealthUser> Widget for HealthChecks<U> {
    type User = U;
    type Filters = ();
    type Content = StatsOverviewWidget;

    async fn content(_context: &Context<'_, Self>) -> laravel::Result<StatsOverviewWidget> {
        let checks = latest().await?.map(|run| run.check_results).unwrap_or_default();
        Ok(StatsOverviewWidget::new(checks.iter().map(card)).empty_state(
            EmptyState::new(HealthText::NoResults)
                .description(HealthText::NoResultsDescription)
                .icon(Icon::HeartPulse),
        ))
    }
}

fn card(check: &CheckResult) -> Stat {
    let (icon, color) = look(check.status);
    let stat = Stat::new(check_label(check), check_summary(check))
        .icon(icon)
        .color(color);
    match check_message(check) {
        Some(message) => stat.description(message),
        None => stat,
    }
}

fn look(status: Status) -> (Icon, Color) {
    match status {
        Status::Ok => (Icon::CircleCheck, Color::Success),
        Status::Warning => (Icon::TriangleExclamationPoint, Color::Warning),
        Status::Failed | Status::Crashed => (Icon::CircleX, Color::Danger),
        Status::Skipped => (Icon::CircleMinus, Color::Gray),
    }
}

/// How many checks need attention, on the home dashboard of the panel `P`, whose Health page the card
/// opens. A dashboard leaves it out with `widgets.without::<HealthSummary<User>>()`.
#[derive(Widget)]
pub struct HealthSummary<U, P = halogen::Admin>(PhantomData<fn() -> (U, P)>);

impl<U: HealthUser, P: PanelId> Widget for HealthSummary<U, P> {
    type User = U;
    type Filters = ();
    type Content = StatsOverviewWidget;

    async fn content(_context: &Context<'_, Self>) -> laravel::Result<StatsOverviewWidget> {
        let health = HealthText::Health.message();
        let stat = match latest().await? {
            None => Stat::new(health, HealthText::SummaryNoResults.message()),
            Some(run) => {
                let labels: Vec<_> = problems(&run).map(check_label).collect();
                if labels.is_empty() {
                    Stat::new(health, HealthText::SummaryAllPass.message()).color(Color::Success)
                } else {
                    Stat::new(HealthText::SummaryAttention.message(), labels.len())
                        .description(labels.join(", "))
                        .color(Color::Danger)
                }
            }
        };
        Ok(StatsOverviewWidget::new([stat
            .icon(Icon::HeartPulse)
            .url(HealthPage::<U>::url_in::<P>()?)]))
    }
}
