use std::collections::HashMap;

use laravel::config::features::Store;
use laravel::db::{self, Builder, FromRow, col};
use laravel::lang;

use crate::state::State;

/// Where the application's configuration says that Laravel keeps the values. Only a table of the database can be listed.
pub(crate) struct Kept {
    pub(crate) table: Option<Builder>,
    /// Why the page lists no values, or can't change any.
    pub(crate) notice: Option<String>,
    /// Whether a value outlives the process, so that a change means something.
    pub(crate) outlives_process: bool,
}

pub(crate) async fn kept() -> laravel::Result<Kept> {
    let config = laravel::config();
    let features = &config.features;
    let notice = match &features.store {
        Store::Database => {
            let connection = match &features.connection {
                Some(name) => db::connection(name)?,
                None => db::default_connection()?,
            };
            if connection.schema().has_table(features.table.clone()).await? {
                return Ok(Kept {
                    table: Some(connection.table(features.table.clone())),
                    notice: None,
                    outlives_process: true,
                });
            }
            lang::get!(
                "The database has no [:table] table. Run the migration that creates it.",
                table = features.table
            )
        }
        Store::Memory => lang::get!("The flags' values are in memory, so there's nothing to change here."),
        Store::Custom(_) => {
            lang::get!("The application's store can't list who has a flag. You can still turn it on or off.")
        }
    };
    Ok(Kept {
        table: None,
        notice: Some(notice),
        outlives_process: features.store != Store::Memory,
    })
}

/// How many of a flag's stored values are on, off or something else.
#[derive(Clone, Copy, Default)]
pub(crate) struct Counts {
    pub(crate) on: u64,
    pub(crate) off: u64,
    pub(crate) other: u64,
}

impl Counts {
    pub(crate) fn of(self, state: Option<State>) -> u64 {
        match state {
            Some(State::On) => self.on,
            Some(State::Off) => self.off,
            Some(State::Other) => self.other,
            _ => self.on + self.off + self.other,
        }
    }

    pub(crate) fn state(self) -> State {
        match (self.on, self.off, self.other) {
            (_, _, 1..) => State::Other,
            (1.., 1.., _) => State::Mixed,
            (1.., ..) => State::On,
            (_, 1.., _) => State::Off,
            _ => State::Unchecked,
        }
    }
}

#[derive(FromRow)]
struct Counted {
    name: String,
    stored: u64,
    is_on: u64,
    is_off: u64,
}

/// Reads the counts of `flags` in one pass over the table, which has no index on what is stored. A flag without values
/// has none.
pub(crate) async fn counts(table: &Builder, flags: Vec<String>) -> laravel::Result<HashMap<String, Counts>> {
    let rows: Vec<Counted> = table
        .clone()
        .filter(col("name").is_in(flags))
        .group_by(["name"])
        .select((
            "name",
            col("*").count().alias("stored"),
            db::raw!("count(case when value = 'true' then 1 end)").alias("is_on"),
            db::raw!("count(case when value = 'false' then 1 end)").alias("is_off"),
        ))
        .get()
        .await?;
    let counts = rows.into_iter().map(|row| {
        let counts = Counts {
            on: row.is_on,
            off: row.is_off,
            other: row.stored.saturating_sub(row.is_on + row.is_off),
        };
        (row.name, counts)
    });
    Ok(counts.collect())
}

/// What is stored of `flag` for `scope`, none for nothing.
pub(crate) async fn state_for(flag: &str, scope: &str) -> laravel::Result<Option<State>> {
    let Some(table) = kept().await?.table else {
        return Ok(None);
    };
    let value: Option<String> = table
        .filter(col("name").eq(flag) & col("scope").eq(scope))
        .value("value")
        .await?;
    Ok(value.as_deref().map(State::of))
}
