use std::marker::PhantomData;

use serde::Serialize;
use serde_json::Value;

use crate::i18n::Label;
use crate::model_column::{ModelColumn, label_for};
use crate::schema::{self, Icon};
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
    model: PhantomData<fn() -> M>,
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

    /// Shows how many records the tab keeps beside its label. Only a table that counts its records,
    /// as one paginated by page number does, can count them.
    pub fn badge_count(mut self) -> Self {
        self.badge_count = true;
        self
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
}
