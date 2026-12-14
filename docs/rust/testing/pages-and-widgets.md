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

Use [both testing preludes](set-up.md#import-the-preludes) to visit a page as each role. Check what the page offers, then exercise the endpoints behind its actions, filters and forms.

## Open a dashboard and read its widgets

Import `ShopDashboard` from `app::admin::dashboard` and its three widgets from `app::admin::widgets`. Open the dashboard as staff with `page::<ShopDashboard>()`. The test checks the home URL, two visible widgets and the first stat's label.

::include[../../../rust/examples/shop/docs/testing/tests/samples/pages_and_widgets.rs#testing/pages-and-widgets/1]{meta='title="tests/dashboard.rs"'}

`widget_data::<W>().await` loads deferred or lazy props before returning the typed data. The chart counts every order placed in the last 30 days, the seed's among them, so the test reads the counts before it creates the orders and checks what each status gained.

Use `assert_widget_hidden::<W>()` for a restricted widget. For a table widget, check the records through the [resource list](resources.md#open-a-page).

## Filter a dashboard

Get the URL from `page_url::<D>()` and send `filters[field]` through `app.get`. Check `filters`, `optionLabels` and `filterErrors`. Invalid input should leave the widgets on their defaults.

Load relationship choices with `page_options::<D>(field)`. The dashboard policy applies first. A hidden or read-only field gives `403`. A field without options gives `404`.

## Run a page's header action

Check the trigger with `assert_page_action_visible` or `assert_page_action_hidden`. Use `assert_page_action_enabled` or `assert_page_action_disabled::<A>(tooltip)` to check availability and the reason.

Send `call_page_action::<P, A>(input)` as the same user. Both the page and action must allow the request. Expect `404` for a missing registration and `403` for a denied, hidden or disabled action. [Confirm the password](accounts.md#confirm-the-password) if the action requires it.

## Open and save a schema page

Open a schema page with `page::<P>()` and check `Halogen/Pages/Show`. For a refused save, check that `page.hasSubmit` is absent, read `page.submitDenial` and expect `403` from a direct submission.

For validation, use the page's data type. Shop imports `Profile` and `ProfilePage` together. The test keeps the staff member's email and submits a blank name from the profile URL.

::include[../../../rust/examples/shop/docs/testing/tests/samples/pages_and_widgets.rs#testing/pages-and-widgets/2]{meta='title="tests/profile.rs"'}

Carry the redirect cookies back to the profile. Selecting `schema_page::<ProfilePage>()` lets Rust check that `Profile::name` belongs to the page. The test checks the error and the absence of a toast.

Use `table[page]=2` for an embedded table, the dashboard assertions for header and footer widgets, and `call_page_form_action::<P, A>` for form actions.

### Live fields

Pass the original state to `page_form_state::<P>(input)` and apply `set` to the changed field. Await the request to run `after_state_updated`. Inspect its [patch](forms.md#change-a-live-field) with `assert_set` and `assert_not_set`.

### Uploads

Call `page_upload::<P>(field, file)` and read the token with `assert_upload_token`. Submit that token in the same session. Check `422` for invalid files and `403` for denied access.

## Open and save a record page

Use `record_page::<P>(key)` and `submit_record_page::<P>(key, input)` with the route key. Inspect `record`, `subNavigation` and breadcrumbs. A denied page disappears from sub-navigation and returns `403`. An unreachable record or a submission to a page without a form gives `404`.

Pass the key first to `record_page_options::<P>(key, field)` and `record_page_upload::<P>(key, field, file)`.

## Check a render hook's props

With `contract-checks`, call `assert_render_hook_props(component, schema)` on an open page. It reloads `renderHookProps`, validates the values from `props_with` against the component's schema and returns them for further checks. Use [the static props assertion](extensions.md#check-a-custom-components-props) for fixed values.

## Open a custom page

Check the page's `COMPONENT` and look under `props` for its data. Check `title`, `maxContentWidth`, `headerActions` and `actionStates` alongside it. Pass query parameters through `app.get`. Exercise custom handlers with HTTP requests and check invalid input (`422`) and denial (`403`). Check the result [in a browser](browser-tests.md).

## Read a page in several panels

Select `panel::<Warehouse>()` before building the request. Inside that panel's `scope`, use `P::url_in::<Warehouse>()` for a panel-specific page. Check access, actions and locale independently in each panel.

## See also

- **Testing** [Test forms](forms.md)
- **Testing** [Smoke-test every resource](smoke-tests.md)
- **Reference** [Testing helpers and assertions](reference.md)
- **Explanation** [Types, boot checks and request checks](../concepts/type-safety.md)
