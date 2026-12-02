//! Action modals, groups and URL actions (P8): the "Change author" modal with its relationship
//! select, the posts' row menu and the "Open original" URL action.

use app::admin::actions::{ChangeAuthor, ChangeAuthorInput};
use app::admin::resources::PostResource;
use app::models::{Category, CategoryPolicy, Post, User};
use halogen::events::{ActionRan, FieldChange};
use halogen::form::{Form, Select, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::testing::prelude::*;
use halogen::{Action, ActionDefinition, ActionResult, Input, Panel, Status, any_user};
use laravel::auth::Access;
use laravel::event;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde::{Deserialize, Serialize};

#[laravel::test]
async fn the_row_menu_groups_change_author_and_open_original(app: Application) -> laravel::Result<()> {
    let ann = User::factory().create().await?;
    let change_author = "resource.table.recordActions.1.group.0";
    let open_original = "resource.table.recordActions.1.group.1";
    app.halogen()
        .index::<PostResource>()
        .acting_as(&ann)
        .await
        .assert_halogen()
        .equals("resource.table.recordActions.0.name", "publish")
        .equals(&format!("{change_author}.name"), "change-author")
        .equals(&format!("{change_author}.label"), "Change author")
        .equals(&format!("{change_author}.modalHeading"), "Hand the post over")
        .equals(
            &format!("{change_author}.modalDescription"),
            "The new author can edit, publish and delete it.",
        )
        .equals(&format!("{change_author}.modalSubmitActionLabel"), "Change author")
        .equals(&format!("{change_author}.modalIcon"), "user-pen")
        .equals(&format!("{change_author}.modalWidth"), "md")
        .equals(&format!("{change_author}.schema.0.name"), "user_id")
        .equals(&format!("{change_author}.schema.0.label"), "New author")
        .equals(&format!("{change_author}.schema.0.relationship.titleAttribute"), "name")
        .equals(&format!("{open_original}.name"), "open-original")
        .equals(&format!("{open_original}.icon"), "external-link")
        .equals(&format!("{open_original}.shouldOpenUrlInNewTab"), true)
        .missing(&format!("{open_original}.url"));
    Ok(())
}

#[laravel::test]
async fn each_row_carries_the_states_of_its_actions(app: Application) -> laravel::Result<()> {
    let ann = User::factory().create().await?;
    let bob = User::factory().create().await?;
    let mine = create!(Post::factory() { user: &ann, canonical_url: "https://example.com/hello" }).await?;
    let theirs = create!(Post::factory() { user: &bob }).await?;
    app.halogen()
        .index::<PostResource>()
        .acting_as(&ann)
        .await
        .assert_halogen()
        .equals(&format!("recordActions.{}.publish", mine.id), json!({}))
        .equals(&format!("recordActions.{}.change-author", mine.id), json!({}))
        .equals(
            &format!("recordActions.{}.open-original.url", mine.id),
            "https://example.com/hello",
        )
        .equals(&format!("recordActions.{}", theirs.id), json!({}));
    Ok(())
}

#[laravel::test]
async fn changing_the_author_writes_it_and_dispatches_action_ran(app: Application) -> laravel::Result<()> {
    let ann = User::factory().create().await?;
    let bob = User::factory().create().await?;
    let post = create!(Post::factory() { user: &ann }).await?;
    let events = event::fake();

    app.halogen()
        .call_action::<PostResource, ChangeAuthor>(post.id, ChangeAuthorInput { user_id: bob.id })
        .acting_as(&ann)
        .from("/admin/posts")
        .follow_redirects()
        .await
        .assert_halogen()
        .component("Halogen/Resources/Index")
        .assert_notified(Status::Success, "Author changed.");
    assert_eq!(Post::find_or_fail(post.id).await?.user_id, bob.id);
    assert_write_event::<ActionRan>(&events, |event| {
        event.action == "change-author"
            && event.change("user_id")
                == Some(&FieldChange {
                    field: "user_id".into(),
                    old: json!(ann.id),
                    new: json!(bob.id),
                })
    });
    Ok(())
}

#[laravel::test]
async fn the_select_sends_the_users_key_as_text(app: Application) -> laravel::Result<()> {
    let ann = User::factory().create().await?;
    let bob = User::factory().create().await?;
    let post = create!(Post::factory() { user: &ann }).await?;

    app.post(format!("/admin/posts/{}/actions/change-author", post.id))
        .json(json!({ "user_id": bob.id.to_string() }))
        .acting_as(&ann)
        .await
        .assert_redirect();
    assert_eq!(Post::find_or_fail(post.id).await?.user_id, bob.id);
    Ok(())
}

#[laravel::test]
async fn the_new_author_is_one_the_post_forms_author_select_offers(app: Application) -> laravel::Result<()> {
    let ann = create!(User::factory() { name: "Ann Author", email: "ann@author.test" }).await?;
    let bob = User::factory().create().await?;
    let post = create!(Post::factory() { user: &ann }).await?;
    let url = format!("/admin/posts/{}/actions/change-author", post.id);
    let events = event::fake();

    // Ann reaches only her own user, so Bob, who exists, is no author she may choose.
    for user_id in [json!(bob.id), json!(i64::MAX)] {
        app.post(&url)
            .json(json!({ "user_id": user_id }))
            .acting_as(&ann)
            .await
            .assert_unprocessable()
            .assert_invalid_messages(&[("user_id", "The selected new author is invalid.")]);
    }
    app.post(&url)
        .json(json!({}))
        .acting_as(&ann)
        .await
        .assert_unprocessable()
        .assert_invalid(&["user_id"]);
    assert_eq!(Post::find_or_fail(post.id).await?.user_id, ann.id);
    events.assert_not_dispatched::<ActionRan>();
    Ok(())
}

#[laravel::test]
async fn only_the_posts_author_may_hand_it_over(app: Application) -> laravel::Result<()> {
    let ann = User::factory().create().await?;
    let bob = User::factory().create().await?;
    let bobs = create!(Post::factory() { user: &bob }).await?;

    app.halogen()
        .call_action::<PostResource, ChangeAuthor>(bobs.id, ChangeAuthorInput { user_id: ann.id })
        .acting_as(&ann)
        .await
        .assert_forbidden();
    assert_eq!(Post::find_or_fail(bobs.id).await?.user_id, bob.id);
    Ok(())
}

#[laravel::test]
async fn a_url_action_has_no_endpoint(app: Application) -> laravel::Result<()> {
    let ann = User::factory().create().await?;
    let post = create!(Post::factory() { user: &ann, canonical_url: "https://example.com/hello" }).await?;

    app.post(format!("/admin/posts/{}/actions/open-original", post.id))
        .json(json!({}))
        .acting_as(&ann)
        .await
        .assert_not_found();
    Ok(())
}

/// Reassigns a category to a user, which the category form has no select of.
#[derive(halogen::Action)]
pub struct AssignCategory;

#[derive(Input, Serialize, Deserialize)]
pub struct AssignCategoryInput {
    pub user_id: i64,
}

#[halogen::resource(model = Category, policy = CategoryPolicy, user = User, slug = "assigned-categories")]
impl AssignedCategoryResource {
    fn form(form: Form<Category>) -> Form<Category> {
        form.components((TextInput::new(Category::name).required(),))
    }

    fn table(table: Table<Category>) -> Table<Category> {
        table.columns((TextColumn::new(Category::name),))
    }

    fn record_actions(actions: halogen::action::Actions<Self>) -> halogen::action::Actions<Self> {
        actions.add::<AssignCategory>()
    }
}

impl Action<AssignedCategoryResource> for AssignCategory {
    type Input = AssignCategoryInput;

    fn definition(
        definition: ActionDefinition<Category, AssignCategoryInput>,
    ) -> ActionDefinition<Category, AssignCategoryInput> {
        definition.schema((Select::relationship(AssignCategoryInput::user_id, User::name).label("User"),))
    }

    async fn authorize(_user: &User, _category: &Category) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(
        _category: &mut Category,
        _user: &User,
        _input: AssignCategoryInput,
    ) -> laravel::Result<ActionResult> {
        Ok(ActionResult::default())
    }
}

#[test]
#[should_panic(
    expected = "AssignedCategoryResource's form has no relationship select of the same column and title as the action \
                `assign-category`'s `user_id`"
)]
fn a_modal_relationship_select_without_the_forms_fails_at_boot() {
    let _ = Panel::<User>::new(any_user).resource(AssignedCategoryResource::new());
}
