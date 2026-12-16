//! The test samples of docs/rust/upgrade/0-4.md.

mod stored_ulids_are_lowercase {
    use app::models::{
        AccessToken, ActivityEntry, DiscussionMessage, OauthClient, OauthToken, User,
    };
    use halogen::ai::Grant;
    use halogen::events::FieldChange;
    use halogen::store::{AccessTokenStore, OauthStore};
    use laravel::db::{self, Json};
    use laravel::str::Ulid;
    use laravel::testing::prelude::*;
    use laravel::time::ToSpan;
    use upgrade::v0_4::stored_ulids_are_lowercase::migrate;

    const CLIENT: &str = "01KC0000000000000000000CNT";
    const TOKEN: &str = "01KC0000000000000000000TKN";
    const ACCESS_TOKEN: &str = "01KC0000000000000000000ACC";
    const MESSAGE: &str = "01KC0000000000000000000MSG";
    const REPLY: &str = "01KC0000000000000000000RPY";
    const ENTRY: &str = "01KC0000000000000000000NTR";

    /// The rows that 0.3 wrote, each with its IDs in uppercase.
    async fn rows_of_0_3(user: &User) -> laravel::Result<()> {
        let now = laravel::now().timestamp();
        let later = now + 1.hour();
        db::table("halogen_oauth_clients")
            .insert(db::values! {
                id: CLIENT, client_id: "https://claude.ai/client", name: "Claude",
                redirect_uris: Json(vec!["https://claude.ai/callback"]), is_registered: false,
                created_at: now, updated_at: now,
            })
            .await?;
        db::table("halogen_oauth_tokens")
            .insert(db::values! {
                id: TOKEN, user_id: user.id, oauth_client_id: CLIENT, token_hash: "of the token",
                scopes: Json(Grant::default()), resource: "http://localhost/admin/mcp",
                expires_at: later, created_at: now,
            })
            .await?;
        db::table("halogen_access_tokens")
            .insert(db::values! {
                id: ACCESS_TOKEN, user_id: user.id, name: "Claude Code", token_hash: "of the token",
                scopes: Json(Grant::default()), expires_at: later, created_at: now,
            })
            .await?;
        for (id, parent) in [(MESSAGE, None), (REPLY, Some(MESSAGE))] {
            db::table("halogen_discussion_messages")
                .insert(db::values! {
                    id: id, panel: "/admin", context_type: "orders", context_key: "1",
                    parent_id: parent, user_id: user.id, body: "Where is it?",
                    mentions: Json(Vec::<i64>::new()), created_at: now,
                })
                .await?;
        }
        db::table("activity_log")
            .insert(db::values! {
                id: ENTRY, user_id: user.id, panel: "/admin", event: "updated",
                changes: Json(Vec::<FieldChange>::new()), created_at: now,
            })
            .await?;
        Ok(())
    }

    #[laravel::test]
    async fn the_rows_that_0_3_wrote_are_found_and_still_bound_to_each_other(
        _app: Application,
    ) -> laravel::Result<()> {
        let user = User::factory().create().await?;
        rows_of_0_3(&user).await?;

        db::transaction(async |tx| migrate(tx).await).await?;

        assert!(ActivityEntry::find(ENTRY.parse::<Ulid>()?).await?.is_some());
        let reply = DiscussionMessage::find_or_fail(REPLY.parse::<Ulid>()?).await?;
        assert_eq!(reply.parent_id, Some(MESSAGE.parse::<Ulid>()?));
        assert_eq!(
            OauthToken::find_or_fail(TOKEN.parse::<Ulid>()?)
                .await?
                .oauth_client_id,
            CLIENT.parse::<Ulid>()?
        );

        assert!(<OauthClient as OauthStore<User>>::revoke_token(TOKEN).await?);
        <AccessToken as AccessTokenStore<User>>::revoke(&user, ACCESS_TOKEN).await?;
        let token = AccessToken::find_or_fail(ACCESS_TOKEN.parse::<Ulid>()?).await?;
        assert!(token.revoked_at.is_some());

        OauthClient::find_or_fail(CLIENT.parse::<Ulid>()?)
            .await?
            .delete()
            .await?;
        assert_eq!(
            OauthToken::query().count().await?,
            0,
            "a client's tokens go with it"
        );
        Ok(())
    }
}

mod fields_are_named_by_column {
    //#region upgrade/0-4/test-kit-after
    use app::admin::resources::ProductResource;
    use app::models::{Product, User};
    use halogen::testing::prelude::*;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn a_product_needs_a_sku(app: Application) -> laravel::Result<()> {
        let admin = User::factory().create().await?;

        let page = app
            .halogen()
            .create::<ProductResource>()
            .acting_as(&admin)
            .await
            .assert_halogen()
            .resource::<ProductResource>();

        page.assert_form_field_visible(Product::sku);
        assert_eq!(page.form_field(Product::sku)["required"], true);
        Ok(())
    }
    //#endregion upgrade/0-4/test-kit-after
}
