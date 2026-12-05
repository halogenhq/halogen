//! `halogen:doctor` and the readiness route, which the deploy checks before a release takes
//! traffic: The Forge's tables match its resources, and a migration that drops the index of the
//! posts' writer, or the table of notifications, is caught.

use laravel::testing::prelude::*;

#[laravel::test]
async fn the_forges_tables_match_its_resources(app: Application) -> laravel::Result<()> {
    app.command("halogen:doctor --strict")
        .await
        .assert_successful()
        .assert_output_contains("PostPolicy::view_any")
        .assert_error_output_contains("No problems found.");
    app.get("/admin/ready").await.assert_no_content();
    Ok(())
}

#[laravel::test]
async fn a_writers_posts_without_an_index_are_flagged(app: Application) -> laravel::Result<()> {
    // A migration that drops the index which the writer's posts and drafts read. MySQL keeps a
    // foreign key's index, so the key goes too.
    laravel::db::default_connection()?
        .schema()
        .alter("posts", |table| {
            table.drop_foreign(["user_id"]);
            table.drop_index(["user_id", "published"]);
        })
        .await?;

    let flagged = "`posts.user_id` is a relation's key with no index";
    app.command("halogen:doctor")
        .await
        .assert_successful()
        .assert_error_output_contains(flagged);
    app.command("halogen:doctor --strict")
        .await
        .assert_exit_code(1)
        .assert_error_output_contains(flagged);
    app.get("/admin/ready").await.assert_status(503);
    Ok(())
}

#[laravel::test]
async fn a_missing_table_of_notifications_is_flagged(app: Application) -> laravel::Result<()> {
    laravel::db::default_connection()?
        .schema()
        .drop("notifications")
        .await?;

    app.command("halogen:doctor")
        .await
        .assert_successful()
        .assert_error_output_contains("The database has no table of notifications");
    Ok(())
}
