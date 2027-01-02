use std::any::{TypeId, type_name};
use std::fmt;
use std::sync::Arc;

use laravel::db::{Builder, Direction};

use super::{ChosenPeriod, FilterValue};
use crate::resource::engine::query::{AnyQuery, ModelQuery};
use crate::resource::engine::viewer::ErasedUser;

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Argument {
    None,
    Value(FilterValue),
    Choice(bool),
    Period(ChosenPeriod),
    Search(String),
}

type Run = dyn Fn(AnyQuery, Option<ErasedUser<'_>>, &Argument) -> Option<AnyQuery> + Send + Sync;

// What a builder's `scope` and `query_with` do to its query: a step of each at most, in the order of their calls.
#[derive(Debug, Clone)]
pub(crate) struct QueryClosure {
    steps: Vec<Step>,
}

#[derive(Clone)]
struct Step {
    // The user that it takes, by its type's ID and name: none for a scope, which takes the query alone.
    user: Option<(TypeId, &'static str)>,
    query_type: &'static str,
    run: Arc<Run>,
}

impl fmt::Debug for Step {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Step")
            .field("user", &self.user)
            .finish_non_exhaustive()
    }
}

impl QueryClosure {
    pub(crate) fn scope<Q: Send + 'static>(run: impl Fn(Q) -> Q + Send + Sync + 'static) -> Self {
        Self::of(Step {
            user: None,
            query_type: type_name::<Q>(),
            run: Arc::new(move |query, _, _| Some(Box::new(run(*query.downcast::<Q>().ok()?)))),
        })
    }

    pub(crate) fn new<Q, U>(run: impl Fn(Q, &U, &Argument) -> Q + Send + Sync + 'static) -> Self
    where
        Q: Send + 'static,
        U: Send + Sync + 'static,
    {
        Self::of(Step {
            user: Some((TypeId::of::<U>(), type_name::<U>())),
            query_type: type_name::<Q>(),
            run: Arc::new(move |query, user, argument| {
                let (query, user) = (query.downcast::<Q>().ok()?, user?.downcast_ref::<U>()?);
                Some(Box::new(run(*query, user, argument)))
            }),
        })
    }

    fn of(step: Step) -> Self {
        Self { steps: vec![step] }
    }

    // The closure of a builder that has `earlier`, whose step of the same setter this one replaces.
    pub(crate) fn after(mut self, earlier: Option<Self>) -> Self {
        let mut steps = earlier.map(|earlier| earlier.steps).unwrap_or_default();
        steps.retain(|step| self.steps.iter().all(|own| own.user.is_some() != step.user.is_some()));
        steps.append(&mut self.steps);
        Self { steps }
    }

    fn user(&self) -> Option<(TypeId, &'static str)> {
        self.steps.iter().find_map(|step| step.user)
    }

    pub(crate) fn bind(&self, owner: &'static str, argument: Argument) -> QueryCallback {
        QueryCallback {
            owner,
            argument,
            closure: self.clone(),
        }
    }

    pub(crate) fn user_problem<U: 'static>(&self, what: &str) -> Option<String> {
        let (user, user_type) = self.user()?;
        (user != TypeId::of::<U>()).then(|| {
            format!(
                "{what} takes a `{user_type}`, but the panel's user is a `{}`: take the panel's user",
                type_name::<U>()
            )
        })
    }
}

/// A filter's, a tab's, a lens's or the search's query closure with what it is given bound, which a list
/// applies to its model's query for the user who lists the records, as a
/// [`Constraint::Query`](super::Constraint::Query) carries it.
#[derive(Clone)]
pub struct QueryCallback {
    owner: &'static str,
    argument: Argument,
    closure: QueryClosure,
}

impl QueryCallback {
    /// The name of the filter, the tab or the lens whose closure it is, or `search` for the table's search.
    pub fn owner(&self) -> &'static str {
        self.owner
    }

    // Whether the closure takes the user, so that a guest's list has nothing to run it with.
    pub(crate) fn takes_user(&self) -> bool {
        self.closure.user().is_some()
    }

    // `query` as the closure narrows it for `user`. The panel refuses a closure of another user type at boot.
    pub(crate) fn apply(&self, query: ModelQuery, user: Option<ErasedUser<'_>>) -> laravel::Result<ModelQuery> {
        let given = query.type_name();
        query.through(&|query| self.run(query, user)).ok_or_else(|| {
            laravel::Error::msg(format!(
                "the `{}` query closure takes a `{}` and a `{}`, not a `{given}` and a `{}`",
                self.owner,
                self.closure.steps.first().map_or(given, |step| step.query_type),
                self.closure.user().map_or("guest", |(_, user_type)| user_type),
                user.map_or("guest", ErasedUser::type_name),
            ))
        })
    }

    // `None` for a query or a user of another type than the closure takes.
    pub(crate) fn run(&self, query: AnyQuery, user: Option<ErasedUser<'_>>) -> Option<AnyQuery> {
        self.closure
            .steps
            .iter()
            .try_fold(query, |query, step| (step.run)(query, user, &self.argument))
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

type Keys = dyn Fn(&str, &[String], Option<ErasedUser<'_>>) -> Option<Builder> + Send + Sync;

// A filter's closure that gives a query of the keys of the records that it keeps, of no model's own.
#[derive(Clone)]
pub(crate) struct KeysClosure {
    user_type: &'static str,
    run: Arc<Keys>,
}

impl fmt::Debug for KeysClosure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("KeysClosure")
            .field("user_type", &self.user_type)
            .finish_non_exhaustive()
    }
}

impl KeysClosure {
    pub(crate) fn new<U: Send + Sync + 'static>(
        keys: impl Fn(&str, &[String], Option<&U>) -> Builder + Send + Sync + 'static,
    ) -> Self {
        Self {
            user_type: type_name::<U>(),
            run: Arc::new(move |slug, values, user| match user {
                Some(user) => Some(keys(slug, values, Some(user.downcast_ref::<U>()?))),
                None => Some(keys(slug, values, None)),
            }),
        }
    }

    pub(crate) fn bind(&self, owner: &'static str, values: Vec<String>) -> KeysCallback {
        KeysCallback {
            owner,
            values,
            closure: self.clone(),
        }
    }
}

/// A filter's query of the keys of the records that it keeps, with the chosen values bound, which a list
/// compares its model's key with, as a [`Constraint::Keys`](super::Constraint::Keys) carries it.
#[derive(Clone)]
pub struct KeysCallback {
    owner: &'static str,
    values: Vec<String>,
    closure: KeysClosure,
}

impl KeysCallback {
    /// The name of the filter whose query it is.
    pub fn owner(&self) -> &'static str {
        self.owner
    }

    // The query of the keys for the resource `slug` and the user who lists its records, none for a guest.
    pub(crate) fn query(&self, slug: &str, user: Option<ErasedUser<'_>>) -> laravel::Result<Builder> {
        (self.closure.run)(slug, &self.values, user).ok_or_else(|| {
            laravel::Error::msg(format!(
                "the `{}` filter's query takes a `{}`, not a `{}`",
                self.owner,
                self.closure.user_type,
                user.map_or("guest", ErasedUser::type_name),
            ))
        })
    }
}

impl fmt::Debug for KeysCallback {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("KeysCallback")
            .field("owner", &self.owner)
            .field("values", &self.values)
            .finish_non_exhaustive()
    }
}

/// Two callbacks are alike when they are the same filter's with the same values.
impl PartialEq for KeysCallback {
    fn eq(&self, other: &Self) -> bool {
        self.owner == other.owner && self.values == other.values
    }
}

type Order = dyn Fn(AnyQuery, Direction) -> Option<AnyQuery> + Send + Sync;

/// A named sort's closure, as [`Sort::order_with`](super::Sort::order_with) gives it, which orders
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
            order: Arc::new(move |query, direction| Some(Box::new(order(*query.downcast::<Q>().ok()?, direction)))),
        }
    }

    /// The sort's name, which `sort=name` asks for.
    pub fn name(&self) -> &'static str {
        self.name
    }

    // `query` ordered in `direction`. A `Sort<M>`'s closure takes `M`'s query, which the table of `M` gives it.
    pub(crate) fn apply(&self, query: ModelQuery, direction: Direction) -> laravel::Result<ModelQuery> {
        let given = query.type_name();
        query
            .through(&|query| self.run(query, direction))
            .ok_or_else(|| laravel::Error::msg(format!("the `{}` sort's closure doesn't order a `{given}`", self.name)))
    }

    // `None` for a query of another type than the closure takes.
    pub(crate) fn run(&self, query: AnyQuery, direction: Direction) -> Option<AnyQuery> {
        (self.order)(query, direction)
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

// The fixtures' queries are the clauses that the closures add to them.
#[cfg(test)]
impl QueryCallback {
    pub(crate) fn queried(&self, user: &String) -> Vec<String> {
        let query = self.run(Box::new(Vec::<String>::new()), Some(ErasedUser::new(user)));
        *query
            .expect("the closure's query and user")
            .downcast()
            .expect("its query")
    }
}

#[cfg(test)]
impl SortCallback {
    pub(crate) fn ordered(&self, direction: Direction) -> Vec<String> {
        let query = self.run(Box::new(Vec::<String>::new()), direction);
        *query.expect("the closure's query").downcast().expect("its query")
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
        let callback = closure.bind("mine", Argument::Choice(true));
        let ann = "ann".to_owned();
        assert_eq!(callback.queried(&ann), ["ann: Choice(true)"]);
        assert!(
            callback
                .run(Box::new(Vec::<String>::new()), Some(ErasedUser::new(&7_u32)))
                .is_none()
        );
        assert!(callback.run(Box::new(0_u8), Some(ErasedUser::new(&ann))).is_none());
        assert_eq!(callback.owner(), "mine");
        assert_eq!(callback, closure.bind("mine", Argument::Choice(true)));
        assert_ne!(callback, closure.bind("mine", Argument::Choice(false)));
    }

    #[test]
    fn a_scope_takes_the_query_alone_and_runs_for_a_guest() {
        let closure = QueryClosure::scope(|mut query: Vec<String>| {
            query.push("low".to_owned());
            query
        });
        let callback = closure.bind("low", Argument::None);
        assert!(!callback.takes_user());
        assert_eq!(closure.user_problem::<u32>("Posts's `low` tab's `query_with`"), None);
        let query = callback.run(Box::new(Vec::<String>::new()), None).expect("its query");
        assert_eq!(*query.downcast::<Vec<String>>().unwrap(), ["low"]);
        assert!(callback.run(Box::new(0_u8), None).is_none());

        let of_the_user = QueryClosure::new(|query: Vec<String>, _: &String, _| query).bind("mine", Argument::None);
        assert!(of_the_user.takes_user());
        assert!(of_the_user.run(Box::new(Vec::<String>::new()), None).is_none());
    }

    #[test]
    fn a_scope_and_a_closure_of_the_user_both_apply_in_the_order_of_their_calls() {
        fn scope(clause: &'static str) -> QueryClosure {
            QueryClosure::scope(move |mut query: Vec<String>| {
                query.push(clause.to_owned());
                query
            })
        }
        fn of_the_user(clause: &'static str) -> QueryClosure {
            QueryClosure::new(move |mut query: Vec<String>, user: &String, _| {
                query.push(format!("{clause} of {user}"));
                query
            })
        }
        let ann = "ann".to_owned();
        let queried = |closure: QueryClosure| closure.bind("mine", Argument::None).queried(&ann);
        let both = of_the_user("posts").after(Some(scope("low")));
        assert_eq!(queried(both.clone()), ["low", "posts of ann"]);
        assert_eq!(
            queried(scope("low").after(Some(of_the_user("posts")))),
            ["posts of ann", "low"]
        );
        assert_eq!(
            queried(scope("high").after(Some(both.clone()))),
            ["posts of ann", "high"]
        );
        assert_eq!(queried(scope("high").after(Some(scope("low")))), ["high"]);
        assert!(both.user_problem::<u32>("it").is_some());
        assert!(both.bind("mine", Argument::None).takes_user());
    }

    #[test]
    fn a_closure_of_another_user_type_is_a_problem() {
        let closure = QueryClosure::new(|query: Vec<String>, _: &String, _| query);
        let what = "Posts's `mine` filter's `query_with`";
        assert_eq!(closure.user_problem::<String>(what), None);
        assert_eq!(
            closure.user_problem::<u32>(what).as_deref(),
            Some(
                "Posts's `mine` filter's `query_with` takes a `alloc::string::String`, but the panel's user is a `u32`: \
                 take the panel's user"
            )
        );
    }

    #[test]
    fn a_sort_callback_orders_its_query_in_a_direction() {
        let sort = SortCallback::new("next", |mut query: Vec<String>, direction| {
            query.push(format!("{direction:?}"));
            query
        });
        assert_eq!(sort.ordered(Direction::Desc), ["Desc"]);
        assert!(sort.run(Box::new(3_u8), Direction::Asc).is_none());
        assert_eq!(sort, sort.clone());
    }
}
