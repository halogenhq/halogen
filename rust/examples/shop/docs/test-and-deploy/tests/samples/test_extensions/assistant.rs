//! Samples for docs/test-and-deploy/test-extensions.md.

mod answer {
    //#region test-and-deploy/test-extensions/assistant-answer
    use app::models::{Order, User};
    use halogen::ai::Tool;
    use halogen::schema::MessageStatus;
    use halogen::testing::Reply;
    use halogen::testing::prelude::*;
    use laravel::model::create;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn the_assistant_answers_from_the_orders(
        app: Application,
    ) -> laravel::Result<()> {
        let staff = User::factory().staff().create().await?;
        create!(Order::factory() {
            number: "87201",
            notes: Some("Leave it with the neighbour at 12.".to_owned()),
        })
        .await?;
        let provider = app.fake_assistant().script([
            Reply::call(
                "list-records",
                json!({ "resource": "orders", "search": "87201" }),
            ),
            Reply::text("Order #87201 waits to ship."),
        ]);

        app.halogen()
            .assistant(&staff)
            .send("Which orders wait to ship?")
            .await
            .assert_status(MessageStatus::Completed)
            .assert_tool_called(Tool::ListRecords)
            .assert_nothing_proposed()
            .assert_text("Order #87201 waits to ship.");
        provider.assert_sent(|step| step.contains("87201"));
        provider.assert_not_prompted("Leave it with the neighbour");
        Ok(())
    }
    //#endregion test-and-deploy/test-extensions/assistant-answer
}

mod approval {
    //#region test-and-deploy/test-extensions/assistant-approval
    use app::models::{Order, OrderStatus, User};
    use halogen::ai::Tool;
    use halogen::schema::MessageStatus;
    use halogen::testing::Reply;
    use halogen::testing::prelude::*;
    use laravel::model::create;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn an_order_ships_once_the_staff_member_approves(
        app: Application,
    ) -> laravel::Result<()> {
        let staff = User::factory().staff().create().await?;
        let order = create!(Order::factory() { number: "87202" }).await?;
        let _provider = app.fake_assistant().script([
            Reply::call(
                "run-action",
                json!({
                    "resource": "orders",
                    "action": "mark-as-shipped",
                    "keys": ["87202"],
                }),
            ),
            Reply::text("Order #87202 is with the carrier."),
        ]);
        let assistant = app.halogen().assistant(&staff);

        let asked = assistant.send("Ship order 87202").await;
        asked
            .assert_status(MessageStatus::AwaitingApproval)
            .assert_proposed(Tool::RunAction, &["87202"]);
        assert_eq!(
            Order::find_or_fail(order.id).await?.status,
            OrderStatus::Pending
        );

        assistant
            .approve(&asked)
            .await
            .assert_status(MessageStatus::Completed)
            .assert_text("Order #87202 is with the carrier.");
        assert_eq!(
            Order::find_or_fail(order.id).await?.status,
            OrderStatus::Shipped
        );
        assistant.approve(&asked).await.assert_http_status(409);
        Ok(())
    }
    //#endregion test-and-deploy/test-extensions/assistant-approval
}

mod decline {
    //#region test-and-deploy/test-extensions/assistant-decline
    use app::models::{Order, User};
    use halogen::schema::MessageStatus;
    use halogen::testing::Reply;
    use halogen::testing::prelude::*;
    use laravel::model::create;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn a_declined_delete_leaves_the_order(app: Application) -> laravel::Result<()> {
        let admin = User::factory().create().await?;
        let order = create!(Order::factory() { number: "87203" }).await?;
        let provider = app.fake_assistant().script([
            Reply::call(
                "delete-record",
                json!({ "resource": "orders", "key": "87203" }),
            ),
            Reply::text("I left order #87203 as it is."),
        ]);
        let assistant = app.halogen().assistant(&admin);

        let asked = assistant.send("Delete order 87203").await;
        assistant
            .decline(&asked, Some("The customer paid for it."))
            .await
            .assert_status(MessageStatus::Completed)
            .assert_text("I left order #87203 as it is.");
        assert!(Order::find(order.id).await?.is_some());
        provider.assert_sent(|step| step.contains("The customer paid for it."));
        Ok(())
    }
    //#endregion test-and-deploy/test-extensions/assistant-decline
}

mod shared_context {
    //#region test-and-deploy/test-extensions/assistant-shared-context
    use app::admin::resources::OrderResource;
    use app::models::{Order, User};
    use halogen::testing::Reply;
    use halogen::testing::prelude::*;
    use laravel::model::create;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn the_assistant_reads_the_order_that_the_page_shares(
        app: Application,
    ) -> laravel::Result<()> {
        let staff = User::factory().staff().create().await?;
        create!(Order::factory() {
            number: "87204",
            notes: Some("Gift for Ethan, no invoice in the box.".to_owned()),
        })
        .await?;
        let provider = app.fake_assistant().script([
            Reply::call("get-shared-context", json!({})),
            Reply::text("It goes out today."),
        ]);

        app.halogen()
            .assistant(&staff)
            .share_record::<OrderResource>("87204")
            .send("When does this one ship?")
            .await
            .assert_tool_called("get-shared-context")
            .assert_text("It goes out today.");
        provider.assert_sent(|step| step.contains("87204"));
        provider.assert_not_prompted("no invoice in the box");
        Ok(())
    }
    //#endregion test-and-deploy/test-extensions/assistant-shared-context
}

mod limits {
    //#region test-and-deploy/test-extensions/assistant-limits
    use app::models::User;
    use halogen::schema::MessageStatus;
    use halogen::testing::Reply;
    use halogen::testing::prelude::*;
    use laravel::http::Method;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn the_eleventh_message_in_a_minute_waits(
        app: Application,
    ) -> laravel::Result<()> {
        let staff = User::factory().staff().create().await?;
        let _provider = app
            .fake_assistant()
            .script((0..10).map(|_| Reply::text("Noted.")));
        let assistant = app.halogen().assistant(&staff);
        for _ in 0..10 {
            assistant
                .send("Note it")
                .await
                .assert_status(MessageStatus::Completed);
        }

        let limited = assistant
            .request_to(Method::POST, "")
            .json(json!({ "text": "And this" }))
            .await;
        limited.assert_status(429);
        assert!(limited.header("retry-after").is_some());
        Ok(())
    }

    #[laravel::test]
    async fn a_provider_outage_fails_the_answer(app: Application) -> laravel::Result<()> {
        let staff = User::factory().staff().create().await?;
        let _provider = app
            .fake_assistant()
            .script([Reply::failure("The provider is overloaded.")]);

        app.halogen()
            .assistant(&staff)
            .send("Which orders wait to ship?")
            .await
            .assert_status(MessageStatus::Failed);
        Ok(())
    }
    //#endregion test-and-deploy/test-extensions/assistant-limits
}
