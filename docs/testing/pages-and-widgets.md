---
title: Test pages, dashboards and widgets
description: Open pages and dashboards, save their forms, run header actions and read typed widget data.
type: how-to
related:
  - dashboards-and-widgets/dashboards
  - dashboards-and-widgets/write-a-widget
  - panels/schema-pages
  - panels/custom-pages
prerequisites:
  - testing
---

Test page data, form submissions, header actions and widget results as the users who can access them.

Before you start: [Set up tests](set-up.md).

## Open a dashboard and read its widgets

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

`page::<D>()` visits a [dashboard](../dashboards-and-widgets/dashboards.md); `page_url::<D>()` returns its address. The home dashboard has an empty slug, so Shop's dashboard opens at `/admin`.

`assert_widget_visible::<W>()` checks placement. `widget_data::<W>().await` returns `schema::StatsOverview`, `schema::Chart`, or a custom widget's props, according to its content type. It fetches deferred or lazy data through a reload and uses eager data already on the page. A [table widget](../dashboards-and-widgets/table-widgets.md) has no typed `widget_data`; test its records through the resource list.

Use `assert_widget_hidden::<W>()` for a widget excluded by `visible_for`, a table widget whose resource cannot be listed, or a widget absent from that page. A failed widget assertion lists the page's widgets.

## Filter a dashboard

Visit the dashboard URL through `app.get` to supply filters such as `filters[category_id]=3`; `page::<D>()` uses the page URL alone. The server validates filters before widgets read them. Inspect `filters` for accepted values, `filterErrors` for invalid input, and `optionLabels` for selected relationship labels. Invalid filters cause widgets to use defaults.

`page_options::<D>(field)` requests a relationship filter's options, narrowed by the panel builder's `search`. Hidden or uneditable filter fields return `403`; unsupported fields return `404`. Dashboard authorization runs before its page, actions and option requests.

## Run a page's header action

`call_page_action::<P, A>(input)` runs a schema page, custom page or dashboard header action. Check its presence with `assert_page_action_visible` or `assert_page_action_hidden`.

The page and action must both authorize the user. Denied, hidden or disabled actions return `403`; an action missing from the page returns `404`. Add `with_password_confirmed(&user)` for actions requiring [password confirmation](accounts.md#confirm-the-password). The page-action generator creates a test that submits from the page and follows the redirect to its toast.

## Open and save a schema page

For a [schema page](../panels/schema-pages.md), use `page::<P>()` to open `Halogen/Pages/Show` and `submit::<P>(input)` to save its form. Input is `FormData<P::Data>` with the page data's typed columns. URLs include the [cluster](../panels/clusters.md) path when configured.

Submit from the page URL to follow back to its notification, ordinarily "Saved.". Check invalid submissions as [form validation errors](resources.md#check-validation-errors). If `authorize_submit` denies saving, `page.hasSubmit` is false, `page.submitDenial` holds the reason, and an attempted submit returns `403`.

A page's table query is nested under `table`, such as `table[page]=2`; send it through `app.get`. Header and footer widgets use the dashboard assertions. Use `call_page_action` for header actions and `call_page_form_action` for [form actions](actions.md#run-an-action-from-a-header-a-page-or-a-form).

## Open and save a record page

Use `record_page::<P>(key)` for a [record page](../resources/record-pages.md) at `{panel}/{resource}/{key}/{slug}` and `submit_record_page::<P>(key, input)` for its form. The input is typed by the page's data.

The response uses `Halogen/Pages/Show` with `record`, `subNavigation` and `breadcrumbs`. Assert active navigation through props such as `subNavigation.2.isActive`. The record policy controls access: a denied page returns `403` and is absent from sub-navigation. An out-of-scope record returns `404`, as does submitting a page without a submit handler.

## Open a custom page

Use `page`, `page_url` and `call_page_action` for a [custom page](../panels/custom-pages.md). Check the component named by its `COMPONENT`, then inspect its content under `props` with `equals` and `has`. Halogen does not type-check that custom payload. Its shared page fields include `title`, `maxContentWidth` and `headerActions`.

Supply parameters through `app.get` with the query string. Call custom handlers through ordinary HTTP requests, such as a JSON post to `/admin/fulfillment/assign-carrier`. Invalid handler input returns `422`; a handler authorization denial returns `403`. Check what the component draws in a [browser](browser-tests.md).

## Read a page in several panels

Select another [panel](../panels/multiple-panels.md) with `panel::<Warehouse>().page::<P>()`. When a panel registers the page under a different slug, build `P::url_in::<Warehouse>()` inside that panel's `scope`, then visit the URL through `app.get`. Test the access, locale and actions each panel supplies.

## See also

- Guide: [Build a dashboard](../dashboards-and-widgets/dashboards.md)
- Guide: [Write a widget](../dashboards-and-widgets/write-a-widget.md)
- Guide: [Schema pages](../panels/schema-pages.md)
- Reference: [`halogen::testing`](reference.md#requests-to-a-page)
