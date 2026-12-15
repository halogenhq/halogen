//! A table whose records the user puts in order, which a position column of the model keeps.

use laravel::validation::{Rule, Rules};
use serde_json::{Map, Value};

use super::Table;
use super::sort::{DefaultLevel, SortDirection};
use crate::{ModelColumn, Position};

/// Checks the route keys of a reorder, `keys`, before any record is read, with laravel-rust's rules:
/// at least one, none twice, and at most `limit`, the table's selection, which a list on one page
/// shows at most (D12). Any other is a `422` on `keys`.
pub async fn check_reorder_keys(keys: &[String], limit: u64) -> laravel::Result<()> {
    let limit = usize::try_from(limit).unwrap_or(usize::MAX);
    let rules = Rules::new().field("keys", [Rule::required(), Rule::distinct(), Rule::max_items(limit)]);
    let input = Map::from_iter([("keys".to_owned(), Value::from(keys))]);
    Ok(rules.validate(&input).await?)
}

/// The column that keeps a [reorderable](Table::reorderable) table's order, and the direction its
/// positions run in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReorderColumn {
    /// The model column that holds each record's position.
    pub column: &'static str,
    /// Which way the positions run: the first record holds 1 when ascending, and the last when
    /// descending.
    pub direction: SortDirection,
}

impl ReorderColumn {
    /// The position, from 1, of the record at `index` in an order of `count` records, as the
    /// column's type: `index + 1` ascending, and `count - index` descending. None when it doesn't
    /// fit the column.
    pub fn position<T: Position>(&self, index: usize, count: usize) -> Option<T> {
        let position = match self.direction {
            SortDirection::Asc => index + 1,
            SortDirection::Desc => count.checked_sub(index)?,
        };
        T::try_from(position).ok()
    }
}

impl<M: 'static> Table<M> {
    /// Lets the users whom the resource's policy lets `reorder` put the records in order, by
    /// dragging a row's handle or with the keyboard, and keeps each record's position, from 1, in
    /// `column`, an integer column of the model, as in `reorderable(Category::position)`. The list
    /// sends the order of every record of the resource's scope to
    /// `POST {panel}/{resource}/reorderings`, which writes the positions in one transaction.
    ///
    /// The table shows every record on one page, as [`without_pagination`](Self::without_pagination)
    /// or [`client_side`](Self::client_side) make it, and sorts them by `column` by default, in the
    /// [`reorder_direction`](Self::reorder_direction): the panel refuses to boot otherwise, and
    /// when the table has groups. A resource whose table is reorderable fails to compile without
    /// the policy's `pub fn reorder(user: &User)`.
    pub fn reorderable<C>(mut self, column: C) -> Self
    where
        C: ModelColumn<M>,
        C::Value: Position,
    {
        self.reorder = Some(column.name());
        self
    }

    /// Runs the positions from the highest down, with `SortDirection::Desc`, so that the record on
    /// top holds the most, as a column that new records join at the top does. They run from 1 up,
    /// `SortDirection::Asc`, by default.
    pub fn reorder_direction(mut self, direction: SortDirection) -> Self {
        self.reorder_direction = Some(direction);
        self
    }

    /// Whether the user may put the records in order (see [`reorderable`](Self::reorderable)).
    pub fn is_reorderable(&self) -> bool {
        self.reorder.is_some()
    }

    /// The column that keeps the table's order, and its direction, or none for a table that isn't
    /// [`reorderable`](Self::reorderable).
    pub fn reorder_column(&self) -> Option<ReorderColumn> {
        self.reorder.map(|column| ReorderColumn {
            column,
            direction: self.reorder_direction.unwrap_or(SortDirection::Asc),
        })
    }

    /// What a reorderable table asks that it can't have, which `owner`'s boot check refuses: pages,
    /// which leave records out of the order that the user sends, groups, which order the records
    /// before their positions, and a default sort that isn't the positions'.
    pub(super) fn reorder_problems(&self, owner: &str) -> Vec<String> {
        let Some(reorder) = self.reorder_column() else {
            return match self.reorder_direction {
                Some(_) => vec![format!(
                    "{owner}'s `reorder_direction(..)` orders nothing: add `reorderable(..)` to the table"
                )],
                None => Vec::new(),
            };
        };
        let column = reorder.column;
        let mut problems = Vec::new();
        if self.is_paginated() {
            problems.push(format!(
                "{owner} puts every one of its records in order, which one page shows: add `without_pagination()` or \
                 `client_side()` to the table"
            ));
        }
        if self.has_groups() {
            problems.push(format!(
                "{owner} can't group its records and keep them in the order of `{column}`: remove `groups(..)` or \
                 `reorderable(..)`"
            ));
        }
        let sorted = DefaultLevel {
            name: column,
            direction: reorder.direction,
            named: false,
            order: None,
        };
        if self.default_sort != [sorted] {
            let direction = match reorder.direction {
                SortDirection::Asc => "Asc",
                SortDirection::Desc => "Desc",
            };
            problems.push(format!(
                "{owner} keeps its order in `{column}`, so it lists its records by it: set \
                 `default_sort(..::{column}, SortDirection::{direction})` alone as the table's default sort"
            ));
        }
        problems
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model_column::fixtures::Post;
    use crate::table::{Group, TextColumn};

    fn reorderable() -> Table<Post> {
        Table::new()
            .columns((TextColumn::new(Post::TITLE),))
            .without_pagination()
            .default_sort(Post::VIEWS, SortDirection::Asc)
            .reorderable(Post::VIEWS)
    }

    #[test]
    fn a_reorderable_table_on_one_page_sorted_by_its_positions_boots() {
        assert!(reorderable().reorder_problems("PostResource").is_empty());
        let descending = reorderable()
            .default_sort(Post::VIEWS, SortDirection::Desc)
            .reorder_direction(SortDirection::Desc);
        assert!(descending.reorder_problems("PostResource").is_empty());
        assert!(
            Table::<Post>::new()
                .client_side()
                .default_sort(Post::VIEWS, SortDirection::Asc)
                .reorderable(Post::VIEWS)
                .reorder_problems("PostResource")
                .is_empty()
        );
    }

    #[test]
    fn a_reorderable_table_refuses_pages_groups_and_another_default_sort() {
        let paged = Table::<Post>::new()
            .default_sort(Post::VIEWS, SortDirection::Asc)
            .reorderable(Post::VIEWS);
        assert_eq!(
            paged.reorder_problems("PostResource"),
            [
                "PostResource puts every one of its records in order, which one page shows: add `without_pagination()` \
              or `client_side()` to the table"
            ]
        );

        let grouped = reorderable().groups([Group::new(Post::PUBLISHED)]);
        assert_eq!(
            grouped.reorder_problems("PostResource"),
            [
                "PostResource can't group its records and keep them in the order of `views`: remove `groups(..)` \
              or `reorderable(..)`"
            ]
        );

        let unsorted = Table::<Post>::new().without_pagination().reorderable(Post::VIEWS);
        let sorted_otherwise = reorderable().default_sort(Post::TITLE, SortDirection::Asc);
        let against = reorderable().reorder_direction(SortDirection::Desc);
        for table in [unsorted, sorted_otherwise] {
            assert_eq!(
                table.reorder_problems("PostResource"),
                [
                    "PostResource keeps its order in `views`, so it lists its records by it: set \
                  `default_sort(..::views, SortDirection::Asc)` alone as the table's default sort"
                ]
            );
        }
        assert!(against.reorder_problems("PostResource")[0].contains("SortDirection::Desc"));
    }

    #[test]
    fn a_direction_without_a_position_column_orders_nothing() {
        let table = Table::<Post>::new().reorder_direction(SortDirection::Desc);
        assert_eq!(
            table.reorder_problems("PostResource"),
            ["PostResource's `reorder_direction(..)` orders nothing: add `reorderable(..)` to the table"]
        );
        assert!(Table::<Post>::new().reorder_problems("PostResource").is_empty());
    }

    #[test]
    fn positions_run_from_one_in_the_direction_of_the_order() {
        let ascending = ReorderColumn {
            column: "position",
            direction: SortDirection::Asc,
        };
        assert_eq!(ascending.position::<i32>(0, 3), Some(1));
        assert_eq!(ascending.position::<i32>(2, 3), Some(3));
        let descending = ReorderColumn {
            direction: SortDirection::Desc,
            ..ascending
        };
        assert_eq!(descending.position::<i64>(0, 3), Some(3));
        assert_eq!(descending.position::<i64>(2, 3), Some(1));
        assert_eq!(ascending.position::<i16>(40_000, 40_001), None);
    }

    #[tokio::test]
    async fn a_reorder_takes_each_key_once_up_to_the_selection() {
        let keys = |keys: &[&str]| keys.iter().map(|&key| key.to_owned()).collect::<Vec<_>>();
        assert!(check_reorder_keys(&keys(&["news", "events"]), 1000).await.is_ok());
        for (keys, limit) in [
            (keys(&[]), 1000),
            (keys(&["news", "news"]), 1000),
            (keys(&["a", "b", "c"]), 2),
        ] {
            let error = check_reorder_keys(&keys, limit).await.unwrap_err();
            assert_eq!(
                error.status(),
                laravel::http::StatusCode::UNPROCESSABLE_ENTITY,
                "{keys:?}"
            );
        }
    }

    #[test]
    fn the_schema_offers_a_reorder_unless_the_table_is_read_only() {
        assert!(reorderable().to_schema().reorderable);
        assert!(!Table::<Post>::new().to_schema().reorderable);
    }
}
