use std::marker::PhantomData;

use serde::Serialize;
use serde_json::Value;

use super::callback::{Argument, QueryClosure};
use crate::i18n::Label;
use crate::model_column::{HasQuery, ModelColumn, label_for};
use crate::resource::{AnyAbility, BoxAbility};
use crate::schema::{self, Color, Icon};
use crate::table::Constraint;

/// A tab above a list, which keeps the records that its filters match, as Filament's list tabs do.
/// [`Table::tabs`](super::Table::tabs) adds them, the `tab` query string names the open one, and
/// the first is open without it.
///
/// ```ignore
/// table.tabs([
///     Tab::new("all"),
///     Tab::new("published").filter(Post::published, true).badge_count(),
///     Tab::new("drafts").filter(Post::published, false),
/// ])
/// ```
pub struct Tab<M> {
    pub(super) spec: TabSpec,
    model: PhantomData<fn() -> M>,
}

#[derive(Clone)]
pub(super) struct TabSpec {
    name: &'static str,
    label: Option<Label>,
    icon: Option<Icon>,
    constraints: Vec<Constraint>,
    closure: Option<QueryClosure>,
    badge_count: bool,
    badge_color: Option<Color>,
    visible_for: Option<AnyAbility>,
}

impl<M> std::fmt::Debug for Tab<M> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Tab")
            .field("name", &self.spec.name)
            .field("badge_count", &self.spec.badge_count)
            .finish_non_exhaustive()
    }
}

/// What [`Tab::constraint`] keeps of a column's values `V`.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum Is<V> {
    /// No value.
    Null,
    /// Any value.
    NotNull,
    /// A value greater than this one.
    Above(V),
    /// This value or a greater one.
    AtLeast(V),
    /// A value less than this one.
    Below(V),
    /// This value or a less one.
    AtMost(V),
    /// One of these values.
    OneOf(Vec<V>),
}

impl<M> Tab<M> {
    /// The tab that `tab=name` opens. Its label defaults to the name, as in "Published".
    pub fn new(name: &'static str) -> Self {
        Self {
            spec: TabSpec {
                name,
                label: None,
                icon: None,
                constraints: Vec::new(),
                closure: None,
                badge_count: false,
                badge_color: None,
                visible_for: None,
            },
            model: PhantomData,
        }
    }

    /// The tab's text.
    pub fn label(mut self, label: impl Into<Label>) -> Self {
        self.spec.label = Some(label.into());
        self
    }

    /// The icon before the tab's text.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.spec.icon = Some(icon);
        self
    }

    /// Keeps the records whose `column` equals `value`, or is null for `None`. Call it again to
    /// keep the records that match every one.
    ///
    /// # Panics
    ///
    /// When `value` doesn't serialize to JSON.
    #[track_caller]
    pub fn filter<C>(mut self, column: C, value: C::Value) -> Self
    where
        C: ModelColumn<M>,
        C::Value: Serialize,
    {
        let constraint = match serde_json::to_value(value) {
            Ok(Value::Null) => Constraint::IsNull(column.name()),
            Ok(value) => Constraint::Equals(column.name(), value),
            Err(error) => panic!("a tab's filter value must serialize to JSON: {error}"),
        };
        self.spec.constraints.push(constraint);
        self
    }

    /// Keeps the records whose `column` is as `is` says, as in `constraint(Post::reviewer_id,
    /// Is::Null)` or `constraint(Post::published_at, Is::Above(Some(now)))`. Call it again to keep the
    /// records that match every one.
    ///
    /// # Panics
    ///
    /// When a value doesn't serialize to JSON.
    #[track_caller]
    pub fn constraint<C>(mut self, column: C, is: Is<C::Value>) -> Self
    where
        C: ModelColumn<M>,
        C::Value: Serialize,
    {
        let name = column.name();
        let json = |value: C::Value| {
            serde_json::to_value(value)
                .unwrap_or_else(|error| panic!("a tab's constraint value must serialize to JSON: {error}"))
        };
        self.spec.constraints.push(match is {
            Is::Null => Constraint::IsNull(name),
            Is::NotNull => Constraint::IsNotNull(name),
            Is::Above(value) => Constraint::Gt(name, json(value)),
            Is::AtLeast(value) => Constraint::Gte(name, json(value)),
            Is::Below(value) => Constraint::Lt(name, json(value)),
            Is::AtMost(value) => Constraint::Lte(name, json(value)),
            Is::OneOf(values) => Constraint::In(name, values.into_iter().map(json).collect()),
        });
        self
    }

    /// Shows how many records the tab keeps beside its label: every counted tab in one deferred query,
    /// however the table pages.
    pub fn badge_count(mut self) -> Self {
        self.spec.badge_count = true;
        self
    }

    /// The color of the tab's badge, gray without one, as a queue that needs attention in warning.
    pub fn badge_color(mut self, color: Color) -> Self {
        self.spec.badge_color = Some(color);
        self
    }

    /// Shows the tab only to the users whom `ability` allows, a policy method that takes no record, as
    /// in `OrderPolicy::view_finances`. It is checked on each request. Anyone else's list has no such
    /// tab and opens on the first of theirs when it is the default.
    ///
    /// It tidies the list. The policy and the resource's `query` guard the records.
    pub fn visible_for<U, F, K>(mut self, ability: F) -> Self
    where
        U: Send + Sync + 'static,
        F: crate::IntoAbility<U, (), K>,
        K: 'static,
    {
        self.spec.visible_for = Some(AnyAbility::new(ability));
        self
    }
}

impl<M: HasQuery> Tab<M> {
    /// Keeps the records that `scope` keeps of the model's query, beside the tab's columns'
    /// constraints, for a condition that no column holds, such as one on the time of the request, as
    /// Filament's `modifyQueryUsing` does. A scope of the model fits as it is, as in
    /// `scope(Post::trending)`.
    ///
    /// ```ignore
    /// Tab::new("scheduled").scope(|query| query.filter(Post::published_at.gt(Timestamp::now())))
    /// ```
    ///
    /// Beside [`query_with`](Self::query_with), both apply, in the order of the calls.
    pub fn scope<F>(mut self, scope: F) -> Self
    where
        F: Fn(M::Query) -> M::Query + Send + Sync + 'static,
    {
        self.spec.closure = Some(QueryClosure::scope(scope).after(self.spec.closure.take()));
        self
    }

    /// Keeps the records that `query` keeps for the panel's user, as [`scope`](Self::scope) does for
    /// everyone.
    ///
    /// ```ignore
    /// Tab::new("mine").query_with(|query, user: &User| query.filter(Post::user_id.eq(user.id)))
    /// ```
    ///
    /// A guest's list runs none: the tab keeps no record for a guest.
    /// Beside [`scope`](Self::scope), both apply, in the order of the calls.
    pub fn query_with<U, F>(mut self, query: F) -> Self
    where
        U: Send + Sync + 'static,
        F: Fn(M::Query, &U) -> M::Query + Send + Sync + 'static,
    {
        let closure = QueryClosure::new(move |builder: M::Query, user: &U, _: &Argument| query(builder, user));
        self.spec.closure = Some(closure.after(self.spec.closure.take()));
        self
    }
}

impl TabSpec {
    /// The tab's value in the `tab` query string.
    pub fn name(&self) -> &'static str {
        self.name
    }

    pub(super) fn visible_for(&self) -> Option<&AnyAbility> {
        self.visible_for.as_ref()
    }

    pub(super) fn visible_ability<U: 'static>(&self) -> Option<&BoxAbility<U>> {
        self.visible_for.as_ref()?.of::<U>()
    }

    pub(super) async fn is_visible_for<U: Send + Sync + 'static>(&self, user: Option<&U>) -> laravel::Result<bool> {
        match &self.visible_for {
            Some(ability) => {
                let setter = || format!("the `visible_for` of the `{}` tab", self.name);
                ability.allows(user, setter).await
            }
            None => Ok(true),
        }
    }

    pub(super) fn constraints(&self) -> Vec<Constraint> {
        let mut constraints = self.constraints.clone();
        if let Some(closure) = &self.closure {
            constraints.push(Constraint::Query(closure.bind(self.name, Argument::None)));
        }
        constraints
    }

    pub(super) fn keeps_all(&self) -> bool {
        self.constraints.is_empty() && self.closure.is_none()
    }

    pub(super) fn closure(&self) -> Option<&QueryClosure> {
        self.closure.as_ref()
    }

    pub(super) fn to_schema(&self) -> schema::TableTab {
        schema::TableTab {
            name: self.name.into(),
            label: self.label.as_ref().map_or_else(|| label_for(self.name), Label::text),
            icon: self.icon,
            badge_count: self.badge_count,
            badge_color: self.badge_color,
        }
    }
}

impl<M> Clone for Tab<M> {
    fn clone(&self) -> Self {
        Self {
            spec: self.spec.clone(),
            model: PhantomData,
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::model_column::fixtures::Post;

    #[test]
    fn a_tab_filters_on_its_columns_and_serializes() {
        let tab = Tab::<Post>::new("scheduled")
            .icon(Icon::Clock)
            .filter(Post::PUBLISHED, false)
            .filter(Post::FEATURED, None)
            .badge_count();
        assert_eq!(
            tab.spec.constraints(),
            [
                Constraint::Equals("published", json!(false)),
                Constraint::IsNull("featured")
            ]
        );
        assert_eq!(
            serde_json::to_value(tab.spec.to_schema()).unwrap(),
            json!({ "name": "scheduled", "label": "Scheduled", "icon": "clock", "badgeCount": true })
        );
        let all = serde_json::to_value(Tab::<Post>::new("all").label("Everything").spec.to_schema()).unwrap();
        assert_eq!(all, json!({ "name": "all", "label": "Everything" }));
    }

    #[test]
    fn a_tab_constrains_its_columns() {
        let tab = Tab::<Post>::new("review")
            .constraint(Post::PUBLISHED_AT, Is::Null)
            .constraint(Post::VIEWS, Is::AtLeast(10))
            .constraint(Post::TITLE, Is::OneOf(vec!["a".to_owned(), "b".to_owned()]))
            .badge_color(Color::Warning);
        assert_eq!(
            tab.spec.constraints(),
            [
                Constraint::IsNull("published_at"),
                Constraint::Gte("views", json!(10)),
                Constraint::In("title", vec![json!("a"), json!("b")]),
            ]
        );
        assert_eq!(tab.spec.to_schema().badge_color, Some(Color::Warning));
    }

    #[test]
    fn a_tab_queries_through_its_closure() {
        let tab =
            Tab::<Post>::new("scheduled")
                .filter(Post::PUBLISHED, false)
                .query_with(|mut query, user: &String| {
                    query.push(format!("scheduled for {user}"));
                    query
                });
        let constraints = tab.spec.constraints();
        let [columns, Constraint::Query(callback)] = &constraints[..] else {
            panic!("the tab's closure comes after its columns");
        };
        assert_eq!(*columns, Constraint::Equals("published", json!(false)));
        assert_eq!(callback.owner(), "scheduled");
        assert_eq!(callback.queried(&"ann".to_owned()), ["scheduled for ann"]);
        assert!(tab.spec.closure().is_some() && Tab::<Post>::new("all").spec.closure().is_none());
    }

    #[test]
    fn a_tab_applies_its_scope_and_its_closure_of_the_user() {
        let tab = Tab::<Post>::new("mine")
            .query_with(|mut query, user: &String| {
                query.push(format!("posts of {user}"));
                query
            })
            .scope(|mut query| {
                query.push("late".to_owned());
                query
            });
        let constraints = tab.spec.constraints();
        let [Constraint::Query(callback)] = &constraints[..] else {
            panic!("the tab has one constraint");
        };
        assert_eq!(callback.queried(&"ann".to_owned()), ["posts of ann", "late"]);
    }
}
