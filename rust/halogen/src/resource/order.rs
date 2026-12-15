use laravel::db::{Direction, Driver};

use crate::table::{Collation, Nulls};

/// The direction of an order by whether a column is NULL, before the column's own in `direction`,
/// that puts its NULLs where `nulls` says. `None` where `driver` puts them there itself, as its
/// indexes hold them: Postgres puts them last going up and first going down, and the other engines
/// the other way round. The query builder names no place of its own for them (U22).
pub fn nulls_key(driver: Driver, direction: Direction, nulls: Nulls) -> Option<Direction> {
    let puts_first = (direction == Direction::Desc) == (driver == Driver::Postgres);
    match nulls {
        Nulls::First => (!puts_first).then_some(Direction::Desc),
        Nulls::Last => puts_first.then_some(Direction::Asc),
    }
}

/// The collation that a sort compares a text column's values in on `driver`, as `collation` asks
/// (D41), or `None` for the column's own.
pub fn collation_name(driver: Driver, collation: Collation) -> Option<&'static str> {
    match (collation, driver) {
        (Collation::CaseInsensitive, Driver::Sqlite) => Some("nocase"),
        (Collation::Binary, Driver::Postgres) => Some("\"C\""),
        (Collation::Binary, Driver::MySql | Driver::MariaDb) => Some("utf8mb4_bin"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nulls_are_ordered_apart_only_where_an_index_holds_them_at_the_other_end() {
        use Direction::{Asc, Desc};
        for (driver, direction, nulls, key) in [
            (Driver::Postgres, Desc, Nulls::Last, Some(Asc)),
            (Driver::Postgres, Asc, Nulls::Last, None),
            (Driver::Postgres, Asc, Nulls::First, Some(Desc)),
            (Driver::Postgres, Desc, Nulls::First, None),
            (Driver::MySql, Desc, Nulls::Last, None),
            (Driver::MySql, Asc, Nulls::Last, Some(Asc)),
            (Driver::MariaDb, Asc, Nulls::First, None),
            (Driver::MariaDb, Desc, Nulls::First, Some(Desc)),
            (Driver::Sqlite, Desc, Nulls::Last, None),
            (Driver::Sqlite, Asc, Nulls::Last, Some(Asc)),
        ] {
            assert_eq!(
                nulls_key(driver, direction, nulls),
                key,
                "{driver:?} {direction:?} {nulls:?}"
            );
        }
    }
}
