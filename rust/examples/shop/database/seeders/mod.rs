//! The shop's seed: fixed rows from the tables below, with no fake data, and times at
//! fixed distances from the moment it runs, so that every run gives the same records,
//! keys and order.

mod catalog;
mod sales;
mod team;

use laravel::db::seeder;
use laravel::time::{Timestamp, ToSpan};

pub use catalog::catalog;
pub use sales::sales;
pub use team::team;

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    team().await?;
    catalog().await?;
    sales().await?;

    Ok(())
}

/// The moment that many minutes before the seed runs.
fn ago(minutes: i64) -> Timestamp {
    (laravel::now() - minutes.minutes()).into()
}
