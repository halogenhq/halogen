//! The Forge's seed: fixed rows from the tables below, with no fake data, and dates at fixed offsets
//! from the run's date, so that every run gives the same records, keys and order, and the E2E
//! scenarios need nothing else.

mod audience;
mod events;
mod newsroom;
mod publications;
mod staff;

use laravel::db::seeder;
use laravel::str::Ulid;
use laravel::time::{Dates, Timestamp, ToSpan, today};

pub use audience::audience;
pub use events::events;
pub use newsroom::newsroom;
pub use publications::publications;
pub use staff::staff;

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    staff().await?;
    publications().await?;
    newsroom().await?;
    events().await?;
    audience().await?;

    Ok(())
}

/// The key of a discussion's message posted at `posted`, which orders its thread by that moment, as a
/// message posted live is keyed, and stays the same from one run to the next.
fn message_id(posted: Timestamp) -> Ulid {
    Ulid::from_parts(posted.as_millisecond().unsigned_abs(), 0)
}

/// The moment `days` from the run's date, at `hour:minute` UTC.
fn at(days: i64, hour: i8, minute: i8) -> laravel::Result<Timestamp> {
    Ok(today()
        .plus(days.days())
        .at(hour, minute, 0, 0)
        .in_tz("UTC")?
        .timestamp())
}
