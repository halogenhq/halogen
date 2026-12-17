//! The newsroom's assistant over the posts, as The Forge's script answers it without a key: an editor
//! publishes the posts that are ready in one batch, once he approves the card that names them.

use app::models::{Post, Role, Stage, User};
use halogen::schema::MessageStatus;
use halogen::testing::prelude::*;
use laravel::storage;
use laravel::testing::prelude::*;

use crate::support::forge;

#[laravel::test]
async fn the_editor_publishes_the_ready_posts_once_he_approves_them(app: Application) -> laravel::Result<()> {
    let _local = storage::fake("local")?;
    let _public = storage::fake("public")?;
    app.seed(app::seeders::newsroom).await;
    let forge = forge().await?;
    let editor = User::query()
        .filter(User::role.eq(Role::Editor))
        .first_or_fail()
        .await?;
    let ready = || {
        Post::query()
            .filter(Post::publication_id.eq(forge.id))
            .filter(Post::stage.eq(Stage::Ready))
            .filter(Post::published.eq(false))
    };
    assert_eq!(ready().count().await?, 8);
    let assistant = app.halogen().tenant(&forge).assistant(&editor);

    let asked = assistant.send("Publish the ready ones").await;
    asked
        .assert_tool_called("list-records")
        .assert_status(MessageStatus::AwaitingApproval);
    assert_eq!(asked.waiting().count(), 1, "one card waits for the whole batch");
    assert_eq!(ready().count().await?, 8, "nothing is published before he approves");

    assistant
        .approve(&asked)
        .await
        .assert_status(MessageStatus::Completed)
        .assert_text("Published the 8 posts that were ready.");
    assert_eq!(ready().count().await?, 0);
    Ok(())
}
