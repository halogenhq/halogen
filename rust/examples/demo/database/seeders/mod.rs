//! The Forge's seed: fixed rows from the tables below, with no fake data, and dates at fixed offsets
//! from the run's date but for the readers of The Forge's launch year, so that every run gives the
//! same records, keys and order, and the HTTP cases and the E2E scenarios need nothing else.

mod activity;
mod audience;
mod events;
mod health;
mod newsroom;
mod operations;
mod publications;
mod roles;
mod staff;
mod webhooks;

use laravel::db::seeder;
use laravel::str::Ulid;
use laravel::time::{Dates, Timestamp, ToSpan, today};

pub use activity::activity;
pub use audience::audience;
pub use events::events;
pub use health::health;
pub use newsroom::newsroom;
pub use operations::operations;
pub use publications::publications;
pub use roles::roles;
pub use staff::staff;
pub use webhooks::webhooks;

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    staff().await?;
    publications().await?;
    roles().await?;
    newsroom().await?;
    events().await?;
    audience().await?;
    health().await?;
    operations().await?;
    webhooks().await?;
    activity().await?;

    Ok(())
}

/// The key of a row made at `moment`, a discussion's message or an access token, which orders the rows by
/// that moment, as a row made live is keyed, and stays the same from one run to the next.
fn ulid_at(moment: Timestamp) -> Ulid {
    ulid::Ulid::from_parts(moment.as_millisecond().unsigned_abs(), 0).into()
}

/// The moment `days` from the run's date, at `hour:minute` UTC.
fn at(days: i64, hour: i8, minute: i8) -> laravel::Result<Timestamp> {
    Ok(today()
        .plus(days.days())
        .at(hour, minute, 0, 0)
        .in_tz("UTC")?
        .timestamp())
}
