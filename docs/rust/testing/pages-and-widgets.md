---
title: Test pages, dashboards and widgets
description: Test a dashboard's widgets and filters, a page's header actions, a schema or record page's form, its uploads and live fields, and render hooks.
type: how-to
related:
  - testing/index
  - testing/forms
  - concepts/type-safety
  - concepts/writes
prerequisites:
  - testing/set-up
---

Test each page as every user who reaches it: what it shows them, what its actions and its form let them do, and what it refuses. The helpers on this page come from `halogen::testing::prelude`; [Set up the tests](set-up.md) shows the test file they run in.

## Open a dashboard and read its widgets

`page::<D>()` visits the dashboard `D`, and `page_url::<D>()` gives its URL; Shop's home dashboard is at `/admin`. `assert_widget_visible::<W>()` and `assert_widget_hidden::<W>()` check which widgets the user sees, and `widget_data::<W>().await` reads a widget's typed result, loading its deferred and lazy props as the browser would:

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

A table widget has no typed result: test its records through its resource's list, as [Test resource pages and writes](resources.md) does.

## Filter a dashboard

Send the dashboard's filters as `filters[field]` query parameters through `app.get`, and read `filters`, `filterErrors` and `optionLabels` from the page. Input that the filters' rules refuse shows its errors under `filterErrors`, and the widgets keep their defaults. `page_options::<D>(field)` fetches a relationship filter's options as its select loads them, once the dashboard's policy lets the user in: a hidden or read-only field answers `403`, and a field without options `404`.

## Run a page's header action

`call_page_action::<P, A>(input)` runs the header action `A` of the page `P`, which both the page's policy and the action's `authorize` must allow. An action that the page doesn't register answers `404`, and one that is denied, hidden or disabled `403`. The header shows each action as the user sees it: `assert_page_action_visible::<A>()` and `assert_page_action_hidden::<A>()` check that it shows, and `assert_page_action_enabled::<A>()` and `assert_page_action_disabled::<A>(tooltip)` how, with the reason that a disabled action gives. Seed the password confirmation for an action that requires it, as [Test account flows](accounts.md) shows.

## Open and save a schema page

`page::<P>()` opens the schema page `P`, whose component is `Halogen/Pages/Show`, and `submit::<P>(FormData<P::Data>)` saves its form with input typed by the page's data. When the policy denies the save, the page leaves out `page.hasSubmit` and gives the reason as `page.submitDenial`, and a submit sent anyway answers `403`.

An invalid submit goes back to the page with its errors. `schema_page::<P>()` types the page by `P`, so `assert_has_form_errors` takes the columns of the page's data, and a column of another type fails to compile:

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

A page with a table takes its state under `table`, such as `table[page]=2`. Its header and footer widgets take the dashboard's assertions, `page_options::<P>(field)` fetches its selects' options, and `call_page_form_action::<P, A>(input)` runs a form action of its form.

### Live fields

`page_form_state::<P>(input)` changes a live field of the page's form, as the browser does when the field's value changes: `input` is the form's state before the change, and `set` gives the field its new value. Awaiting it runs the field's `after_state_updated`, and `assert_set` and `assert_not_set` check what the callback wrote to the other fields. [Test forms](forms.md) describes the form state's assertions, and its paths into a repeater's items and a builder's blocks.

### Uploads

`page_upload::<P>(field, file)` uploads `file` for the file field `field` of the page's form, as the field does before the submit, through `POST {panel}/uploads`. `assert_upload_token` reads the token that the answer gives, which the submit then sends as the field's value. The upload follows the field's rules and the page's policy, so a file that the rules refuse answers `422` and a user whom the policy keeps out `403`.

## Open and save a record page

`record_page::<P>(key)` opens the record page `P` of the record whose route key is `key`, and `submit_record_page::<P>(key, input)` saves its form. The page carries `record`, `subNavigation` and the breadcrumbs on `Halogen/Pages/Show`. A page that its policy denies answers `403` and leaves the sub-navigation, and a record outside the resource's scope, or a submit to a page without a form, answers `404`. `record_page_options::<P>(key, field)` fetches its selects' options and `record_page_upload::<P>(key, field, file)` uploads a file for its form, as the schema page's helpers do, under the record.

## Check a render hook's props

A render hook whose props `props_with` computes in each request sends them as the `renderHookProps` prop of every page it renders on. `assert_render_hook_props(component, schema)` reloads them on a page that the test opened, checks them against `schema`, the component's `<name>.schema.json` that the generator wrote, and gives them back for the test's own assertions. It needs the `contract-checks` feature, which a host enables in its dev-dependencies. A hook whose props are set once has them checked at boot by `assert_custom_props`, as [Test server extensions and stores](extensions.md) shows.

## Open a custom page

A custom page's component is its `COMPONENT`, and its own props sit under `props`, beside `title`, `maxContentWidth`, `headerActions` and `actionStates`. Pass a query string through `app.get`, and test a handler of your own with plain HTTP requests: input that its rules refuse answers `422`, and a denial `403`. What the component draws belongs to a [browser test](browser-tests.md).

## Read a page in several panels

Call `panel::<Warehouse>()` before a page's helpers to visit it in the panel `Warehouse`. For a page of one panel's own, build its URL with `P::url_in::<Warehouse>()` within that panel's `scope`. Test each panel's access, actions and locale, since a page can differ in each.

## See also

- Testing: [Test forms](forms.md)
- Testing: [Smoke-test every resource](smoke-tests.md)
- Reference: [Testing helpers and assertions](reference.md)
- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
