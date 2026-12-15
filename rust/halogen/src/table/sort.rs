//! The order of a table's records: the levels of its sort, which the query string's
//! `sort=-published_at,title` asks for and its [`default_sort_by`](super::Table::default_sort_by)
//! sets, each of which orders the records that the levels before it order alike.

use std::marker::PhantomData;

use laravel::db::Direction;

use super::callback::SortCallback;
use crate::ModelColumn;
use crate::model_column::HasQuery;
use crate::schema::props::SortLevel;

/// The most levels that a sort takes from the query string. Further levels are ignored, so that a
/// query string can't expand into an unbounded `order by`.
pub const MAX_SORT_LEVELS: usize = 5;

/// The direction of a sort.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortDirection {
    /// From the lowest value up.
    Asc,
    /// From the highest value down.
    Desc,
}

impl SortDirection {
    /// Whether the direction runs from the highest value down.
    pub fn is_descending(self) -> bool {
        self == Self::Desc
    }
}

/// A level of a table's [`default_sort_by`](super::Table::default_sort_by): a column of the model
/// `M` and its direction, or a named sort, which its [`query_with`](Sort::query_with) orders.
///
/// ```ignore
/// table.default_sort_by([Sort::asc(Post::stage), Sort::desc(Post::published_at)])
/// table.default_sort_by([Sort::named("next_occurrence", SortDirection::Asc)
///     .query_with(|query, direction| query.order_by(Meetup::starts_at.order(direction)))])
/// ```
pub struct Sort<M> {
    name: &'static str,
    direction: SortDirection,
    named: bool,
    order: Option<SortCallback>,
    model: PhantomData<fn() -> M>,
}

impl<M> std::fmt::Debug for Sort<M> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Sort")
            .field("name", &self.name)
            .field("named", &self.named)
            .finish_non_exhaustive()
    }
}

impl<M> Sort<M> {
    /// Sorts by `column`, from its lowest value up.
    pub fn asc<C: ModelColumn<M>>(column: C) -> Self {
        Self::column(column.name(), SortDirection::Asc)
    }

    /// Sorts by `column`, from its highest value down.
    pub fn desc<C: ModelColumn<M>>(column: C) -> Self {
        Self::column(column.name(), SortDirection::Desc)
    }

    /// Sorts as its [`query_with`](Self::query_with) orders the query, in `direction`: an order that
    /// no column holds, such as the upcoming meetups soonest first and then the past ones.
    /// `sort=name` asks for it too. Without `query_with`, it orders nothing, which the panel refuses
    /// at boot.
    pub fn named(name: &'static str, direction: SortDirection) -> Self {
        Self {
            named: true,
            ..Self::column(name, direction)
        }
    }

    fn column(name: &'static str, direction: SortDirection) -> Self {
        Self {
            name,
            direction,
            named: false,
            order: None,
            model: PhantomData,
        }
    }

    pub(crate) fn level(&self) -> DefaultLevel {
        DefaultLevel {
            name: self.name,
            direction: self.direction,
            named: self.named,
            order: self.order.clone(),
        }
    }
}

impl<M: HasQuery> Sort<M> {
    /// Orders a named sort's records with `order`, which takes the model's query and the direction
    /// that the level or the query string asks for, as Filament's `sortable(query: ..)` does:
    /// `query_with(|query, direction| query.order_by(Meetup::starts_at.order(direction)))`.
    pub fn query_with<F>(mut self, order: F) -> Self
    where
        F: Fn(M::Query, Direction) -> M::Query + Send + Sync + 'static,
    {
        self.order = Some(SortCallback::new(self.name, order));
        self
    }
}

/// A level of a table's default sort.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct DefaultLevel {
    pub name: &'static str,
    pub direction: SortDirection,
    /// Whether the level is a named sort, rather than the model column `name`.
    pub named: bool,
    /// What orders a named sort's records, its `query_with`.
    pub order: Option<SortCallback>,
}

impl DefaultLevel {
    pub(crate) fn to_schema(&self) -> crate::schema::DefaultSort {
        crate::schema::DefaultSort {
            column: self.name.into(),
            descending: self.direction.is_descending(),
        }
    }
}

/// What orders the records by a level of a sort.
#[derive(Debug, Clone, PartialEq)]
pub enum SortTarget {
    /// The model columns, or relation columns, in turn, as a column's
    /// [`sortable_by`](super::TextColumn::sortable_by) names them.
    Columns(Vec<&'static str>),
    /// A named sort's [`query_with`](Sort::query_with).
    Query(SortCallback),
}

/// The levels of `value`, a query string's `sort`, as in `-published_at,title`: at most
/// [`MAX_SORT_LEVELS`], each named once, the first time.
pub(crate) fn parse_levels(value: &str) -> Vec<SortLevel> {
    let mut levels: Vec<SortLevel> = Vec::new();
    for part in value.split(',').map(str::trim).filter(|part| !part.is_empty()) {
        if levels.len() == MAX_SORT_LEVELS {
            break;
        }
        let level = parse_level(part);
        if !level.name.is_empty() && !levels.iter().any(|known| known.name == level.name) {
            levels.push(level);
        }
    }
    levels
}

/// `value` as one level: `name`, or `-name` from the highest value down.
pub(crate) fn parse_level(value: &str) -> SortLevel {
    SortLevel {
        name: value.trim_start_matches('-').to_owned(),
        descending: value.starts_with('-'),
    }
}

/// `levels` as the query string writes them, as in `-published_at,title`.
pub fn sort_param(levels: &[SortLevel]) -> String {
    levels.iter().map(level_param).collect::<Vec<_>>().join(",")
}

/// One level as the query string writes it: `name`, or `-name` from the highest value down.
pub fn level_param(level: &SortLevel) -> String {
    match level.descending {
        true => format!("-{}", level.name),
        false => level.name.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model_column::fixtures::Post;

    fn level(name: &str, descending: bool) -> SortLevel {
        SortLevel {
            name: name.into(),
            descending,
        }
    }

    #[test]
    fn a_sort_splits_into_levels_each_named_once() {
        assert_eq!(
            parse_levels("-published_at, title,,-title,id"),
            [level("published_at", true), level("title", false), level("id", false)]
        );
        assert_eq!(parse_levels("-"), []);
        let many = "a,b,c,d,e,f,g";
        assert_eq!(parse_levels(many).len(), MAX_SORT_LEVELS);
    }

    #[test]
    fn levels_write_back_as_the_query_string_reads_them() {
        let levels = [level("published_at", true), level("title", false)];
        assert_eq!(sort_param(&levels), "-published_at,title");
        assert_eq!(parse_levels(&sort_param(&levels)), levels);
    }

    #[test]
    fn a_default_level_names_a_column_or_a_named_sort() {
        let stage = Sort::<Post>::asc(Post::TITLE).level();
        assert_eq!(
            (stage.name, stage.direction, stage.named),
            ("title", SortDirection::Asc, false)
        );
        let latest = Sort::<Post>::desc(Post::CREATED_AT).level();
        assert_eq!(latest.direction, SortDirection::Desc);
        let next = Sort::<Post>::named("next_occurrence", SortDirection::Asc).level();
        assert!(next.named && next.order.is_none());
    }

    #[test]
    fn a_named_sorts_closure_gets_the_direction() {
        let next = Sort::<Post>::named("next_occurrence", SortDirection::Asc)
            .query_with(|mut query, direction| {
                query.push(format!("next occurrence {direction:?}"));
                query
            })
            .level();
        let order = next.order.expect("the named sort orders through its closure");
        assert_eq!(order.name(), "next_occurrence");
        assert_eq!(
            order.apply(Vec::<String>::new(), Direction::Desc),
            ["next occurrence Desc"]
        );
    }
}
