use serde_json::Value;

use super::model::ModelFacts;
use super::relations::RelationColumn;
use crate::model_database::is_out_of_reach;
use crate::table::{PaginationMode, TableSpec};

/// Why `table` can't list the records of `model`, for `owner`'s boot check. `relation_filters` are the
/// relations that its relationship filters name as `Model::relation`.
pub fn table_problems(
    owner: &str,
    table: &TableSpec,
    model: &ModelFacts,
    relation_filters: &[&str],
    is_manager: bool,
) -> Vec<String> {
    let mut problems = relation_problems(owner, table, model);
    let name = model.record().name;
    if table.has_trashed_filter() && model.deletion_time().is_none() {
        problems.push(format!(
            "{owner}'s `TrashedFilter` lists the trash, and the resource deletes its records for good: soft-delete \
             them with `soft_deletes = {name}::deleted_at`"
        ));
    }
    for filter in table.to_schema().filters {
        if let Some(Value::String(relation)) = filter.props.get("relationship").and_then(|related| related.get("name"))
            && !relation_filters.contains(&relation.as_str())
        {
            problems.push(format!(
                "{owner} can't filter through `{relation}`: write its relation as `{name}::{relation}` in `table()`"
            ));
        }
    }
    for column in table.searchable_columns() {
        if !model.can_search(column) {
            problems.push(table.placed(
                column,
                format!("{owner} can't search `{column}`: write its column as `{name}::{column}` in `table()`"),
            ));
        }
    }
    problems.extend(connection_problems(owner, table, model));
    problems.extend(cursor_problems(owner, table, model));
    problems.extend(table.list_problems(owner));
    if is_manager && table.board.is_some() {
        problems.push(format!(
            "{owner} can't show a board: a resource's list and its lenses offer one. Remove `board(..)`"
        ));
    }
    if is_manager && table.calendar.is_some() {
        problems.push(format!(
            "{owner} can't show a calendar: a resource's list, its lenses and a `CalendarWidget` offer one. Remove \
             `calendar(..)`"
        ));
    }
    if is_manager && table.planner.is_some() {
        problems.push(format!(
            "{owner} can't show a planner: a resource's list, its lenses and a `PlannerWidget` offer one. Remove \
             `planner(..)`"
        ));
    }
    if is_manager && table.has_tree() {
        problems.push(format!(
            "{owner} can't show a tree, which needs every record of the related resource: show it in the resource's own \
             `table()`, and remove `tree(..)`"
        ));
    }
    if !is_manager {
        for column in table.iter_columns().filter(|column| column.join_row_type().is_some()) {
            problems.push(column.site().of(format!(
                "{owner} can't show `{}` of a join row: only a relation manager's table reads the join row that links \
                 its records to its owner",
                column.name(),
            )));
        }
    } else if table.is_lazy_loaded() {
        problems.push(format!(
            "{owner} can't load its records after its tab: a relation manager's tab loads them as it opens. Remove \
             `lazy_loaded()`"
        ));
    }
    problems
}

// A related record's column sorts and groups through the foreign key that the record holds, and links one record.
fn relation_problems(owner: &str, table: &TableSpec, model: &ModelFacts) -> Vec<String> {
    let has_no_key = |name: &str| {
        model
            .related_column(name)
            .is_some_and(|(_, relation, _)| model.foreign_key(relation.name()).is_none())
    };
    let several = table.related_link_columns().filter_map(|name| {
        let (shown, relation, _) = model.related_column(name)?;
        (!shown.relates_one()).then(|| {
            let problem = format!(
                "{owner} can't link `{name}` to its related record: `{}` relates several records. Link a column of \
                 a relation to one record, or drop `url_to_related()`",
                relation.name()
            );
            table.placed(name, problem)
        })
    });
    let sorts = table.sortable_columns().into_iter().filter(|name| has_no_key(name));
    let sorts = sorts.map(|name| {
        let problem = format!(
            "{owner} can't sort by `{name}`: a table sorts by a related record's column through a `#[belongs_to]` \
             relation, whose foreign key the record holds"
        );
        table.placed(name, problem)
    });
    let groups = table.group_columns().into_iter().filter(|(name, _)| has_no_key(name));
    let groups = groups.map(|(name, _)| {
        format!(
            "{owner} can't group by `{name}`: a table groups by a related record through a `#[belongs_to]` relation, \
             whose foreign key the record holds"
        )
    });
    several.chain(sorts).chain(groups).collect()
}

// The list's query orders by a related record's column, keeps the records of a relation and, through one that isn't a
// `#[belongs_to]`, searches in the query itself, which reads no other database. A shown column loads apart, and the
// foreign keys of the related records that a search finds are the list's own.
fn connection_problems(owner: &str, table: &TableSpec, model: &ModelFacts) -> Vec<String> {
    let elsewhere = |relation: &str| connection_elsewhere(model, relation);
    let of_column = |name: &str| {
        let relation = model.table_column(name)?.relation;
        Some((relation, elsewhere(relation)?))
    };
    let refused = |what: String, relation: &str, connection: &str| refusal(owner, &what, relation, connection);
    let mut sorted: Vec<&str> = Vec::new();
    for column in table.sortable_columns() {
        for name in table.sort_columns(column).unwrap_or_default() {
            if !sorted.contains(&name) {
                sorted.push(name);
            }
        }
    }
    let sorts = sorted.into_iter().filter_map(|name| {
        let (relation, connection) = of_column(name)?;
        Some(table.placed(name, refused(format!("sort by `{name}`"), relation, connection)))
    });
    let groups = table.group_columns().into_iter().filter_map(|(name, _)| {
        let (relation, connection) = of_column(name)?;
        Some(refused(format!("group by `{name}`"), relation, connection))
    });
    let searches = table.searchable_columns().into_iter().filter_map(|name| {
        let (relation, connection) = of_column(name)?;
        model
            .foreign_key(relation)
            .is_none()
            .then(|| table.placed(name, refused(format!("search `{name}`"), relation, connection)))
    });
    let filters = table.to_schema().filters;
    let filters = filters.iter().flat_map(|filter| {
        let constraints = filter.props.get("constraints").and_then(Value::as_array);
        let constraints = constraints
            .into_iter()
            .flatten()
            .filter(|constraint| constraint["kind"] == "relationship");
        filter.props.get("relationship").into_iter().chain(constraints)
    });
    let filters = filters.filter_map(|related| {
        let relation = related.get("name")?.as_str()?;
        Some(refused(
            format!("filter through `{relation}`"),
            relation,
            elsewhere(relation)?,
        ))
    });
    sorts.chain(groups).chain(searches).chain(filters).collect()
}

/// Why the global search of `owner` can't look in the related columns that it names: it does so in the query of the
/// records, through a `#[belongs_to]` relation too.
pub fn global_search_problems(owner: &str, model: &ModelFacts) -> Vec<String> {
    model
        .searched_related_names()
        .filter_map(|(relation, column)| {
            let connection = connection_elsewhere(model, relation)?;
            let what = format!("search `{relation}__{column}` globally");
            Some(refusal(owner, &what, relation, connection))
        })
        .collect()
}

// The connection of the related records, when it leads to another database than the model's.
fn connection_elsewhere(model: &ModelFacts, relation: &str) -> Option<&'static str> {
    let relation = model.relation(relation)?;
    is_out_of_reach(model.connection, relation.related_connection, relation.related_table)
        .then(|| relation.related_connection.unwrap_or_default())
}

fn refusal(owner: &str, what: &str, relation: &str, connection: &str) -> String {
    format!(
        "{owner} can't {what}: `{relation}` relates records of the connection `{connection}`, another database, which \
         the same query can't read"
    )
}

// A cursor holds the values of the columns that order the records, none of them NULL.
fn cursor_problems(owner: &str, table: &TableSpec, model: &ModelFacts) -> Vec<String> {
    let mut problems = Vec::new();
    if !table.pagination_mode().is_cursor() {
        return problems;
    }
    let paging = match table.pagination_mode() {
        PaginationMode::Infinite => "infinite_scroll()",
        _ => "cursor_paginate()",
    };
    for (column, labelled) in table.group_columns() {
        if labelled {
            problems.push(format!(
                "{owner} can't order its `{column}` groups by their labels: a cursor-paginated table orders by columns \
                 alone. Remove the group's `labels(..)` or `{paging}`"
            ));
        } else if model.is_nullable(column) || table.is_translatable(column) {
            problems.push(format!(
                "{owner} can't group by `{column}`: a cursor-paginated table can't order by a column that holds NULL. \
                 Remove the group or `{paging}`"
            ));
        }
    }
    for name in table.named_sorts() {
        problems.push(format!(
            "{owner} can't sort by `{name}`: a cursor-paginated table can't sort through a closure. Remove \
             `Sort::named({name:?}, ..)` or `{paging}`"
        ));
    }
    for sortable in table.sortable_columns() {
        for column in table.sort_columns(sortable).unwrap_or_default() {
            let problem = if model.table_column(column).is_some_and(RelationColumn::is_total) {
                format!(
                    "{owner} can't sort by `{column}`: a cursor-paginated table can't sort by a total of related \
                     records. Remove `sortable()` or `{paging}`"
                )
            } else if table.is_translatable(column) {
                format!(
                    "{owner} can't sort by `{column}`: a cursor-paginated table can't sort by a translated column, which \
                     holds NULL in a locale without a value. Remove `sortable()` or `{paging}`"
                )
            } else if model.is_nullable(column) && column == sortable {
                format!(
                    "{owner} can't sort by `{column}`: a cursor-paginated table can't sort by a column that holds \
                     NULL. Remove `sortable()` or `{paging}`"
                )
            } else if model.is_nullable(column) {
                format!(
                    "{owner} can't sort `{sortable}` by `{column}`: a cursor-paginated table can't sort by a column \
                     that holds NULL. Sort it by columns that hold none, or remove `{paging}`"
                )
            } else {
                continue;
            };
            problems.push(table.placed(sortable, problem));
        }
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::super::fixtures::{Article, articles};
    use super::*;
    use crate::table::{Table, TextColumn, TrashedFilter};

    fn problems(table: Table<Article>) -> Vec<String> {
        table_problems("Articles", &table.into(), &articles(), &[], false)
    }

    #[test]
    fn a_table_names_only_columns_that_the_resource_declares() {
        let columns = || (TextColumn::new(Article::title).searchable(),);
        assert!(problems(Table::new().columns(columns())).is_empty());
        assert_eq!(
            problems(Table::new().searchable((Article::id,)).columns(columns())),
            ["Articles can't search `id`: write its column as `Article::id` in `table()`"]
        );
    }

    #[test]
    fn a_cursor_orders_by_columns_that_hold_no_null() {
        let columns = (
            TextColumn::new(Article::votes).sortable(),
            TextColumn::new(Article::title).sortable(),
        );
        assert_eq!(
            problems(Table::new().cursor_paginate().columns(columns)),
            [
                "Articles can't sort by `title`: a cursor-paginated table can't sort by a column that holds NULL. \
                 Remove `sortable()` or `cursor_paginate()`"
            ]
        );
    }

    #[test]
    fn a_filter_of_the_trash_takes_a_resource_that_keeps_one() {
        let table = || Table::new().filters((TrashedFilter::new(),));
        let [problem] = &*problems(table()) else {
            panic!("the filter passes");
        };
        assert!(problem.contains("`soft_deletes = Article::deleted_at`"), "{problem}");
        let model = articles().deleted_at(Article::deleted_at);
        assert!(table_problems("Articles", &table().into(), &model, &[], false).is_empty());
    }
}
