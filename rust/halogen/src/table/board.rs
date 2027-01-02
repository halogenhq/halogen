use std::any::{TypeId, type_name};
use std::fmt;
use std::sync::Arc;

use laravel::auth::Access;
use serde::Serialize;
use serde_json::Value;

use super::columns::select_column::{SelectColumn, SelectColumnSpec};
use super::{ColumnSpec, Constraint, Table, TableSpec};
use crate::form::FormValue;
use crate::model_column::{HasKey, KeyOf, ModelColumn, Searchable};
use crate::options::EnumColumn;
use crate::resource::engine::viewer::ErasedUser;
use crate::resource::{ErasedRecord, RecordOptions, TableQuery};
use crate::schema::props::ListLayout;
use crate::schema::{self, Color, Icon};

/// A layout that groups a table's records into columns, one for each value of a column, which the list
/// offers beside its rows at `?layout=board`. Its cards take the title, the badge and the image that
/// the table's columns give a phone's cards.
///
/// ```ignore
/// Table::new()
///     .columns((TextColumn::new(Post::title), ImageColumn::new(Post::cover).decorative()))
///     .board(Board::new(Post::stage).colors(Stage::colors()).icons(Stage::icons()))
/// ```
///
/// A card that the user moves to another column writes the model's column as a [`SelectColumn`]'s cell
/// does, through the form's field of the same name: `PATCH {panel}/{resource}/{key}/columns/{name}`
/// checks the policy's `update`, the field's access and rules and the record's version, and the card
/// goes back when the write fails. The cards of one column change places in a
/// [`reorderable`](Table::reorderable) table.
pub struct Board<M, V> {
    select: SelectColumn<M, V>,
    settings: Settings,
}

impl<M, V> fmt::Debug for Board<M, V> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("Board").finish_non_exhaustive()
    }
}

type Decide = dyn Fn(&ErasedRecord<'_>, Value, Value, ErasedUser<'_>) -> laravel::Result<Access> + Send + Sync;

struct MoveRule {
    decide: Box<Decide>,
    // Of the user that the closure takes, which the boot checks.
    user: (TypeId, &'static str),
}

pub(crate) struct BoardSpec {
    pub(crate) lanes: LaneColumn,
    settings: Settings,
}

/// The column whose values part a list's records into the columns of a board or the rows of a planner.
pub(crate) struct LaneColumn {
    select: SelectColumnSpec,
    typed: fn(&str) -> Option<Value>,
}

struct Settings {
    // Whether `columns` leaves some of the type's values out.
    is_partial: bool,
    colors: Vec<(String, Color)>,
    icons: Vec<(String, Icon)>,
    rule: Option<MoveRule>,
}

/// A column of a board, or a row of a planner, as a list's query reads it.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Lane {
    /// The value's text, or none for the records without a value.
    pub(crate) value: Option<String>,
    /// The related record's title, on a board by a relation and on a planner.
    pub(crate) label: Option<String>,
}

fn typed<V: FormValue>(value: &str) -> Option<Value> {
    V::decode(Value::String(value.to_owned())).map(V::encode)
}

impl<M, V: FormValue> Board<M, V> {
    /// A board with a column for each value of `column`'s type, an enum that implements
    /// [`HasOptions`](crate::HasOptions), in their order. A nullable column's board starts with the
    /// records without a value.
    #[track_caller]
    pub fn new<C: ModelColumn<M, Value = V>>(column: C) -> Self
    where
        V: EnumColumn,
    {
        Self::of(SelectColumn::new(column).enum_options())
    }

    /// A board with a column for each record of a related model, `R`: `key` is this model's foreign key
    /// column and `title` the related model's text column that heads each column, as in
    /// `Board::relationship(Post::category_id, Category::name)`. The columns are the first
    /// [`OPTIONS_LIMIT`](crate::form::OPTIONS_LIMIT) records by title, unless
    /// [`options_limit`](Self::options_limit) sets another number, of the related model's resource in the
    /// panel, in its query scope, for a user whom it allows to `view_any`.
    #[track_caller]
    pub fn relationship<K, T, R>(key: K, title: T) -> Self
    where
        K: ModelColumn<M, Value = V>,
        T: ModelColumn<R>,
        T::Value: Searchable,
        R: HasKey,
        V: KeyOf<R::Key>,
    {
        Self::of(SelectColumn::relationship(key, title))
    }

    fn of(select: SelectColumn<M, V>) -> Self {
        Self {
            select,
            settings: Settings {
                is_partial: false,
                colors: Vec::new(),
                icons: Vec::new(),
                rule: None,
            },
        }
    }

    /// Shows a column for at most the first `limit` related records, rather than
    /// [`OPTIONS_LIMIT`](crate::form::OPTIONS_LIMIT).
    ///
    /// # Panics
    ///
    /// When `limit` is 0, or the board isn't of a [`relationship`](Self::relationship), so that the panel
    /// fails to boot.
    #[track_caller]
    pub fn options_limit(mut self, limit: u64) -> Self {
        match self.select.relationship_mut() {
            Some(options) => options.set_limit(limit),
            None => panic!("a board's `options_limit` counts related records: start it with `Board::relationship`"),
        }
        self
    }

    /// Shows a column for each of `values` alone, in this order, as in
    /// `columns([Stage::Pitch, Stage::Draft, Stage::Ready])`. The board leaves out the records of any
    /// other value, and its cards can't move to one.
    ///
    /// # Panics
    ///
    /// When a value repeats another, so that the panel fails to boot.
    #[track_caller]
    pub fn columns(mut self, values: impl IntoIterator<Item = V::Enum>) -> Self
    where
        V: EnumColumn,
    {
        self.select = self.select.options(
            values
                .into_iter()
                .map(|value| (value.clone(), crate::HasLabel::label(&value))),
        );
        self.settings.is_partial = true;
        self
    }

    /// Colors the columns, as `colors(Stage::colors())` does for an enum that implements
    /// [`HasColor`](crate::HasColor).
    #[track_caller]
    pub fn colors(mut self, colors: impl IntoIterator<Item = (V::Enum, Color)>) -> Self
    where
        V: EnumColumn,
    {
        self.settings.colors = colors
            .into_iter()
            .map(|(value, color)| (text_of(value), color))
            .collect();
        self
    }

    /// Shows an icon before the columns' labels, as `icons(Stage::icons())` does for an enum that
    /// implements [`HasIcon`](crate::HasIcon).
    #[track_caller]
    pub fn icons(mut self, icons: impl IntoIterator<Item = (V::Enum, Icon)>) -> Self
    where
        V: EnumColumn,
    {
        self.settings.icons = icons.into_iter().map(|(value, icon)| (text_of(value), icon)).collect();
        self
    }

    /// Decides whether the user may move a record from one value of the column to another, after the
    /// policy's `update` and over the record as the write locks it. A denial's message tells the user
    /// why the card went back.
    ///
    /// ```ignore
    /// Board::new(Post::stage).can_move_with(|post: &Post, _from, to, user: &User| match to {
    ///     Stage::Ready if !user.is_editor() => Access::deny("Only an editor marks a post ready."),
    ///     _ => Access::allow(),
    /// })
    /// ```
    pub fn can_move_with<U: Send + Sync + 'static>(
        mut self,
        can_move: impl Fn(&M, V::Input, V::Input, &U) -> Access + Send + Sync + 'static,
    ) -> Self
    where
        M: 'static,
    {
        self.settings.rule = Some(MoveRule {
            decide: Box::new(move |record, from, to, user| {
                let record = record.downcast_ref::<M>()?;
                let (Some(from), Some(user)) = (V::decode(from), user.downcast_ref::<U>()) else {
                    return Ok(Access::from(false));
                };
                // The form's rules refuse a value that isn't the column's.
                Ok(V::decode(to).map_or_else(Access::allow, |to| can_move(record, from, to, user)))
            }),
            user: (TypeId::of::<U>(), type_name::<U>()),
        });
        self
    }
}

#[track_caller]
fn text_of(value: impl Serialize) -> String {
    match serde_json::to_value(value) {
        Ok(Value::String(text)) => text,
        Ok(Value::Number(number)) => number.to_string(),
        _ => panic!("a value of a board's column must serialize to a string or a number"),
    }
}

impl<M: 'static> Table<M> {
    /// Offers a [`Board`] of the records beside the table's rows, which the user chooses from the View
    /// button.
    pub fn board<V: FormValue>(mut self, board: Board<M, V>) -> Self {
        self.spec.board = Some(Arc::new(BoardSpec {
            lanes: LaneColumn::new(board.select),
            settings: board.settings,
        }));
        self
    }
}

impl LaneColumn {
    pub(super) fn new<M, V: FormValue>(select: SelectColumn<M, V>) -> Self {
        Self {
            select: select.into_select(),
            typed: typed::<V>,
        }
    }

    pub(crate) fn name(&self) -> &'static str {
        self.select.column().name()
    }

    /// The select column whose write a move is.
    pub(crate) fn select_schema(&self) -> schema::SelectColumn {
        self.select.select_schema()
    }

    pub(crate) fn relationship(&self) -> Option<&RecordOptions> {
        self.select.relationship()
    }

    pub(super) fn relationship_mut(&mut self) -> Option<&mut RecordOptions> {
        self.select.relationship_mut()
    }

    /// The value that `text` writes, as the column's type encodes it.
    pub(super) fn typed(&self, text: &str) -> Option<Value> {
        (self.typed)(text)
    }

    /// The columns or the rows, whose related records are `related` where a relation gives them.
    pub(crate) fn lanes(&self, related: Vec<schema::SelectOption>) -> Vec<Lane> {
        let schema = self.select_schema();
        let unset = schema.nullable.then_some(Lane {
            value: None,
            label: None,
        });
        let is_related = self.relationship().is_some();
        let options = if is_related { related } else { schema.options };
        let lanes = options.into_iter().map(|option| Lane {
            value: Some(option.value),
            label: is_related.then_some(option.label),
        });
        unset.into_iter().chain(lanes).collect()
    }

    /// What keeps the records of `lane` alone.
    pub(crate) fn constraint(&self, lane: &Lane) -> Constraint {
        match lane.value.as_deref() {
            None => Constraint::IsNull(self.name()),
            Some(value) => Constraint::Equals(self.name(), self.typed(value).unwrap_or(Value::Null)),
        }
    }
}

impl BoardSpec {
    pub(crate) fn column(&self) -> &'static str {
        self.lanes.name()
    }

    fn to_schema(&self) -> schema::Board {
        let Settings { colors, icons, .. } = &self.settings;
        schema::Board {
            column: self.column().to_owned(),
            columns: self
                .lanes
                .select_schema()
                .options
                .into_iter()
                .map(|option| schema::BoardColumn {
                    color: colors
                        .iter()
                        .find(|(value, _)| *value == option.value)
                        .map(|(_, color)| *color),
                    icon: icons
                        .iter()
                        .find(|(value, _)| *value == option.value)
                        .map(|(_, icon)| *icon),
                    value: option.value,
                    label: option.label,
                })
                .collect(),
        }
    }

    /// What `can_move_with` says of a move of `record` from the column's value `from` to `to`.
    pub(crate) fn access(
        &self,
        record: &ErasedRecord<'_>,
        from: Value,
        to: &Value,
        user: Option<ErasedUser<'_>>,
    ) -> laravel::Result<Access> {
        let Some(rule) = &self.settings.rule else {
            return Ok(Access::allow());
        };
        // A key may come as its text.
        let to = match to {
            Value::String(text) => self.lanes.typed(text).unwrap_or_else(|| to.clone()),
            to => to.clone(),
        };
        if from == to {
            return Ok(Access::allow());
        }
        match user {
            Some(user) => (rule.decide)(record, from, to, user),
            None => Ok(Access::from(false)),
        }
    }
}

impl TableSpec {
    /// The table's board, whose column the user may see.
    pub(crate) fn shown_board(&self) -> Option<&BoardSpec> {
        self.board.as_deref().filter(|board| !self.is_withheld(board.column()))
    }

    /// The board that `query` lays the list out as.
    pub(crate) fn board_of(&self, query: &TableQuery) -> Option<&BoardSpec> {
        self.shown_board().filter(|_| query.layout == Some(ListLayout::Board))
    }

    pub(super) fn board_schema(&self) -> Option<schema::Board> {
        self.shown_board().map(BoardSpec::to_schema)
    }

    pub(super) fn board_problems(&self, owner: &str) -> Vec<String> {
        let Some(board) = &self.board else {
            return Vec::new();
        };
        let mut problems = Vec::new();
        if self.pagination_mode().is_cursor() {
            problems.push(format!(
                "{owner}'s board loads more of each column on its own: remove `cursor_paginate()` or \
                 `infinite_scroll()`, or the board"
            ));
        }
        if self.is_reorderable() && board.settings.is_partial {
            problems.push(format!(
                "{owner} puts every one of its records in order, and its board's `columns(..)` leaves some out: remove \
                 `columns(..)` or `reorderable(..)`"
            ));
        }
        problems
    }

    pub(super) fn board_user_problem<U: 'static>(&self, owner: &str) -> Option<String> {
        let (user, user_type) = self.board.as_ref()?.settings.rule.as_ref()?.user;
        (user != TypeId::of::<U>()).then(|| {
            format!(
                "{owner}'s board's `can_move_with` takes a `{user_type}`, but the panel's user is a `{}`: take the \
                 panel's user",
                type_name::<U>()
            )
        })
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::model_column::fixtures::{Post, User};
    use crate::options::fixtures::Status;
    use crate::table::TextColumn;

    struct Stage;

    impl ModelColumn<Post> for Stage {
        type Value = Status;

        fn name(&self) -> &'static str {
            "stage"
        }
    }

    fn table(board: Board<Post, Status>) -> TableSpec {
        Table::<Post>::new()
            .columns((TextColumn::new(Post::TITLE),))
            .board(board)
            .spec
    }

    #[test]
    fn a_board_by_an_enum_has_a_column_for_each_value() {
        let board = Board::new(Stage)
            .colors([(Status::Draft, Color::Gray)])
            .icons([(Status::Published, Icon::Check)]);
        assert_eq!(
            serde_json::to_value(table(board).board_schema()).unwrap(),
            json!({
                "column": "stage",
                "columns": [
                    { "value": "draft", "label": "Draft", "color": "gray" },
                    { "value": "in_review", "label": "In review" },
                    { "value": "published", "label": "Published", "icon": "check" },
                ],
            })
        );
    }

    #[test]
    fn a_board_of_some_columns_leaves_the_others_out() {
        let spec = table(Board::new(Stage).columns([Status::InReview, Status::Draft]));
        let board = spec.shown_board().unwrap();
        let lanes = board.lanes.lanes(Vec::new());
        let values: Vec<_> = lanes.iter().map(|lane| lane.value.as_deref()).collect();
        assert_eq!(values, [Some("in_review"), Some("draft")]);
        assert_eq!(
            board.lanes.constraint(&lanes[0]),
            Constraint::Equals("stage", json!("in_review"))
        );
    }

    #[test]
    fn a_board_by_a_relation_takes_its_columns_from_the_related_records() {
        let spec = Table::<Post>::new()
            .board(Board::relationship(Post::ID, User::NAME))
            .spec;
        let board = spec.shown_board().unwrap();
        assert!(board.to_schema().columns.is_empty());
        let lanes = board.lanes.lanes(vec![schema::SelectOption::new("7", "Ann")]);
        assert_eq!(lanes[0].label.as_deref(), Some("Ann"));
        assert_eq!(board.lanes.constraint(&lanes[0]), Constraint::Equals("id", json!(7)));
    }

    #[test]
    fn a_board_by_a_relation_shows_as_many_columns_as_its_limit() {
        let mut board = Board::relationship(Post::ID, User::NAME).options_limit(200);
        assert_eq!(board.select.relationship_mut().unwrap().limit(), 200);
    }

    #[test]
    #[should_panic(expected = "a board's `options_limit` counts related records")]
    fn a_board_of_its_own_values_has_no_limit() {
        let _ = Board::new(Stage).options_limit(5);
    }

    #[test]
    fn a_move_asks_its_rule_unless_the_value_stays() {
        let spec = table(Board::new(Stage).can_move_with(|_, from, to, user: &String| {
            if from == Status::Draft && to == Status::Published && user != "ann" {
                Access::deny("Ann publishes.")
            } else {
                Access::allow()
            }
        }));
        let board = spec.shown_board().unwrap();
        let (post, ann, bob) = (Post, "ann".to_owned(), "bob".to_owned());
        let record = ErasedRecord::new("posts", &post);
        let allows = |from: &str, to: &str, user: &String| {
            let access = board.access(&record, json!(from), &json!(to), Some(ErasedUser::new(user)));
            access.unwrap().allowed()
        };
        assert!(!allows("draft", "published", &bob));
        assert!(allows("draft", "published", &ann));
        assert!(allows("draft", "in_review", &bob));
        assert!(allows("published", "published", &bob));
        assert!(spec.board_user_problem::<u32>("Posts").is_some());
        assert!(spec.board_user_problem::<String>("Posts").is_none());
    }

    #[test]
    fn a_reorderable_board_shows_every_value() {
        let reorderable = |board| Table::<Post>::new().reorderable(Post::VIEWS).board(board).spec;
        assert!(reorderable(Board::new(Stage)).board_problems("Posts").is_empty());
        let some = reorderable(Board::new(Stage).columns([Status::Draft]));
        assert_eq!(some.board_problems("Posts").len(), 1);
    }
}
