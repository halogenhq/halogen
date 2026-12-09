---
title: Test pages, dashboards and widgets
description: Open schema pages, record pages, custom pages and dashboards as each role, save their forms, run their header actions, and read each widget's data typed.
type: how-to
related:
  - dashboards-and-widgets/dashboards
  - dashboards-and-widgets/write-a-widget
  - panels/schema-pages
  - panels/custom-pages
prerequisites:
  - testing
---

Test the panel's pages beyond a resource's own: what each role sees on them, what their forms save, what their header actions do, and what each widget shows.

Before you start: [Set up tests](set-up.md).

## Open a dashboard and read its widgets

`page::<D>()` opens a [dashboard](../dashboards-and-widgets/dashboards.md) at its slug, and `page_url::<D>()` returns its URL. The home dashboard's slug is empty, so Shop's `ShopDashboard` opens at the panel's own path, `/admin`. A widget goes by its type: `assert_widget_visible::<W>()` passes when the page shows it, and `widget_data::<W>().await` returns its data, typed by its content:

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

`widget_data` returns a `schema::StatsOverview` for a stats overview, with its `stats`, a `schema::Chart` for a chart, with its `labels` and `datasets`, and a custom widget's own props for a custom widget. A widget's data arrives after the page, or for a chart once it scrolls into view, so `widget_data` sends the reload that fetches it, unless the widget is eager and its data came with the page, as Shop's `ShopOverview` does. A [table widget](../dashboards-and-widgets/table-widgets.md) shows a resource's table, which that resource's list tests cover, so `widget_data` on one doesn't compile.

`assert_widget_hidden::<W>()` passes when the page leaves the widget out, so the user receives none of its data: its `can_view` keeps it from them, the resource of a table widget doesn't let them list its records, or a resource's widget isn't placed on this page. Each assertion that can't find a widget names those the page shows.

## Filter a dashboard

A dashboard's [filters](../dashboards-and-widgets/dashboards.md) travel in the query string, as `filters[category_id]=3`, and every request validates them before a widget reads them. Visit the page with them through `app.get(format!("{}?filters[category_id]={}", panel.page_url::<D>(), id))`, since `page` goes to the page's URL alone. Its props then hold:

- `filters`, the values the widgets read;
- `filterErrors`, the errors of invalid filters, whose widgets read the defaults instead;
- `optionLabels`, the label of a chosen record, which a select shows before its options load.

`page_options::<D>(field)` fetches the options of a relationship select among the filters, from the dashboard's own `fields/{field}/options`, narrowed by the panel's `search`: the records of the related model's resource that the user may list. A filter hidden from the user, or one they may not change, answers `403`, and any other field `404`.

A dashboard's `authorize` comes before everything else: a user it refuses gets `403` from the page, its actions and its options alike.

## Run a page's header action

`call_page_action::<P, A>(input)` runs an action of the header of a schema page, a custom page or a dashboard, where `assert_page_action_visible::<A>()` and `assert_page_action_hidden::<A>()` look for it. Two checks guard the run: the page's own authorization, and then the action's `authorize`. Failing either answers `403`, and so does an action that `visible` hides or `disabled` disables, while an action the page doesn't list answers `404`. A page action that [requires a password confirmation](accounts.md#confirm-the-password) runs only with `with_password_confirmed(&user)`.

`make:halogen-action --page` writes a test that runs the action `from` the page's URL and follows the redirect back to the page and its toast.

## Open and save a schema page

A [schema page](../panels/schema-pages.md) is a page that Halogen draws from a form, a table and widgets. Four helpers reach it, at its slug or under its cluster's path when it joins a [cluster](../panels/clusters.md):

- `page::<P>()` opens it, as `Halogen/Pages/Show`;
- `submit::<P>(input)` saves its form, with `input` a `FormData` of the page's data, as `FormData::new().set(Setting::support_email, "help@example.com")` for the store's settings;
- `call_page_action::<P, A>(input)` runs an action of its header;
- `call_page_form_action::<P, A>(input)` runs one of its form's own [form actions](actions.md#run-an-action-from-a-header-a-page-or-a-form).

A submit sent `from` the page follows back to it with the page's toast, "Saved." unless the page words its own, which `assert_notified(Status::Success, "Saved.")` reads. Invalid input comes back as on a resource's form (see [Check validation errors](resources.md#check-validation-errors)).

A user whom the page's `authorize_submit` denies opens the same page without `page.hasSubmit`, with the denial's message in `page.submitDenial`, and a submit they send anyway answers `403` with that message. A [table under the form](../panels/schema-pages.md) comes with the page, its state in the query string under `table`, as `table[page]=2`, which a visit through `app.get` sends. A widget in the page's header or footer reads as on a dashboard.

## Open and save a record page

A [record page](../resources/record-pages.md) belongs to one record of a resource, at `{panel}/{resource}/{key}/{slug}`, beside the record's View and edit pages. `record_page::<P>(key)` opens it for the record whose route key is `key`, and `submit_record_page::<P>(key, input)` saves a submitting one, with `input` a `FormData` of the page's data.

The page is `Halogen/Pages/Show`, with the record under `record`, and its `subNavigation` and `breadcrumbs` props hold the record's other pages and the way back to its list, as `equals("subNavigation.2.isActive", true)` reads. The record's policy authorizes the page: a page the user may not open answers `403` and is missing from their sub-navigation, a page without a submit answers a save with `404`, and a record outside the resource's query scope answers `404`.

## Open a custom page

A [custom page](../panels/custom-pages.md) is drawn by your own component, and uses those of the schema page's helpers that need no form: `page::<P>()` opens it at its slug, `page_url::<P>()` returns its URL, and `call_page_action::<P, A>(input)` runs its header actions. Its component is the one its `COMPONENT` names, as `component("Fulfillment")` checks.

The page's props arrive under `props`, beside `title`, `maxContentWidth` and `headerActions`. No type of Halogen's describes them, so `assert_halogen()` doesn't check them, and the test reads them with `equals` and `has`, as `has("props.parcels")`. `assert_page_action_visible` reads `headerActions`, the actions the user may see, whatever draws the page's content.

A page with [parameters](../panels/custom-pages.md) takes them in its URL's query string, which a visit through `app.get` sends, as `app.get("/admin/fulfillment?day=2026-12-09")`. A handler of the page is a plain request, `app.post("/admin/fulfillment/assign-carrier")` with its input as JSON, answered with JSON: `422` with the fields' errors for invalid input, and `403` with the handler's message for a user its `authorize` refuses. Refusals work as on a schema page, except that the page's `authorize` stands where a schema page's policy would.

What a custom page's component draws needs a [browser test](browser-tests.md).

## Read a page in several panels

A page that [several panels](../panels/multiple-panels.md) register opens in each at its own URL: `app.halogen().panel::<Warehouse>().page::<P>()` opens it in the panel `Warehouse`. A page registered at a slug of its own in another panel is visited at `P::url_in::<Warehouse>()`, which a test builds inside `scope` on a `TestPanel` of that panel, then visits with `app.get`. Each panel answers under its own access, its own locale and the actions its places list.

## See also

- Guide: [Build a dashboard](../dashboards-and-widgets/dashboards.md)
- Guide: [Write a widget](../dashboards-and-widgets/write-a-widget.md)
- Guide: [Schema pages](../panels/schema-pages.md)
- Reference: [`halogen::testing`](reference.md#requests-to-a-page)
