// The group orders the records before the sort, so that each group's records follow each other.

use std::marker::PhantomData;

use laravel::time::Timestamp;
use laravel::time::civil;
use serde::Serialize;
use serde_json::Value;

use super::filters::date_filter::{End, Moments};
use crate::form::relation_name;
use crate::i18n::{Label, timezone};
use crate::model_column::{DateTime, HasRelation, RelationKey, RelationSource, RelationValue};
use crate::schema::props::RecordGroup;
use crate::table::{Constraint, option_text};
use crate::{ModelColumn, schema};

/// A group that a [`Table`](super::Table)'s records may be grouped by, through its
/// [`groups`](super::Table::groups): a column of the model `M`, whose values `V` tell the groups
/// apart, the days of a date column, or the records that a relation relates.
///
/// ```ignore
/// table.groups((
///     Group::new(Post::stage).labels(Stage::options()).collapsible(),
///     Group::date(Comment::created_at).descending(),
///     Group::relationship(Post::category, Category::name),
/// ))
/// ```
pub struct Group<M, V> {
    spec: GroupSpec,
    value: PhantomData<fn() -> (M, V)>,
}

impl<M, V> std::fmt::Debug for Group<M, V> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("Group").finish_non_exhaustive()
    }
}

/// A [`Group`] without the types of its model and column, as a table keeps it.
#[derive(Debug, Clone)]
pub struct GroupSpec {
    name: &'static str,
    label: Option<Label>,
    collapsible: bool,
    collapsed: bool,
    descending: bool,
    days: Option<Moments>,
    labels: Vec<(Value, Label)>,
    relation: Option<GroupRelation>,
}

#[derive(Debug, Clone, Copy)]
struct GroupRelation {
    source: RelationSource,
    name: &'static str,
}

impl<M, V> Group<M, V> {
    /// Groups the records by the values of `column`, in the column's order, each group titled by
    /// its value, or by its label once [`labels`](Self::labels) gives the values theirs.
    pub fn new<C: ModelColumn<M, Value = V>>(column: C) -> Self {
        Self::of(column.name(), None)
    }

    /// Groups the records by the day of `column`, a timestamp, date or date-time column, in the
    /// time zone of the panel's request: the comments received on one day follow each other.
    pub fn date<C: ModelColumn<M, Value = V>>(column: C) -> Self
    where
        V: DateTime,
    {
        Self::of(column.name(), Some(Moments::of::<V>()))
    }

    /// Groups the records by the record that `relation`, a `#[belongs_to]` relation such as
    /// `Post::category`, relates to each, in the order of `column`, the related model's column that
    /// titles each group, as in `Group::relationship(Post::category, Category::name)`. The records
    /// without a related record form the last group, and two related records with one title are
    /// two groups. Write both as paths: `#[halogen::resource]` names the group after the
    /// relationship's column, `category__name`, and the panel fails to boot when the relation isn't
    /// a `#[belongs_to]` one.
    pub fn relationship<R, Q, C>(_relation: R, column: C) -> Self
    where
        R: Fn(&M) -> Q + 'static,
        M: HasRelation<R>,
        C: ModelColumn<<M as HasRelation<R>>::Related, Value = V>,
    {
        let mut group = Self::of(column.name(), None);
        group.spec.relation = Some(GroupRelation {
            source: RelationSource::of::<R>(RelationValue::Column(column.name())),
            name: relation_name::<R>(),
        });
        group
    }

    fn of(name: &'static str, days: Option<Moments>) -> Self {
        Self {
            spec: GroupSpec {
                name,
                label: None,
                collapsible: false,
                collapsed: false,
                descending: false,
                days,
                labels: Vec::new(),
                relation: None,
            },
            value: PhantomData,
        }
    }

    /// The group's text in the list's grouping control, its column's name in sentence case
    /// without one, or a group by a related record's, its relation's name.
    pub fn label(mut self, label: impl Into<Label>) -> Self {
        self.spec.label = Some(label.into());
        self
    }

    /// Titles each group by its value's label, as in `Stage::options()` for a type that implements
    /// [`HasOptions`](crate::HasOptions), and orders the groups as the labels are, rather than by
    /// the value: the stages of the editors' plan in their workflow's order. The values without a
    /// label follow them. A cursor-paginated table can't order its groups by labels, which the
    /// panel checks at boot.
    ///
    /// # Panics
    ///
    /// When a value doesn't serialize to JSON, so that the panel fails to boot.
    #[track_caller]
    pub fn labels<K: Into<V>, L: Into<Label>>(mut self, labels: impl IntoIterator<Item = (K, L)>) -> Self
    where
        V: Serialize,
    {
        for (value, label) in labels {
            let value = serde_json::to_value(value.into()).expect("a group's value serializes to JSON");
            self.spec.labels.retain(|(known, _)| *known != value);
            self.spec.labels.push((value, label.into()));
        }
        self
    }

    /// Lets the user collapse and expand each group's records under its row.
    pub fn collapsible(mut self) -> Self {
        self.spec.collapsible = true;
        self
    }

    /// Makes the groups collapsible and starts them collapsed, so that the list opens on their titles
    /// alone.
    pub fn collapsed(mut self) -> Self {
        self.spec.collapsible = true;
        self.spec.collapsed = true;
        self
    }

    /// Orders the groups from the highest value down once the user chooses the group, as a queue's
    /// days newest first. The user may still turn the order around.
    pub fn descending(mut self) -> Self {
        self.spec.descending = true;
        self
    }

    pub(crate) fn into_spec(self) -> GroupSpec {
        self.spec
    }
}

/// How the records of a grouped list are ordered before the sort, which `#[halogen::resource]`'s
/// read applies.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct GroupOrder {
    /// The model column whose values tell the groups apart, or for a group by a related record, the
    /// relationship's column, as in `category__name`.
    pub column: &'static str,
    /// For a group by a related record, the relation, whose foreign key orders the groups after
    /// their titles and tells apart the related records of one title.
    pub relation: Option<&'static str>,
    /// Whether the groups run from the highest value down, or from the last label up.
    pub descending: bool,
    /// The values in the order of their labels, which come before the other values, or none to
    /// order the groups by the column alone.
    pub labels: Vec<Value>,
}

impl GroupSpec {
    pub(crate) fn name(&self) -> &'static str {
        self.name
    }

    pub(crate) fn relation(&self) -> Option<&'static str> {
        self.relation.map(|relation| relation.name)
    }

    // The records of the group of the day `key`, as `record_groups` keys a group by the day of a moment: those from the
    // day's first moment to its last in the panel's time zone, or on that date for a column of dates. `None` for a group
    // by a column's values, and for a key that names no day.
    pub(crate) fn day(&self, key: &str) -> Option<Constraint> {
        let (days, day) = (self.days?, End::Day(key.parse::<civil::Date>().ok()?));
        Some(Constraint::Between(self.name, days.first(day)?, days.last(day)?))
    }

    pub(crate) fn is_by_day(&self) -> bool {
        self.days.is_some()
    }

    pub(crate) fn is_labelled(&self) -> bool {
        !self.labels.is_empty()
    }

    #[track_caller]
    pub(crate) fn name_relation(&mut self, keys: &[RelationKey]) {
        let Some(relation) = self.relation else {
            return;
        };
        self.name = relation.source.key(keys).unwrap_or_else(|| {
            panic!(
                "a table can't name the group by `{}`'s `{}`: write its relation as a path, as in \
                 `Group::relationship(Post::category, Category::name)`, in the `table()` of a `#[halogen::resource]`",
                relation.name, self.name
            )
        });
    }

    pub(crate) fn order(&self, descending: bool) -> GroupOrder {
        GroupOrder {
            column: self.name,
            relation: self.relation(),
            descending,
            labels: self.labels.iter().map(|(value, _)| value.clone()).collect(),
        }
    }

    pub(crate) fn to_schema(&self) -> schema::TableGroup {
        schema::TableGroup {
            name: self.name.into(),
            label: self.label.as_ref().map_or_else(
                || Label::attribute(self.relation().unwrap_or(self.name)).text(),
                Label::text,
            ),
            collapsible: self.collapsible,
            collapsed: self.collapsed,
            date: self.is_by_day(),
            descending: self.descending,
        }
    }

    pub(crate) fn record_groups(&self, values: impl IntoIterator<Item = (Value, Value)>) -> Vec<RecordGroup> {
        let mut groups: Vec<RecordGroup> = Vec::new();
        for (index, (value, title)) in values.into_iter().enumerate() {
            let key = self.key(&value);
            match groups.last_mut() {
                Some(group) if group.key == key => group.count += 1,
                _ => groups.push(RecordGroup {
                    title: key.as_ref().and_then(|key| self.title(&title, key)),
                    key,
                    start: index as u64,
                    count: 1,
                    ..RecordGroup::default()
                }),
            }
        }
        groups
    }

    fn key(&self, value: &Value) -> Option<String> {
        let text = match value {
            Value::Null => return None,
            Value::String(text) => text.clone(),
            value => value.to_string(),
        };
        if !self.is_by_day() {
            return Some(text);
        }
        if let Ok(timestamp) = text.parse::<Timestamp>() {
            return Some(timestamp.to_zoned_datetime(timezone()).date().to_string());
        }
        text.parse::<civil::DateTime>()
            .map(|at| at.date())
            .or_else(|_| text.parse::<civil::Date>())
            .ok()
            .map(|date| date.to_string())
            .or(Some(text))
    }

    fn title(&self, value: &Value, key: &str) -> Option<String> {
        if let Some((_, label)) = self.labels.iter().find(|(labelled, _)| labelled == value) {
            return Some(label.text());
        }
        match self.relation {
            Some(_) => option_text(value),
            None => Some(key.to_owned()),
        }
    }
}

/// Groups that [`Table::groups`](super::Table::groups) accepts: a tuple of up to 32 groups, whose
/// columns may be of different types, or an array or `Vec` of groups of one column type.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a list of groups for this model",
    label = "expected a tuple, array or `Vec` of groups bound to this table's model",
    note = "write the groups as a tuple to mix column types: `(Group::new(Post::stage), \
            Group::date(Post::created_at))`",
    note = "for one group, write `[group]`"
)]
pub trait IntoGroups<M> {
    /// The groups, without the types of their columns.
    fn into_specs(self) -> Vec<GroupSpec>;
}

impl<M, V, const N: usize> IntoGroups<M> for [Group<M, V>; N] {
    fn into_specs(self) -> Vec<GroupSpec> {
        self.into_iter().map(Group::into_spec).collect()
    }
}

impl<M, V> IntoGroups<M> for Vec<Group<M, V>> {
    fn into_specs(self) -> Vec<GroupSpec> {
        self.into_iter().map(Group::into_spec).collect()
    }
}

macro_rules! tuple_groups {
    ($($v:ident),+) => {
        impl<M, $($v),+> IntoGroups<M> for ($(Group<M, $v>,)+) {
            fn into_specs(self) -> Vec<GroupSpec> {
                #[expect(non_snake_case, reason = "the bindings reuse the type parameters' names")]
                let ($($v,)+) = self;
                vec![$($v.into_spec()),+]
            }
        }
    };
}

crate::form::tuples!(tuple_groups);

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::model_column::fixtures::{Post, User};

    fn keys(groups: &[RecordGroup]) -> Vec<(Option<&str>, Option<&str>, u64, u64)> {
        groups
            .iter()
            .map(|group| (group.key.as_deref(), group.title.as_deref(), group.start, group.count))
            .collect()
    }

    #[test]
    fn each_run_of_one_value_is_a_group_titled_by_its_label() {
        let group = Group::<Post, String>::new(Post::TITLE)
            .labels([("draft", "Draft"), ("review", "In review")])
            .into_spec();
        let groups = group.record_groups(
            [
                json!("draft"),
                json!("draft"),
                json!("review"),
                json!("other"),
                json!(null),
            ]
            .map(|value| (value.clone(), value)),
        );
        assert_eq!(
            keys(&groups),
            [
                (Some("draft"), Some("Draft"), 0, 2),
                (Some("review"), Some("In review"), 2, 1),
                (Some("other"), Some("other"), 3, 1),
                (None, None, 4, 1),
            ]
        );
        assert_eq!(group.order(true).labels, [json!("draft"), json!("review")]);
    }

    #[test]
    fn a_date_group_keeps_the_day_in_the_panel_time_zone() {
        let group = Group::<Post, Timestamp>::date(Post::CREATED_AT).into_spec();
        let groups = group.record_groups(
            [
                json!("2026-03-04T10:00:00Z"),
                json!("2026-03-04T23:30:00Z"),
                json!("2026-03-05T08:00:00Z"),
            ]
            .map(|value| (value.clone(), value)),
        );
        assert_eq!(
            keys(&groups),
            [
                (Some("2026-03-04"), Some("2026-03-04"), 0, 2),
                (Some("2026-03-05"), Some("2026-03-05"), 2, 1),
            ]
        );
    }

    #[test]
    fn a_day_holds_the_records_from_its_first_moment_to_its_last() {
        let group = Group::<Post, Timestamp>::date(Post::CREATED_AT).into_spec();
        assert_eq!(
            group.day("2026-03-04"),
            Some(Constraint::Between(
                "created_at",
                json!("2026-03-04T00:00:00Z"),
                json!("2026-03-04T23:59:59.999999Z")
            ))
        );
        assert_eq!(group.day("someday"), None);
        let dates = Group::<Post, Option<civil::Date>>::date(Post::EXPIRES_ON).into_spec();
        assert_eq!(
            dates.day("2026-03-04"),
            Some(Constraint::Between(
                "expires_on",
                json!("2026-03-04"),
                json!("2026-03-04")
            ))
        );
        let wall = Group::<Post, Option<civil::DateTime>>::date(Post::REMIND_AT).into_spec();
        assert_eq!(
            wall.day("2026-03-04"),
            Some(Constraint::Between(
                "remind_at",
                json!("2026-03-04T00:00:00"),
                json!("2026-03-04T23:59:59.999999")
            ))
        );
        assert_eq!(
            Group::<Post, String>::new(Post::TITLE).into_spec().day("2026-03-04"),
            None
        );
    }

    #[test]
    fn a_group_names_itself_after_its_column() {
        let group = Group::<Post, String>::new(Post::TITLE)
            .collapsible()
            .descending()
            .into_spec();
        let schema = group.to_schema();
        assert_eq!((schema.name.as_str(), schema.label.as_str()), ("title", "Title"));
        assert!(schema.collapsible && !schema.collapsed && schema.descending && !schema.date);
        let folded = Group::<Post, String>::new(Post::TITLE)
            .collapsed()
            .into_spec()
            .to_schema();
        assert!(folded.collapsible && folded.collapsed);
    }

    #[test]
    fn a_group_by_a_related_record_keys_it_by_its_foreign_key_and_titles_it_by_its_column() {
        let mut group = Group::<Post, String>::relationship(Post::user, User::NAME).into_spec();
        group.name_relation(&[RelationKey::new(
            Post::user,
            RelationValue::Column("name"),
            "user__name",
        )]);
        let schema = group.to_schema();
        assert_eq!((schema.name.as_str(), schema.label.as_str()), ("user__name", "User"));
        let order = group.order(false);
        assert_eq!((order.column, order.relation), ("user__name", Some("user")));
        let groups = group.record_groups([
            (json!(1), json!("Ann")),
            (json!(1), json!("Ann")),
            (json!(2), json!("Ann")),
            (json!(null), json!(null)),
        ]);
        assert_eq!(
            keys(&groups),
            [
                (Some("1"), Some("Ann"), 0, 2),
                (Some("2"), Some("Ann"), 2, 1),
                (None, None, 3, 1),
            ]
        );
    }

    #[test]
    #[should_panic(expected = "write its relation as a path")]
    fn a_group_by_a_related_record_needs_its_relation_named() {
        Group::<Post, String>::relationship(Post::user, User::NAME)
            .into_spec()
            .name_relation(&[]);
    }
}
