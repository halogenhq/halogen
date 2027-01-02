//! The hooks around a restore and a delete for good. The magazine restores any comment, so a stand of this test's own
//! has one place a post, as an event has seats.

use std::sync::Mutex;

use app::models::{Comment, CommentPolicy, CommentStatus, Role, User};
use halogen::action::{
    Actions, BulkActions, DeleteAction, DeleteBulkAction, ForceDeleteAction, ForceDeleteBulkAction, RestoreAction,
    RestoreBulkAction,
};
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn, TrashedFilter};
use halogen::testing::prelude::*;
use halogen::{Notification, Panel, PanelId, Status, any_user};
use halogen_react::React;
use laravel::testing::prelude::*;

use crate::support::{draft, pending_comment, staff};

const TAKEN: &str = "The place is taken.";
const LIST: &str = "/stand/places";

#[derive(Default)]
struct Steps(Mutex<Vec<&'static str>>);

async fn step(name: &'static str) -> laravel::Result<()> {
    laravel::resolve::<Steps>().await?.0.lock().unwrap().push(name);
    Ok(())
}

#[halogen::resource(model = Comment, policy = CommentPolicy, user = User, slug = "places", without_tenant_scope,
    soft_deletes = Comment::deleted_at)]
impl halogen::ResourceHooks for PlaceResource {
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

    async fn before_delete(_comment: &Comment, _user: &User) -> laravel::Result<()> {
        step("before_delete").await
    }

    async fn before_restore(comment: &Comment, _user: &User) -> laravel::Result<()> {
        comment.clone().update().status(CommentStatus::Pending).await?;
        step("before_restore").await
    }

    /// Refuses once the record is out of the trash, so that the restore itself has to go back too.
    async fn after_restore(comment: &Comment, _user: &User) -> laravel::Result<()> {
        let placed = Comment::query()
            .filter(Comment::post_id.eq(comment.post_id))
            .filter(Comment::deleted_at.is_null())
            .count()
            .await?;
        if placed > 1 {
            return Err(laravel::abort_with(409, TAKEN));
        }
        step("after_restore").await
    }

    async fn before_force_delete(comment: &Comment, _user: &User) -> laravel::Result<()> {
        if comment.status == CommentStatus::Approved {
            return Err(laravel::abort_with(409, "An approved reader stays on file."));
        }
        step("before_force_delete").await
    }

    async fn after_force_delete(_comment: &Comment, _user: &User) -> laravel::Result<()> {
        step("after_force_delete").await
    }
}

pub struct Stand;

impl PanelId for Stand {
    const ID: &'static str = "stand";
}

fn with_stand() -> Application {
    app::testing::configure()
        .with_providers(|providers| {
            providers.add(
                Panel::new(any_user::<User>)
                    .id::<Stand>()
                    .path("/stand")
                    .renderer::<React>()
                    .resource::<PlaceResource>(),
            );
        })
        .with_services(|app| {
            app.instance(Steps::default());
        })
        .create()
}

/// Two approved comments on one post.
async fn two_approved() -> laravel::Result<[Comment; 2]> {
    let post = draft(&staff(Role::Author).await?, "Rust 2027").await?;
    let mut comments = [pending_comment(&post).await?, pending_comment(&post).await?];
    for comment in &mut comments {
        comment.update().status(CommentStatus::Approved).await?;
    }
    Ok(comments)
}

async fn steps(app: &Application) -> Vec<&'static str> {
    std::mem::take(&mut *app.resolve::<Steps>().await.0.lock().unwrap())
}

#[laravel::test(app = with_stand)]
async fn a_restore_hook_refuses_with_its_message_and_leaves_nothing_written(app: Application) -> laravel::Result<()> {
    let admin = staff(Role::Admin).await?;
    let [first, second] = two_approved().await?;
    let panel = app.halogen().panel::<Stand>();

    let undo = panel
        .call_bulk_action::<PlaceResource, DeleteBulkAction>([first.id, second.id], ())
        .acting_as(&admin)
        .from(LIST)
        .follow_redirects()
        .await
        .assert_halogen()
        .undo_url();
    assert_eq!(steps(&app).await, ["before_delete", "before_delete"]);

    // The toast of the delete restores the one that has a place, and says why the other has none.
    panel
        .undo(&undo)
        .acting_as(&admin)
        .from(LIST)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notification(Notification::new("Undone").status(Status::Warning).body(TAKEN));
    assert_eq!(steps(&app).await, ["before_restore", "after_restore", "before_restore"]);
    let restored = Comment::find_or_fail(first.id).await?;
    assert!(restored.deleted_at.is_none());
    assert_eq!(restored.status, CommentStatus::Pending);
    let refused = || async {
        let refused = Comment::find_or_fail(second.id).await?;
        assert!(refused.deleted_at.is_some());
        assert_eq!(refused.status, CommentStatus::Approved);
        laravel::Result::Ok(())
    };
    refused().await?;

    panel
        .call_action::<PlaceResource, RestoreAction>(second.id, ())
        .acting_as(&admin)
        .from(LIST)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Danger, TAKEN);
    refused().await?;

    panel
        .call_bulk_action::<PlaceResource, RestoreBulkAction>([second.id], ())
        .acting_as(&admin)
        .from(LIST)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Danger, "Restore: done for 0, skipped 1");
    refused().await
}

#[laravel::test(app = with_stand)]
async fn a_delete_for_good_runs_hooks_of_its_own(app: Application) -> laravel::Result<()> {
    let admin = staff(Role::Admin).await?;
    let [approved, mut pending] = two_approved().await?;
    pending.update().status(CommentStatus::Pending).await?;
    let panel = app.halogen().panel::<Stand>();
    panel
        .call_bulk_action::<PlaceResource, DeleteBulkAction>([approved.id, pending.id], ())
        .acting_as(&admin)
        .await
        .assert_redirect();
    steps(&app).await;

    panel
        .call_action::<PlaceResource, ForceDeleteAction>(approved.id, ())
        .acting_as(&admin)
        .from(LIST)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Danger, "An approved reader stays on file.");
    assert!(steps(&app).await.is_empty());

    panel
        .call_bulk_action::<PlaceResource, ForceDeleteBulkAction>([approved.id, pending.id], ())
        .acting_as(&admin)
        .from(LIST)
        .await
        .assert_redirect();
    assert_eq!(steps(&app).await, ["before_force_delete", "after_force_delete"]);
    assert!(Comment::find(approved.id).await?.is_some());
    assert!(Comment::find(pending.id).await?.is_none());
    Ok(())
}
