//! `halogen:mcp`, the development server that a coding agent reads The Forge through: the calls that every
//! Forge answers the same, what the doctor tool finds once a unique index is gone, and no tool in production.

use std::path::Path;

use app::models::User;
use halogen::testing::DevMcp;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

fn seeded() -> Application {
    app::testing::seeded().create()
}

#[laravel::test(app = seeded)]
async fn each_tool_answers_as_every_implementation_does(app: Application) {
    let cases = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../conformance/dev-mcp/cases.json");
    DevMcp::new(&app).await.assert_cases(cases, User::role).await;
}

#[laravel::test]
async fn the_doctor_tool_finds_tags_without_their_unique_index(app: Application) -> laravel::Result<()> {
    laravel::db::default_connection()?
        .schema()
        .alter("post_tags", |table| {
            table.drop_unique(["publication_id", "name"]);
        })
        .await?;

    let report = DevMcp::new(&app)
        .await
        .call("doctor", json!({}))
        .await
        .expect("a report");
    let tags = report["panels"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|panel| panel["id"] == "admin")
        .filter_map(|panel| panel["resources"].as_array())
        .flatten()
        .find(|resource| resource["slug"] == "tags")
        .expect("the tags' report");
    assert!(
        tags["findings"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .any(|finding| finding.starts_with("`post_tags.name` is `.unique()` with no unique index")),
        "{tags}"
    );
    Ok(())
}

// No database: `refresh_database` refuses any environment but `testing`, and a closed server reads none.
pub(crate) fn in_production() -> Application {
    app::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("APP_ENV", "production"),
            ("APP_URL", "http://localhost"),
            ("OTEL_SDK_DISABLED", "true"),
        ])
        .create()
}

#[laravel::test(app = in_production)]
async fn production_lists_no_tool_and_answers_none(app: Application) {
    let server = DevMcp::new(&app).await;
    assert!(server.tool_names().is_empty());
    let refusal = server.call("list-resources", json!({})).await.unwrap_err();
    assert!(refusal.contains("`local` or `testing`"), "{refusal}");
}
