//! `halogen:doctor` and the readiness route, which the deploy checks before a release takes
//! traffic: The Forge's tables match its resources, each title's lists and checks read indexes after
//! the title's column, a migration that drops the unique index of the tags, the table of
//! notifications or a table that the subscribers import writes through is caught, and the report
//! lists the panel's plugins, for a person and as JSON, with what a plugin's bug report asks for.
//! What a table's growth makes slow is a note, which stops no release. The route holds traffic for a
//! missing table alone, and counts no rows.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use app::admin::resources::PostResource;
use app::models::{Tag, User};
use halogen::Plugin;
use halogen_backup::Backup;
use halogen_barcodes::Barcodes;
use halogen_documents::Documents;
use halogen_email_texts::EmailTexts;
use halogen_feature_flags::FeatureFlags;
use halogen_headline_notice::HeadlineNotice;
use halogen_health::Health;
use halogen_maps::Maps;
use halogen_media_library::MediaLibraryPlugin;
use halogen_operations::Operations;
use halogen_permissions::Permissions;
use halogen_permissions::spatie_permission::TeamRole;
use halogen_redirects::Redirects;
use halogen_settings::Settings;
use halogen_signature::Signatures;
use halogen_tags::TagsPlugin;
use halogen_translatable::Translatable;
use halogen_webhooks::Webhooks;
use laravel::db::{self, Driver};
use laravel::http::client;
use laravel::storage;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

use crate::support::forge;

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
async fn the_report_lists_each_plugin(app: Application) -> laravel::Result<()> {
    app.command("halogen:doctor")
        .await
        .assert_successful()
        .assert_output_contains("redirects (Redirects)")
        .assert_output_contains("headline-notice/headline-notice.js (custom elements)");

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
        json!([
            {
                "id": "redirects",
                "name": "Redirects",
                "version": <Redirects as Plugin<User>>::VERSION,
                "schema": 1,
                "assetModules": [],
                "configSection": "none",
            },
            {
                "id": "headline-notice",
                "name": "HeadlineNotice",
                "version": <HeadlineNotice<PostResource> as Plugin<User>>::VERSION,
                "schema": 1,
                "assetModules": [{ "module": "headline-notice/headline-notice.js", "renderer": null }],
                "configSection": "set",
            },
            {
                "id": "health",
                "name": "Health",
                "version": <Health as Plugin<User>>::VERSION,
                "schema": 1,
                "assetModules": [],
                "configSection": "none",
            },
            {
                "id": "backup",
                "name": "Backup",
                "version": <Backup as Plugin<User>>::VERSION,
                "schema": 1,
                "assetModules": [],
                "configSection": "none",
            },
            {
                "id": "operations",
                "name": "Operations",
                "version": <Operations as Plugin<User>>::VERSION,
                "schema": 1,
                "assetModules": [],
                "configSection": "none",
            },
            {
                "id": "webhooks",
                "name": "Webhooks",
                "version": <Webhooks as Plugin<User>>::VERSION,
                "schema": 1,
                "assetModules": [],
                "configSection": "none",
            },
            {
                "id": "feature-flags",
                "name": "FeatureFlags",
                "version": <FeatureFlags<User> as Plugin<User>>::VERSION,
                "schema": 1,
                "assetModules": [],
                "configSection": "none",
            },
            {
                "id": "permissions",
                "name": "Permissions",
                "version": <Permissions<TeamRole> as Plugin<User>>::VERSION,
                "schema": 1,
                "assetModules": [],
                "configSection": "none",
            },
            {
                "id": "documents",
                "name": "Documents",
                "version": <Documents as Plugin<User>>::VERSION,
                "schema": 1,
                "assetModules": [],
                "configSection": "set",
            },
            {
                "id": "tags",
                "name": "TagsPlugin",
                "version": <TagsPlugin as Plugin<User>>::VERSION,
                "schema": 1,
                "assetModules": [],
                "configSection": "none",
            },
            {
                "id": "media-library",
                "name": "MediaLibraryPlugin",
                "version": <MediaLibraryPlugin as Plugin<User>>::VERSION,
                "schema": 1,
                "assetModules": [{ "module": "media-library-panel/media-library.js", "renderer": null }],
                "configSection": "set",
            },
            {
                "id": "email-texts",
                "name": "EmailTexts",
                "version": <EmailTexts<User> as Plugin<User>>::VERSION,
                "schema": 1,
                "assetModules": [{ "module": "email-texts-panel/email-texts.js", "renderer": null }],
                "configSection": "none",
            },
            {
                "id": "maps",
                "name": "Maps",
                "version": <Maps as Plugin<User>>::VERSION,
                "schema": 1,
                "assetModules": [{ "module": "maps-panel/maps.js", "renderer": null }],
                "configSection": "none",
            },
            {
                "id": "barcodes",
                "name": "Barcodes",
                "version": <Barcodes as Plugin<User>>::VERSION,
                "schema": 1,
                "assetModules": [{ "module": "barcodes-panel/barcodes.js", "renderer": null }],
                "configSection": "none",
            },
            {
                "id": "signature",
                "name": "Signatures",
                "version": <Signatures as Plugin<User>>::VERSION,
                "schema": 1,
                "assetModules": [{ "module": "signature-panel/signature.js", "renderer": null }],
                "configSection": "set",
            },
            {
                "id": "settings",
                "name": "Settings",
                "version": <Settings as Plugin<User>>::VERSION,
                "schema": 1,
                "assetModules": [],
                "configSection": "none",
            },
            {
                "id": "translatable",
                "name": "Translatable",
                "version": <Translatable as Plugin<User>>::VERSION,
                "schema": 1,
                "assetModules": [],
                "configSection": "none",
            },
        ])
    );
    assert_eq!(admin["themes"], json!([{ "id": "forge-theme", "contract": 3 }]));
    assert!(
        admin["resources"]
            .as_array()
            .is_some_and(|resources| resources.iter().any(|resource| resource["slug"] == "website/redirects")),
        "the plugin's resource is checked as the panel's own"
    );
    Ok(())
}

#[laravel::test]
async fn an_advisory_names_halogen_or_the_redirects_plugin(app: Application) -> laravel::Result<()> {
    let version = <Redirects as Plugin<User>>::VERSION.expect("the plugin's crate has a version");
    let advisories = format!(
        r#"
            [[advisory]]
            id = "HALOGEN-2026-0001"
            plugin = "redirects"
            summary = "An old link redirects to another origin"
            severity = "high"
            url = "https://github.com/halogenhq/plugins/issues/1"
            affected = [{{ introduced = "{version}" }}]
        "#
    );
    let http = client::fake()
        .with("raw.githubusercontent.com/halogenhq/plugins/*", advisories)
        .with(
            "api.github.com/repos/halogenhq/halogen/security-advisories?state=published&per_page=100",
            client::response()
                .header(
                    "link",
                    r#"<https://api.github.com/repos/halogenhq/halogen/security-advisories?after=1>; rel="next""#,
                )
                .json(json!([])),
        )
        .with(
            "api.github.com/repos/halogenhq/halogen/security-advisories?after=1",
            json!([{
                "ghsa_id": "GHSA-aaaa-aaaa-aaaa",
                "severity": "medium",
                "summary": "A list shows a title",
                "html_url": "https://github.com/halogenhq/halogen/security/advisories/GHSA-aaaa-aaaa-aaaa",
                "vulnerabilities": [{
                    "package": { "ecosystem": "rust", "name": "halogen" },
                    "vulnerable_version_range": ">= 0.1.0",
                    "patched_versions": null,
                }],
            }]),
        )
        .prevent_stray_requests();

    app.command("halogen:doctor").await.assert_successful();
    http.assert_nothing_sent();

    let warning = format!(
        "The `redirects` plugin {version} has a high severity advisory, HALOGEN-2026-0001: An old link redirects to \
         another origin. No version fixes it yet: https://github.com/halogenhq/plugins/issues/1"
    );
    app.command("halogen:doctor --advisories --strict")
        .await
        .assert_exit_code(1)
        .assert_error_output_contains(&warning)
        .assert_error_output_contains(
            "has a medium severity advisory, GHSA-aaaa-aaaa-aaaa: A list shows a title. No version fixes it yet: \
             https://github.com/halogenhq/halogen/security/advisories/GHSA-aaaa-aaaa-aaaa",
        );

    let command = app.command("halogen:doctor --advisories --json").await;
    command.assert_successful();
    let report: Value = serde_json::from_str(command.output())?;
    assert_eq!(report["advisories"][0]["id"], "GHSA-aaaa-aaaa-aaaa");
    let redirects = report["panels"]
        .as_array()
        .into_iter()
        .flatten()
        .flat_map(|panel| panel["plugins"].as_array().into_iter().flatten())
        .find(|plugin| plugin["id"] == "redirects")
        .expect("the redirects plugin");
    assert_eq!(
        redirects["advisories"],
        json!([{
            "id": "HALOGEN-2026-0001",
            "severity": "high",
            "summary": "An old link redirects to another origin",
            "url": "https://github.com/halogenhq/plugins/issues/1",
            "fixed": null,
        }])
    );
    Ok(())
}

#[laravel::test]
async fn advisories_that_cannot_be_fetched_fail_the_command(app: Application) -> laravel::Result<()> {
    let _http = client::fake().with("raw.githubusercontent.com/*", 404).with(
        "api.github.com/*",
        client::sequence().push(json!([])).push(
            client::response()
                .status(403)
                .json(json!({ "message": "API rate limit exceeded for 192.0.2.1." })),
        ),
    );

    app.command("halogen:doctor --advisories")
        .await
        .assert_failed()
        .assert_error_output_contains("the plugin directory's advisories couldn't be fetched from");
    app.command("halogen:doctor --advisories")
        .await
        .assert_failed()
        .assert_error_output_contains("the advisories of Halogen couldn't be fetched from GitHub")
        .assert_error_output_contains("API rate limit exceeded");
    Ok(())
}

#[laravel::test]
async fn a_tag_that_two_saves_may_store_twice_is_flagged(app: Application) -> laravel::Result<()> {
    laravel::db::default_connection()?
        .schema()
        .alter("post_tags", |table| {
            table.drop_unique(["publication_id", "name"]);
        })
        .await?;

    let flagged = "`post_tags.name` is `.unique()` with no unique index";
    app.command("halogen:doctor")
        .await
        .assert_successful()
        .assert_error_output_contains(flagged);
    app.command("halogen:doctor --strict")
        .await
        .assert_exit_code(1)
        .assert_error_output_contains(flagged);
    app.get("/admin/ready").await.assert_no_content();
    Ok(())
}

// The archive's lists slow down only once it is large.
#[laravel::test]
async fn a_writers_posts_without_an_index_stop_no_release(app: Application) -> laravel::Result<()> {
    // MySQL keeps a foreign key's index, so the key goes too.
    laravel::db::default_connection()?
        .schema()
        .alter("posts", |table| {
            table.drop_foreign(["user_id"]);
            table.drop_index(["user_id", "published"]);
        })
        .await?;

    app.command("halogen:doctor --strict")
        .await
        .assert_successful()
        .assert_error_output_contains("No problems found.");
    Ok(())
}

// The tags' list counts and searches its rows, so its table's growth is worth a note, which stops no release.
#[laravel::test]
async fn a_table_that_grew_stops_no_release(app: Application) -> laravel::Result<()> {
    let forge = forge().await?.id;
    let now = laravel::now();
    let row = |name: String| {
        db::values! { publication_id: forge, handle: name.clone(), name: name, created_at: now.clone(), updated_at: now.clone() }
    };
    let stored = Tag::query().count().await?;
    let names: Vec<_> = (stored..99_999).map(|at| format!("bulk{at}")).collect();
    for names in names.chunks(1_000) {
        let rows: Vec<_> = names.iter().cloned().map(row).collect();
        db::table("post_tags").insert(rows).await?;
    }
    let counted = "`post_tags` holds 100,000 rows or more, which each page of the list counts";
    app.command("halogen:doctor --strict")
        .await
        .assert_successful()
        .assert_output_missing(counted);

    db::table("post_tags").insert(row("last".to_owned())).await?;
    app.command("halogen:doctor --strict")
        .await
        .assert_successful()
        .assert_output_contains(counted)
        .assert_output_contains("`post_tags.name` is searched in 100,000 rows or more")
        .assert_error_output_contains("No problems found.");
    Ok(())
}

#[laravel::test]
async fn readiness_counts_no_rows(app: Application) -> laravel::Result<()> {
    let queries = Arc::new(Mutex::new(Vec::new()));
    let ran = Arc::clone(&queries);
    db::listen(move |query| ran.lock().expect("the queries").push(query.sql.clone()));
    app.get("/admin/ready").await.assert_no_content();
    let queries = queries.lock().expect("the queries");
    assert!(!queries.is_empty());
    // The queries on the catalog bind a table's name, so SQL that names one reads its rows.
    let read: Vec<_> = queries
        .iter()
        .filter(|sql| {
            ["posts", "post_tags", "access_tokens"]
                .iter()
                .any(|table| sql.contains(table))
        })
        .collect();
    assert!(read.is_empty(), "{read:#?}");
    Ok(())
}

#[laravel::test]
async fn a_server_keeps_what_it_told_a_probe_for_ten_seconds(app: Application) -> laravel::Result<()> {
    let queries = Arc::new(AtomicUsize::new(0));
    let ran = Arc::clone(&queries);
    db::listen(move |_| {
        ran.fetch_add(1, Ordering::Relaxed);
    });
    let probe = || async {
        app.get("/admin/ready").await.assert_no_content();
    };
    tokio::join!(probe(), probe(), probe(), probe(), probe(), probe(), probe(), probe());
    let once = queries.swap(0, Ordering::Relaxed);
    app.travel(11.seconds());
    probe().await;
    assert!(once > 0);
    assert_eq!(queries.load(Ordering::Relaxed), once);

    laravel::db::default_connection()?
        .schema()
        .drop("notifications")
        .await?;
    probe().await;
    app.travel(11.seconds());
    app.get("/admin/ready").await.assert_status(503);
    Ok(())
}

// `refresh_database` refuses any environment but `testing`, and the settings need no table.
fn in_production(envs: [(&'static str, &'static str); 5]) -> Application {
    app::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([("APP_ENV", "production"), ("OTEL_SDK_DISABLED", "true")])
        .with_envs(envs)
        .create()
}

fn with_settings_that_break_it() -> Application {
    in_production([
        ("APP_DEBUG", "true"),
        ("CACHE_STORE", "discard"),
        ("MAIL_MAILER", "log"),
        ("APP_URL", "http://forge.example.com"),
        ("RESEND_API_KEY", "key"),
    ])
}

#[laravel::test(app = with_settings_that_break_it)]
async fn the_settings_that_break_a_production_panel_are_flagged(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    app.command("halogen:doctor")
        .await
        .assert_error_output_contains("`APP_DEBUG` is on")
        .assert_error_output_contains("The default cache store `discard` keeps nothing")
        .assert_error_output_contains("The default mailer `log` sends nothing")
        .assert_error_output_contains("`APP_URL` is `http://forge.example.com`")
        .assert_error_output_contains("names no Reverb server");
    Ok(())
}

fn ready_for_production() -> Application {
    in_production([
        ("APP_DEBUG", "false"),
        ("CACHE_STORE", "database"),
        ("MAIL_MAILER", "resend"),
        ("APP_URL", "https://forge.example.com"),
        ("RESEND_API_KEY", "key"),
    ])
}

#[laravel::test(app = ready_for_production)]
async fn settings_that_serve_a_production_panel_are_not(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    app.command("halogen:doctor")
        .await
        .assert_error_output_missing("APP_DEBUG")
        .assert_error_output_missing("keeps nothing")
        .assert_error_output_missing("sends nothing")
        .assert_error_output_missing("APP_URL");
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
        .assert_error_output_contains(
            "The database has no table of notifications, which the bell reads: run `halogen:install --notifications` \
             and migrate.",
        );
    app.get("/admin/ready").await.assert_status(503);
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

#[laravel::test]
async fn the_extension_that_a_search_needs_is_named_and_holds_no_traffic(app: Application) -> laravel::Result<()> {
    let connection = db::default_connection()?;
    if connection.driver() != Driver::Postgres {
        return Ok(());
    }
    connection.query("create schema elsewhere").statement().await?;
    connection
        .query("alter extension unaccent set schema elsewhere")
        .statement()
        .await?;

    app.command("halogen:doctor")
        .await
        .assert_successful()
        .assert_error_output_contains("list needs PostgreSQL's `unaccent` extension, which the database lacks");
    app.get("/admin/ready").await.assert_no_content();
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
