---
title: Test pages, dashboards and widgets
description: Check who opens a page and saves it, what its form answers and the data of its widgets.
type: how-to
related:
  - testing/index
  - testing/forms
  - concepts/type-safety
  - concepts/writes
prerequisites:
  - testing/set-up
---

Set up [a test client](set-up.md#import-the-preludes) and open the page as each role. Check the controls that the role sees, then send the request that it shouldn't make and check the refusal.

## Open a dashboard and read its widgets

The home dashboard answers at the panel's path, and another dashboard at its slug under it. Import your widgets' package, since `halogentest` names a widget by its Go type. Shop's test opens the home dashboard as staff and checks its URL, two of its widgets and the first stat's label:

::include[../../../go/examples/shop/tests/samples/testing_pages_and_widgets_test.go#testing/pages-and-widgets/1]{meta='title="tests/dashboard_test.go"'}

`StatsOverviewData[W]` and `ChartData[W]` return the widget's data from the page, or from the partial reload that the browser sends for a widget that loads after it. `TableWidgetData[W]` and `CustomWidgetData[W, D]` do the same for a table and for a component of your own. The chart counts every order of the last 30 days, the seed's among them, so the test reads the counts before it creates its orders and compares.

`AssertWidgetHidden[W]` checks that a widget is missing for a user whom its ability denies, and that the page holds none of its data. Check which records a table widget shows on [the resource's list](tables.md), and [what it returns](../../widgets/table-widgets.md#testing) with the widget.

## Filter a dashboard

Filters travel in the query string, as `/admin/reports?filters[from]=2026-11-01`. The `filters` prop holds the values that the dashboard accepted, `optionLabels` the chosen records' labels, and `filterErrors` the messages of the values that it refused. With one refused value, the widgets read the filters' defaults.

A relationship filter loads its choices from `GET {dashboard}/fields/{field}/options`, with the text that the user typed in `search`. Request it with `GetJSON`, and decode the list with `JSON[[]schema.SelectOption]()`. The dashboard's ability comes first. A filter that the user may not see or change answers `403`, and so does one whose related resource's `ViewAny` denies them. A filter that loads no options answers `404`.

## Run a page's header action

`AssertPageActionVisible(t, page, name)` and `AssertPageActionHidden` check the header of a dashboard, a schema page or a custom page. `AssertPageActionEnabled` and `AssertPageActionDisabled(t, page, name, tooltip)` check whether the user can run the action, and the reason they read when they can't.

`halogentest.CallAction(browser, path, name, input)` runs the action, where `path` is the page's own, such as `/admin/reports`. The page's ability and the action's both apply. Expect `404` for an action that the page doesn't register, and `403` for one that is denied, hidden or disabled. An action that needs a recent [password confirmation](../../users-and-access/profile.md#password-confirmation) answers `423` until the client [confirms the password](accounts.md#confirm-the-password) with `halogentest.WithPasswordConfirmed`.

## Open and save a schema page

A schema page answers at its slug. `page.title` names it, and `halogentest.ReadFormPage` checks it against the contract and reads its form. When a role reads the page but may not save it, `page.submit` is absent and `page.submitDenial` holds the ability's reason. Send the save too, as a `PATCH` to the page's path, and check the `403`.

To check a validation error as the user sees it, send the form with `From`, which names the page that the request came from. Here a member of Shop's staff submits their profile with a blank name:

::include[../../../go/examples/shop/docs/testing/pages-and-widgets/tests/profile_test.go#testing/pages-and-widgets/2]{meta='title="tests/profile_test.go"'}

The client follows the redirect back, so the response is the profile with the error on its field, and no toast says that it was saved. `PatchJSON` asks for JSON and gets a `422` with the same errors.

A relationship select on the form loads its choices from `GET {page}/fields/{field}/options`, with the typed text in `search`, for a user who may save the page. Another user gets `403`, and so does a field that this user may not see or change. A field that loads no options answers `404`. The page's `optionLabels` holds the name of the record that the select starts with.

The table under a page's form reads its query under `table`, as `table[page]=2`. The widgets in the page's header and footer take the dashboard's assertions.

### Live fields

`halogentest.ResourceAt` takes a page's path as well as a list's. `ResourceAt("/admin/delivery").FormState(state).Set("supplier", "Saigon")` changes a live field of the page's form, and `Send` posts it to `{page}/form-state`. Read what the field's `AfterStateUpdated` changed with [`AssertSet`, `AssertNotSet` and `Patch`](forms.md#change-a-live-field). `FormAction(name, state)` runs an action beside a field the same way.

Both need the ability to save the page, and a user who may only read it gets `403`. A field without an `AfterStateUpdated` answers `404`, and so does an action that the form doesn't hold.

### Uploads

Post the file to the panel's `uploads` route as its `file`, with the page's path under the panel in the query's `page` and the field's name in its `field`:

```text
POST /admin/uploads?page=delivery&field=slip
file=slip.pdf
```

Send it with the client's `Upload`, and put the `token` that it answers in the save from the same client. Fake both disks as [the form's upload test](forms.md#upload-a-file) does. A token belongs to the page and the field that it was uploaded for. A file that the field's rules refuse is a `422` on `file`. A user who may not save the page gets `403`, and a field that takes no files answers `404`.

## Open and save a record page

A record page answers at its slug under the record, as `/admin/products/linen-apron/shelf`, with a schema page's props. Check `record` for the values that the page loads, `subNavigation` for the items that the user reaches, and `breadcrumbs` for the resource, the record and the page. Save it with a `PATCH` to the same path.

A user whom the page's `VisibleFor` denies gets `403`, and the item is missing from their sub-navigation. A record outside the resource's scope answers `404`, and so does a save of a page without a `SubmitFunc`.

A relationship select on the page loads its choices from `GET {record}/{page}/fields/{field}/options`, under the abilities that save the page. Its form never sends its state, so it has no live field to test. An upload names the page by its path under the panel, so `page` is `products/linen-apron/shelf`.

## Check a render hook's props

`halogentest.AssertRenderHookProps(t, page, component, schema)` reloads the page for the props that a hook's `PropsFunc` computes. It checks them against `schema`, the bytes of the component's `<name>.schema.json`, and returns them. For the props that the panel sets once with `Props`, use [`AssertCustomProps`](extensions.md#check-a-custom-components-props).

## Open a custom page

`halogentest.ReadPage[schema.HostPageProps](t, page)` checks that the response is a custom page that meets the contract, and returns its props. Check `title`, and the page's own data under `props`, as `props.shipUrl`, with `AssertProp`. `maxContentWidth`, `headerActions` and `actionStates` sit beside them. `AssertInertia` looks for the component's file in [`resources/js/pages`](set-up.md#import-the-preludes), where an asset module's components have none. `LoadDeferredProps` loads the counts of the header's actions into `actionBadges`. Put the page's query parameters in the path that you request.

Post to a handler with `PostJSON` at the URL that the page gives its component. Check its result, the `422` of an invalid input and the `403` of a user whom its `Authorize` denies. What the component draws needs [a browser test](browser-tests.md).

## Read a page in several panels

Each panel serves a shared page under its own path, so request it once per panel. Shop's settings are at `/admin/store/settings` in the admin panel and at `/warehouse/rates` in [the warehouse's](../panels/multiple-panels.md#configure-a-shared-page-per-panel). For a panel on a domain of its own, request the full URL, such as `http://warehouse.example.com/rates`. Check the access, the header's actions and the locale in each, since each panel sets its own.

## See also

- Testing: [Test forms](forms.md)
- Testing: [Test account flows](accounts.md)
- Testing: [Smoke-test every resource](smoke-tests.md)
- How-to: [Build a dashboard](../../widgets/dashboards.md)
- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
