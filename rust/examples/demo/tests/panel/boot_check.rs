//! The boot check: The Forge's panel boots, and misuse that the domain must not model fails at boot
//! with one report of every problem. Each fixture is a resource of this test: an empty label, a slug
//! that the panel or another resource has, nullable cursor sorts, a lazily loaded list that scrolls
//! infinitely, a modal relationship select that the form doesn't have, a rule on a column that the
//! form doesn't have, a relationship select of a column that no relation holds its key in, two
//! actions of one page on one key binding, actions placed where they can't run, and a component
//! that no asset module lists.

use std::panic::{AssertUnwindSafe, catch_unwind};

use app::admin::actions::{ClearMyDrafts, SubmitForReview};
use app::admin::components::MapPicker;
use app::admin::pages::CalendarPage;
use app::admin::panel;
use app::admin::resources::{IssueResource, PostResource, SubscriberResource};
use app::models::{Category, CategoryPolicy, Post, PostPolicy, User};
use app::write::Write;
use halogen::action::{Actions, BulkActions, DeleteAction, EditAction};
use halogen::auth::social::Provider;
use halogen::custom::CustomField;
use halogen::form::{Form, Rule, Rules, Select, TextInput};
use halogen::import::{ImportAction, ImportColumn};
use halogen::table::{Group, Table, TextColumn};
use halogen::testing::assert_panel_boots;
use halogen::{
    Action, ActionDefinition, ActionResult, Admin, AssetModule, Input, Key, KeyBinding, MenuItem, Panel, PanelId,
    any_user,
};
use halogen_react::React;
use laravel::auth::Access;
use serde::{Deserialize, Serialize};

/// The Forge's panel boots: the test that `halogen:install` writes, as `tests/install.rs` checks.
#[path = "../fixtures/installed/tests/panel_boots.rs"]
mod installed;

/// The report that `panel` fails to boot with.
pub fn boot_report<I: PanelId>(panel: &Panel<User, I>) -> String {
    let panic = catch_unwind(AssertUnwindSafe(|| assert_panel_boots(panel))).expect_err("the panel boots");
    *panic.downcast::<String>().expect("the report")
}

#[laravel::test]
fn the_contributors_panel_boots(_app: laravel::Application) {
    assert_panel_boots(&app::write::panel());
}

#[test]
fn a_panel_named_after_its_pages_fails_to_boot() {
    let panel = Panel::new(any_user::<User>)
        .renderer::<React>()
        .custom_page::<CalendarPage>()
        .id::<Write>();
    let report = boot_report(&panel);
    assert!(
        report.contains("`.id::<Write>()` comes right after `Panel::new`"),
        "{report}"
    );
    assert!(report.contains("the page `CalendarPage`"), "{report}");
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

#[halogen::resource(model = Category, policy = CategoryPolicy, without_tenant_scope, user = User, slug = "unlabeled-categories")]
impl UnlabeledCategoryResource {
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
impl UploadsResource {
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
impl CategoryTreeResource {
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
            .lazy_loaded()
    }
}

#[halogen::resource(model = Category, policy = CategoryPolicy, without_tenant_scope, user = User, slug = "ruled-categories")]
impl RuledCategoryResource {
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

/// Chooses a staff member for a post's fee, an amount rather than any relation's key.
#[halogen::resource(model = Post, policy = PostPolicy, without_tenant_scope, user = User, slug = "paid-posts")]
impl PaidPostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((Select::relationship(Post::fee, User::name),))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table.columns((TextColumn::new(Post::title),))
    }
}

/// Assigns a category to a staff member, whose select the category form doesn't have.
#[derive(Action)]
pub struct AssignCategory;

#[derive(Input, Serialize, Deserialize)]
pub struct AssignCategoryInput {
    pub user_id: i64,
}

#[halogen::resource(model = Category, policy = CategoryPolicy, without_tenant_scope, user = User, slug = "assigned-categories")]
impl AssignedCategoryResource {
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

impl Action<AssignedCategoryResource> for AssignCategory {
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
- CategoryTreeResource can't load its records after its page and scroll infinitely, which appends each page's \
         records to those it holds: remove `lazy_loaded()` or `infinite_scroll()`
- RuledCategoryResource's `rules` checks `parent_id`, which the form has no field for, so the rule never sees a \
         value that the form writes: add the field, or remove the rule
- PaidPostResource's relationship select of `fee` writes a related record's key in a column that no \
         `#[belongs_to]` relation of Post holds its key in: choose the relation's foreign key, as in \
         `Select::relationship(Post::user_id, User::name)`
- AssignedCategoryResource's form has no relationship select of the same column and title as the action \
         `assign-category`'s `user_id`: an action's relationship select chooses among the records that the form's does
- UploadsResource's slug `uploads` is one of the panel's own paths, whose routes would shadow it: give it another
- the `paid-posts` resource's `fee` relates to a model that the panel has no resource for: add that model's \
         resource, whose query scope and policy bound the records it offers and writes"
    );
}

/// Places each action where it can't run: Edit on the list, which has no record, the import on the edit
/// page, and an export that it doesn't configure.
#[halogen::resource(model = Post, policy = PostPolicy, without_tenant_scope, user = User, slug = "misplaced-posts")]
impl MisplacedPostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((TextInput::new(Post::title).required(),))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table.columns((TextColumn::new(Post::title),))
    }

    fn import(action: ImportAction<Post>) -> ImportAction<Post> {
        action.columns([ImportColumn::new(Post::title)])
    }

    fn index_header_actions(actions: Actions<Self>) -> Actions<Self> {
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

/// Files categories under `posts`, the posts' slug.
#[halogen::resource(model = Category, policy = CategoryPolicy, without_tenant_scope, user = User, slug = "posts")]
impl PostCategoryResource {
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

#[test]
fn two_resources_with_one_slug_are_one_problem_that_names_both() {
    assert_eq!(
        boot_report(&panel().resource::<PostCategoryResource>()),
        "the panel at `/admin` can't boot:
- PostResource and PostCategoryResource share the slug `posts`, so only the first would be reachable: give each \
         its own"
    );
}

#[test]
fn a_relationship_whose_model_has_no_resource_fails_the_boot() {
    let report = boot_report(
        &Panel::<User>::new(any_user)
            .renderer::<React>()
            .resource::<PostResource>(),
    );

    for relationship in ["user_id", "category_id"] {
        assert!(
            report.contains(&format!(
                "- the `posts` resource's `{relationship}` relates to a model that the panel has no resource for"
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
- the user menu has the action `clear-my-drafts` twice
- a user menu item has no URL: give it one, as in `MenuItem::new(\"Billing\").url(\"/billing\")`"
    );
}

/// Features a category on the home page, on the shortcut that also pins one, and on the command
/// palette's.
#[derive(Action)]
pub struct Feature;

/// Pins a category to the top of the menu, on the shortcut that also features one.
#[derive(Action)]
pub struct Pin;

#[halogen::resource(model = Category, policy = CategoryPolicy, without_tenant_scope, user = User, slug = "featured-categories")]
impl FeaturedCategoryResource {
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
        actions.add::<Feature>().add::<Pin>()
    }
}

impl Action<FeaturedCategoryResource> for Feature {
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

impl Action<FeaturedCategoryResource> for Pin {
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
- FeaturedCategoryResource's action `feature` binds `mod+k`, which opens the command palette: give it another key
- FeaturedCategoryResource's actions `feature` and `pin` both bind `f` on one page: give each its own"
    );
}

/// The Calendar, with a module that lists the venues' map picker alone, as after a component was registered in
/// `resources/js/halogen-extensions.ts` and left out of the panel's list.
#[test]
fn a_component_that_no_asset_module_lists_fails_the_boot() {
    let panel = Panel::<User>::new(any_user)
        .renderer::<React>()
        .custom_page::<CalendarPage>()
        .asset_module(
            AssetModule::new::<React>("/build/halogen-extensions/extensions.js").components([MapPicker::COMPONENT]),
        );
    assert_eq!(
        boot_report(&panel),
        "the panel at `/admin` can't boot:
- CalendarPage renders the component `Calendar`, which none of the panel's asset modules lists: register it in one, \
         and list it, as in `AssetModule::new::<R>(url).pages([\"Calendar\"])`"
    );
}
