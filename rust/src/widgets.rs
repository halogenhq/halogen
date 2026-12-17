use std::marker::PhantomData;

use halogen::i18n::Catalog;
use halogen::widgets::{Context, EmptyState, Formatted, Stat, StatsOverviewWidget, Widget};
use halogen::{Color, Icon};
use laravel::time::Timestamp;
use spatie_backup::monitor::BackupDestinationStatus;

use crate::destinations::{destinations, id};
use crate::runs::{Outcome, Run, RunState, WHOLE_RUN};
use crate::{BackupText, BackupUser};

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
                Stat::new(BackupText::ScheduledRun.message(), BackupText::RunFailed.message())
                    .description(BackupText::ScheduledFailure.message_with(&[("error", &error)]))
                    .description_value("failed", Formatted::since(at))
                    .icon(Icon::CircleX)
                    .color(Color::Danger),
            );
        }
        Ok(StatsOverviewWidget::new(stats))
    }
}

fn stat(run: &Run) -> Stat {
    let (value, icon, color) = match &run.state {
        RunState::Queued => (BackupText::RunWaiting, Icon::Clock, Color::Info),
        RunState::Running => (BackupText::RunRunning, Icon::LoaderCircle, Color::Info),
        RunState::Finished => (BackupText::RunFinished, Icon::CircleCheck, Color::Success),
        RunState::Skipped => (BackupText::RunSkipped, Icon::CircleMinus, Color::Warning),
        RunState::Failed(_) => (BackupText::RunFailed, Icon::CircleX, Color::Danger),
    };
    let description = match &run.state {
        RunState::Failed(error) => BackupText::RunFailedFor.message_with(&[("name", &run.by), ("error", error)]),
        _ => BackupText::RunStartedBy.message_with(&[("name", &run.by)]),
    };
    Stat::new(BackupText::BackUpNow.message(), value.message())
        .description(description)
        .description_value("at", Formatted::since(run.at))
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
            cards.push(card(&status, &outcome)?);
        }
        Ok(StatsOverviewWidget::new(cards).empty_state(
            EmptyState::new(BackupText::NoDestination)
                .description(BackupText::NoDestinationDescription)
                .icon(Icon::DatabaseBackup),
        ))
    }
}

// What is wrong with the destination, then how old its newest archive is and how much room the archives take, which
// the reader's browser writes in their locale and time zone.
fn card(status: &BackupDestinationStatus, outcome: &Outcome) -> laravel::Result<Stat> {
    let mut lines: Vec<_> = status
        .failure_messages
        .iter()
        .map(|failure| problem(status, &failure.check, &failure.message))
        .collect();
    let mut values = Vec::new();
    if let Some((at, error)) = &outcome.failure {
        lines.push(BackupText::RunFailedOnDisk.message_with(&[("error", error)]));
        values.push(("failed", Formatted::since(*at)));
    }
    let healthy = status.is_healthy() && outcome.failure.is_none();
    if let Some(newest) = status.backups.newest() {
        lines.push(BackupText::Usage.message());
        let made_at = Timestamp::from_millisecond(newest.date.timestamp_millis())?;
        values.push(("newest", Formatted::since(made_at)));
        values.push(("size", Formatted::bytes(status.backups.size())));
    }
    let label = BackupText::Destination.message_with(&[("backup", &status.backup_name), ("disk", &status.disk_name)]);
    let card = match (status.reachable, healthy) {
        (true, true) => Stat::new(label, BackupText::Healthy.message())
            .icon(Icon::CircleCheck)
            .color(Color::Success),
        (true, false) => Stat::new(label, BackupText::Unhealthy.message())
            .icon(Icon::CircleX)
            .color(Color::Danger),
        (false, _) => Stat::new(label, BackupText::Unreachable.message())
            .icon(Icon::CircleX)
            .color(Color::Danger),
    };
    if lines.is_empty() {
        return Ok(card);
    }
    Ok(values
        .into_iter()
        .fold(card.description(lines.join(" ")), |card, (name, value)| {
            card.description_value(name, value)
        }))
}

// laravel-backup's own checks in the reader's words, and the application's own checks in theirs.
fn problem(status: &BackupDestinationStatus, check: &str, message: &str) -> String {
    match check {
        "IsReachable" => BackupText::CantRead.message_with(&[("error", &message)]),
        "MaximumAgeInDays" if status.backups.is_empty() => BackupText::NoArchive.message(),
        "MaximumAgeInDays" => BackupText::TooOld.message(),
        "MaximumStorageInMegabytes" => BackupText::TooLarge.message(),
        _ => message.to_owned(),
    }
}
