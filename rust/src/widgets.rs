use std::marker::PhantomData;

use halogen::i18n::Catalog;
use halogen::widgets::{Context, EmptyState, Formatted, Stat, StatsOverviewWidget, Widget};
use halogen::{Color, Icon};
use laravel::time::Timestamp;
use spatie_backup::monitor::BackupDestinationStatus;

use crate::destinations::{destinations, id};
use crate::runs::{Outcome, WHOLE_RUN};
use crate::{BackupText, BackupUser};

/// The last run, scheduled or started with "Back up now", when it failed as a whole, until a run succeeds.
#[derive(Widget)]
pub struct LastRun<U>(PhantomData<fn() -> U>);

impl<U: BackupUser> Widget for LastRun<U> {
    type User = U;
    type Filters = ();
    type Content = StatsOverviewWidget;

    async fn content(_context: &Context<'_, Self>) -> laravel::Result<StatsOverviewWidget> {
        let failure = Outcome::of(WHOLE_RUN).await?.failure;
        let stats = failure.map(|(at, error)| {
            Stat::new(BackupText::LastRun.message(), BackupText::LastRunFailed.message())
                .description(BackupText::LastRunFailure.message_with(&[("error", &error)]))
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
