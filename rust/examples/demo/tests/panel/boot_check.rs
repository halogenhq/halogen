//! The boot check: The Forge's panel boots, and misuse that the domain must not model fails at boot
//! with one report of every problem. Each fixture is a resource or a page of this test: an empty label, a slug
//! that the panel has, nullable cursor sorts, a lazily loaded list that scrolls infinitely, a modal's
//! relationship select of a model that the panel has no resource for, a rule on a column that the
//! form doesn't have, a relationship select of a column that no relation holds its key in, links to
//! one of several related records and to a record that the panel has no resource for, two actions of
//! one page on one key binding, actions placed where they can't run, option forms in a relation
//! manager's form, a form field of the version column, and a component that no asset module lists.

use std::future::Future;
use std::panic::{AssertUnwindSafe, catch_unwind};

use app::admin::actions::{ClearMyDrafts, SubmitForReview};
use app::admin::panel;
use app::admin::resources::{IssueResource, PostResource, SubscriberResource};
use app::admin::topics::topics;
use app::admin::widgets::NextMeetupData;
use app::models::{Category, CategoryPolicy, Meetup, MeetupPolicy, Post, PostPolicy, Publication, Tag, User};
use app::write::Write;
use halogen::accounts::social::Provider;
use halogen::action::{Actions, BulkActions, DeleteAction, EditAction};
use halogen::custom::CustomPage;
use halogen::form::{Form, Rule, Rules, Select, TextInput};
use halogen::i18n::Label;
use halogen::import::{ImportAction, ImportColumn};
use halogen::relation_manager::RelationManagers;
use halogen::table::{Group, QueryBuilder, RelationshipConstraint, Table, TextColumn};
use halogen::testing::assert_panel_boots;
use halogen::widgets::CustomWidget;
use halogen::{
    Action, ActionDefinition, ActionResult, Admin, AssetModule, Input, Key, KeyBinding, MenuItem, NavigationItem,
    Panel, PanelId, PanelPage, any_user,
};
use halogen_react::React;
use laravel::Application;
use laravel::auth::Access;
use laravel::config::database::{ConnectionConfig, Source};
use laravel::model::{BelongsTo, HasMany, model};
use serde::{Deserialize, Serialize};

fn placed_report<I: PanelId>(panel: &Panel<User, I>) -> String {
    let panic = catch_unwind(AssertUnwindSafe(|| assert_panel_boots(panel))).expect_err("the panel boots");
    *panic.downcast::<String>().expect("the report")
}

fn placed(line: &str) -> Option<(&str, &str, &str)> {
    let (file, rest) = line.strip_prefix("- ")?.split_once(".rs:")?;
    let (number, problem) = rest.split_once(": ")?;
    (!file.contains(' ')).then_some((file, number, problem))
}

/// The report that `panel` fails to boot with, without the lines in front of its problems, which move with the tests.
pub fn boot_report<I: PanelId>(panel: &Panel<User, I>) -> String {
    let report = placed_report(panel);
    let lines = report.lines().map(|line| match placed(line) {
        Some((_, _, problem)) => format!("- {problem}"),
        None => line.to_owned(),
    });
    lines.collect::<Vec<_>>().join("\n")
}

struct StyleGuide;

impl PanelPage for StyleGuide {
    type User = User;

    const SLUG: &'static str = "style-guide";

    fn title() -> Label {
        "Style guide".into()
    }
}

impl CustomPage for StyleGuide {
    type Props = ();
    type Query = ();

    const COMPONENT: &'static str = "StyleGuide";

    fn authorize(_user: &User) -> impl Future<Output = laravel::Result<Access>> + Send {
        std::future::ready(Ok(Access::allow()))
    }

    async fn props(_user: &User, _query: ()) -> laravel::Result<()> {
        Ok(())
    }
}

#[laravel::test]
fn the_forges_panel_boots(_app: Application) {
    assert_panel_boots(&panel());
}

// The newsroom's, the records' and the portal's catalogs, and those that the plugins register: each locale that a
// catalog holds has every key's message, and declares each key that it names.
#[laravel::test]
fn both_panels_boot_with_every_catalog_whole(_app: Application) {
    assert_panel_boots(&panel());
    assert_panel_boots(&app::write::panel());
}

#[laravel::test]
fn lists_and_editors_that_follow_broadcasts_need_a_panel_that_sends_them(_app: Application) {
    let report = boot_report(
        &Panel::new(any_user::<User>)
            .renderer::<React>()
            .tenant::<Publication>()
            .resource::<PostResource>()
            .resource::<IssueResource>(),
    );
    for problem in [
        "the `posts` resource's `content` is collaborative, which its editors share over a broadcast: ",
        "the `issues` resource's list has `auto_refresh`, which follows the panel's broadcasts: ",
        "the `issues` resource's list has `live_on_channel`, which follows the panel's broadcasts: ",
    ] {
        assert!(
            report.contains(&format!("{problem}add `broadcasting()` to the panel")),
            "{report}"
        );
    }
}

#[test]
fn a_panel_named_after_its_pages_fails_to_boot() {
    let panel = Panel::new(any_user::<User>)
        .renderer::<React>()
        .custom_page::<StyleGuide>()
        .id::<Write>();
    let report = boot_report(&panel);
    assert!(
        report.contains("`.id::<Write>()` comes right after `Panel::new`"),
        "{report}"
    );
    assert!(report.contains("the page `StyleGuide`"), "{report}");
}

#[test]
#[should_panic(expected = "the action `submit-for-review` is added twice")]
fn an_action_shows_once_in_each_panel() {
    let _ = Actions::<PostResource>::new()
        .add::<SubmitForReview>()
        .in_panel::<Write>(|actions| actions.add::<SubmitForReview>());
}

#[test]
#[should_panic(expected = "shows in another panel")]
fn a_panels_actions_name_no_other_panel() {
    let _ = Actions::<PostResource>::new()
        .in_panel::<Write>(|actions| actions.in_panel::<Admin>(|actions| actions.add::<SubmitForReview>()));
}

#[test]
fn the_boot_refuses_a_social_login_without_providers_with_one_twice_or_without_a_login_page() {
    let panel = || Panel::new(any_user::<User>).renderer::<React>();
    let none = boot_report(&panel().social_login([]));
    assert!(none.contains("its social login has no providers"), "{none}");
    let twice = boot_report(&panel().social_login([Provider::github(), Provider::github()]));
    assert!(twice.contains("offers the provider `github` twice"), "{twice}");
    let hidden = boot_report(&panel().without_login().social_login([Provider::github()]));
    assert!(hidden.contains("it has a social login and no login page"), "{hidden}");
    assert_panel_boots(&panel().social_login([Provider::github(), Provider::google()]));
}

#[test]
fn the_boot_refuses_a_passkey_login_without_passkeys_or_a_login_page() {
    let panel = || Panel::new(any_user::<User>).renderer::<React>();
    let without_passkeys = boot_report(&panel().passkey_login());
    assert!(
        without_passkeys.contains("it has a passkey login but no passkeys"),
        "{without_passkeys}"
    );
    let hidden = boot_report(&panel().without_login().passkey_login());
    assert!(hidden.contains("it has a passkey login and no login page"), "{hidden}");
}

#[model(connection = "directory")]
pub struct Correspondent {
    pub id: i64,
    pub name: String,
}

#[model(connection = "directory")]
pub struct Telegram {
    pub id: i64,
    pub dispatch_id: i64,
    pub text: String,
}

#[model(table = "posts")]
pub struct Dispatch {
    pub id: i64,
    pub correspondent_id: i64,
    pub title: String,

    #[belongs_to]
    pub correspondent: BelongsTo<Correspondent>,

    #[has_many]
    pub telegrams: HasMany<Telegram>,
}

pub struct DispatchPolicy;

impl DispatchPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn view(_user: &User, _dispatch: &Dispatch) -> bool {
        true
    }

    pub fn create(_user: &User) -> bool {
        false
    }

    pub fn update(_user: &User, _dispatch: &Dispatch) -> bool {
        false
    }

    pub fn delete(_user: &User, _dispatch: &Dispatch) -> bool {
        false
    }
}

#[halogen::resource(
    model = Dispatch,
    policy = DispatchPolicy,
    without_tenant_scope,
    user = User,
    slug = "dispatches",
    record_title_attribute = Dispatch::title,
    globally_searchable_attributes = [Dispatch::title, (Dispatch::correspondent, Correspondent::name)]
)]
impl halogen::ResourceHooks for DispatchResource {
    fn form(form: Form<Dispatch>) -> Form<Dispatch> {
        form.components((TextInput::new(Dispatch::title).required(),))
    }

    fn table(table: Table<Dispatch>) -> Table<Dispatch> {
        table
            .columns((
                TextColumn::new(Dispatch::title).sortable().searchable(),
                TextColumn::relationship(Dispatch::correspondent, Correspondent::name)
                    .sortable()
                    .searchable(),
                TextColumn::relationship(Dispatch::telegrams, Telegram::text).searchable(),
                TextColumn::count(Dispatch::telegrams).sortable(),
            ))
            .groups([Group::relationship(Dispatch::correspondent, Correspondent::name)])
            .filters((QueryBuilder::new().constraints((RelationshipConstraint::new(Dispatch::correspondent),)),))
    }
}

#[halogen::resource(model = Dispatch, policy = DispatchPolicy, without_tenant_scope, user = User, slug = "read-dispatches")]
impl halogen::ResourceHooks for ReadDispatchResource {
    fn form(form: Form<Dispatch>) -> Form<Dispatch> {
        form.components((TextInput::new(Dispatch::title).required(),))
    }

    fn table(table: Table<Dispatch>) -> Table<Dispatch> {
        table.columns((
            TextColumn::new(Dispatch::title).sortable().searchable(),
            TextColumn::relationship(Dispatch::correspondent, Correspondent::name).searchable(),
            TextColumn::relationship(Dispatch::telegrams, Telegram::text),
            TextColumn::computed("telegram", |dispatch: &Dispatch| dispatch.title.clone())
                .sortable_by([Dispatch::title]),
        ))
    }
}

fn with_a_directory(url: impl FnOnce(&str) -> String + 'static) -> Application {
    app::testing::configure()
        .with_config(|config, _| {
            let Source::Url(own) = &config.database.connections[&config.database.default].source else {
                panic!("The Forge's connection is a URL");
            };
            let directory = ConnectionConfig::new(url(own));
            config.database.connections.insert("directory".to_owned(), directory);
        })
        .create()
}

fn with_a_directory_elsewhere() -> Application {
    with_a_directory(|own| {
        // A build has the driver of its own engine alone.
        let (engine, _) = own.split_once(':').expect("a URL");
        format!("{engine}://directory.test/directory")
    })
}

fn with_a_directory_of_the_same_database() -> Application {
    with_a_directory(|own| own.to_owned())
}

#[laravel::test(app = with_a_directory_elsewhere)]
fn the_boot_refuses_a_query_through_records_of_another_database(_app: Application) {
    let panel = || Panel::new(any_user::<User>).renderer::<React>();
    let report = boot_report(&panel().resource::<DispatchResource>());
    let refused: Vec<&str> = report
        .lines()
        .filter_map(|line| line.split_once("DispatchResource can't ")?.1.split_once(": `"))
        .map(|(what, _)| what)
        .collect();
    assert_eq!(
        refused,
        [
            "sort by `correspondent__name`",
            "sort by `telegrams_count`",
            "group by `correspondent__name`",
            "search `telegrams__text`",
            "filter through `correspondent`",
            "search `correspondent__name` globally",
        ],
        "{report}"
    );
    assert!(
        report.contains("of the connection `directory`, another database"),
        "{report}"
    );
    assert_panel_boots(&panel().resource::<ReadDispatchResource>());
}

#[laravel::test(app = with_a_directory_of_the_same_database)]
fn two_connections_to_one_database_share_its_records(_app: Application) {
    assert_panel_boots(
        &Panel::new(any_user::<User>)
            .renderer::<React>()
            .resource::<DispatchResource>(),
    );
}

#[halogen::resource(model = Category, policy = CategoryPolicy, without_tenant_scope, user = User, slug = "unlabeled-categories")]
impl halogen::ResourceHooks for UnlabeledCategoryResource {
    fn form(form: Form<Category>) -> Form<Category> {
        form.components((
            TextInput::new(Category::name).required().label(""),
            TextInput::new(Category::slug).required(),
        ))
    }

    fn table(table: Table<Category>) -> Table<Category> {
        table.columns((
            TextColumn::new(Category::name),
            TextColumn::new(Category::slug).label(" "),
        ))
    }
}

#[halogen::resource(model = Category, policy = CategoryPolicy, without_tenant_scope, user = User, slug = "uploads")]
impl halogen::ResourceHooks for UploadsResource {
    fn form(form: Form<Category>) -> Form<Category> {
        form.components((
            TextInput::new(Category::name).required(),
            TextInput::new(Category::slug).required(),
        ))
    }

    fn table(table: Table<Category>) -> Table<Category> {
        table.columns((TextColumn::new(Category::name),))
    }
}

#[halogen::resource(model = Category, policy = CategoryPolicy, without_tenant_scope, user = User, slug = "category-trees")]
impl halogen::ResourceHooks for CategoryTreeResource {
    fn form(form: Form<Category>) -> Form<Category> {
        form.components((
            TextInput::new(Category::name).required(),
            TextInput::new(Category::slug).required(),
        ))
    }

    fn table(table: Table<Category>) -> Table<Category> {
        table
            .columns((
                TextColumn::new(Category::name),
                TextColumn::new(Category::parent_id).sortable(),
                TextColumn::computed("accent", |category: &Category| category.color.clone())
                    .sortable_by([Category::color]),
            ))
            .groups((
                Group::new(Category::parent_id),
                Group::new(Category::name).labels([("News", "News first")]),
            ))
            .infinite_scroll()
    }
}

#[halogen::resource(model = Category, policy = CategoryPolicy, without_tenant_scope, user = User, slug = "ruled-categories")]
impl halogen::ResourceHooks for RuledCategoryResource {
    fn form(form: Form<Category>) -> Form<Category> {
        form.components((
            TextInput::new(Category::name).required(),
            TextInput::new(Category::slug).required(),
        ))
    }

    fn rules(_user: &User, _record: Option<&Category>) -> Rules<Category> {
        Rules::new().field(Category::parent_id, [Rule::not_one_of([0])])
    }

    fn table(table: Table<Category>) -> Table<Category> {
        table.columns((TextColumn::new(Category::name),))
    }
}

/// Chooses a staff member for a post's fee, an amount rather than any relation's key, and links a post
/// to its tags and to its author, which it peeks at too.
#[halogen::resource(model = Post, policy = PostPolicy, without_tenant_scope, user = User, slug = "paid-posts")]
impl halogen::ResourceHooks for PaidPostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((Select::relationship(Post::fee, User::name),))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table.columns((
            TextColumn::new(Post::title),
            TextColumn::relationship(Post::tags, Tag::handle)
                .url_to_related()
                .peek(),
            TextColumn::relationship(Post::user, User::name).url_to_related().peek(),
        ))
    }
}

/// Names a plugin's column as one of the meetup's own.
#[halogen::resource(model = Meetup, policy = MeetupPolicy, without_tenant_scope, user = User, slug = "titled-meetups")]
impl halogen::ResourceHooks for TitledMeetupResource {
    fn form(form: Form<Meetup>) -> Form<Meetup> {
        form.components((TextInput::new(Meetup::title).required(),))
    }

    fn table(table: Table<Meetup>) -> Table<Meetup> {
        table.columns((TextColumn::new(Meetup::title), topics().column("title")))
    }
}

/// Shows the counter of a post's saves in its form, as a field that the editor would fill in.
#[halogen::resource(
    model = Post,
    policy = PostPolicy,
    without_tenant_scope,
    user = User,
    slug = "counted-posts",
    version = Post::lock_version
)]
impl halogen::ResourceHooks for CountedPostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((TextInput::new(Post::title), TextInput::new(Post::lock_version)))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table.columns((TextColumn::new(Post::title),))
    }
}

/// Assigns a category to a staff member, whose model this panel has no resource of.
#[derive(Action)]
pub struct AssignCategory;

#[derive(Input, Serialize, Deserialize)]
pub struct AssignCategoryInput {
    pub user_id: i64,
}

#[halogen::resource(model = Category, policy = CategoryPolicy, without_tenant_scope, user = User, slug = "assigned-categories")]
impl halogen::ResourceHooks for AssignedCategoryResource {
    fn form(form: Form<Category>) -> Form<Category> {
        form.components((
            TextInput::new(Category::name).required(),
            TextInput::new(Category::slug).required(),
        ))
    }

    fn table(table: Table<Category>) -> Table<Category> {
        table.columns((TextColumn::new(Category::name),))
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<AssignCategory>()
    }
}

impl Action for AssignCategory {
    type Model = Category;
    type User = User;
    type Input = AssignCategoryInput;

    fn definition(
        definition: ActionDefinition<Category, AssignCategoryInput>,
    ) -> ActionDefinition<Category, AssignCategoryInput> {
        definition.schema((Select::relationship(AssignCategoryInput::user_id, User::name).label("Staff member"),))
    }

    async fn authorize(_user: &User, _category: &Category) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(
        _category: &mut Category,
        _user: &User,
        _input: AssignCategoryInput,
    ) -> laravel::Result<ActionResult> {
        Ok(ActionResult::none())
    }
}

#[test]
fn a_problem_names_the_line_that_a_developer_changes() {
    let report = placed_report(
        &Panel::<User>::new(any_user)
            .renderer::<React>()
            .navigation_item(NavigationItem::resource::<UploadsResource>())
            .resource::<CategoryTreeResource>()
            .resource::<PaidPostResource>()
            .resource::<TitledMeetupResource>(),
    );
    let source: Vec<&str> = include_str!("boot_check.rs").lines().collect();
    for (problem, line) in [
        (
            "CategoryTreeResource can't sort by `parent_id`",
            "TextColumn::new(Category::parent_id)",
        ),
        (
            "PaidPostResource can't link `tags__handle`",
            "TextColumn::relationship(Post::tags, Tag::handle)",
        ),
        (
            "PaidPostResource's relationship select of `fee`",
            "#[halogen::resource(model = Post",
        ),
        (
            "TitledMeetupResource's table has two columns named `title`",
            "topics().column(\"title\")",
        ),
        ("`UploadsResource`", "NavigationItem::resource::<UploadsResource>()"),
    ] {
        let (file, number, _) = report
            .lines()
            .filter_map(placed)
            .find(|(_, _, text)| text.contains(problem))
            .unwrap_or_else(|| panic!("no line for {problem}\n\n{report}"));
        assert_eq!(format!("{file}.rs"), file!(), "{report}");
        let number: usize = number.parse().expect("a line");
        assert!(
            source[number - 1].contains(line),
            "{problem} is at {number}\n\n{report}"
        );
    }
}

#[test]
fn every_misuse_fails_the_boot_in_one_report() {
    let panel = Panel::<User>::new(any_user)
        .renderer::<React>()
        .resource::<UnlabeledCategoryResource>()
        .resource::<UploadsResource>()
        .resource::<CategoryTreeResource>()
        .resource::<RuledCategoryResource>()
        .resource::<PaidPostResource>()
        .resource::<AssignedCategoryResource>();

    assert_eq!(
        boot_report(&panel),
        "the panel at `/admin` can't boot:
- UnlabeledCategoryResource has an empty label on the form's `name` (TextInput), the column `slug`: give each a \
         label, as in `.label(\"Title\")`
- CategoryTreeResource can't group by `parent_id`: a cursor-paginated table can't order by a column that holds \
         NULL. Remove the group or `infinite_scroll()`
- CategoryTreeResource can't order its `name` groups by their labels: a cursor-paginated table orders by columns \
         alone. Remove the group's `labels(..)` or `infinite_scroll()`
- CategoryTreeResource can't sort by `parent_id`: a cursor-paginated table can't sort by a column that holds NULL. \
         Remove `sortable()` or `infinite_scroll()`
- CategoryTreeResource can't sort `accent` by `color`: a cursor-paginated table can't sort by a column that holds \
         NULL. Sort it by columns that hold none, or remove `infinite_scroll()`
- RuledCategoryResource's `rules` checks `parent_id`, which the form has no field for, so the rule never sees a \
         value that the form writes: add the field, or remove the rule
- PaidPostResource's relationship select of `fee` writes a related record's key in a column that no \
         `#[belongs_to]` relation of Post holds its key in: choose the relation's foreign key, as in \
         `Select::relationship(Post::user_id, User::name)`
- PaidPostResource can't link `tags__handle` to its related record: `tags` relates several records. Link a column \
         of a relation to one record, or drop `url_to_related()`
- UploadsResource's slug `uploads` is one of the panel's own paths, whose routes would shadow it: give it another
- the `paid-posts` resource can't link `user__name` to its related record: the panel has no resource for `User`, or \
         only one nested under a parent record. Drop `url_to_related()`, and add it back once `laravel \
         make:halogen-resource User` wrote the resource, whose policy decides the page that the cell opens
- the `paid-posts` resource can't peek at the related record of `tags__handle`: its relation relates several \
         records. Peek from a relation to one record, or drop the peek
- the `paid-posts` resource can't peek at the related record of `user__name`: the panel has no resource for \
         `User` with an infolist, or only one nested under a parent record. Add an `infolist()` to the model's \
         resource, whose entries the peek shows, or drop the peek. `laravel make:halogen-resource User` writes the \
         resource, once the peek is out
- the `paid-posts` resource's `fee` relates to `User`, which the panel has no resource for: take it out, run \
         `laravel make:halogen-resource User` and put it back beside that resource, whose query scope and policy \
         bound the records it offers and writes
- the `assigned-categories` resource's action `assign-category` relates its `user_id` to `User`, which the panel \
         has no resource for: take it out, run `laravel make:halogen-resource User` and put it back beside that \
         resource, whose query scope and policy bound the records it offers"
    );
}

/// Places each action where it can't run: Edit on the list, which has no record, the import on the edit
/// page, and an export that it doesn't configure.
#[halogen::resource(model = Post, policy = PostPolicy, without_tenant_scope, user = User, slug = "misplaced-posts")]
impl halogen::ResourceHooks for MisplacedPostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((TextInput::new(Post::title).required(),))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table.columns((TextColumn::new(Post::title),))
    }

    fn import(action: ImportAction<Post>) -> ImportAction<Post> {
        action.columns([ImportColumn::new(Post::title)])
    }

    fn index_header_actions(actions: Actions<Self>, _: &()) -> Actions<Self> {
        actions.add::<EditAction>()
    }

    fn edit_header_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add_import().add::<DeleteAction>()
    }

    fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self> {
        actions.add_export()
    }
}

#[test]
fn a_form_field_of_the_version_column_fails_the_boot() {
    let report = boot_report(
        &Panel::new(any_user)
            .renderer::<React>()
            .resource::<CountedPostResource>(),
    );
    assert!(
        report.contains(
            "CountedPostResource can't show a field of `lock_version`, the version column that counts its saves: leave \
             it out of the form"
        ),
        "{report}"
    );
}

#[test]
fn an_action_placed_where_it_cannot_run_fails_the_boot() {
    assert_eq!(
        boot_report(
            &Panel::<User>::new(any_user)
                .renderer::<React>()
                .resource::<MisplacedPostResource>()
        ),
        "the panel at `/admin` can't boot:
- MisplacedPostResource's `index_header_actions` shows `edit`, which runs on a record, and the page has none: show \
         it in `record_actions`, `edit_header_actions` or `view_header_actions`
- MisplacedPostResource shows the export, which it doesn't configure: add `fn export`
- MisplacedPostResource's `edit_header_actions` shows the import, which only the list's header and the table's \
         toolbar can show: move `add_import()` to `index_header_actions` or `toolbar_actions`
- MisplacedPostResource's `fn import` configures the import, which no place shows: add `add_import()` to \
         `index_header_actions` or `toolbar_actions`
- the `misplaced-posts` resource's import tells its user how it went in a database notification: add \
         `database_notifications` to the panel"
    );
}

#[test]
fn a_queued_action_on_a_panel_without_database_notifications_fails_the_boot() {
    let report = boot_report(
        &Panel::<User>::new(any_user)
            .renderer::<React>()
            .resource::<IssueResource>()
            .resource::<SubscriberResource>(),
    );

    for (resource, action) in [
        ("issues", "send-issue"),
        ("subscribers", "unsubscribe-selected"),
        ("subscribers", "email-selected-subscribers"),
    ] {
        assert!(
            report.contains(&format!(
                "- the `{resource}` resource's `{action}` runs on the queue and tells its user how it went in a \
                 database notification: add `database_notifications` to the panel"
            )),
            "{report}"
        );
    }
}

#[test]
fn a_user_menu_action_added_twice_fails_the_boot() {
    let menu = [MenuItem::action::<ClearMyDrafts>(), MenuItem::new("Nowhere")];
    assert_eq!(
        boot_report(&panel().user_menu_items(menu)),
        "the panel at `/admin` can't boot:
- the user menu has the action `clear-my-drafts` twice: keep one
- a user menu item has no URL: give it one, as in `MenuItem::new(\"Billing\").url(\"/billing\")`"
    );
}

/// Features a category on the home page, on the shortcut that also pins one, and on the command
/// palette's.
#[derive(Action)]
pub struct FeatureCategory;

/// Pins a category to the top of the menu, on the shortcut that also features one.
#[derive(Action)]
pub struct Pin;

#[halogen::resource(model = Category, policy = CategoryPolicy, without_tenant_scope, user = User, slug = "featured-categories")]
impl halogen::ResourceHooks for FeaturedCategoryResource {
    fn form(form: Form<Category>) -> Form<Category> {
        form.components((
            TextInput::new(Category::name).required(),
            TextInput::new(Category::slug).required(),
        ))
    }

    fn table(table: Table<Category>) -> Table<Category> {
        table.columns((TextColumn::new(Category::name),))
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<FeatureCategory>().add::<Pin>()
    }
}

impl Action for FeatureCategory {
    type Model = Category;
    type User = User;
    type Input = ();

    fn definition(definition: ActionDefinition<Category>) -> ActionDefinition<Category> {
        definition.key_bindings([KeyBinding::new(Key::F), KeyBinding::primary(Key::K)])
    }

    async fn authorize(_user: &User, _category: &Category) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(_category: &mut Category, _user: &User, _input: ()) -> laravel::Result<ActionResult> {
        Ok(ActionResult::none())
    }
}

impl Action for Pin {
    type Model = Category;
    type User = User;
    type Input = ();

    fn definition(definition: ActionDefinition<Category>) -> ActionDefinition<Category> {
        definition.key_bindings([KeyBinding::new(Key::F)])
    }

    async fn authorize(_user: &User, _category: &Category) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(_category: &mut Category, _user: &User, _input: ()) -> laravel::Result<ActionResult> {
        Ok(ActionResult::none())
    }
}

#[test]
fn actions_of_one_page_on_one_key_binding_fail_the_boot_naming_both() {
    assert_eq!(
        boot_report(&panel().resource::<FeaturedCategoryResource>()),
        "the panel at `/admin` can't boot:
- FeaturedCategoryResource's action `feature-category` binds `mod+k`, which opens the command palette: give it another key
- FeaturedCategoryResource's actions `feature-category` and `pin` both bind `f` on one page: give each its own"
    );
}

/// Lists a category's posts, whose form there creates a tag through a form that leaves its handle out.
#[halogen::resource(model = Category, policy = CategoryPolicy, without_tenant_scope, user = User, slug = "filed-categories")]
impl halogen::ResourceHooks for FiledCategoryResource {
    fn form(form: Form<Category>) -> Form<Category> {
        form.components((
            TextInput::new(Category::name).required(),
            TextInput::new(Category::slug).required(),
        ))
    }

    fn table(table: Table<Category>) -> Table<Category> {
        table.columns((TextColumn::new(Category::name),))
    }

    fn relation_managers(managers: RelationManagers<Self>) -> RelationManagers<Self> {
        managers.add::<FiledPostsRelationManager>()
    }
}

#[halogen::relation_manager(relationship = Category::posts, user = User)]
impl halogen::RelationManagerHooks for FiledPostsRelationManager {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((
            TextInput::new(Post::title).required(),
            Select::belongs_to_many(Post::tags, Tag::name)
                .create_option_form_with(|tag: Form<Tag>| tag.components([TextInput::new(Tag::name).required()])),
        ))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table.columns((TextColumn::new(Post::title),))
    }
}

#[test]
fn a_relation_managers_create_form_that_leaves_out_a_required_column_fails_the_boot() {
    let report = boot_report(&panel().resource::<FiledCategoryResource>());
    let problem = "the `filed-categories` resource's relation manager of `posts`'s `tags` creates a record through a \
                   form that the `tags` resource can't save: it leaves out `handle`";
    assert!(report.contains(problem), "{report}");
}

/// A page with a module that lists the next meetup alone, as after a component was registered in
/// `halogen-extensions.ts` and left out of the panel's list.
#[test]
fn a_component_that_no_asset_module_lists_fails_the_boot() {
    let panel = Panel::<User>::new(any_user)
        .renderer::<React>()
        .custom_page::<StyleGuide>()
        .asset_module(
            AssetModule::new(React, "/build/halogen-extensions/extensions.js").components([NextMeetupData::COMPONENT]),
        );
    assert_eq!(
        boot_report(&panel),
        "the panel at `/admin` can't boot:
- StyleGuide renders the component `StyleGuide`, which none of the panel's asset modules lists: register it in one, \
         and list it, as in `AssetModule::new(R, url).pages([\"StyleGuide\"])`"
    );
}
