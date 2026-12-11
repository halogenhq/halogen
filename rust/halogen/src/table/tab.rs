use std::marker::PhantomData;

use serde::Serialize;
use serde_json::Value;

use crate::i18n::Label;
use crate::model_column::{ModelColumn, label_for};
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
    name: &'static str,
    label: Option<Label>,
    icon: Option<Icon>,
    constraints: Vec<Constraint>,
    badge_count: bool,
    badge_color: Option<Color>,
    model: PhantomData<fn() -> M>,
}

impl<M> std::fmt::Debug for Tab<M> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Tab")
            .field("name", &self.name)
            .field("badge_count", &self.badge_count)
            .finish_non_exhaustive()
    }
}

/// What [`Tab::constraint`] keeps of a column's values `V`.
#[derive(Debug, Clone, PartialEq)]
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
            name,
            label: None,
            icon: None,
            constraints: Vec::new(),
            badge_count: false,
            badge_color: None,
            model: PhantomData,
        }
    }

    /// The tab's text, as words or a key of the application's [`Catalog`](crate::i18n::Catalog).
    pub fn label(mut self, label: impl Into<Label>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// The icon before the tab's text.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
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
        self.constraints.push(constraint);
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
        self.constraints.push(match is {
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

    /// Keeps the records that the resource's `#[tab(name)]` method keeps, for a condition that no
    /// column holds, such as one on the time of the request.
    ///
    /// ```ignore
    /// #[tab("scheduled")]
    /// fn scheduled(query: Builder<Post>, user: &User) -> Builder<Post> {
    ///     query.filter(Post::published_at.gt(Timestamp::now()))
    /// }
    /// ```
    pub fn query(mut self, name: &'static str) -> Self {
        self.constraints.push(Constraint::TabQuery(name));
        self
    }

    /// Shows how many records the tab keeps beside its label: a deferred count query per counted tab,
    /// however the table pages.
    pub fn badge_count(mut self) -> Self {
        self.badge_count = true;
        self
    }

    /// The color of the tab's badge, gray without one, as a queue that needs attention in warning.
    pub fn badge_color(mut self, color: Color) -> Self {
        self.badge_color = Some(color);
        self
    }

    /// The resource's `#[tab(name)]` methods that the tab runs.
    pub(super) fn methods(&self) -> impl Iterator<Item = &'static str> + '_ {
        self.constraints.iter().filter_map(|constraint| match constraint {
            Constraint::TabQuery(name) => Some(*name),
            _ => None,
        })
    }

    /// The tab's value in the `tab` query string.
    pub fn name(&self) -> &'static str {
        self.name
    }

    pub(super) fn constraints(&self) -> &[Constraint] {
        &self.constraints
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
            name: self.name,
            label: self.label.clone(),
            icon: self.icon,
            constraints: self.constraints.clone(),
            badge_count: self.badge_count,
            badge_color: self.badge_color,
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
            tab.constraints(),
            [
                Constraint::Equals("published", json!(false)),
                Constraint::IsNull("featured")
            ]
        );
        assert_eq!(
            serde_json::to_value(tab.to_schema()).unwrap(),
            json!({ "name": "scheduled", "label": "Scheduled", "icon": "clock", "badgeCount": true })
        );
        let all = serde_json::to_value(Tab::<Post>::new("all").label("Everything").to_schema()).unwrap();
        assert_eq!(all, json!({ "name": "all", "label": "Everything" }));
    }

    #[test]
    fn a_tab_constrains_its_columns_and_runs_its_methods() {
        let tab = Tab::<Post>::new("review")
            .constraint(Post::PUBLISHED_AT, Is::Null)
            .constraint(Post::VIEWS, Is::AtLeast(10))
            .constraint(Post::TITLE, Is::OneOf(vec!["a".to_owned(), "b".to_owned()]))
            .query("needs_review")
            .badge_color(Color::Warning);
        assert_eq!(
            tab.constraints(),
            [
                Constraint::IsNull("published_at"),
                Constraint::Gte("views", json!(10)),
                Constraint::In("title", vec![json!("a"), json!("b")]),
                Constraint::TabQuery("needs_review"),
            ]
        );
        assert_eq!(tab.methods().collect::<Vec<_>>(), ["needs_review"]);
        assert_eq!(tab.to_schema().badge_color, Some(Color::Warning));
    }
}
