//! `halogen:doctor` and the readiness route, which the deploy checks before a release takes
//! traffic: The Forge's tables match its resources, each title's lists and checks read indexes after
//! the title's column, a migration that drops the index of the posts' writer, a title's unique slugs,
//! the table of notifications or a table that the subscribers import writes through is caught, and
//! the report lists the panel's plugins, for a person and as JSON, with what a plugin's bug report
//! asks for.

use app::admin::resources::PostResource;
use app::models::User;
use halogen::Plugin;
use halogen_redirects::Redirects;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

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
async fn the_report_lists_the_redirects_plugin(app: Application) -> laravel::Result<()> {
    app.command("halogen:doctor")
        .await
        .assert_successful()
        .assert_output_contains("redirects (Redirects)")
        .assert_output_contains("redirects/redirects.js (custom elements)");

    let command = app.command("halogen:doctor --json").await;
    command.assert_successful();
    let report: Value = serde_json::from_str(command.output())?;
    assert_eq!(report["problems"], 0);
    let admin = report["panels"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|panel| panel["id"] == "admin")
        .expect("the staff's panel");
    assert_eq!(admin["findings"], json!([]));
    assert_eq!(
        admin["plugins"],
        json!([{
            "id": "redirects",
            "name": "Redirects",
            "version": <Redirects<PostResource> as Plugin<User>>::VERSION,
            "schema": 1,
            "assetModules": [{ "module": "redirects/redirects.js", "renderer": null }],
            "configSection": "set",
        }])
    );
    assert!(
        admin["resources"]
            .as_array()
            .is_some_and(|resources| resources.iter().any(|resource| resource["slug"] == "website/redirects")),
        "the plugin's resource is checked as the panel's own"
    );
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

#[laravel::test]
async fn a_missing_imported_rows_table_is_flagged(app: Application) -> laravel::Result<()> {
    // The audience desk's subscribers import and the partners' posts import record each row they write, which a
    // chunk that runs again skips. Both write on the default connection, whose table is reported once.
    laravel::db::default_connection()?
        .schema()
        .drop("imported_rows")
        .await?;

    let doctor = app.command("halogen:doctor").await;
    doctor
        .assert_successful()
        .assert_error_output_contains("The database has no imported_rows table, which the `")
        .assert_error_output_contains(
            "import records its written rows in: run `halogen:install --imports` and migrate.",
        );
    assert_eq!(doctor.error_output().matches("no imported_rows table").count(), 1);
    Ok(())
}

/// The Forge with its workflows in the database, as production keeps the imports' runs.
fn with_database_workflows() -> Application {
    app::testing::configure()
        .with_env("WORKFLOW_STORE", "database")
        .create()
}

#[laravel::test(app = with_database_workflows)]
async fn a_missing_workflow_table_is_flagged(app: Application) -> laravel::Result<()> {
    laravel::db::default_connection()?
        .schema()
        .drop("workflow_runs")
        .await?;

    app.command("halogen:doctor")
        .await
        .assert_successful()
        .assert_error_output_contains("The database has no `workflow_runs` table, which the imports' workflow runs in")
        .assert_error_output_missing("`workflow_steps`");
    Ok(())
}

#[laravel::test]
async fn a_titles_sections_without_their_unique_slugs_are_flagged(app: Application) -> laravel::Result<()> {
    // Each title checks a section's slug among its own sections, which the unique index on the title and the slug
    // enforces when two editors save at once. A migration that drops it is caught.
    laravel::db::default_connection()?
        .schema()
        .alter("categories", |table| table.drop_unique(["publication_id", "slug"]))
        .await?;

    app.command("halogen:doctor")
        .await
        .assert_successful()
        .assert_error_output_contains(
            "`categories.slug` is `.unique()` with no unique index on it alone or on `(publication_id, slug)`",
        );
    Ok(())
}
