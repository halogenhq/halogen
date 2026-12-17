//! A plugin crate's board of notices, which knows nothing of the host's user but the trait it
//! declares: its resources, over a model and over a record store, its relation manager and its
//! schema page are generic over the user, its policy implements laravel-rust's `Ability` for any
//! user of the trait through plain generic functions, and its plugin adds them for any such user, in
//! any panel. The host implements the trait for its user and names the plugin.

use crate::support::User;
use halogen::ResourcePage;

mod board {
    use halogen::action::{Actions, BulkActions, DeleteAction, DeleteBulkAction, EditAction, ViewAction};
    use halogen::entries::{Infolist, TextEntry};
    use halogen::form::{Form, FormData, Rule, Rules, TextInput};
    use halogen::i18n::Label;
    use halogen::relation_manager::RelationManagers;
    use halogen::schema::PageHeading;
    use halogen::store::{Capability, RecordStore, Stored};
    use halogen::table::{SourcePage, SourceQuery, Table, TableSource, TextColumn};
    use halogen::{Badge, Panel, PanelId, Plugin, ResourcePage};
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
        /// A hook that takes no user names the resource's records all the same.
        fn record_title(notice: &Notice) -> String {
            format!("Notice: {}", notice.title)
        }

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

    /// A picture on the board, which the plugin keeps on a disk.
    #[derive(Clone, Serialize, halogen::Row)]
    pub struct Picture {
        #[row(key)]
        pub path: String,
        pub caption: String,
    }

    pub struct Pictures;

    impl<U: BoardUser> TableSource<U> for Pictures {
        type Row = Picture;

        const SORTABLE: &'static [&'static str] = &["path"];

        async fn records(&self, _query: &SourceQuery, _user: &U) -> laravel::Result<SourcePage<Picture>> {
            Ok(SourcePage {
                rows: Vec::new(),
                total: Some(0),
            })
        }
    }

    impl<U: BoardUser> RecordStore<U> for Pictures {
        const CAPABILITIES: &'static [Capability] = &[Capability::Find, Capability::Update, Capability::Delete];

        async fn find(&self, _key: &str, _user: &U) -> laravel::Result<Option<Picture>> {
            Ok(None)
        }

        async fn update(
            &self,
            key: &str,
            _version: Option<&str>,
            _data: FormData<Picture>,
            _user: &U,
        ) -> laravel::Result<Stored<Picture>> {
            Err(laravel::Error::msg(format!("no picture `{key}`")))
        }

        async fn delete(&self, _key: &str, _user: &U) -> laravel::Result<()> {
            Ok(())
        }
    }

    pub struct PicturePolicy;

    impl PicturePolicy {
        pub fn view_any<U: BoardUser>(_user: &U) -> bool {
            true
        }

        pub fn view<U: BoardUser>(_user: &U, _picture: &Picture) -> bool {
            true
        }

        pub fn create<U: BoardUser>(_user: &U) -> bool {
            false
        }

        pub async fn update<U: BoardUser>(user: &U, _picture: &Picture) -> bool {
            user.is_board_editor()
        }

        pub fn delete<U: BoardUser>(user: &U, _picture: &Picture) -> bool {
            user.is_board_editor()
        }
    }

    #[halogen::resource(
        store = Pictures,
        policy = PicturePolicy,
        record_title_attribute = Picture::caption,
        configuration = PicturePlace,
        without_create_page
    )]
    impl<U: BoardUser> halogen::StoreHooks for PictureResource<U> {
        fn form(form: Form<Picture>) -> Form<Picture> {
            form.components((TextInput::new(Picture::caption).required(),))
        }

        fn table(table: Table<Picture>) -> Table<Picture> {
            table.columns((TextColumn::new(Picture::path).sortable(),))
        }

        fn infolist(infolist: Infolist<Picture>) -> Infolist<Picture> {
            infolist.components((TextEntry::new(Picture::path),))
        }

        fn rules(_user: &U, _picture: Option<&Picture>) -> Rules<Picture> {
            Rules::new().field(Picture::caption, [Rule::not_one_of(["."])])
        }

        fn record_actions(actions: Actions<Self>) -> Actions<Self> {
            actions.add::<ViewAction>().add::<EditAction>().add::<DeleteAction>()
        }

        fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self> {
            actions.add::<DeleteBulkAction>()
        }

        async fn navigation_badge(user: &U) -> laravel::Result<Option<Badge>> {
            Ok(user.is_board_editor().then(|| Badge::new("New")))
        }

        async fn record_heading(page: ResourcePage<'_, Picture>, _user: &U) -> laravel::Result<PageHeading> {
            Ok(PageHeading {
                heading: page.record().map(|picture| picture.caption.clone()),
                ..PageHeading::default()
            })
        }

        async fn form_locked(_picture: &Picture, user: &U) -> Option<String> {
            (!user.is_board_editor()).then(|| "Only the editors caption a picture.".to_owned())
        }

        async fn mutate_before_save(data: &mut FormData<Picture>, _: &Picture, _user: &U) -> laravel::Result<()> {
            data.insert(Picture::caption, "Untitled".to_owned());
            Ok(())
        }

        async fn after_save(_picture: &Picture, _user: &U) -> laravel::Result<()> {
            Ok(())
        }

        fn edit_page_redirect(picture: &Picture) -> ResourcePage<'_, Picture> {
            ResourcePage::View(picture)
        }
    }

    /// Where the host files the board's pictures.
    #[derive(Default)]
    pub struct PicturePlace {
        pub navigation_group: Option<String>,
    }

    impl halogen::ResourceConfiguration for PicturePlace {
        fn navigation_group(&self) -> Option<Label> {
            self.navigation_group.clone().map(Label::from)
        }
    }

    /// The pictures again, in their list's modals, for a user whose bound the block states in its `where`
    /// clause.
    #[halogen::resource(store = Pictures, policy = PicturePolicy, slug = "gallery", simple, without_create_page)]
    impl<U> halogen::StoreHooks for GalleryResource<U>
    where
        U: BoardUser,
    {
        fn form(form: Form<Picture>) -> Form<Picture> {
            form
        }

        fn table(table: Table<Picture>) -> Table<Picture> {
            table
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
                .configured_resource(PictureResource::<U>::with_configuration(PicturePlace {
                    navigation_group: Some("Pictures".to_owned()),
                }))
                .resource::<GalleryResource<U>>()
                .page::<BoardSettingsPage<U>>()
        }
    }
}

/// The host's side: the plugin's trait for its user, and the plugin on its panel.
impl board::BoardUser for User {
    fn is_board_editor(&self) -> bool {
        self.id == 1
    }
}

fn implements<R: halogen::ModelResource<User = User>>() {}

#[test]
fn a_plugin_takes_any_user_of_its_trait() {
    implements::<board::BoardResource<User>>();
    implements::<board::PictureResource<User>>();
    let _: fn(ResourcePage<'_, str>) -> laravel::Result<String> = board::PictureResource::<User>::url;
    let _ = halogen::Panel::<User>::new(halogen::any_user).plugin::<board::Boards>();
}
