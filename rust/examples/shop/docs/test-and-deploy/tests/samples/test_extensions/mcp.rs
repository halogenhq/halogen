//! Samples for docs/test-and-deploy/test-extensions.md.

mod create_access_token {
    //#region test-and-deploy/test-extensions/mcp-1
    use app::admin::resources::OrderResource;
    use app::models::User;
    use halogen::ai::{Scope, Tool};
    use halogen::events::AccessTokenCreated;
    use halogen::testing::assert_security_event;
    use halogen::testing::prelude::*;
    use laravel::event;
    use laravel::testing::prelude::*;
    use laravel::time::ToSpan;

    #[laravel::test]
    async fn staff_can_list_orders_with_a_read_token(
        app: Application,
    ) -> laravel::Result<()> {
        let staff = User::factory().staff().create().await?;
        let events = event::fake();
        let token = app
            .halogen()
            .access_token(&staff)
            .scopes([Scope::Read])
            .only::<OrderResource>()
            .expires_in(30.days())
            .create()
            .await?;
        assert_security_event::<AccessTokenCreated>(&events, |event| {
            event.actor == json!(staff.id)
        });

        let client = app.halogen().mcp(&staff).token(token);
        client
            .tools()
            .await
            .assert_listed([Tool::DescribeResources, Tool::ListRecords])
            .assert_not_listed([Tool::UpdateRecord, Tool::RunAction]);
        client
            .tool(Tool::ListRecords, json!({ "resource": "orders" }))
            .await
            .assert_ok()
            .assert_structured(json!({ "resource": "orders" }));
        Ok(())
    }
    //#endregion test-and-deploy/test-extensions/mcp-1
}

mod confirm_call {
    //#region test-and-deploy/test-extensions/mcp-2
    use app::models::{Order, User};
    use halogen::ai::{Scope, Tool};
    use halogen::testing::prelude::*;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn deleting_an_order_requires_confirmation(
        app: Application,
    ) -> laravel::Result<()> {
        let admin = User::factory().create().await?;
        let order = Order::factory().create().await?;
        let client = app
            .halogen()
            .mcp(&admin)
            .scopes([Scope::Read, Scope::Delete]);
        let args = json!({ "resource": "orders", "key": order.number });

        let asked = client.tool(Tool::DeleteRecord, args.clone()).await;
        asked.assert_input_required();
        assert!(Order::find(order.id).await?.is_some());
        client.decline(&asked).await.assert_tool_error("cancelled");
        assert!(Order::find(order.id).await?.is_some());

        let asked = client.tool(Tool::DeleteRecord, args).await;
        client.accept(&asked).await.assert_ok();
        assert!(Order::find(order.id).await?.is_none());
        client
            .accept(&asked)
            .await
            .assert_tool_error("invalid_confirmation");
        Ok(())
    }
    //#endregion test-and-deploy/test-extensions/mcp-2
}
