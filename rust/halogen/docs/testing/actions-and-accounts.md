# Testing Actions & Accounts

Test what your actions change, the events they send, how users log in and what each store may see.

## Introduction

An action changes your data with one click. Test what it changes, and test who may run it. This page also covers events, notifications, logins and tenants.

This test ships an order, then checks the message and the order. After that, it tries to ship the same order again:

```rs title="tests/mark_as_shipped.rs"
use app::admin::actions::MarkAsShipped;
use app::admin::resources::OrderResource;
use app::models::{Order, OrderStatus, User};
use halogen::Status;
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn staff_ship_a_pending_order_once(app: Application) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let order = create!(Order::factory() { number: "87101" }).await?;
    let panel = app.halogen();

    panel
        .call_action::<OrderResource, MarkAsShipped>(&order.number, ())
        .acting_as(&staff)
        .from(&panel.index_url::<OrderResource>())
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Order #87101 shipped.");
    let shipped = Order::find_or_fail(order.id).await?;
    assert_eq!(shipped.status, OrderStatus::Shipped);
    assert!(shipped.shipped_at.is_some());

    panel
        .call_action::<OrderResource, MarkAsShipped>(&order.number, ())
        .acting_as(&staff)
        .await
        .assert_forbidden();
    Ok(())
}
```

The second request must answer `403`, because an order can't ship twice.

## Testing actions

### Checking the button

Compare a record that offers the action with one that doesn't:

```rs title="tests/mark_as_shipped.rs"
use app::admin::actions::{MarkAsShipped, MarkSelectedAsShipped};
use app::admin::resources::OrderResource;
use app::models::{Order, OrderStatus, User};
use halogen::action::DeleteAction;
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn only_an_open_order_offers_to_ship(app: Application) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let pending = create!(Order::factory() { number: "87001" }).await?;
    let delivered =
        create!(Order::factory() { number: "87002", status: OrderStatus::Delivered })
            .await?;

    app.halogen()
        .search("8700")
        .index::<OrderResource>()
        .acting_as(&staff)
        .await
        .assert_halogen()
        .assert_record_action_visible::<MarkAsShipped>(&pending.number)
        .assert_record_action_hidden::<MarkAsShipped>(&delivered.number)
        .assert_record_action_hidden::<DeleteAction>(&pending.number)
        .assert_bulk_action_visible::<MarkSelectedAsShipped>()
        .assert_action_has_label::<MarkSelectedAsShipped>("Mark as shipped");
    Ok(())
}
```

A button may also show but be disabled. Check this with `assert_record_action_disabled`, which also takes the message that explains why. If the button must work, use `assert_record_action_enabled`. If the action is a link, check its address with `assert_record_action_has_url`.

Buttons in other places have their own checks:

- In the header of a resource, use `assert_header_action_visible` or `assert_header_action_hidden`.
- In the header of a page or a dashboard, use `assert_page_action_visible` or `assert_page_action_hidden`. To check whether the button works, use `assert_page_action_enabled` or `assert_page_action_disabled`.
- Above the selected rows, use `assert_bulk_action_visible` or `assert_bulk_action_hidden`.

Check the text of any button with `assert_action_has_label`, and its color with `assert_action_has_color`.

### Running an action on many records

Select one record that the action accepts and one that it skips. Check both records, and the message that counts them:

```rs title="tests/mark_as_shipped.rs"
use app::admin::actions::MarkSelectedAsShipped;
use app::admin::resources::OrderResource;
use app::models::{Order, OrderStatus, User};
use halogen::testing::prelude::*;
use halogen::{Notification, Status};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_selection_ships_its_open_orders(app: Application) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let pending = Order::factory().create().await?;
    let delivered =
        create!(Order::factory() { status: OrderStatus::Delivered }).await?;
    let panel = app.halogen();

    panel
        .call_bulk_action::<OrderResource, MarkSelectedAsShipped>(
            [&pending.number, &delivered.number],
            (),
        )
        .acting_as(&staff)
        .from(&panel.index_url::<OrderResource>())
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notification(
            Notification::new("Mark as shipped: done for 1, skipped 1")
                .body(format!(
                    "{} skipped: Only a pending or processing order ships.",
                    delivered.number
                ))
                .status(Status::Warning),
        );
    assert_eq!(
        Order::find_or_fail(pending.id).await?.status,
        OrderStatus::Shipped
    );
    assert_eq!(
        Order::find_or_fail(delivered.id).await?.status,
        OrderStatus::Delivered
    );
    Ok(())
}
```

To run the action on every row that the list matches, use `call_bulk_action_on_matching`. To leave a few rows out, use `call_bulk_action_on_matching_except`. If your action takes the whole selection at once, use `call_bulk_collection_action`.

If you only want to check that some records were skipped, use `assert_partial` on the page.

### Running an action from another place

If an action runs without a record, use `call_resource_action`. For an action in the header of a page, use `call_page_action`.

Some actions [only run on the version that the user saw](../actions/index.md). Send this version with `versions`. Without it, the test runs the action over any version.

### Testing an action with a form

Read what the form starts with. Then send a wrong value, and a right one after it:

```rs title="tests/restock.rs"
use app::models::{Product, User};
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;
use test_and_deploy::product_actions::{
    ProductResource, Restock, RestockInput, panel,
};

/// Shop's `create_with` serves this panel in place of the shop's own. A test of the
/// app's own panel leaves out `app = ..`, and `#[laravel::test]` serves its app.
fn with_restock() -> Application {
    app::testing::create_with(panel())
}

#[laravel::test(app = with_restock)]
async fn a_delivery_adds_to_the_stock(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let product = Product::factory().create().await?;
    let products = app.halogen();
    let restock = |quantity| {
        products
            .call_action::<ProductResource, Restock>(
                &product.slug,
                RestockInput { quantity },
            )
            .acting_as(&admin)
    };

    let modal = products
        .action_modal::<ProductResource, Restock>(&product.slug)
        .acting_as(&admin)
        .await
        .assert_action_modal();
    assert_eq!(modal.fill.expect("the input")["quantity"], 10);

    restock(0)
        .await
        .assert_unprocessable()
        .assert_invalid(&["quantity"]);
    restock(12).await.assert_redirect();
    let restocked = Product::find_or_fail(product.id).await?;
    assert_eq!(restocked.stock, product.stock + 12);
    Ok(())
}
```

A form may have [a second action in its footer](../actions/modals.md). Read the form of that action with `footer_action_modal`, which takes the values of the first form. Run it with `call_footer_action`.

### Testing an action inside a form

An action beside a field changes the open form and saves nothing. This one fills in the country of the chosen customer:

```rs title="tests/orders.rs"
use app::admin::actions::UseCustomerCountry;
use app::admin::resources::OrderResource;
use app::models::{Customer, Order, User};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_button_fills_the_customers_country(
    app: Application,
) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let mai = create!(Customer::factory() { country: "Vietnam" }).await?;

    app.halogen()
        .call_form_action::<OrderResource, UseCustomerCountry>(
            FormData::new().set(Order::customer_id, mai.id),
        )
        .acting_as(&staff)
        .await
        .assert_set(Order::shipping_country, "Vietnam");
    Ok(())
}
```

To run it on the Edit form, add `record` with the key. For the form of a page, use `call_page_form_action`.

If the action [asks for input](../forms/form-actions.md#asking-for-input), give it with `input`, as `FormData` of the action's `Input`.

### Checking the result

Most actions end with a message. Use one of these checks:

- `assert_notified` checks the status, such as success or danger, and the title.
- `assert_notification` checks the whole message, with its text, color and buttons.
- `assert_not_notified` checks that there is no message.
- `assert_action_halted` checks that the action stopped with a danger message. In the browser, the form then stays open. Only a [browser test](index.md#testing-in-a-browser) can see that.

If the action sends the user to another page, check the address. A download answers `409`, with the file's address in the `X-Inertia-Location` header.

### Testing Undo

If your action [can be undone](../actions/results-and-undo.md), get the address of the button with `undo_url`. Call `undo` with this address as the same user, and check the record.

If the user closes the message, the action can't be undone after that. Test this with `forget_undo`.

For any other button in a message, use `toast_action_url`. Check that a button is missing with `assert_no_toast_action`.

### Testing a queued action

A [queued action](../actions/queued-actions.md) runs later, in the background. The user gets a notification when it ends. Fake the queue, run the action, then run its jobs yourself:

```rs title="tests/products.rs"
use app::models::{DatabaseNotification, Product, ProductStatus, User};
use halogen::Notification;
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;
use laravel::{notification, queue};
use test_and_deploy::product_actions::{ArchiveSelected, ProductResource, panel};

/// Shop's `create_with` serves this panel in place of the shop's own. A test of the
/// app's own panel leaves out `app = ..`, and `#[laravel::test]` serves its app.
fn with_archive() -> Application {
    app::testing::create_with(panel())
}

#[laravel::test(app = with_archive)]
async fn the_queue_archives_the_products(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let product = Product::factory().create().await?;
    let (queue, notifications) = (queue::fake(), notification::fake());
    let panel = app.halogen();

    panel
        .call_bulk_action::<ProductResource, ArchiveSelected>([&product.slug], ())
        .acting_as(&admin)
        .from(&panel.index_url::<ProductResource>())
        .follow_redirects()
        .await
        .assert_halogen()
        .equals("queuedRuns.0.label", "Archive")
        .missing("queuedRuns.0.notification");
    queue
        .assert_action_queued::<ArchiveSelected>()
        .assert_bulk_batch(1);

    let (jobs, finished) =
        queue.queued_run::<ProductResource, DatabaseNotification, _>();
    for job in jobs {
        app.job(job).await.assert_succeeded();
    }
    app.callback(finished).finally().await?;
    app.job(queue.queued_run_finish::<DatabaseNotification>())
        .await
        .assert_succeeded();

    let archived = Product::find_or_fail(product.id).await?;
    assert_eq!(archived.status, ProductStatus::Archived);
    notifications.assert_database_notification_sent::<Notification>(&admin, |sent| {
        sent.title == "Archive: done for 1"
    });
    Ok(())
}
```

A bulk action has one job for every 100 records. It has a single job if it [changes all records or none](../actions/bulk-actions.md#changing-all-records-or-none), or takes the whole selection at once. The notification comes from the last step, after all the jobs.

For an action of a page, use `queued_page_run`. For an action of a relation manager, use `queued_relation_manager_run`. The callback of each queues the last step, which `queued_run_finish` returns.

## Testing events

Halogen sends [events](../reference/events.md) when somebody saves a record or runs an action. This test checks who made each change, and what they changed:

```rs title="tests/customers.rs"
use app::admin::actions::MarkAsShipped;
use app::admin::resources::{CustomerResource, OrderResource};
use app::models::{Customer, Order, User};
use halogen::events::{ActionRan, RecordUpdated};
use halogen::testing::assert_write_event;
use halogen::testing::prelude::*;
use laravel::event;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_move_and_a_shipment_leave_their_events(
    app: Application,
) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let customer = Customer::factory().create().await?;
    let order = Order::factory().create().await?;

    let edit = app
        .halogen()
        .edit::<CustomerResource>(customer.id)
        .acting_as(&staff)
        .await
        .assert_halogen()
        .resource::<CustomerResource>();
    let events = event::fake();
    app.halogen()
        .update::<CustomerResource>(
            customer.id,
            edit.submitted().set(Customer::country, "Japan"),
        )
        .acting_as(&staff)
        .await
        .assert_redirect();
    assert_write_event::<RecordUpdated>(&events, |event| {
        event.actor == json!(staff.id)
            && event
                .change("country")
                .is_some_and(|change| change.new == "Japan")
    });

    app.halogen()
        .call_action::<OrderResource, MarkAsShipped>(&order.number, ())
        .acting_as(&staff)
        .await
        .assert_redirect();
    assert_write_event::<ActionRan>(&events, |event| {
        event.actor == json!(staff.id)
            && event.resource == "orders"
            && event
                .change("status")
                .is_some_and(|change| change.new == "shipped")
    });
    Ok(())
}
```

If the values of a save are wrong, Halogen must send no such event.

Logins send events too. This test checks a wrong password:

```rs title="tests/login.rs"
use app::models::User;
use halogen::events::LoginFailed;
use halogen::testing::assert_security_event;
use laravel::event;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_wrong_password_is_on_the_trail(app: Application) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;

    let events = event::fake();
    app.post("/admin/login")
        .json(json!({ "email": staff.email, "password": "wrong" }))
        .await
        .assert_unprocessable();
    assert_security_event::<LoginFailed>(&events, |event| event.login == staff.email);
    Ok(())
}
```

Your listeners don't run while the events are faked. To test what a listener writes, leave out the fake.

To test a listener alone, create an event with `fixture`. It comes from the panel at `/admin`, and its other fields are empty. Set the ones that your listener reads, then run the listener:

```rs title="tests/listeners.rs"
use halogen::events::FieldChange;
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_product_that_sells_out_leaves_the_home_page(
    app: Application,
) -> laravel::Result<()> {
    let mut kettle = Product::factory().create().await?;
    kettle.update().featured(true).await?;

    let mut event = RecordUpdated::fixture();
    event.resource = "products".to_owned();
    event.key = json!(kettle.id);
    event.changes = vec![FieldChange::new("stock", 3, 0)];
    app.listener(unfeature_sold_out, event).await?;

    assert!(!Product::find_or_fail(kettle.id).await?.featured);
    Ok(())
}
```

For the [activity log](../resources/activity-log.md), use `assert_activity_logged` or `assert_activity_not_logged`.

## Testing notifications

### Checking the bell

This test checks a notification that waits [behind the bell](../panels/notifications.md):

```rs title="tests/stock.rs"
use app::models::{Product, Role, User};
use halogen::testing::prelude::*;
use halogen::{Notification, Status};
use laravel::notification;
use laravel::testing::prelude::*;

async fn tell_sold_out(product: &Product) -> laravel::Result<()> {
    let admins = User::query()
        .filter(User::role.eq(Role::Admin))
        .get()
        .await?;
    let sold_out = Notification::new(format!("{} sold out", product.name))
        .status(Status::Danger);
    notification::to(admins.as_slice()).queue(sold_out).await?;
    Ok(())
}

#[laravel::test]
async fn the_admins_hear_of_a_sold_out_product(
    _app: Application,
) -> laravel::Result<()> {
    let notifications = notification::fake();
    let admin = User::factory().create().await?;
    let staff = User::factory().staff().create().await?;
    let product = Product::factory().create().await?;

    tell_sold_out(&product).await?;

    notifications
        .assert_database_notification_sent::<Notification>(&admin, |sent| {
            sent.title.ends_with("sold out")
        })
        .assert_database_notification_not_sent::<Notification>(&staff);
    Ok(())
}
```

To check that a user received nothing, use `assert_database_notification_not_sent`.

### Checking a live message

A live message goes straight to the open page. Fake the broadcasts to catch it:

```rs title="tests/stock.rs"
use app::models::{Product, Role, User};
use halogen::testing::prelude::*;
use halogen::{Notification, Status};
use laravel::broadcast;
use laravel::testing::prelude::*;

async fn announce_sold_out(product: &Product) -> laravel::Result<()> {
    let admins = User::query()
        .filter(User::role.eq(Role::Admin))
        .get()
        .await?;
    let sold_out = Notification::new(format!("{} sold out", product.name))
        .status(Status::Danger);
    for admin in &admins {
        sold_out.clone().broadcast(admin).await?;
    }
    Ok(())
}

#[laravel::test]
async fn the_admins_see_a_product_sell_out(_app: Application) -> laravel::Result<()> {
    let broadcasts = broadcast::fake();
    let admin = User::factory().create().await?;
    let product = Product::factory().create().await?;

    announce_sold_out(&product).await?;

    let title = format!("{} sold out", product.name);
    broadcasts.assert_notification_broadcast(&admin, &title);
    Ok(())
}
```

If your lists [update themselves](../panels/realtime.md), check the message about a record with `assert_record_broadcast`.

### Testing comments and shared editing

The page about [collaboration](../panels/collaboration.md#testing) shows how to test a comment. These helpers cover the rest.

Write a comment with `MessageInput::new`. To answer another comment, add `reply_to` with its ID. To name a colleague, add `mention`. To test somebody who may not be named, send their key with `mention_key`.

Then send the comment, or read what others wrote:

- For a record, use `post_message` and `discussion`.
- For a page, use `post_page_message` and `page_discussion`.
- For the people that a comment may name, use `mention_candidates`.

If some of the people you named can't be told, the answer lists them in `unnotified`.

Next, check who hears about the comment:

- Behind the bell, use `assert_discussion_notified`. To check the text too, use `assert_discussion_notified_where`.
- By email, use `assert_discussion_mailed`.
- On the open page, use `assert_discussion_broadcast`.

To check that a user received nothing, use `assert_not_notified` and `assert_discussion_not_mailed`. To deliver a notification that the fake caught, call `deliver_discussion_notification`.

To ask the assistant in the discussion, add `asks_assistant` to the message, and [script its answer](plugins-and-apis.md#assistant). To try again where an answer failed, use `ask_again` with the answer's ID. If you fake the queue, check it with `assert_assistant_asked`, which takes the key of the record and the user, or with `assert_assistant_not_asked`.

Several people may also write in one field. Test its shared draft like this:

- Start the draft with `start_draft`, and read it with `collaboration_draft`.
- Send an edit with `sync_draft`. Check that it reached the others with `assert_draft_synced`, or that it didn't with `assert_draft_not_synced`.
- After a save, the draft must point to the images that were kept. Check that the others received this change with `assert_attachments_settled`. It doesn't look at the files, so also check that each image is on its disk.

## Testing accounts

### Testing a guest

The panel sends a guest to the login page:

```rs title="tests/guests.rs"
use app::admin::resources::OrderResource;
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_guest_is_sent_to_the_login(app: Application) -> laravel::Result<()> {
    app.halogen()
        .index::<OrderResource>()
        .await
        .assert_redirect_to("/admin/login");
    Ok(())
}
```

### Skipping the second step

If a user logs in with [a second step](../users/multi-factor-authentication.md), your test may start after this step:

```rs title="tests/orders.rs"
use app::admin::resources::OrderResource;
use app::models::User;
use halogen::accounts::HasEmailAuthentication;
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn staff_with_a_second_factor_reach_the_orders(
    app: Application,
) -> laravel::Result<()> {
    let mut staff = User::factory().staff().create().await?;
    staff.save_email_authentication(true).await?;

    app.halogen()
        .index::<OrderResource>()
        .acting_as_past_challenge(&staff)
        .await
        .assert_halogen()
        .component("Halogen/Resources/Index");
    Ok(())
}
```

### Answering the second step

To test the second step itself, log in with the password first. Keep the cookies for the next request. This user receives a code by email:

```rs title="tests/login.rs"
use app::admin::resources::OrderResource;
use app::models::User;
use halogen::accounts::HasEmailAuthentication;
use halogen::testing::prelude::*;
use laravel::mail;
use laravel::testing::prelude::*;

#[laravel::test]
async fn an_emailed_code_logs_the_admin_in(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let mut olivia = User::factory().create().await?;
    olivia.save_email_authentication(true).await?;

    let login = app
        .post("/admin/login")
        .json(json!({ "email": olivia.email, "password": "password" }))
        .await;
    login.assert_redirect_to("/admin/multi-factor-authentication/challenge");
    // The challenge mails the code as it opens.
    app.get("/admin/multi-factor-authentication/challenge")
        .with_cookies_from(&login)
        .await
        .assert_ok();
    app.post("/admin/multi-factor-authentication/challenge")
        .with_cookies_from(&login)
        .json(json!({
            "provider": "email",
            "code": mail.email_authentication_code(&olivia),
        }))
        .await
        .assert_redirect_to("/admin");

    // Requests sent as a user skip the login, so they say the challenge passed.
    app.halogen()
        .index::<OrderResource>()
        .acting_as_past_challenge(&olivia)
        .await
        .assert_ok();
    Ok(())
}
```

If the code comes from an app, get it with `app_authentication_code`. A recovery code goes in `recovery_code` instead of `code`. A wrong code answers `422`, and the user may try again.

If you wrote a second step of your own, you may use a fake in its place. Create it with `FakeMultiFactorAuthenticationProvider::new` and an ID such as `sms`, then add it to the panel of your test:

- The fake accepts the code `123456`. To use another code, set it with `code`.
- It asks only the users that you pass to `enable`.
- After the login, check that a code was sent with `assert_prepared_for`. After the right code, use `assert_verified_for`.
- If no code must be sent, such as after a wrong password, use `assert_nothing_prepared`.

### Logging in with a passkey

A fake passkey takes the place of the user's device. This user adds the passkey on the profile page, then logs in with it:

```rs title="tests/passkeys.rs"
use app::models::User;
use halogen::testing::FakeAuthenticator;
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

const FACTORS: &str = "/admin/multi-factor-authentication";

#[laravel::test]
async fn a_passkey_answers_the_next_login(app: Application) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let laptop = FakeAuthenticator::new();

    let options = app
        .get(format!("{FACTORS}/passkeys/create"))
        .acting_as_past_challenge(&staff)
        .with_password_confirmed(&staff)
        .header("accept", "application/json")
        .await;
    app.post(format!("{FACTORS}/passkeys"))
        .with_cookies_from(&options)
        .acting_as_past_challenge(&staff)
        .with_password_confirmed(&staff)
        .json(json!({
            "name": "Work laptop",
            "credential": laptop.create(&options.json()),
        }))
        .from("/admin/profile")
        .await
        .assert_redirect_to("/admin/profile");

    let login = app
        .post("/admin/login")
        .json(json!({ "email": staff.email, "password": "password" }))
        .await;
    login.assert_redirect_to(format!("{FACTORS}/challenge"));
    let asked = app
        .get(format!("{FACTORS}/challenge?provider=passkey"))
        .with_cookies_from(&login)
        .await
        .assert_halogen()
        .prop("passkeyOptions")
        .cloned()
        .expect("the passkey's options");
    app.post(format!("{FACTORS}/challenge"))
        .with_cookies_from(&login)
        .json(json!({ "provider": "passkey", "code": laptop.get(&asked, 1) }))
        .await
        .assert_redirect_to("/admin");
    Ok(())
}
```

Turn on Halogen's `testing` feature in your development dependencies to use `FakeAuthenticator`. It also needs `passkeys`, which is on unless you turned off the default features.

The number counts how often the passkey was used, so raise it with each login. The fake answers for the address in `APP_URL`. If a user adds a second passkey, give it an ID of its own with `with_id`.

### Confirming a password

Some pages [ask for the password again](../users/profile.md). Until the user gives it, the server refuses the action: it sends a visit to the password page with `303`, and answers `423` to a request that asks for JSON. This test gives the password. The answer is `201` for a JSON request, as the dialog over an action sends, and a redirect for a form:

```rs title="tests/profile.rs"
use app::models::User;
use halogen::events::PasswordConfirmed;
use halogen::testing::assert_security_event;
use laravel::event;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_password_confirms_the_logged_in_user(
    app: Application,
) -> laravel::Result<()> {
    let events = event::fake();
    let olivia = User::factory().create().await?;

    app.post("/admin/confirm-password")
        .acting_as(&olivia)
        .json(json!({ "password": "password" }))
        .await
        .assert_status(201);

    assert_security_event::<PasswordConfirmed>(&events, |event| {
        event.actor == json!(olivia.id)
    });
    Ok(())
}
```

To start a test after this step, use `with_password_confirmed`.

### Changing an email address

If a user changes their address, the change waits until they open a link. The old address receives another link, which takes the change back. This test opens both links:

```rs title="tests/profile.rs"
use app::admin::pages::{Profile, ProfilePage};
use app::models::User;
use halogen::events::EmailChangeReverted;
use halogen::testing::assert_security_event;
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;
use laravel::{event, mail};

#[laravel::test]
async fn the_old_address_takes_the_change_back(
    app: Application,
) -> laravel::Result<()> {
    let (mail, events) = (mail::fake(), event::fake());
    let olivia = User::factory().create().await?;

    let input = FormData::new()
        .set(Profile::name, olivia.name.clone())
        .set(Profile::email, "olivia@shop.test")
        .set(Profile::current_password, Some("password".to_owned()));
    app.halogen()
        .submit::<ProfilePage>(input)
        .acting_as(&olivia)
        .await
        .assert_redirect();
    let waiting = User::find_or_fail(olivia.id).await?;
    assert_eq!(waiting.email, olivia.email);

    let verify = mail.email_change_verification_url("olivia@shop.test");
    app.get(verify.as_str())
        .acting_as(&olivia)
        .await
        .assert_redirect_to("/admin");
    let changed = User::find_or_fail(olivia.id).await?;
    assert_eq!(changed.email, "olivia@shop.test");

    let revert = mail.email_change_revert_url(&olivia);
    app.get(revert.as_str())
        .await
        .assert_redirect_to("/admin/login");
    let restored = User::find_or_fail(olivia.id).await?;
    assert_eq!(restored.email, olivia.email);
    assert_security_event::<EmailChangeReverted>(&events, |event| {
        event.actor == json!(olivia.id)
    });
    Ok(())
}
```

### Deleting an account and revoking tokens

A profile may let users [delete their account](../users/profile.md#delete-the-account) or manage their [access tokens](../ai-and-api/access-tokens.md).

Read these sections of the page with `account_deletion` and `ai_access`. Each returns `None` if the page doesn't show it.

### Acting as another user

An admin may [act as another user](../users/impersonation.md). Test that the admin can stop, and that the event names both people:

```rs title="tests/team.rs"
use app::models::User;
use halogen::action::ImpersonateAction;
use halogen::events::{ImpersonationStarted, ImpersonationStopped};
use halogen::testing::assert_security_event;
use halogen::testing::prelude::*;
use laravel::event;
use laravel::testing::prelude::*;

fn with_team() -> Application {
    app::testing::create_with(panel())
}

#[laravel::test(app = with_team)]
async fn an_admin_returns_from_a_colleagues_account(
    app: Application,
) -> laravel::Result<()> {
    let events = event::fake();
    let (olivia, sam) = (
        User::factory().create().await?,
        User::factory().staff().create().await?,
    );

    let run = app
        .halogen()
        .call_action::<TeamResource, ImpersonateAction>(sam.id, ())
        .acting_as(&olivia)
        .header("x-inertia", "true")
        .await;
    let started = app.get(run.impersonation_url()).acting_as(&olivia).await;
    started.assert_impersonated_by(&olivia);
    assert_security_event::<ImpersonationStarted>(&events, |event| {
        event.actor == json!(olivia.id) && event.impersonated == json!(sam.id)
    });

    app.delete("/admin/impersonation")
        .with_cookies_from(&started)
        .await
        .assert_redirect_to("/admin")
        .assert_not_impersonating();
    assert_security_event::<ImpersonationStopped>(&events, |event| {
        event.actor == json!(olivia.id) && event.impersonated == json!(sam.id)
    });
    Ok(())
}
```

To test the start as well, run the action and open the address that `impersonation_url` returns. Then check the page with `assert_impersonated_by`. To begin a test as the other user, add `impersonated_by` to the request.

## Testing tenants

If your panel has [tenants](../users/tenancy.md), check that one store never reaches the records of another. Give this helper a user of one store, and an order of another store:

```rs title="tests/support/tenancy.rs"
use app::admin::resources::OrderResource;
use app::models::{Order, User};
use halogen::tenancy::Tenant;
use halogen::testing::assert_tenant_isolation;
use laravel::Application;

pub async fn assert_orders_stay_in_their_store<T: Tenant>(
    app: &Application,
    user: &User,
    own: &T,
    foreign_order: &Order,
) -> laravel::Result<()> {
    assert_tenant_isolation::<OrderResource, T>(app, user, own, foreign_order).await
}
```

The helper opens the list and the pages of the order. It tries to save, delete, upload and export the order, and searches the panel for it. It also looks for the order in relation managers and in the choices of selects. After that, the order must be as it was.

It doesn't run your own actions, change a cell of the list or reorder it. Test each of these with an order of another store.

Then test a save with `assert_tenant_owns`. Give it two kinds of forms:

- One form that names the other store as the owner. The record must still belong to the user's store.
- One form for each related record of the other store that somebody might choose. The panel must refuse the form and save nothing.

To run your own query as a store, use `scope` after `tenant(&store)`. A queued job must also run in the store that queued it, so test one.

If a store [has to pay](../users/tenant-domains-and-billing.md) first, the panel sends the browser to the billing page with `303`. A request that asks for JSON gets `402`.

## Available methods

| Option | Method | Does |
|---|---|---|
| Record action | `call_action` | Run an action on a record. |
| Bulk action | `call_bulk_action`, `call_bulk_collection_action`, `call_bulk_action_on_matching`, `call_bulk_action_on_matching_except` | Run an action on many records. |
| Other places | `call_resource_action`, `call_page_action` | Run an action without a record. |
| Form of an action | `action_modal`, `footer_action_modal`, `call_footer_action` | Read an action's form, or run the one in its footer. |
| Action in a form | `call_form_action`, `call_page_form_action` | Run an action beside a field. |
| Button on a row | `assert_record_action_visible`, `assert_record_action_hidden`, `assert_record_action_enabled`, `assert_record_action_disabled`, `assert_record_action_has_url` | Check a button on a record. |
| Button above rows | `assert_bulk_action_visible`, `assert_bulk_action_hidden` | Check a bulk action. |
| Button in a header | `assert_header_action_visible`, `assert_header_action_hidden`, `assert_page_action_visible`, `assert_page_action_hidden`, `assert_page_action_enabled`, `assert_page_action_disabled` | Check a button in a header. |
| Look of a button | `assert_action_has_label`, `assert_action_has_color` | Check the label or the color. |
| Message | `assert_notified`, `assert_notification`, `assert_not_notified`, `assert_partial` | Check the message after a request. |
| Stopped action | `assert_action_halted` | Check that the action stopped. |
| Undo | `undo_url`, `undo`, `forget_undo`, `toast_action_url`, `assert_no_toast_action` | Test the buttons in a message. |
| Queued action | `assert_action_queued`, `assert_bulk_batch`, `queued_run`, `queued_page_run`, `queued_relation_manager_run`, `queued_run_finish` | Run an action's jobs in the test. |
| Events | `assert_write_event`, `assert_security_event` | Check an event. |
| Activity log | `assert_activity_logged`, `assert_activity_not_logged` | Check the log of a record. |
| Bell | `assert_database_notification_sent`, `assert_database_notification_not_sent` | Check a stored notification. |
| Live message | `assert_notification_broadcast`, `assert_record_broadcast` | Check a broadcast. |
| Write a comment | `MessageInput`, `reply_to`, `mention`, `mention_key` | Build a comment. |
| Send and read comments | `post_message`, `discussion`, `post_page_message`, `page_discussion`, `mention_candidates` | Use the discussion of a record or a page. |
| Who hears of a comment | `assert_discussion_notified`, `assert_discussion_notified_where`, `assert_not_notified`, `assert_discussion_mailed`, `assert_discussion_not_mailed`, `assert_discussion_broadcast`, `deliver_discussion_notification` | Check who is told, and how. |
| Ask the assistant in a discussion | `asks_assistant`, `ask_again`, `assert_assistant_asked`, `assert_assistant_not_asked` | Ask, try again, and check what was queued. |
| Shared editing | `start_draft`, `collaboration_draft`, `sync_draft`, `assert_draft_synced`, `assert_draft_not_synced`, `assert_attachments_settled` | Test a draft that several people write. |
| Second step | `acting_as_past_challenge`, `app_authentication_code`, `email_authentication_code`, `FakeMultiFactorAuthenticationProvider` | Skip or answer the second step. |
| Fake second step | `code`, `enable`, `assert_prepared_for`, `assert_verified_for`, `assert_nothing_prepared` | Set up the fake, and check what it was asked. |
| Passkey | `FakeAuthenticator` | Stand in for a passkey. |
| Password | `with_password_confirmed` | Skip or answer the password question. |
| Email links | `email_change_verification_url`, `email_change_revert_url` | Read a link from an email. |
| Parts of a profile | `account_deletion`, `ai_access` | Read the account and token sections of a page. |
| Acting as a user | `impersonated_by`, `impersonation_url`, `assert_impersonated_by`, `assert_not_impersonating` | Test an admin who acts as another user. |
| Tenants | `assert_tenant_isolation`, `assert_tenant_owns`, `scope` | Keep the stores apart. |
