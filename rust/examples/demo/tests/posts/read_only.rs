//! The posts list is read-only for a Viewer: it offers them no action, no selection and no export,
//! and the panel refuses their run of one anyway, while the record's pages keep their own actions.

use app::admin::actions::SyncPartnerFeed;
use app::admin::resources::PostResource;
use app::models::{Post, Role, Stage};
use halogen::action::{ActionName, DeleteBulkAction};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

use crate::support::{draft, forge, staff};

#[laravel::test]
async fn a_viewer_reads_the_list_without_its_actions(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let (viewer, editor) = (staff(Role::Viewer).await?, staff(Role::Editor).await?);
    let post = draft(&editor, "Rust 2027").await?;

    app.halogen()
        .tenant(&forge)
        .index::<PostResource>()
        .acting_as_past_challenge(&viewer)
        .await
        .assert_halogen()
        .equals("resource.table.readOnly", true)
        .equals("resource.table.recordActions", json!([]))
        .equals("resource.table.toolbarActions", json!([]))
        .missing("resource.table.emptyStateActions")
        .equals("recordActions", json!(null))
        .equals("bulkActions", json!(null))
        .equals("recordVersions", json!(null))
        .equals("records.data.0.id", post.id);

    app.halogen()
        .tenant(&forge)
        .index::<PostResource>()
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen()
        .missing("resource.table.readOnly")
        .assert_bulk_action_visible::<DeleteBulkAction>()
        .equals("resource.table.emptyStateActions", [SyncPartnerFeed::NAME])
        .equals(&format!("bulkActions.{}", post.id), ["publish-selected", "delete"]);
    Ok(())
}

#[laravel::test]
async fn a_viewers_forced_run_on_the_read_only_list_is_forbidden(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let (viewer, editor) = (staff(Role::Viewer).await?, staff(Role::Editor).await?);
    let post = create!(Post::factory().stage(Stage::Ready) { user: &editor })
        .recycle(&forge)
        .await?;

    // The export is one of the list's own actions, which a Viewer may otherwise run.
    app.halogen()
        .tenant(&forge)
        .export::<PostResource>()
        .acting_as_past_challenge(&viewer)
        .await
        .assert_forbidden();
    app.halogen()
        .tenant(&forge)
        .call_bulk_action::<PostResource, DeleteBulkAction>([post.id], ())
        .acting_as_past_challenge(&viewer)
        .await
        .assert_forbidden();

    app.halogen()
        .tenant(&forge)
        .export::<PostResource>()
        .acting_as_past_challenge(&editor)
        .follow_redirects()
        .await
        .assert_ok();
    Ok(())
}
