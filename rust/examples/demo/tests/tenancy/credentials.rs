//! A token that its user limited to one title: The Forge's digest script, which an editor of both
//! titles keeps out of The Anvil, whatever she may do there herself.

use app::admin::resources::PostResource;
use app::models::{AccessToken, Post, Publication, Role, User};
use halogen::ai::{Grant, Scope};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

use crate::support::{anvil, forge, staff};

async fn editor_of_both(anvil: &Publication) -> laravel::Result<User> {
    let editor = staff(Role::Editor).await?;
    anvil.users().attach(&editor).await?;
    Ok(editor)
}

/// New token on the editor's profile, limited to the titles whose keys `tenants` lists.
async fn new_token(app: &Application, editor: &User, tenants: Value) -> TestResponse {
    app.post("/admin/forge/access-tokens")
        .acting_as_past_challenge(editor)
        .with_password_confirmed(editor)
        .json(json!({ "name": "Digest script", "scopes": ["read"], "tenants": tenants, "expiresInDays": 30 }))
        .await
}

#[laravel::test]
async fn a_limited_token_finds_no_other_title_and_nothing_outside_one(app: Application) -> laravel::Result<()> {
    let (forge, anvil) = (forge().await?, anvil().await?);
    let editor = editor_of_both(&anvil).await?;
    let stranger = staff(Role::Editor).await?;
    let theirs = create!(Post::factory() { publication: &anvil, title: "The Anvil's scoop" }).await?;

    let whole = app.halogen().tenant(&anvil).api(&editor);
    whole.get::<PostResource>(theirs.id).await.assert_ok();

    // The Anvil answers as it does to an editor who doesn't work there, so the token tells nothing of it.
    let limited = app.halogen().tenant(&anvil).api(&editor).only_tenants([&forge]);
    let refused = limited.get::<PostResource>(theirs.id).await;
    refused.assert_problem_status(404);
    let not_hers = app
        .halogen()
        .tenant(&anvil)
        .api(&stranger)
        .get::<PostResource>(theirs.id)
        .await;
    not_hers.assert_problem_status(404);
    assert_eq!(refused.text(), not_hers.text());
    app.halogen()
        .tenant(&anvil)
        .mcp(&editor)
        .only_tenants([&forge])
        .call("tools/list", json!({}))
        .await
        .assert_status(404);

    app.halogen()
        .tenant(&forge)
        .api(&editor)
        .only_tenants([&forge])
        .index::<PostResource>()
        .await
        .assert_ok();
    app.halogen()
        .tenant(&forge)
        .mcp(&editor)
        .only_tenants([&forge])
        .call("tools/list", json!({}))
        .await
        .assert_ok();

    // The MCP server outside the titles runs no call, limited or not, since the titles hold the panel's checks.
    let outside = app
        .halogen()
        .mcp(&editor)
        .only_tenants([&forge])
        .call("tools/list", json!({}))
        .await;
    let whole = app.halogen().mcp(&editor).call("tools/list", json!({})).await;
    for refused in [&outside, &whole] {
        refused.assert_status(403);
        assert!(
            refused.text().contains("under the URL of one of yours"),
            "{}",
            refused.text()
        );
    }
    Ok(())
}

#[laravel::test]
async fn new_token_takes_the_titles_that_its_user_works_for(app: Application) -> laravel::Result<()> {
    let (forge, anvil) = (forge().await?, anvil().await?);
    let editor = editor_of_both(&anvil).await?;

    let created = new_token(&app, &editor, json!([forge.id.to_string()])).await;
    created.assert_ok();
    assert_eq!(
        created.json()["token"]["grant"],
        json!({ "scopes": ["read"], "tenants": ["The Forge"] })
    );
    let stored = AccessToken::query()
        .filter(AccessToken::user_id.eq(editor.id))
        .first_or_fail()
        .await?;
    assert_eq!(stored.scopes.0, Grant::new([Scope::Read]).only_tenants([&forge])?);

    // An editor of The Forge alone can't name The Anvil, in a forged request either.
    let local = staff(Role::Editor).await?;
    for tenants in [
        json!([anvil.id.to_string()]),
        json!([forge.id.to_string(), anvil.id.to_string()]),
        json!(["nope"]),
    ] {
        let refused = new_token(&app, &local, tenants).await;
        refused.assert_status(422);
        assert!(refused.json()["errors"].get("tenants").is_some(), "{}", refused.text());
    }

    // A token without a limit is stored as it always was.
    new_token(&app, &local, json!([])).await.assert_ok();
    let stored = AccessToken::query()
        .filter(AccessToken::user_id.eq(local.id))
        .first_or_fail()
        .await?;
    assert_eq!(serde_json::to_value(&stored.scopes)?, json!(["read"]));
    Ok(())
}
