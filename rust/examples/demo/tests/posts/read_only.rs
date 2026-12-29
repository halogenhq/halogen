//! The posts list is read-only for a Viewer, and the panel refuses their run of an action that the page
//! doesn't offer.

use app::admin::resources::PostResource;
use app::models::{Post, Role, Stage};
use halogen::action::DeleteBulkAction;
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

use crate::support::{forge, staff};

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
