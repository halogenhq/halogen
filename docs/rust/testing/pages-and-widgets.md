---
title: Test pages, dashboards and widgets
description: Inspect page props, form writes and their errors, header actions and typed widget results.
type: how-to
related:
  - testing/index
  - concepts/type-safety
  - concepts/writes
prerequisites:
  - testing/set-up
---

Test a page as each user who reaches it. [Set up the tests](set-up.md) before loading a dashboard's or a page's data.

## Open a dashboard and read its widgets

`page::<D>()` visits a dashboard and `page_url::<D>()` returns its URL; Shop's home dashboard is at `/admin`. Check where widgets show with `assert_widget_visible` and `assert_widget_hidden`, then read their typed results through `widget_data::<W>().await`.

The data helper loads deferred and lazy props as it needs them. A table widget has no typed data helper: test its records through the resource's list.

```rust,no_run,test_harness {title="tests/dashboard.rs"}
use app::admin::dashboard::ShopDashboard;
use app::admin::widgets::{OrdersByStatus, RevenuePerWeek, ShopOverview};
use app::models::{Order, OrderStatus, User};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_dashboard_counts_the_months_orders_by_status(
    app: Application,
) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    Order::factory().count(2).create().await?;
    create!(Order::factory() { status: OrderStatus::Cancelled }).await?;

    let home = app
        .halogen()
        .page::<ShopDashboard>()
        .acting_as(&staff)
        .await
        .assert_halogen();
    home.component("Halogen/Dashboard")
        .equals("dashboard.url", "/admin")
        .assert_widget_visible::<ShopOverview>()
        .assert_widget_visible::<RevenuePerWeek>();

    let overview = home.widget_data::<ShopOverview>().await;
    assert_eq!(overview.stats[0].label, "Revenue");

    let statuses = home.widget_data::<OrdersByStatus>().await;
    assert_eq!(statuses.labels[0], "Pending");
    assert_eq!(statuses.datasets[0].data, [2.0, 0.0, 0.0, 0.0, 1.0]);
    Ok(())
}
```

## Filter a dashboard

Send `filters[field]` parameters with `app.get`, and read `filters`, `filterErrors` and `optionLabels`; invalid input leaves the widgets on their defaults. `page_options::<D>(field)` fetches a relationship filter's choices after the dashboard's authorization. A hidden or read-only field answers `403`, and a field without options `404`.

## Run a page's header action

`call_page_action::<P, A>(input)` runs only when both the page and the action authorize it. A missing registration answers `404`, and a denied, hidden or disabled action `403`. The header shows each action as it is for the user: `assert_page_action_visible` and `assert_page_action_hidden` check that it shows, and `assert_page_action_enabled` and `assert_page_action_disabled::<A>(tooltip)` how. Seed the password confirmation for an action that requires it.

## Open and save a schema page

`page::<P>()` opens the page and `submit::<P>(FormData<P::Data>)` saves it; the component is `Halogen/Pages/Show`. A submit that the policy denies leaves `page.hasSubmit` out and gives the reason as `page.submitDenial`, and a direct submission answers `403`.

An invalid submit goes back to the page with its errors. `schema_page::<P>()` types the page by `P`, so `assert_has_form_errors` takes the columns of the page's data:

```rust,no_run,test_harness {title="tests/profile.rs"}
use app::admin::pages::{Profile, ProfilePage};
use app::models::User;
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn an_empty_name_goes_back_to_its_field(app: Application) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let panel = app.halogen();

    let refused = panel
        .submit::<ProfilePage>(
            FormData::new()
                .set(Profile::name, "")
                .set(Profile::email, staff.email.as_str()),
        )
        .submitted_from(&panel.page_url::<ProfilePage>())
        .acting_as(&staff)
        .await;
    refused.assert_redirect_back_with_errors(&["name"]);

    panel
        .page::<ProfilePage>()
        .acting_as(&staff)
        .with_cookies_from(&refused)
        .await
        .assert_halogen()
        .schema_page::<ProfilePage>()
        .assert_has_form_errors([Profile::name])
        .assert_not_notified();
    Ok(())
}
```

Send a table's state under `table`, such as `table[page]=2`. The header and footer widgets take the dashboard's assertions, and form actions run through `call_page_form_action`.

## Open and save a record page

`record_page::<P>(key)` and `submit_record_page::<P>(key, input)` take the resource's route key. Read `record`, `subNavigation` and the breadcrumbs on `Halogen/Pages/Show`. A page that the policy denies answers `403` and leaves the navigation; a record outside the scope, and a submit to a page without one, answer `404`.

## Open a custom page

Check the page's `COMPONENT` and its content under `props`, beside `title`, `maxContentWidth`, `headerActions` and `actionStates`. Pass a query string through `app.get`, and test a handler of your own with ordinary HTTP requests. Invalid input answers `422` and a denial `403`. Check the drawn interaction in a browser.

## Read a page in several panels

Select `panel::<Warehouse>()` before the page's helpers. For a slug of one panel's, build `P::url_in::<Warehouse>()` within that panel's `scope` and visit it. Check each panel's access, actions and locale.

## See also

- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
- Testing: [Smoke-test every resource](../testing/smoke-tests.md)
- Reference: [Testing helpers and assertions](../testing/reference.md)
