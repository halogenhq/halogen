//! The Forge's seed: fixed rows from the tables below, with no fake data, and dates at fixed offsets
//! from the run's date, so that every run gives the same records, keys and order, and the E2E
//! scenarios need nothing else.

mod audience;
mod events;
mod newsroom;
mod staff;

use laravel::db::seeder;
use laravel::time::{Dates, Timestamp, ToSpan, today};

pub use audience::audience;
pub use events::events;
pub use newsroom::newsroom;
pub use staff::staff;

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    staff().await?;
    newsroom().await?;
    events().await?;
    audience().await?;

    Ok(())
}

/// The moment `days` from the run's date, at `hour:minute` UTC.
fn at(days: i64, hour: i8, minute: i8) -> laravel::Result<Timestamp> {
    Ok(today()
        .plus(days.days())
        .at(hour, minute, 0, 0)
        .in_tz("UTC")?
        .timestamp())
}
