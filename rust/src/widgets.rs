use std::marker::PhantomData;

use halogen::widgets::{Context, EmptyState, Stat, StatsOverviewWidget, Widget};
use halogen::{Color, Icon};
use spatie_backup::monitor::BackupDestinationStatus;

use crate::BackupUser;
use crate::destinations::{destinations, id};
use crate::runs::{Outcome, Run, RunState, WHOLE_RUN};

/// The last "Back up now", and the last scheduled run when it failed as a whole.
#[derive(Widget)]
pub struct LastRun<U>(PhantomData<fn() -> U>);

impl<U: BackupUser> Widget for LastRun<U> {
    type User = U;
    type Filters = ();
    type Content = StatsOverviewWidget;

    async fn content(_context: &Context<'_, Self>) -> laravel::Result<StatsOverviewWidget> {
        let run = Run::last().await?;
        let failure = Outcome::of(WHOLE_RUN).await?.failure;
        // A failure of "Back up now" is told by its event first, just before the job ends.
        let told = run
            .as_ref()
            .filter(|run| matches!(run.state, RunState::Failed(_)))
            .map(|run| run.at);
        let mut stats: Vec<_> = run.iter().map(stat).collect();
        if let Some((at, error)) = failure.filter(|(at, _)| told.is_none_or(|told| *at > told)) {
            stats.push(
                Stat::new("Last run", "Failed")
                    .description(format!("{}: {error}", when(at)))
                    .icon(Icon::CircleX)
                    .color(Color::Danger),
            );
        }
        Ok(StatsOverviewWidget::new(stats))
    }
}

fn when(at: laravel::time::Timestamp) -> String {
    at.strftime("%Y-%m-%d %H:%M UTC").to_string()
}

fn stat(run: &Run) -> Stat {
    let (value, icon, color) = match &run.state {
        RunState::Queued => ("Waiting for a worker", Icon::Clock, Color::Info),
        RunState::Running => ("Running", Icon::LoaderCircle, Color::Info),
        RunState::Finished => ("Finished", Icon::CircleCheck, Color::Success),
        RunState::Skipped => ("Skipped: another backup was running", Icon::CircleMinus, Color::Warning),
        RunState::Failed(_) => ("Failed", Icon::CircleX, Color::Danger),
    };
    let told = format!("By {}, {}", run.by, when(run.at));
    let description = match &run.state {
        RunState::Failed(error) => format!("{told}: {error}"),
        _ => told,
    };
    Stat::new("Back up now", value)
        .description(description)
        .icon(icon)
        .color(color)
}

/// A card for each destination that the application monitors, which says what is wrong with it.
#[derive(Widget)]
pub struct DestinationCards<U>(PhantomData<fn() -> U>);

impl<U: BackupUser> Widget for DestinationCards<U> {
    type User = U;
    type Filters = ();
    type Content = StatsOverviewWidget;

    async fn content(_context: &Context<'_, Self>) -> laravel::Result<StatsOverviewWidget> {
        let mut cards = Vec::new();
        for status in destinations().await? {
            let outcome = Outcome::of(&id(&status)).await?;
            cards.push(card(&status, &outcome));
        }
        Ok(StatsOverviewWidget::new(cards).empty_state(
            EmptyState::new("No destination is monitored")
                .description("Name the backup and its disks in monitor_backups.")
                .icon(Icon::DatabaseBackup),
        ))
    }
}

fn card(status: &BackupDestinationStatus, outcome: &Outcome) -> Stat {
    let mut problems: Vec<_> = status
        .failure_messages
        .iter()
        .map(|failure| failure.message.clone())
        .collect();
    if let Some((at, error)) = &outcome.failure {
        problems.push(format!("The run of {} failed: {error}", when(*at)));
    }
    let count = status.backups.count();
    let value = match (status.reachable, count) {
        (false, _) => "Unreachable".to_owned(),
        (true, 1) => "1 backup".to_owned(),
        (true, count) => format!("{count} backups"),
    };
    let label = format!("{} on {}", status.backup_name, status.disk_name);
    let (icon, color) = if problems.is_empty() {
        (Icon::CircleCheck, Color::Success)
    } else {
        (Icon::CircleX, Color::Danger)
    };
    let description = if problems.is_empty() {
        let newest = status
            .backups
            .newest()
            .map(|newest| newest.date.format("%Y-%m-%d %H:%M UTC"));
        let size = status.backups.size() as f64 / (1024.0 * 1024.0);
        newest.map_or_else(String::new, |newest| format!("{size:.1} MB, the last of {newest}"))
    } else {
        problems.join(" ")
    };
    Stat::new(label, value).description(description).icon(icon).color(color)
}
