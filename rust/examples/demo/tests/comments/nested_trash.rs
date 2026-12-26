//! The trash of a nested resource. The magazine moderates its comments in one queue, so none of its nested resources
//! has one: a threads panel of this test's own nests the comments under their post.

use app::models::{Comment, CommentPolicy, Post, Role, User};
use halogen::action::{
    Actions, BulkActions, DeleteAction, DeleteBulkAction, ForceDeleteAction, ForceDeleteBulkAction, RestoreAction,
    RestoreBulkAction,
};
use halogen::events::RecordDeleted;
use halogen::form::{Form, TextInput};
use halogen::relation_manager::RelationManagers;
use halogen::table::{Table, TextColumn, TrashedFilter};
use halogen::testing::assert_write_event;
use halogen::testing::prelude::*;
use halogen::{Panel, PanelId, Status, any_user};
use halogen_react::React;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use serde_json::json;

use crate::support::{draft, pending_comment, staff};

pub struct ThreadPolicy;

impl ThreadPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn view(_user: &User, _post: &Post) -> bool {
        true
    }

    pub fn create(_user: &User) -> bool {
        false
    }

    pub fn update(_user: &User, _post: &Post) -> bool {
        true
    }

    pub fn delete(_user: &User, _post: &Post) -> bool {
        false
    }
}

#[halogen::resource(model = Post, policy = ThreadPolicy, user = User, slug = "threads", without_tenant_scope)]
impl halogen::ResourceHooks for ThreadResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((TextInput::new(Post::title).required(),))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table.columns((TextColumn::new(Post::title),))
    }

    fn relation_managers(managers: RelationManagers<Self>) -> RelationManagers<Self> {
        managers.resource::<ReplyResource>()
    }
}

#[halogen::resource(
    model = Comment,
    policy = CommentPolicy,
    user = User,
    slug = "replies",
    without_tenant_scope,
    parent = ThreadResource,
    parent_relationship = Comment::post,
    soft_deletes = Comment::deleted_at
)]
impl halogen::ResourceHooks for ReplyResource {
    fn form(form: Form<Comment>) -> Form<Comment> {
        form.components((TextInput::new(Comment::author_name).required(),))
    }

    fn table(table: Table<Comment>) -> Table<Comment> {
        table
            .columns((TextColumn::new(Comment::author_name),))
            .filters([TrashedFilter::new()])
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions
            .add::<DeleteAction>()
            .add::<RestoreAction>()
            .add::<ForceDeleteAction>()
    }

    fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self> {
        actions
            .add::<DeleteBulkAction>()
            .add::<RestoreBulkAction>()
            .add::<ForceDeleteBulkAction>()
    }
}

/// The threads' panel, beside the staff's and the contributors'.
pub struct Threads;

impl PanelId for Threads {
    const ID: &'static str = "threads";
}

fn with_threads() -> Application {
    app::testing::configure()
        .with_providers(|providers| {
            providers.add(
                Panel::new(any_user::<User>)
                    .id::<Threads>()
                    .path("/threads")
                    .renderer::<React>()
                    .resource::<ThreadResource>()
                    .resource::<ReplyResource>(),
            );
        })
        .create()
}

async fn is_deleted(comment: &Comment) -> laravel::Result<bool> {
    Ok(Comment::find_or_fail(comment.id).await?.deleted_at.is_some())
}

#[laravel::test(app = with_threads)]
async fn a_nested_resource_keeps_its_trash_under_the_parent_record(app: Application) -> laravel::Result<()> {
    let (admin, editor, moderator) = (
        staff(Role::Admin).await?,
        staff(Role::Editor).await?,
        staff(Role::Moderator).await?,
    );
    let author = staff(Role::Author).await?;
    let post = draft(&author, "Rust 2027").await?;
    let (comment, kept) = (pending_comment(&post).await?, pending_comment(&post).await?);
    let mut other = pending_comment(&draft(&author, "Go 2.0").await?).await?;
    other.update().deleted_at(Some(Timestamp::now())).await?;
    let list = format!("/threads/threads/{}/replies", post.id);
    let thread = || {
        app.halogen::<User>()
            .panel::<Threads>()
            .under::<ThreadResource>(post.id)
    };

    let events = laravel::event::fake();
    let restore = thread()
        .call_action::<ReplyResource, DeleteAction>(comment.id, ())
        .acting_as(&admin)
        .from(&list)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_can_not_see_table_records([comment.id])
        .assert_can_see_table_records([kept.id])
        .toast_action_url("restore");
    assert!(
        restore.ends_with(&format!("{list}/{}/actions/restore", comment.id)),
        "{restore}"
    );
    let slug = format!("threads/{}/replies", post.id);
    assert_write_event::<RecordDeleted>(&events, |event| event.resource == slug);
    let trashed = |which: &'static str| {
        thread()
            .query([("filter[trashed]", which)])
            .index::<ReplyResource>()
            .acting_as(&admin)
    };
    trashed("0")
        .await
        .assert_halogen()
        .assert_can_see_table_records([comment.id])
        .assert_can_not_see_table_records([kept.id, other.id]);
    app.post(&restore)
        .json(json!({}))
        .acting_as(&admin)
        .from(&list)
        .await
        .assert_redirect();
    assert!(!is_deleted(&comment).await?);

    // A moderator deletes, an editor restores and an admin alone deletes for good.
    thread()
        .call_action::<ReplyResource, DeleteAction>(comment.id, ())
        .acting_as(&moderator)
        .from(&list)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_no_toast_action("restore");
    thread()
        .call_action::<ReplyResource, RestoreAction>(comment.id, ())
        .acting_as(&moderator)
        .await
        .assert_forbidden();
    thread()
        .call_action::<ReplyResource, ForceDeleteAction>(comment.id, ())
        .acting_as(&editor)
        .await
        .assert_forbidden();
    thread()
        .call_action::<ReplyResource, RestoreAction>(comment.id, ())
        .acting_as(&editor)
        .from(&list)
        .await
        .assert_redirect();
    assert!(!is_deleted(&comment).await?);
    thread()
        .call_action::<ReplyResource, DeleteAction>(comment.id, ())
        .acting_as(&admin)
        .await
        .assert_redirect();
    thread()
        .call_action::<ReplyResource, ForceDeleteAction>(comment.id, ())
        .acting_as(&admin)
        .from(&list)
        .follow_redirects()
        .await
        .assert_halogen()
        .component("Halogen/Resources/Index");
    assert!(Comment::find(comment.id).await?.is_none());

    // Another post's comment stays out of reach.
    thread()
        .call_action::<ReplyResource, RestoreAction>(other.id, ())
        .acting_as(&admin)
        .await
        .assert_not_found();
    thread()
        .call_action::<ReplyResource, ForceDeleteAction>(other.id, ())
        .acting_as(&admin)
        .await
        .assert_not_found();
    thread()
        .call_bulk_action::<ReplyResource, RestoreBulkAction>([other.id], ())
        .acting_as(&admin)
        .from(&list)
        .await
        .assert_redirect();
    thread()
        .call_bulk_action::<ReplyResource, ForceDeleteBulkAction>([other.id], ())
        .acting_as(&admin)
        .from(&list)
        .await
        .assert_redirect();
    assert!(is_deleted(&other).await?);
    Ok(())
}

#[laravel::test(app = with_threads)]
async fn a_nested_resources_manager_lists_no_trash_and_offers_its_restore(app: Application) -> laravel::Result<()> {
    let admin = staff(Role::Admin).await?;
    let post = draft(&staff(Role::Author).await?, "Rust 2027").await?;
    let (first, second) = (pending_comment(&post).await?, pending_comment(&post).await?);
    let thread = format!("/threads/threads/{}", post.id);
    let edit = format!("{thread}/edit?relation=replies");

    let undo = app
        .post(format!("{thread}/relations/replies/{}/actions/delete", first.id))
        .json(json!({}))
        .acting_as(&admin)
        .from(&edit)
        .follow_redirects()
        .await
        .assert_halogen()
        .undo_url();
    assert!(undo.contains(&format!("{thread}/replies/undo/")), "{undo}");
    let page = app
        .get(format!("{edit}&replies[filter][trashed]=1"))
        .acting_as(&admin)
        .await
        .assert_halogen();
    let table = page.prop("relationManager:replies").expect("the manager's table");
    assert_eq!(table["resource"]["table"]["filters"], json!([]));
    let listed = table["records"]["data"].as_array().expect("the manager's rows");
    assert_eq!(listed.iter().map(|row| &row["id"]).collect::<Vec<_>>(), [second.id]);
    app.post(&undo).acting_as(&admin).from(&edit).await.assert_redirect();
    assert!(!is_deleted(&first).await?);

    let undo = app
        .post(format!("{thread}/relations/replies/bulk-actions/delete"))
        .json(json!({ "keys": [first.id.to_string(), second.id.to_string()] }))
        .acting_as(&admin)
        .from(&edit)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Deleted 2")
        .undo_url();
    app.post(&undo).acting_as(&admin).from(&edit).await.assert_redirect();
    assert!(!is_deleted(&first).await? && !is_deleted(&second).await?);
    Ok(())
}
