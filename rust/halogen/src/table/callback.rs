//! The closures that a table's filters, tabs, search and sorts query the records with, as their
//! `query_with` gives them: typed by the model's query and the panel's user, which the list applies
//! once it knows both, and which the panel checks against its own user type at boot.

use std::any::{Any, TypeId, type_name};
use std::fmt;
use std::sync::Arc;

use laravel::db::Direction;

use super::FilterValue;

/// What a query closure is given beside the query and the user: the filter's value, a ternary
/// filter's choice, or the search.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Argument {
    /// Nothing, as a tab's closure takes.
    None,
    /// The filter's value in the query string.
    Value(FilterValue),
    /// A ternary filter's choice: yes, no, or either while it is blank.
    Choice(Option<bool>),
    /// The search.
    Search(String),
}

type Run =
    dyn Fn(Box<dyn Any + Send>, &(dyn Any + Send + Sync), &Argument) -> Option<Box<dyn Any + Send>> + Send + Sync;

/// A query closure with its query's and its user's types erased, and the user's type kept, which the
/// panel checks at boot.
#[derive(Clone)]
pub(crate) struct QueryClosure {
    user: TypeId,
    user_type: &'static str,
    query_type: &'static str,
    run: Arc<Run>,
}

impl fmt::Debug for QueryClosure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("QueryClosure")
            .field("user_type", &self.user_type)
            .finish_non_exhaustive()
    }
}

impl QueryClosure {
    /// The closure `run` over a query `Q` and a user `U`.
    pub(crate) fn new<Q, U>(run: impl Fn(Q, &U, &Argument) -> Q + Send + Sync + 'static) -> Self
    where
        Q: Send + 'static,
        U: Send + Sync + 'static,
    {
        Self {
            user: TypeId::of::<U>(),
            user_type: type_name::<U>(),
            query_type: type_name::<Q>(),
            run: Arc::new(move |query, user, argument| {
                let (Ok(query), Some(user)) = (query.downcast::<Q>(), user.downcast_ref::<U>()) else {
                    return None;
                };
                Some(Box::new(run(*query, user, argument)))
            }),
        }
    }

    /// The closure with `argument` bound, which `owner`, the filter, tab or search, applies.
    pub(crate) fn bind(&self, owner: &'static str, argument: Argument) -> QueryCallback {
        QueryCallback {
            owner,
            argument,
            closure: self.clone(),
        }
    }

    /// Why the closure can't run for the panel's user `U`: it takes a user of another type. `what`
    /// names the closure, as in "PostResource's `mine` filter's `query_with`".
    pub(crate) fn user_problem<U: 'static>(&self, what: &str) -> Option<String> {
        (self.user != TypeId::of::<U>()).then(|| {
            format!(
                "{what} takes a `{}`, but the panel's user is a `{}`",
                self.user_type,
                type_name::<U>()
            )
        })
    }
}

/// A filter's, a tab's or the search's query closure with what it is given bound, which a list
/// applies to its model's query for the user who lists the records, as a
/// [`Constraint::Query`](super::Constraint::Query) carries it.
#[derive(Clone)]
pub struct QueryCallback {
    owner: &'static str,
    argument: Argument,
    closure: QueryClosure,
}

impl QueryCallback {
    /// The name of the filter or the tab whose closure it is, or `search` for the table's search.
    pub fn owner(&self) -> &'static str {
        self.owner
    }

    /// `query` as the closure narrows it for `user`.
    ///
    /// # Errors
    ///
    /// A `500` when the closure takes another query or user type, which the panel refuses at boot.
    pub fn apply<Q: Send + 'static, U: Send + Sync + 'static>(&self, query: Q, user: &U) -> laravel::Result<Q> {
        let mismatch = || {
            laravel::abort_with(
                500,
                format!(
                    "the `{}` query closure takes a `{}` and a `{}`, not a `{}` and a `{}`",
                    self.owner,
                    self.closure.query_type,
                    self.closure.user_type,
                    type_name::<Q>(),
                    type_name::<U>()
                ),
            )
        };
        let queried = (self.closure.run)(Box::new(query), user, &self.argument).ok_or_else(mismatch)?;
        queried.downcast().map(|query| *query).map_err(|_| mismatch())
    }
}

impl fmt::Debug for QueryCallback {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("QueryCallback")
            .field("owner", &self.owner)
            .field("argument", &self.argument)
            .finish_non_exhaustive()
    }
}

/// Two callbacks are alike when they are the same owner's with the same argument.
impl PartialEq for QueryCallback {
    fn eq(&self, other: &Self) -> bool {
        self.owner == other.owner && self.argument == other.argument
    }
}

type Order = dyn Fn(Box<dyn Any + Send>, Direction) -> Box<dyn Any + Send> + Send + Sync;

/// A named sort's closure, as [`Sort::query_with`](super::Sort::query_with) gives it, which orders
/// its model's query in a direction.
#[derive(Clone)]
pub struct SortCallback {
    name: &'static str,
    order: Arc<Order>,
}

impl SortCallback {
    pub(crate) fn new<Q: Send + 'static>(
        name: &'static str,
        order: impl Fn(Q, Direction) -> Q + Send + Sync + 'static,
    ) -> Self {
        Self {
            name,
            order: Arc::new(move |query, direction| match query.downcast::<Q>() {
                Ok(query) => Box::new(order(*query, direction)) as Box<dyn Any + Send>,
                Err(query) => query,
            }),
        }
    }

    /// The sort's name, which `sort=name` asks for.
    pub fn name(&self) -> &'static str {
        self.name
    }

    /// `query` ordered in `direction`. A `Sort<M>`'s closure takes `M`'s query, which the table of
    /// `M` gives it, and leaves a query of any other type as it is.
    pub fn apply<Q: Send + 'static>(&self, query: Q, direction: Direction) -> Q {
        match (self.order)(Box::new(query), direction).downcast::<Q>() {
            Ok(query) => *query,
            Err(_) => unreachable!("a sort's closure gives back a query of the type it takes"),
        }
    }
}

impl fmt::Debug for SortCallback {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("SortCallback")
            .field("name", &self.name)
            .finish_non_exhaustive()
    }
}

/// Two sort callbacks are alike when they are one closure.
impl PartialEq for SortCallback {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name && Arc::ptr_eq(&self.order, &other.order)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_callback_runs_for_its_query_and_user_and_refuses_others() {
        let closure = QueryClosure::new(|mut query: Vec<String>, user: &String, argument| {
            query.push(format!("{user}: {argument:?}"));
            query
        });
        let callback = closure.bind("mine", Argument::Choice(Some(true)));
        assert_eq!(
            callback.apply(Vec::<String>::new(), &"ann".to_owned()).unwrap(),
            ["ann: Choice(Some(true))"]
        );
        assert!(callback.apply(Vec::<String>::new(), &7_u32).is_err());
        assert!(callback.apply(0_u8, &"ann".to_owned()).is_err());
        assert_eq!(callback.owner(), "mine");
        assert_eq!(callback, closure.bind("mine", Argument::Choice(Some(true))));
        assert_ne!(callback, closure.bind("mine", Argument::Choice(None)));
    }

    #[test]
    fn a_closure_of_another_user_type_is_a_problem() {
        let closure = QueryClosure::new(|query: Vec<String>, _: &String, _| query);
        let what = "Posts's `mine` filter's `query_with`";
        assert_eq!(closure.user_problem::<String>(what), None);
        assert_eq!(
            closure.user_problem::<u32>(what).as_deref(),
            Some(
                "Posts's `mine` filter's `query_with` takes a `alloc::string::String`, but the panel's user is a `u32`"
            )
        );
    }

    #[test]
    fn a_sort_callback_orders_its_query_in_a_direction() {
        let sort = SortCallback::new("next", |mut query: Vec<String>, direction| {
            query.push(format!("{direction:?}"));
            query
        });
        assert_eq!(sort.apply(Vec::<String>::new(), Direction::Desc), ["Desc"]);
        assert_eq!(sort.apply(3_u8, Direction::Asc), 3);
        assert_eq!(sort, sort.clone());
    }
}
