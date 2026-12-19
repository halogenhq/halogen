use std::marker::PhantomData;

use halogen::i18n::Catalog;
use halogen::widgets::{Context, EmptyState, Formatted, Stat, StatsOverviewWidget, Widget};
use halogen::{Color, Icon};
use laravel::time::Timestamp;
use spatie_backup::monitor::BackupDestinationStatus;

use crate::destinations::{destinations, id};
use crate::runs::{WHOLE_RUN, failed_at};
use crate::{BackupText, BackupUser};

/// The last run, scheduled or started with "Back up now", when it failed as a whole, until a run succeeds.
#[derive(Widget)]
pub struct LastRun<U>(PhantomData<fn() -> U>);

impl<U: BackupUser> Widget for LastRun<U> {
    type User = U;
    type Filters = ();
    type Content = StatsOverviewWidget;

    async fn content(_context: &Context<'_, Self>) -> laravel::Result<StatsOverviewWidget> {
        let stats = failed_at(WHOLE_RUN).await?.map(|at| {
            Stat::new(BackupText::LastRun.message(), BackupText::LastRunFailed.message())
                .description(BackupText::LastRunFailure)
                .description_value("failed", Formatted::since(at))
                .icon(Icon::CircleX)
                .color(Color::Danger)
        });
        Ok(StatsOverviewWidget::new(stats))
    }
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
            let failed = failed_at(&id(&status)).await?;
            cards.push(card(&status, failed)?);
        }
        Ok(StatsOverviewWidget::new(cards).empty_state(
            EmptyState::new(BackupText::NoDestination)
                .description(BackupText::NoDestinationDescription)
                .icon(Icon::DatabaseBackup),
        ))
    }
}

// What is wrong with the destination, then how old its newest archive is and how much room the archives take, which
// the reader's browser writes in their locale and time zone. The disk's error, the messages of the application's own
// checks and the run's error are in the log.
fn card(status: &BackupDestinationStatus, failed: Option<Timestamp>) -> laravel::Result<Stat> {
    let mut lines = Vec::new();
    let mut own_checks = 0;
    for failure in &status.failure_messages {
        match failure.check.as_str() {
            "IsReachable" => lines.push(BackupText::CantRead.message()),
            "MaximumAgeInDays" if status.backups.is_empty() => lines.push(BackupText::NoArchive.message()),
            "MaximumAgeInDays" => lines.push(BackupText::TooOld.message()),
            "MaximumStorageInMegabytes" => lines.push(BackupText::TooLarge.message()),
            _ => own_checks += 1,
        }
    }
    if own_checks > 0 {
        lines.push(BackupText::OwnChecksFail.message_count(own_checks, &[]));
    }
    let mut values = Vec::new();
    if let Some(at) = failed {
        lines.push(BackupText::RunFailedOnDisk.message());
        values.push(("failed", Formatted::since(at)));
    }
    if !status.reachable || own_checks > 0 || failed.is_some() {
        lines.push(BackupText::Logged.message());
    }
    let healthy = status.is_healthy() && failed.is_none();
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
