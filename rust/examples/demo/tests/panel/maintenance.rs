//! Maintenance mode, which The Forge's deploy turns on around a release's migrations: `halogen:down`
//! answers the panel's requests with its maintenance page and a `503` until `halogen:up`, the deploy
//! opens the panel through its secret to check the release, and the readiness route holds traffic
//! back meanwhile.

use app::models::Role;
use halogen::testing::prelude::*;
use laravel::db;
use laravel::testing::prelude::*;
use serde_json::Value;

use crate::support::{ActingAsStaff, log_in, script_nonce, staff};

/// The Forge with its cache in the database, which the deploy's command shares with the web servers.
fn with_database_cache() -> Application {
    app::testing::configure().with_env("CACHE_STORE", "database").create()
}

#[laravel::test(app = with_database_cache)]
async fn the_deploy_holds_the_panel_in_maintenance_until_it_is_up(app: Application) -> laravel::Result<()> {
    let editor = staff(Role::Editor).await?;
    app.command("halogen:down --secret=deploy-4f1c --retry=60 --refresh=15")
        .await
        .assert_successful()
        .assert_output_contains("/admin/deploy-4f1c");

    // A visit gets the maintenance page, an Inertia visit the same page as an Inertia response, and
    // a request that expects JSON a JSON answer, each with the deploy's `Retry-After` and `Refresh`.
    let visit = app.get("/admin/forge").acting_as_staff(&editor).await;
    visit
        .assert_status(503)
        .assert_header("retry-after", "60")
        .assert_header("refresh", "15")
        .assert_halogen()
        .component("Halogen/Error")
        .equals("error.status", 503);
    // The page runs under the panel's policy, as every other page does.
    let nonce = script_nonce(&visit);
    assert!(
        visit
            .text()
            .contains(&format!(r#"<meta property="csp-nonce" nonce="{nonce}""#)),
        "{}",
        visit.text()
    );
    let version = visit.assert_inertia().page().version.clone();
    app.get("/admin/login")
        .header("x-inertia", "true")
        .header("x-inertia-version", &version)
        .await
        .assert_status(503)
        .assert_halogen()
        .component("Halogen/Error");
    let json = app
        .get("/admin/forge/posts")
        .acting_as_staff(&editor)
        .header("accept", "application/json")
        .await;
    json.assert_status(503).assert_header("retry-after", "60");
    assert_eq!(json.json()["message"], "Service unavailable");
    app.get("/admin/ready")
        .await
        .assert_status(503)
        .assert_header("retry-after", "60");

    // The secret's URL lets the deploy's browser through, and no other secret does.
    app.get("/admin/deploy-0000").await.assert_status(503);
    let bypass = app.get("/admin/deploy-4f1c").await;
    bypass.assert_redirect_to("/admin");
    app.get("/admin/forge")
        .with_cookies_from(&bypass)
        .acting_as_staff(&editor)
        .await
        .assert_ok();

    app.command("halogen:up").await.assert_successful();
    app.get("/admin/forge").acting_as_staff(&editor).await.assert_ok();
    app.get("/admin/ready").await.assert_no_content();
    Ok(())
}

#[laravel::test(app = with_database_cache)]
async fn a_logged_in_editor_gets_the_maintenance_page_while_a_migration_holds_the_users_table(
    app: Application,
) -> laravel::Result<()> {
    let editor = staff(Role::Editor).await?;
    let session = log_in(&app, &editor).await;
    app.command("halogen:down --retry=60").await.assert_successful();
    // The release's migration has the users' table, while the cache and the sessions answer.
    db::query!("ALTER TABLE users RENAME TO users_migrating")
        .statement()
        .await?;

    app.get("/admin/forge")
        .with_cookies_from(&session)
        .await
        .assert_status(503)
        .assert_header("retry-after", "60")
        .assert_halogen()
        .component("Halogen/Error")
        .equals("error.status", 503)
        .equals("auth.user", Value::Null);
    app.get("/admin/forge/posts")
        .with_cookies_from(&session)
        .header("accept", "application/json")
        .await
        .assert_status(503)
        .assert_header("retry-after", "60");

    db::query!("ALTER TABLE users_migrating RENAME TO users")
        .statement()
        .await?;
    app.command("halogen:up").await.assert_successful();
    app.get("/admin/forge").with_cookies_from(&session).await.assert_ok();
    Ok(())
}

#[laravel::test(app = with_database_cache)]
async fn a_bypass_cookie_stops_when_the_deploy_goes_down_with_another_secret(app: Application) -> laravel::Result<()> {
    let editor = staff(Role::Editor).await?;
    app.command("halogen:down --secret=deploy-4f1c")
        .await
        .assert_successful();
    let bypass = app.get("/admin/deploy-4f1c").await;
    app.command("halogen:down --secret=deploy-9a2e")
        .await
        .assert_successful();
    app.get("/admin/forge")
        .with_cookies_from(&bypass)
        .acting_as_staff(&editor)
        .await
        .assert_status(503);
    Ok(())
}

#[laravel::test(app = with_database_cache)]
async fn the_deploy_goes_down_with_a_secret_that_the_command_generates(app: Application) -> laravel::Result<()> {
    let editor = staff(Role::Editor).await?;
    app.command("halogen:down --with-secret --secret=deploy-4f1c")
        .await
        .assert_failed()
        .assert_error_output_contains("--secret");

    let down = app.command("halogen:down --with-secret").await;
    down.assert_successful();
    let output = down.output();
    let start = output.find("`/admin/").expect("the secret's URL") + 1;
    let url = &output[start..start + output[start..].find('`').expect("the URL's end")];
    let secret = url.trim_start_matches("/admin/");
    assert!(
        secret.len() == 32 && secret.bytes().all(|byte| byte.is_ascii_alphanumeric()),
        "{output}"
    );
    let bypass = app.get(url).await;
    bypass.assert_redirect_to("/admin");
    app.get("/admin/forge")
        .with_cookies_from(&bypass)
        .acting_as_staff(&editor)
        .await
        .assert_ok();
    Ok(())
}

#[laravel::test]
async fn the_command_refuses_a_cache_that_the_web_servers_dont_share(app: Application) {
    app.command("halogen:down")
        .await
        .assert_failed()
        .assert_error_output_contains("`memory`");
    app.get("/admin/login").await.assert_ok();
}
