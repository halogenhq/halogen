//! A freelance writer deletes their account from their portal profile, and their posts pass to their title's editor.
//! That the panel asks them to confirm it's them first, and that the newsroom refuses staff with its reason, is the
//! HTTP case `authentication/account-deletion.json`.

use app::models::{AccessToken, DiscussionMessage, Post, Role, User};
use app::write::{PortalProfilePage, Write};
use halogen::events::AccountDeleted;
use halogen::testing::assert_security_event;
use halogen::testing::prelude::*;
use laravel::db::Json;
use laravel::event;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

use crate::support::{draft, forge, staff};

#[laravel::test]
async fn a_freelance_writer_deletes_their_account_and_their_posts_pass_to_the_titles_editor(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let writer = staff(Role::Contributor).await?;
    let post = draft(&writer, "Async closures, in practice").await?;
    app.post("/write/forge/access-tokens")
        .acting_as(&writer)
        .with_password_confirmed(&writer)
        .json(json!({ "name": "Drafting", "scopes": ["read"], "expiresInDays": 30 }))
        .await
        .assert_ok();
    let message = create!(DiscussionMessage {
        user_id: writer.id,
        panel: "/write",
        context_type: "posts",
        context_key: post.id.to_string(),
        body: "Call me on 555-0142.",
        mentions: Json(Vec::<serde_json::Value>::new()),
    })
    .await?;
    let profile = app
        .halogen()
        .panel::<Write>()
        .tenant(&forge)
        .page::<PortalProfilePage>()
        .acting_as(&writer)
        .await;
    let deletion = profile
        .assert_halogen()
        .account_deletion()
        .expect("the portal's profile offers to delete the account");
    assert_eq!(deletion.url, "http://localhost/write/forge/profile");
    assert_eq!(deletion.denial, None);
    let events = event::fake();

    app.delete("/write/forge/profile")
        .acting_as(&writer)
        .with_password_confirmed(&writer)
        .await
        .assert_redirect_to("/write");

    assert!(User::find(writer.id).await?.is_none());
    assert_eq!(Post::find_or_fail(post.id).await?.user_id, editor.id);
    assert_eq!(DiscussionMessage::find_or_fail(message.id).await?.body, "");
    assert!(
        AccessToken::query()
            .filter(AccessToken::user_id.eq(writer.id))
            .get()
            .await?
            .is_empty()
    );
    assert_security_event::<AccountDeleted>(&events, |deleted| {
        deleted.panel == "/write" && deleted.actor == json!(writer.id)
    });
    Ok(())
}

#[laravel::test]
async fn a_staff_writer_and_an_impersonating_admin_keep_the_account(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let author = staff(Role::Author).await?;
    let contributor = staff(Role::Contributor).await?;
    let admin = staff(Role::Admin).await?;

    let profile = app
        .halogen()
        .panel::<Write>()
        .tenant(&forge)
        .page::<PortalProfilePage>()
        .acting_as(&author)
        .await;
    let deletion = profile
        .assert_halogen()
        .account_deletion()
        .expect("the section says why");
    assert_eq!(
        deletion.denial.as_deref(),
        Some("Quản trị viên đóng tài khoản nhân sự từ danh sách Nhân sự")
    );
    app.delete("/write/forge/profile")
        .acting_as(&author)
        .with_password_confirmed(&author)
        .await
        .assert_status(403);

    app.delete("/write/forge/profile")
        .acting_as(&contributor)
        .impersonated_by(&admin)
        .await
        .assert_status(403);
    assert!(User::find(author.id).await?.is_some());
    assert!(User::find(contributor.id).await?.is_some());
    Ok(())
}
