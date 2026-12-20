//! A writer's AI access in the portal: the tokens that they create on their portal profile, which belong to the
//! portal alone. That each panel's servers refuse the other's tokens is the HTTP case
//! `security/tokens-belong-to-their-panel.json`.

use app::admin::profile::ProfilePage;
use app::models::{AccessToken, Role};
use app::write::{PortalProfilePage, Write};
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;
use serde_json::json;

use crate::support::{forge, staff};

#[laravel::test]
async fn a_writer_s_portal_token_belongs_to_the_portal_alone(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let writer = staff(Role::Author).await?;

    let created = app
        .post("/write/forge/access-tokens")
        .acting_as_past_challenge(&writer)
        .with_password_confirmed(&writer)
        .json(json!({ "name": "Drafting", "scopes": ["read"], "expiresInDays": 30 }))
        .await;
    created.assert_ok().assert_header("cache-control", "no-store");
    assert_eq!(created.json()["mcpUrl"], "http://localhost/write/forge/mcp");
    let token = AccessToken::query()
        .filter(AccessToken::user_id.eq(writer.id))
        .first_or_fail()
        .await?;
    assert_eq!(token.panel, "/write");

    // The portal's profile lists it, and the newsroom's neither lists nor revokes it.
    let portal = app
        .halogen()
        .panel::<Write>()
        .tenant(&forge)
        .page::<PortalProfilePage>()
        .acting_as(&writer)
        .await;
    let access = portal
        .assert_halogen()
        .ai_access()
        .expect("the portal's profile shows the AI access");
    assert_eq!(access.tokens.len(), 1);
    assert_eq!(access.tokens[0].name, "Drafting");
    let newsroom = app
        .halogen()
        .tenant(&forge)
        .page::<ProfilePage>()
        .acting_as_past_challenge(&writer)
        .await;
    let access = newsroom
        .assert_halogen()
        .ai_access()
        .expect("the newsroom's profile shows the AI access");
    assert!(access.tokens.is_empty(), "{:?}", access.tokens);
    app.delete(format!("/admin/forge/access-tokens/{}", token.id))
        .acting_as_past_challenge(&writer)
        .await
        .assert_status(404);
    assert!(
        AccessToken::query()
            .filter(AccessToken::id.eq(token.id))
            .first_or_fail()
            .await?
            .revoked_at
            .is_none()
    );
    Ok(())
}
