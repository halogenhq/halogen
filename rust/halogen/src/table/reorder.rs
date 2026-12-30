use super::sort::{DefaultLevel, SortDirection};
use super::{Table, TableSpec};
use crate::{ModelColumn, Position};

/// The column that keeps a [reorderable](Table::reorderable) table's order, and the direction its
/// positions run in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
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
        T::at(position)
    }
}

impl<M: 'static> Table<M> {
    /// Lets the users whom the resource's policy lets `reorder` put the records in order, by
    /// dragging a row's handle or with the keyboard, and keeps each record's position, from 1, in
    /// `column`, an integer column of the model, as in `reorderable(Category::position)`. The list
    /// sends the order of every record of the resource's scope to
    /// `POST {panel}/{resource}/reorderings`, which writes the positions in one transaction. A
    /// [`tree`](Self::tree) sends the one record that moves, and each parent's records have
    /// positions of their own.
    ///
    /// The table shows its records on one page, as [`without_pagination`](Self::without_pagination)
    /// does, and sorts them by `column`, in the [`reorder_direction`](Self::reorder_direction). The
    /// panel refuses to boot when it has another default sort, groups or pages by a cursor. A
    /// resource whose table is reorderable fails to compile without the policy's
    /// `pub fn reorder(user: &User)`.
    pub fn reorderable<C>(mut self, column: C) -> Self
    where
        C: ModelColumn<M>,
        C::Value: Position,
    {
        self.spec.reorder = Some(column.name());
        self
    }

    /// Runs the positions from the highest down, with `SortDirection::Desc`, so that the record on
    /// top holds the most, as a column that new records join at the top does. They run from 1 up,
    /// `SortDirection::Asc`, by default.
    pub fn reorder_direction(mut self, direction: SortDirection) -> Self {
        self.spec.reorder_direction = Some(direction);
        self
    }
}

impl TableSpec {
    /// Whether the user may put the records in order (see `reorderable`).
    pub fn is_reorderable(&self) -> bool {
        self.reorder_column().is_some()
    }

    /// The column that keeps the table's order, and its direction, or none for a table that isn't
    /// `reorderable`, or whose tree's parents the user may not see.
    pub fn reorder_column(&self) -> Option<ReorderColumn> {
        self.reorder.filter(|_| !self.hides_tree()).map(|column| ReorderColumn {
            column,
            direction: self.reorder_direction.unwrap_or(SortDirection::Asc),
        })
    }

    // Pages would leave records out of the order that the user sends, and children away from their parents.
    pub(super) fn in_order(mut self) -> Self {
        if self.reorder.is_none() && self.tree.is_none() {
            return self;
        }
        self.pagination.show_one_page();
        if self.default_sort.is_empty()
            && let Some(column) = self.reorder
        {
            self.default_sort.push(DefaultLevel {
                name: column,
                direction: self.reorder_direction.unwrap_or(SortDirection::Asc),
                named: false,
                order: None,
            });
        }
        self
    }

    pub(super) fn reorder_problems(&self, owner: &str) -> Vec<String> {
        let Some(reorder) = self.reorder_column() else {
            return Vec::new();
        };
        let column = reorder.column;
        let mut problems = Vec::new();
        if self.pagination_mode().is_cursor() {
            problems.push(format!(
                "{owner} puts every one of its records in order on one page: remove its pages by a cursor or \
                 `reorderable(..)`"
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
                "{owner} keeps its order in `{column}`, so it lists its records by it: remove \
                 its default sort, or make it `default_sort(..::{column}, SortDirection::{direction})` alone"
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
            .reorderable(Post::VIEWS)
    }

    fn problems(table: Table<Post>) -> Vec<String> {
        TableSpec::from(table).reorder_problems("PostResource")
    }

    #[test]
    fn a_reorderable_table_shows_one_page_sorted_by_its_positions() {
        let descending = reorderable().reorder_direction(SortDirection::Desc);
        let paged = reorderable().paginated([5, 10]);
        let client_side = reorderable().client_side();
        let spelled = reorderable()
            .without_pagination()
            .default_sort(Post::VIEWS, SortDirection::Asc);
        for (table, is_descending) in [
            (reorderable(), false),
            (descending, true),
            (paged, false),
            (client_side, false),
            (spelled, false),
        ] {
            let spec = TableSpec::from(table);
            assert!(spec.reorder_problems("PostResource").is_empty());
            assert!(!spec.is_paginated());
            let sort = spec.default_sort_levels();
            assert_eq!(
                sort.iter()
                    .map(|level| (level.name.as_str(), level.descending))
                    .collect::<Vec<_>>(),
                [("views", is_descending)]
            );
        }
    }

    #[test]
    fn a_reorderable_table_refuses_a_cursor_groups_and_another_default_sort() {
        for table in [reorderable().cursor_paginate(), reorderable().infinite_scroll()] {
            assert_eq!(
                problems(table),
                [
                    "PostResource puts every one of its records in order on one page: remove its pages by a cursor \
                  or `reorderable(..)`"
                ]
            );
        }

        let grouped = reorderable().groups([Group::new(Post::PUBLISHED)]);
        assert_eq!(
            problems(grouped),
            [
                "PostResource can't group its records and keep them in the order of `views`: remove `groups(..)` \
              or `reorderable(..)`"
            ]
        );

        assert_eq!(
            problems(reorderable().default_sort(Post::TITLE, SortDirection::Asc)),
            [
                "PostResource keeps its order in `views`, so it lists its records by it: remove its default sort, or \
              make it `default_sort(..::views, SortDirection::Asc)` alone"
            ]
        );
        let against = reorderable()
            .default_sort(Post::VIEWS, SortDirection::Asc)
            .reorder_direction(SortDirection::Desc);
        assert!(problems(against)[0].contains("SortDirection::Desc"));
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
        assert_eq!(ascending.position::<Option<i32>>(1, 3), Some(Some(2)));
        assert_eq!(ascending.position::<Option<i16>>(40_000, 40_001), None);
    }

    #[test]
    fn the_schema_offers_a_reorder_unless_the_table_is_read_only() {
        assert!(reorderable().to_schema().reorderable);
        assert!(!Table::<Post>::new().to_schema().reorderable);
    }
}
