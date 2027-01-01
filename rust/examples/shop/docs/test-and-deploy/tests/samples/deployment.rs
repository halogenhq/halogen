//! Samples for docs/production/deployment.md.

use std::path::PathBuf;
use std::time::Duration;
use std::{env, process};

use app::admin::resources::CustomerResource;
use app::models::{Customer, DatabaseNotification, User};
use halogen::Panel;
use halogen::testing::prelude::*;
use laravel::db;
use laravel::foundation::ApplicationBuilder;
use laravel::http::{Next, Request, Response, middleware};
use laravel::prelude::*;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::json;
use test_and_deploy::deployment::read_replicas;

fn on_the_primary(shop: ApplicationBuilder, primary: &str) -> ApplicationBuilder {
    shop.for_testing(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))
        .with_envs([
            ("APP_ENV", "testing"),
            ("APP_URL", "http://localhost"),
            ("SESSION_DRIVER", "memory"),
            ("CACHE_STORE", "memory"),
            ("DB_CONNECTION", "sqlite"),
            ("DATABASE_URL", primary),
        ])
}

/// Saves a customer on a shop with `panel`, whose reads go to a copy of its seeded database that
/// gets no later write, and reads the customer until `window` has passed.
async fn assert_reads_its_save(
    panel: Panel<User>,
    name: &str,
    window: Duration,
) -> laravel::Result<()> {
    let file = |database: &str| -> PathBuf {
        env::temp_dir().join(format!(
            "halogen-shop-{}-{name}-{database}.sqlite",
            process::id()
        ))
    };
    let (primary, replica) = (file("primary"), file("replica"));
    let url = format!("sqlite://{}?mode=rwc", primary.display());
    let seeded = on_the_primary(app::configure(), &url).create();
    seeded.command("migrate --seed").await.assert_successful();
    seeded
        .scope(async || {
            let copy = replica.display().to_string();
            db::query!("VACUUM INTO {copy}").statement().await
        })
        .await?;

    let app = on_the_primary(app::configure_with(panel), &url)
        .with_env("DB_READ_HOSTS", format!("sqlite://{}", replica.display()))
        .create();
    app.freeze_time();
    app.scope(async || {
        let user = User::query().first_or_fail().await?;
        let customer = Customer::query().first_or_fail().await?;
        let shop = app.halogen();
        let edit = async |session: Option<&TestResponse>| {
            let page = shop.edit::<CustomerResource>(customer.id).acting_as(&user);
            let page = match session {
                Some(session) => page.with_cookies_from(session).await,
                None => page.await,
            };
            page.assert_ok();
            let record = page.assert_inertia().page().props["record"].clone();
            (page, record)
        };
        let (session, before) = edit(None).await;
        let opened = before["$version"].as_str().expect("the customer's version");
        app.halogen()
            .versions([(customer.id, opened)])
            .update_raw::<CustomerResource>(
                customer.id,
                json!({ "name": "Ada Lovelace", "email": "ada@example.com", "country": "GB" }),
            )
            .acting_as(&user)
            .with_cookies_from(&session)
            .await
            .assert_redirect();

        app.travel(window - Duration::from_millis(1));
        let (_, saved) = edit(Some(&session)).await;
        assert_eq!(saved["name"], "Ada Lovelace");
        assert_ne!(saved["$version"], before["$version"]);
        assert_eq!(
            edit(None).await.1,
            before,
            "another session reads the replica"
        );

        app.travel(Duration::from_millis(1));
        assert_eq!(
            edit(Some(&session)).await.1,
            before,
            "the window has passed"
        );
        Ok::<_, laravel::Error>(())
    })
    .await?;
    for file in [primary, replica] {
        std::fs::remove_file(file)?;
    }
    Ok(())
}

#[laravel::test]
async fn a_save_shows_to_its_session_while_the_replica_lags() -> laravel::Result<()> {
    assert_reads_its_save(app::admin::panel(), "short", Duration::from_secs(2)).await
}

#[laravel::test]
async fn a_longer_window_of_the_panel_wins() -> laravel::Result<()> {
    assert_reads_its_save(patient_panel(), "long", Duration::from_secs(10)).await
}

fn patient_panel() -> Panel<User> {
    read_replicas::panel()
        .database_notifications::<DatabaseNotification>()
        .resource::<CustomerResource>()
}

#[middleware]
async fn touch(request: Request, next: Next) -> laravel::Result<Response> {
    db::table("customers")
        .update(db::values! { phone: "+44 20 7946 0000" })
        .await?;
    Ok(next.run(request).await)
}

fn shop_whose_requests_write() -> Application {
    app::testing::create_with(patient_panel().middleware(touch))
}

// The panel's own window keeps its mark in the session, which a reload doesn't save and may lose.
#[laravel::test(app = shop_whose_requests_write)]
async fn a_reload_that_writes_the_database_passes_a_longer_window(
    app: Application,
) -> laravel::Result<()> {
    let user = User::query().first_or_fail().await?;
    let shop = app.halogen::<User>();
    let list = shop.index::<CustomerResource>().acting_as(&user).await;
    list.assert_ok();
    shop.index::<CustomerResource>()
        .acting_as(&user)
        .with_cookies_from(&list)
        .header("x-inertia", "true")
        .header("x-inertia-version", shop.asset_version().await)
        .header("x-inertia-partial-component", "Halogen/Resources/Index")
        .header("x-inertia-partial-data", "records")
        .await
        .assert_ok();
    Ok(())
}
