//! A plugin crate's board of notices, which knows nothing of the host's user but the trait it
//! declares: its resource, its relation manager and its schema page are generic over the user, its
//! policy implements laravel-rust's `Ability` for any user of the trait through plain generic
//! functions, and its plugin adds them for any such user, in any panel. The host implements the
//! trait for its user and names the plugin.

#[path = "../support/mod.rs"]
mod support;

mod board {
    use halogen::action::{Actions, DeleteAction, EditAction};
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};
    use halogen::relation_manager::RelationManagers;
    use halogen::{Panel, PanelId, Plugin};
    use laravel::auth::Authenticatable;
    use laravel::db::Builder;
    use laravel::model::{BelongsTo, HasMany, model};
    use laravel::time::Timestamp;
    use serde::Serialize;

    /// What the board needs from the host's user.
    pub trait BoardUser: Authenticatable + Serialize {
        /// Whether the user may pin and edit notices.
        fn is_board_editor(&self) -> bool;
    }

    #[model(table = "boards")]
    pub struct Board {
        pub id: i64,
        pub name: String,
        pub created_at: Timestamp,
        pub updated_at: Timestamp,

        #[has_many]
        pub notices: HasMany<Notice>,
    }

    #[model(table = "notices")]
    pub struct Notice {
        pub id: i64,
        pub board_id: i64,
        pub title: String,
        #[default]
        pub pinned: bool,
        pub created_at: Timestamp,
        pub updated_at: Timestamp,

        #[belongs_to]
        pub board: BelongsTo<Board>,
    }

    /// The policies, generic functions that laravel-rust's `Ability` takes for any `BoardUser`, as
    /// `#[policy]` takes no generic `impl`.
    pub struct BoardPolicy;

    impl BoardPolicy {
        pub fn view_any<U: BoardUser>(_user: &U) -> bool {
            true
        }

        pub fn create<U: BoardUser>(user: &U) -> bool {
            user.is_board_editor()
        }

        pub fn update<U: BoardUser>(user: &U, _board: &Board) -> bool {
            user.is_board_editor()
        }

        pub fn delete<U: BoardUser>(user: &U, _board: &Board) -> bool {
            user.is_board_editor()
        }

        pub fn view_settings<U: BoardUser>(user: &U) -> bool {
            user.is_board_editor()
        }
    }

    pub struct NoticePolicy;

    impl NoticePolicy {
        pub fn view_any<U: BoardUser>(_user: &U) -> bool {
            true
        }

        pub fn create<U: BoardUser>(user: &U) -> bool {
            user.is_board_editor()
        }

        pub fn update<U: BoardUser>(user: &U, _notice: &Notice) -> bool {
            user.is_board_editor()
        }

        pub fn delete<U: BoardUser>(user: &U, _notice: &Notice) -> bool {
            user.is_board_editor()
        }
    }

    #[halogen::resource(model = Board, policy = BoardPolicy, record_title_attribute = Board::name)]
    impl<U: BoardUser> halogen::ResourceHooks for BoardResource<U> {
        fn query(query: Builder<Board>, _user: Option<&U>, _: &()) -> Builder<Board> {
            query
        }

        async fn after_create(_board: &Board, _input: &(), _user: &U) -> laravel::Result<()> {
            Ok(())
        }

        fn form(form: Form<Board>) -> Form<Board> {
            form.components((TextInput::new(Board::name).required(),))
        }

        fn table(table: Table<Board>) -> Table<Board> {
            table.columns((TextColumn::new(Board::name).searchable().sortable(),))
        }

        fn record_actions(actions: Actions<Self>) -> Actions<Self> {
            actions.add::<EditAction>().add::<DeleteAction>()
        }

        fn relation_managers(managers: RelationManagers<Self>) -> RelationManagers<Self> {
            managers.add::<NoticesRelationManager<U>>()
        }
    }

    #[halogen::resource(model = Notice, policy = NoticePolicy)]
    impl<U: BoardUser> halogen::ResourceHooks for NoticeResource<U> {
        fn form(form: Form<Notice>) -> Form<Notice> {
            form.components((TextInput::new(Notice::title).required(),))
        }

        fn table(table: Table<Notice>) -> Table<Notice> {
            table.columns((TextColumn::new(Notice::title),))
        }
    }

    #[halogen::relation_manager(relationship = Board::notices, title = "On this board", record_title_attribute = Notice::title)]
    impl<U: BoardUser> halogen::RelationManagerHooks for NoticesRelationManager<U> {
        fn is_visible(_owner: &Board) -> bool {
            true
        }

        fn form(form: Form<Notice>) -> Form<Notice> {
            form.components((TextInput::new(Notice::title).required(),))
        }

        fn table(table: Table<Notice>) -> Table<Notice> {
            table
                .model_label("announcement")
                .plural_model_label("announcements")
                .columns((TextColumn::new(Notice::title).searchable(),))
        }

        fn record_actions(actions: Actions<Self>) -> Actions<Self> {
            actions.add::<EditAction>().add::<DeleteAction>()
        }
    }

    #[derive(Clone, Default, Serialize, serde::Deserialize, halogen::Input)]
    pub struct BoardSettings {
        pub heading: String,
    }

    #[halogen::page(policy = BoardPolicy::view_settings, slug = "board-settings")]
    impl<U: BoardUser> halogen::Page for BoardSettingsPage<U> {
        fn components(form: Form<BoardSettings>) -> Form<BoardSettings> {
            form.components((TextInput::new(BoardSettings::heading).required(),))
        }

        async fn mount(_user: &U) -> laravel::Result<Option<BoardSettings>> {
            Ok(Some(BoardSettings::default()))
        }
    }

    /// A page of each board, under its record.
    #[halogen::page(resource = BoardResource<U>, policy = BoardPolicy::update)]
    impl<U: BoardUser> halogen::RecordPage for BoardHeadingPage<U> {
        fn components(form: Form<BoardSettings>) -> Form<BoardSettings> {
            form.components((TextInput::new(BoardSettings::heading),))
        }

        async fn mount(_user: &U, board: &Board) -> laravel::Result<BoardSettings> {
            Ok(BoardSettings {
                heading: board.name.clone(),
            })
        }
    }

    /// The plugin, which adds the board to any panel of any user that implements `BoardUser`.
    #[derive(Default)]
    pub struct Boards;

    impl<U: BoardUser, P: PanelId> Plugin<U, P> for Boards {
        const ID: &'static str = "boards";
        const SCHEMA: u32 = 1;
        type Config = ();

        fn register(&self, panel: Panel<U, P>, _config: &()) -> Panel<U, P> {
            panel
                .resource::<BoardResource<U>>()
                .resource::<NoticeResource<U>>()
                .page::<BoardSettingsPage<U>>()
        }
    }
}

/// The host's side: the plugin's trait for its user, and the plugin on its panel.
impl board::BoardUser for support::User {
    fn is_board_editor(&self) -> bool {
        self.id == 1
    }
}

fn implements<R: halogen::ModelResource<User = support::User>>() {}

fn main() {
    implements::<board::BoardResource<support::User>>();
    let _ = halogen::Panel::<support::User>::new(halogen::any_user).plugin::<board::Boards>();
}
