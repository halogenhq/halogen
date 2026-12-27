use super::{Table, TableSpec};
use crate::model_column::{HasKey, KeyOf, ModelColumn};
use crate::resource::TableQuery;
use crate::schema;

impl<M: 'static> Table<M> {
    /// Shows each record under the one whose key its `column` holds, as in
    /// `tree(Category::parent_id)`, in the table's default sort and on one page. A search, a filter
    /// and another sort list the records flat.
    ///
    /// ```ignore
    /// Table::new()
    ///     .columns((TextColumn::new(Category::name),))
    ///     .without_pagination()
    ///     .default_sort(Category::position, SortDirection::Asc)
    ///     .tree(Category::parent_id)
    /// ```
    ///
    /// With [`reorderable`](Self::reorderable), the user also drags a record under another one, which
    /// writes the parent through the form's [`Select::tree`](crate::form::Select::tree) of the column
    /// and needs the policy's `update` beside its `reorder`.
    pub fn tree<C>(mut self, column: C) -> Self
    where
        C: ModelColumn<M>,
        M: HasKey,
        C::Value: KeyOf<M::Key>,
    {
        self.spec.tree = Some(column.name());
        self
    }

    /// The most levels of the table's [`tree`](Self::tree), counted from 1 for the records without a
    /// parent. It holds for a move and for the form's tree select of the parent, and records that are
    /// deeper already still show.
    pub fn max_depth(mut self, levels: u64) -> Self {
        self.spec.max_depth = Some(levels);
        self
    }
}

/// The tree that a table shows of its records.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Tree {
    /// The model column that holds the key of the record above.
    pub(crate) parent: &'static str,
    /// The most levels, counted from 1 for the records without a parent.
    pub(crate) max_depth: Option<u64>,
}

impl TableSpec {
    pub(crate) fn has_tree(&self) -> bool {
        self.tree.is_some()
    }

    // Whether the user may not see what each record stands under, so that the table is a list and keeps its order.
    pub(super) fn hides_tree(&self) -> bool {
        self.tree.is_some_and(|column| self.is_withheld(column))
    }

    /// The table's tree, whose parent column the user may see.
    pub(crate) fn shown_tree(&self) -> Option<Tree> {
        self.tree.filter(|_| !self.hides_tree()).map(|parent| Tree {
            parent,
            max_depth: self.max_depth,
        })
    }

    /// The most levels of the records that nest by their column `parent`, whoever sees the table.
    pub(crate) fn max_depth_of(&self, parent: &str) -> Option<u64> {
        self.max_depth.filter(|_| self.tree == Some(parent))
    }

    /// Whether `query` asks for every record in the table's own order.
    pub(crate) fn is_untouched(&self, query: &TableQuery) -> bool {
        query.search.is_none()
            && query.search_columns.is_empty()
            && query.filters.is_empty()
            && query.tab.is_none()
            && query.group.is_none()
            && query.layout.is_none()
            && query.sort == self.default_sort_levels()
    }

    pub(super) fn tree_schema(&self) -> Option<schema::TableTree> {
        self.shown_tree().map(|tree| schema::TableTree {
            max_depth: tree.max_depth,
        })
    }

    pub(super) fn tree_problems(&self, owner: &str) -> Vec<String> {
        if self.tree.is_none() {
            return match self.max_depth {
                Some(_) => vec![format!(
                    "{owner}'s `max_depth(..)` counts the levels of a tree: add `tree(..)` to the table"
                )],
                None => Vec::new(),
            };
        }
        let refused = [
            (
                self.max_depth == Some(0),
                "leaves no level to its tree: give `max_depth(..)` 1 or more",
            ),
            (
                self.is_paginated(),
                "needs every record of its tree on one page: add `without_pagination()` or `client_side()` to the table",
            ),
            (
                !self.tabs.is_empty(),
                "shows every record under its parent, and a tab shows some of them: remove `tabs(..)` or `tree(..)`",
            ),
            (
                self.has_groups(),
                "puts each record under its parent, and a group under its own heading: remove `groups(..)` or \
                 `tree(..)`",
            ),
            (
                self.content_grid.is_some() || !self.layout.is_empty(),
                "nests its rows, and a card has none: remove the cards' layout or `tree(..)`",
            ),
            (
                self.expansion.is_some(),
                "opens what stands under a row, and `expand(..)` the row itself: remove one of them",
            ),
            (
                self.reorder.is_some() && self.board.is_some(),
                "puts its records in order under each parent, and its board in one order of its own: remove \
                 `reorderable(..)`, `board(..)` or `tree(..)`",
            ),
        ];
        refused
            .into_iter()
            .filter(|(is_refused, _)| *is_refused)
            .map(|(_, why)| format!("{owner} {why}"))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model_column::fixtures::Post;
    use crate::schema::props::SortLevel;
    use crate::table::{FilterValue, Group, SortDirection, Tab, TextColumn};

    fn tree() -> Table<Post> {
        Table::new()
            .columns((TextColumn::new(Post::TITLE), TextColumn::new(Post::USER_ID)))
            .without_pagination()
            .default_sort(Post::VIEWS, SortDirection::Asc)
            .tree(Post::USER_ID)
    }

    #[test]
    fn a_tree_on_one_page_boots() {
        for table in [
            tree(),
            tree().max_depth(3),
            tree().reorderable(Post::VIEWS),
            tree().client_side(),
        ] {
            assert_eq!(table.spec.tree_problems("PostResource"), [""; 0]);
        }
        assert_eq!(
            tree().max_depth(3).to_schema().tree,
            Some(schema::TableTree { max_depth: Some(3) })
        );
        assert_eq!(Table::<Post>::new().to_schema().tree, None);
    }

    #[test]
    fn a_tree_refuses_what_lists_its_records_in_another_way() {
        let refused = [
            (
                Table::<Post>::new().max_depth(2),
                "PostResource's `max_depth(..)` counts the levels of a tree: add `tree(..)` to the table",
            ),
            (
                tree().max_depth(0),
                "PostResource leaves no level to its tree: give `max_depth(..)` 1 or more",
            ),
            (
                Table::<Post>::new().tree(Post::USER_ID),
                "PostResource needs every record of its tree on one page: add `without_pagination()` or \
                 `client_side()` to the table",
            ),
            (
                tree().tabs([Tab::new("drafts")]),
                "PostResource shows every record under its parent, and a tab shows some of them: remove `tabs(..)` or \
                 `tree(..)`",
            ),
            (
                tree().groups([Group::new(Post::PUBLISHED)]),
                "PostResource puts each record under its parent, and a group under its own heading: remove \
                 `groups(..)` or `tree(..)`",
            ),
            (
                tree().content_grid(2_u8),
                "PostResource nests its rows, and a card has none: remove the cards' layout or `tree(..)`",
            ),
        ];
        for (table, problem) in refused {
            assert_eq!(table.spec.tree_problems("PostResource"), [problem]);
        }
    }

    #[test]
    fn a_table_that_withholds_the_parents_is_a_list_that_keeps_its_order() {
        let mut spec = tree().reorderable(Post::VIEWS).spec;
        assert!(spec.is_reorderable() && spec.shown_tree().is_some());
        spec.columns.pop();
        spec.withheld.push("user_id");
        assert!(!spec.is_reorderable() && spec.shown_tree().is_none());
    }

    #[test]
    fn a_search_a_filter_and_another_sort_touch_the_list() {
        let spec = tree().spec;
        let views = |descending| SortLevel {
            name: "views".into(),
            descending,
        };
        let untouched = TableQuery {
            sort: vec![views(false)],
            ..TableQuery::default()
        };
        assert!(spec.is_untouched(&untouched));
        let touched = [
            TableQuery {
                search: Some("news".into()),
                ..untouched.clone()
            },
            TableQuery {
                filters: [("status".to_owned(), FilterValue::One("draft".into()))].into(),
                ..untouched.clone()
            },
            TableQuery {
                sort: vec![views(true)],
                ..untouched.clone()
            },
        ];
        for query in touched {
            assert!(!spec.is_untouched(&query), "{query:?}");
        }
    }
}
