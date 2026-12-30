# Testing Plugins & APIs

Test a plugin, the MCP server and the HTTP API, and script what the assistant's model answers.

## Introduction

A plugin, a script and an AI client each reach your panel in their own way. Halogen has helpers for all three, so your tests need no browser and no real AI model.

For a plugin, start with one check. It tells you whether the plugin fits the panel:

```rs title="tests/admin/stock_alerts_plugin.rs"
use app::admin::plugins::StockAlerts;
use app::models::User;
use halogen::testing::assert_plugin_conforms;
use halogen_react::React;

#[test]
fn stock_alerts_conforms() {
    assert_plugin_conforms::<User, React>(StockAlerts::default());
}
```

The helper starts a panel with the plugin, and checks that the plugin's files were built for your version of Halogen. It also compares the values of the plugin's components with their schema files.

The helper skips a component without a schema file.

## Testing a plugin

### Using a panel of your own

A plugin may need a panel with certain settings or tenants. Build that panel in the test:

```rs title="tests/maintenance_banner.rs"
use app::models::User;
use halogen::testing::assert_plugin_conforms_in;
use halogen::{Panel, PanelId, any_user};
use halogen_react::React;
use maintenance_banner::MaintenanceBanner;

/// The panel of the store's suppliers, beside the admin panel.
struct Suppliers;

impl PanelId for Suppliers {
    const ID: &'static str = "suppliers";
}

#[test]
fn the_banner_conforms_in_the_suppliers_panel() {
    let panel = Panel::new(any_user::<User>)
        .id::<Suppliers>()
        .path("/suppliers")
        .plugin::<MaintenanceBanner>();
    assert_plugin_conforms_in::<MaintenanceBanner, React, _, _>(panel);
}
```

### Testing a plugin without an application

If a plugin has [its own repository](../plugins/publish-a-plugin.md), there is no application around it. Build a small one in the test:

```rs title="tests/common/mod.rs"
use halogen::testing::{FixtureUser, plugin_app};
use halogen::{Panel, any_user};
use halogen_react::React;
use laravel::foundation::ApplicationBuilder;
use laravel::testing::prelude::*;
use maintenance_banner::MaintenanceBanner;

pub fn configure() -> ApplicationBuilder {
    let panel = Panel::new(any_user::<FixtureUser>)
        .renderer::<React>()
        .plugin::<MaintenanceBanner>();
    plugin_app(env!("CARGO_MANIFEST_DIR"), panel)
}

pub fn create() -> Application {
    configure().create()
}

#[laravel::test(app = create)]
async fn the_banner_shows_above_the_dashboard(app: Application) {
    app.get("/admin")
        .acting_as(&FixtureUser::new(1, "Ada"))
        .await
        .assert_ok();
}
```

The `plugin_app` helper needs the `database-sqlite` feature. Keep these tests in a file of their own, away from the login pages of an application.

`FixtureUser` is a user who may open the panel. If your plugin sends notifications to the bell, add `FixtureNotification` to the panel.

Your plugin may ask something of the user, such as who may publish. If so, write a user type of your own:

```rs title="tests/announcements.rs"
use announcements::{Announcements, AnnouncementsUser};
use laravel::auth::Authenticatable;
use laravel::hash::PasswordHash;
use serde::Serialize;

/// A colleague, whom the announcements let publish when they edit.
#[derive(Clone, Serialize)]
pub struct Colleague {
    pub id: i64,
    pub edits: bool,
}

impl Authenticatable for Colleague {
    type Id = i64;

    fn auth_id(&self) -> i64 {
        self.id
    }

    fn auth_password(&self) -> Option<&PasswordHash> {
        None
    }

    fn remember_token(&self) -> Option<&str> {
        None
    }
}

impl AnnouncementsUser for Colleague {
    fn can_publish_announcements(&self) -> bool {
        self.edits
    }
}

pub fn colleagues() -> Application {
    let panel = Panel::new(any_user::<Colleague>)
        .renderer::<React>()
        .plugin::<Announcements>();
    plugin_app(env!("CARGO_MANIFEST_DIR"), panel).create()
}

#[laravel::test(app = colleagues)]
async fn a_reader_opens_the_dashboard_and_publishes_nothing(app: Application) {
    let reader = Colleague {
        id: 2,
        edits: false,
    };
    assert!(!reader.can_publish_announcements());
    app.get("/admin").acting_as(&reader).await.assert_ok();
}
```

### Testing a component

Each [custom component](../customization/custom-components.md) has a schema file, which describes the values that it receives. This test compares the values with the file:

```rs title="tests/components.rs"
use app::models::User;
use app::policies::AdminPolicy;
use extending::custom_components::bind_field_column::ProductResource;
use halogen::Panel;
use halogen::testing::assert_custom_props;
use halogen_react::React;

/// The shop's panel with the product form whose stepper binds the stock.
fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .resource::<ProductResource>()
}

#[test]
fn the_stock_stepper_receives_what_its_schema_describes() {
    let schema =
        std::fs::read_to_string("resources/js/halogen/stock-stepper.schema.json")
            .expect("the stepper's schema");
    assert_custom_props(&panel(), "StockStepper", &schema);
}
```

This check doesn't cover a value that you compute on each request. To check such a value, open the page that shows the component.

### Testing records of your own

A resource may read its records from [a store that you write](../resources/custom-data-sources.md). Shop has one for the rates of its carriers. In the test, describe what the store holds:

```rs title="tests/rate_cards.rs"
use app::models::User;
use halogen::testing::StoreFixtures;
use serde::Serialize;

#[derive(halogen::Row, Serialize, Clone)]
pub struct RateCard {
    #[row(key)]
    pub service: String,
    pub zone: String,
}

pub fn fixtures(admin: &User) -> StoreFixtures<'_, User, RateCard> {
    StoreFixtures::new(admin, ["dhl-express", "ups-ground", "usps-priority"])
        .search("ground", ["ups-ground"])
        .sort(RateCard::zone)
        .outside("fedex-freight")
}
```

Pass this description to `assert_store_conforms`. The helper lists, searches and sorts the records, and checks each answer. The `outside` key belongs to a record that this user must never see.

If your store also saves records, describe the values to save with `create` and `update`. If its records have versions, the helper also checks that the store refuses a stale save.

### Testing a renderer, a theme or icons

If you wrote a renderer, check the files that it ships:

```rs title="tests/contract.rs"
use halogen_react::React;

#[test]
fn the_renderer_keeps_the_contract() {
    halogen::testing::assert_renderer_conforms::<React>();
}
```

This check doesn't draw anything. The [renderer contract](../shared/renderer-contract.md) says how to test what the renderer shows.

For a [theme](../customization/themes.md#testing-the-theme), use `assert_theme_conforms`. For a set of icons, use `assert_icon_set_conforms`.

### Replacing a service

A plugin may bring a service that Halogen calls. In a test, you may use a fake instead. Add the fake to the panel of your test.

**A search of your own.** Create the fake with an ID and a label, as in `FakeGlobalSearchProvider::new("help", "Help")`. Then:

- Add what every search finds with `result`, which takes a title and an address.
- Search the panel, and check the titles with `assert_global_search_provider_results`.
- Check what the user searched for with `assert_searched`, or that they searched for nothing with `assert_nothing_searched`. To read every search, use `searches`.

**The store of translated values.** Create the fake with `FakeTranslations::new()`, and name the translated columns with `translates`. If a value is missing in one language, `fallback` names the language to show instead.

**The company login of an AI client.** This fake needs the `testing` feature. Create it with `FakeIdentityProvider::new`, the address of the company login and the ID of its key. Then:

1. Fake Laravel's HTTP client, and answer the address of the company's keys with `jwk_set`.
2. Sign the user's details with `id_jag`, and send the result to the panel as the client would.

## Testing the MCP server

### Reading with a token

An AI client may do only what its [access token](../ai-and-api/access-tokens.md) allows. This test creates a token that reads orders, then checks which tools the client gets:

```rs title="tests/mcp.rs"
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
```

You may leave out the token. The helper then creates one with the `scopes`, `only` and `only_tenants` that you set on it. If you create a token yourself, its name is "Test token" unless you set another with `name`.

To read the names of all the tools, use `names` on the list. The `definition` of a tool holds the values that it takes and returns. To read a tool's answer, use `structured` for its data and `text` for the text that the model reads.

Text that a customer wrote may try to give orders to the AI model, so Halogen marks it as untrusted. Check the mark with `assert_untrusted`.

### Confirming a change

The server asks the user before it deletes a record. Say no first, then yes, then send the same yes again:

```rs title="tests/mcp.rs"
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
```

The second yes must fail, because each confirmation works once.

Some clients can't ask their user. Set what the client can do with `capabilities`, and check that the server answers `confirmation_unavailable`. If the client opens a page instead, check the address with `assert_input_required_at`.

For any other reply, use `cancel` or `answer`. Each question carries a state, which the client sends back with its reply. To test a state that somebody changed, read it with `request_state`.

### Checking errors and long work

The server reports a failure in one of three places:

- If the token is wrong, the answer has the HTTP status of an error.
- If the request is wrong, the answer has an error code. Check it with `assert_error_code`.
- If a tool can't do its work, it answers with an error of its own. Check it with `assert_tool_error`.

If a tool runs in the queue, it answers with a task. Get the ID of the task with `assert_task_started` and the fake queue, as in `assert_task_started::<ArchiveSelected>(&queue)`. Then follow the task with `task`, and stop it with `cancel_task`.

To send any other request, use `call`, and read its answer with `result`. If you need to change the request before you send it, such as one of its headers, use `request`. To read what the server offers, use `discover`.

## Testing the HTTP API

### Reading and saving

Your panel must serve [the API](../ai-and-api/http-api.md) first. Each record comes with a tag, which you send back when you save:

```rs title="tests/api.rs"
use app::models::{Order, User};
use halogen::ai::Scope;
use halogen::testing::prelude::*;
use integrations::http_api::{enable_api, orders::OrderResource};
use laravel::model::create;
use laravel::testing::prelude::*;

/// Omit `app = with_api` if the application's own panel serves the API.
fn with_api() -> Application {
    app::testing::create_with(enable_api::panel())
}

#[laravel::test(app = with_api)]
async fn a_script_corrects_the_notes_of_the_order_it_read(
    app: Application,
) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let order = create!(Order::factory() { number: "87263" }).await?;
    let api = app
        .halogen()
        .api(&staff)
        .scopes([Scope::Read, Scope::Write]);

    let read = api.get::<OrderResource>(&order.number).await;
    read.assert_ok();
    let etag = read.header("etag").expect("the order's version");

    api.patch::<OrderResource>(&order.number, json!({ "notes": "Leave at the door" }))
        .header("if-match", etag)
        .await
        .assert_ok();
    assert_eq!(
        Order::find_or_fail(order.id).await?.notes.as_deref(),
        Some("Leave at the door")
    );
    Ok(())
}
```

### Checking what fails

By default, the API refuses a save without the tag, a save with a wrong value and a save with an old tag. Check that none of them changes the record:

```rs title="tests/api.rs"
let key = &order.number;
let change = json!({ "notes": "Leave at the door" });
api.patch::<OrderResource>(key, change.clone())
    .await
    .assert_precondition_required();

api.patch::<OrderResource>(key, json!({ "shipping_country": "" }))
    .header("if-match", etag)
    .await
    .assert_problem(422, "/shipping_country");

api.patch::<OrderResource>(key, change)
    .header("if-match", etag)
    .await
    .assert_ok();
let stale = api
    .patch::<OrderResource>(key, json!({ "notes": "Call first" }))
    .header("if-match", etag)
    .await;
stale.assert_precondition_failed();
assert_eq!(stale.json()["record"]["notes"], "Leave at the door");

let stored = Order::find_or_fail(order.id).await?;
assert_eq!(stored.notes.as_deref(), Some("Leave at the door"));
assert_eq!(stored.shipping_country, order.shipping_country);
```

The API answers these with `428`, `422` and `412`. If the resource uses `without_version_check`, it doesn't compare the tag, so the first and the last save go through.

### Running an action

A client needs the scope for actions. Try the action without this scope first. Then run it, and compare the records that changed with the ones that you asked for:

```rs title="tests/api.rs"
use app::admin::actions::MarkSelectedAsShipped;
use app::models::OrderStatus;

#[laravel::test(app = with_api)]
async fn the_warehouse_ships_all_matching_orders_but_one(
    app: Application,
) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let held = create!(Order::factory() {
        number: "87270", status: OrderStatus::Processing
    })
    .await?;
    let ready = create!(Order::factory() {
        number: "87271", status: OrderStatus::Processing
    })
    .await?;
    let api = app
        .halogen()
        .api(&staff)
        .scopes([Scope::Read, Scope::Actions]);
    let body = json!({
        "selection": {
            "all": true, "tab": "processing", "search": "8727", "except": ["87270"]
        }
    });

    app.halogen()
        .api(&staff)
        .action::<MarkSelectedAsShipped>(body.clone())
        .await
        .assert_problem_status(403);

    let response = api.action::<MarkSelectedAsShipped>(body).await;
    response.assert_ok();
    let records = &response.json()["records"];
    assert_eq!(records.as_array().unwrap().len(), 1);
    assert_eq!(records[0]["key"], ready.number);
    assert_eq!(records[0]["outcome"], "succeeded");
    assert_eq!(
        Order::find_or_fail(ready.id).await?.status,
        OrderStatus::Shipped
    );
    assert_eq!(
        Order::find_or_fail(held.id).await?.status,
        OrderStatus::Processing
    );
    Ok(())
}
```

You may also limit a client to some resources or stores with `only` and `only_tenants`. Any other record must answer `404`.

If an action runs in the queue, the API answers `202`. Check this with `assert_accepted`. Then pass the `Location` header to `run` to read the progress.

To see the progress change, fake the queue before the request. Then [run the jobs](actions-and-accounts.md#testing-a-queued-action) and read the progress again.

### Sending other requests

Create a record with `post`, delete one with `delete` and list them with `index`. Use `search` to find records, and `openapi` to fetch the description of the API.

For anything else, use `request`. Add a header with `header` and a body with `json`. To change the request further with Laravel's own helpers, call `build`. If you created a token yourself, send it with `token`.

## Testing the assistant

### Scripting the answers

A fake model answers what you write, so your tests need no key and no network. Install it with `fake_assistant` before you create the assistant, or the test may call the real model. This test writes two answers, and checks what the model received:

```rs title="tests/assistant.rs"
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
```

The last line matters most. The AI may not read the notes of an order, so the model must never receive them. To read everything that the model received, use `sent`.

If the model asks for an answer that you didn't write, the test fails.

A model may also use several tools at once, or write some text first. Script this with `Reply::calls` and `Reply::step`.

### Approving a change

The assistant asks the user before it changes a record. Check that the record is still the same, then approve the change:

```rs title="tests/assistant.rs"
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
```

The second approval must answer `409`, so the order ships only once.

### Declining a change

If the user says no, the record stays as it is, and the model receives the reason:

```rs title="tests/assistant.rs"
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
```

### Sharing the open page

A user may share what they look at with the assistant. This test shares an order, and checks that its notes stay private:

```rs title="tests/assistant.rs"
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
```

You may also share a list, the selected rows or an open form with `share_list`, `share_selection` and `share_form`. If the record is under a parent, build what you share yourself and pass it to `share`.

### Testing limits and failures

By default, a user may send ten messages a minute. The first of these tests sends one message more. In the second test, the model fails:

```rs title="tests/assistant.rs"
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
```

Some other cases have a helper too:

- To refuse with an HTTP status, use `Reply::refusal`.
- To set the tokens that count for the user's budget, use `usage`.
- To keep an answer open, use `held`. Then stop it with `stop`, or let it go on with `release`.
- To run code while the model answers, such as a delete, use `during`. To have the model run out of tokens in the middle, use `cut_short`.
- To read an answer that goes on after a lost connection, use `follow`.
- To check the message of a failed answer, use `assert_failed`.
- To check how many seconds the assistant waits for the provider, use `assert_waited`.
- To read the saved messages, use `show`. To send any other request, use `request_to`.
- To continue an older conversation, pass its ID to `in_conversation`. The ID of the current one is in `conversation`.

You may also read an answer yourself. Its text is in `text`, and the changes that wait for the user are in `waiting`. The parts of the message are in `parts`, the stream that brought them is in `chunks`, and the status of the request is in `http_status`.

### Testing a screen

The assistant may answer with [a screen](../ai-and-api/assistant-screens.md) instead of text. You may test a screen without a model. Pass it to `resolve_screen` with a user, and check that this user may see it with `assert_resolved`. If the screen names a value that the user may not read, check the refusal with `assert_fault`, which takes the place and the message.

## Available methods

| Option | Method | Does |
|---|---|---|
| Plugin | `assert_plugin_conforms`, `assert_plugin_conforms_in` | Check a plugin. |
| Small application | `plugin_app`, `FixtureUser`, `FixtureNotification` | Test a plugin on its own. |
| Component | `assert_custom_props` | Check the values of a component. |
| Record store | `StoreFixtures`, `assert_store_conforms` | Check a store of records. |
| Look | `assert_renderer_conforms`, `assert_theme_conforms`, `assert_icon_set_conforms` | Check a renderer, a theme or icons. |
| Fake search | `FakeGlobalSearchProvider`, `result`, `searches`, `assert_searched`, `assert_nothing_searched`, `assert_global_search_provider_results` | Stand in for a search of your own. |
| Fake translations | `FakeTranslations`, `translates`, `fallback` | Stand in for the store of translated values. |
| Fake company login | `FakeIdentityProvider`, `jwk_set`, `id_jag` | Stand in for a company login. |
| Access token | `access_token`, `name`, `expires_in`, `create` | Create a token. |
| Rights | `scopes`, `only`, `only_tenants`, `token` | Limit what a client may do. |
| MCP client | `mcp`, `tools`, `tool`, `call`, `discover`, `capabilities`, `request` | Send a request to the MCP server. |
| MCP confirmation | `accept`, `decline`, `cancel`, `answer` | Answer the question of a tool. |
| MCP answer | `names`, `definition`, `result`, `structured`, `text`, `request_state` | Read an answer yourself. |
| MCP task | `task`, `cancel_task`, `assert_task_started` | Follow work in the queue. |
| MCP checks | `assert_listed`, `assert_not_listed`, `assert_ok`, `assert_structured`, `assert_untrusted`, `assert_input_required`, `assert_input_required_at`, `assert_error_code`, `assert_tool_error` | Check an answer of the MCP server. |
| API client | `api`, `index`, `get`, `post`, `patch`, `delete`, `action`, `search`, `openapi`, `run`, `request`, `header`, `json`, `build` | Send a request to the API. |
| API checks | `assert_problem`, `assert_problem_status`, `assert_precondition_required`, `assert_precondition_failed`, `assert_accepted` | Check an answer of the API. |
| Model | `fake_assistant`, `script`, `release`, `sent`, `assert_sent`, `assert_not_prompted` | Stand in for the AI model. |
| Reply | `Reply::text`, `Reply::call`, `Reply::calls`, `Reply::step`, `Reply::failure`, `Reply::refusal` | Write what the model answers. |
| Slow or counted reply | `held`, `usage` | Hold a reply, or count its tokens. |
| Conversation | `assistant`, `send`, `approve`, `decline`, `stop`, `follow`, `show`, `conversation`, `in_conversation`, `request_to` | Talk to the assistant. |
| Shared page | `share_record`, `share_list`, `share_selection`, `share_form`, `share` | Share what the user looks at. |
| Answer | `assert_status`, `assert_text`, `assert_tool_called`, `assert_tool_error`, `assert_proposed`, `assert_nothing_proposed`, `assert_failed`, `assert_waited`, `assert_http_status` | Check an answer of the assistant. |
| Read an answer | `text`, `waiting`, `parts`, `chunks`, `http_status` | Read an answer of the assistant yourself. |
| Screen | `resolve_screen`, `assert_resolved`, `assert_fault` | Check a screen that the assistant draws. |
