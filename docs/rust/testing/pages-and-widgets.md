---
title: Test pages, dashboards and widgets
description: Inspect page props, form writes, header actions and typed widget results.
type: how-to
related:
  - testing/index
  - concepts/type-safety
  - concepts/writes
prerequisites:
  - testing/set-up
---

Test the page as each user who can reach it. Configure [tests](set-up.md) before loading dashboard and page data.

## Open a dashboard and read its widgets

`page::<D>()` visits a dashboard and `page_url::<D>()` returns its URL. Shop’s home dashboard lives at `/admin`. Assert placement with `assert_widget_visible` or `assert_widget_hidden`, then read typed results through `widget_data::<W>().await`.

The data helper loads deferred and lazy props when needed. Table widgets have no typed widget-data helper; test their records through the resource list.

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

Use `app.get` with `filters[field]` parameters. Inspect `filters`, `filterErrors` and `optionLabels`; invalid input makes widgets use defaults. `page_options::<D>(field)` fetches relationship choices after dashboard authorization. Hidden or uneditable fields return `403`, unsupported ones `404`.

## Run a page's header action

`call_page_action::<P, A>(input)` requires both the page and action to authorize. Missing registrations return `404`; denied, hidden and disabled actions return `403`. Check action presence on the page and seed password confirmation where required.

## Open and save a schema page

Open with `page::<P>()`; save with `submit::<P>(FormData<P::Data>)`. The component is `Halogen/Pages/Show`. A denied submit sets `page.hasSubmit` false and exposes `page.submitDenial`; a direct submission returns `403`.

Send table state under `table`, such as `table[page]=2`. Header and footer widgets use dashboard assertions; form actions use `call_page_form_action`.

## Open and save a record page

`record_page::<P>(key)` and `submit_record_page::<P>(key, input)` use the resource’s route key. Inspect `record`, `subNavigation` and breadcrumbs on `Halogen/Pages/Show`. Policy-denied pages return `403` and disappear from navigation; scoped records and pages without submit handlers return `404` on the corresponding request.

## Open a custom page

Check the page’s `COMPONENT` and content under `props`, alongside `title`, `maxContentWidth` and `headerActions`. Pass queries through `app.get`, and test custom handlers with ordinary HTTP requests. Invalid input returns `422`; authorization denials return `403`. Verify rendered interaction in a browser.

## Read a page in several panels

Select `panel::<Warehouse>()` before page helpers. For a per-panel slug, build `P::url_in::<Warehouse>()` within that panel’s `scope` and visit the result. Check each panel’s access, actions and locale.

## See also

- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
- Testing: [Smoke-test every resource](../testing/smoke-tests.md)
- Reference: [Testing helpers and assertions](../testing/reference.md)
