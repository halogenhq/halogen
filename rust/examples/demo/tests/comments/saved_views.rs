//! The moderator's views of the queue: the default one, which a visit to the queue without a query
//! opens it on.

use app::admin::resources::CommentResource;
use app::models::Role;
use halogen::SavedViewChanges;
use halogen::testing::SavedViewChoice;
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

use crate::support::{forge, staff};

#[laravel::test]
async fn the_moderators_default_view_opens_the_queue(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let colleague = staff(Role::Moderator).await?;

    app.halogen()
        .tenant(&forge)
        .query([("tab", "spam"), ("group", "")])
        .save_view::<CommentResource>(SavedViewChoice::new("My spam sweep").as_default())
        .acting_as_past_challenge(&moderator)
        .await
        .assert_redirect_back();

    // A visit without a query, as from the sidebar, goes to the view's query, which the address shows.
    app.halogen()
        .tenant(&forge)
        .index::<CommentResource>()
        .acting_as_past_challenge(&moderator)
        .await
        .assert_redirect_to("/admin/forge/comments?group=&tab=spam");
    // A visit with a query, and the queue's own visits, which reload its records alone, stay where
    // they are, so a queue whose query the moderator clears stays cleared.
    let pending = app
        .halogen()
        .tenant(&forge)
        .query([("tab", "pending")])
        .index::<CommentResource>()
        .acting_as_past_challenge(&moderator)
        .await
        .assert_halogen();
    app.halogen()
        .tenant(&forge)
        .index::<CommentResource>()
        .header("X-Inertia", "true")
        .header("X-Inertia-Version", &pending.page().version)
        .header("X-Inertia-Partial-Component", "Halogen/Resources/Index")
        .header("X-Inertia-Partial-Data", "records,query")
        .acting_as_past_challenge(&moderator)
        .await
        .assert_ok();
    // Another moderator's queue opens as it is.
    app.halogen()
        .tenant(&forge)
        .index::<CommentResource>()
        .acting_as_past_challenge(&colleague)
        .await
        .assert_ok();

    // A view that becomes the default takes the place of the other.
    app.halogen()
        .tenant(&forge)
        .query([("tab", "approved")])
        .save_view::<CommentResource>(SavedViewChoice::new("Approved today").as_default())
        .acting_as_past_challenge(&moderator)
        .await
        .assert_redirect_back();
    let page = app
        .halogen()
        .tenant(&forge)
        .query([("tab", "pending")])
        .index::<CommentResource>()
        .acting_as_past_challenge(&moderator)
        .await
        .assert_halogen();
    let sweep = page.saved_view("My spam sweep");
    assert!(!sweep.is_default);
    assert!(page.saved_view("Approved today").is_default);

    // Without a default, the queue opens on its own tab.
    let no_default = SavedViewChanges {
        is_default: Some(false),
        ..SavedViewChanges::default()
    };
    app.halogen()
        .tenant(&forge)
        .update_view::<CommentResource>(&page.saved_view("Approved today").id, no_default)
        .acting_as_past_challenge(&moderator)
        .await
        .assert_redirect_back();
    app.halogen()
        .tenant(&forge)
        .index::<CommentResource>()
        .acting_as_past_challenge(&moderator)
        .await
        .assert_ok();
    Ok(())
}
