---
title: Test resource pages and writes
description: Test what a user can open and save, then check storage after successful writes, rejected input and conflicting edits.
type: how-to
related:
  - testing/index
  - testing/forms
  - getting-started/how-it-works
prerequisites:
  - testing/set-up
---

Start with [a panel test client](index.md). In Shop, `tests.New(t)` boots the application for a test. Create the user and the records with factories, then send requests as that user. Check the page that the user receives, and the values that the application stores.

## Open a page

Visit the resource's list URL, append `/create` for Create or the route key for View, and add `/edit` to the record's URL for Edit. Shop routes orders by number, products by slug and customers by ID.

::include[../../../go/examples/shop/docs/testing/resources/tests/orders_test.go#testing/resources/1]{meta='title="tests/orders_test.go"'}

## Assert on a page

Check the status first, then the page. Each kind of page has a reader in `halogentest` that checks it against the contract and names its columns, fields and entries: `ReadList` for a list, `ReadFormPage` for Create and Edit, `ReadInfolist` for View and `ReadRelationManager` for a relation manager's table. Laravel's `AssertProp` checks a single prop at its dotted path. Its `AssertInertia` is for [the pages of your application](set-up.md#import-the-preludes).

Here the count and the two record assertions, chained on the list that `ReadList` returns, check that the search found the right order. The Edit assertions check the value of `record.status` and the presence of the number field. Request deferred props apart with `ReloadOnly`.

## Read a failure

Start with the component and the URL in the failure. A field assertion lists the fields that Halogen found. When the list is empty, check which page the redirect reached, and whether the acting user can see the field or the layout around it. When the page itself failed, check the response's status and the policy's denial first.

## Create, save and delete a record

Pass the list's path to `halogentest.ResourceAt`. The test creates the customer with `Store`, reads the Edit form's `Submitted()` values and changes the name. The delete runs the record's `delete` action through `halogentest.CallAction`.

::include[../../../go/examples/shop/docs/testing/resources/tests/customers_test.go#testing/resources/3]{meta='title="tests/customers_test.go"'}

A save redirects to Edit or elsewhere, by the resource's redirects and the user's access. Send `_another=1` for another create or `_section` for a section's save. To test a background save, call `Autosave` and check that it leaves out the success toast.

## Save from a simple resource's modal

Shop edits categories on the list. Open it with `edit=<key>` and read `recordModal`, or with `create=1` for Create's modal. A save returns to the list.

::include[../../../go/examples/shop/docs/testing/resources/tests/categories_test.go#testing/resources/4]{meta='title="tests/categories_test.go"'}

## Check validation errors

Leave one required value blank. Check the JSON response for a `422` and the field's name. For a form's submission, call `SubmittedFrom` with the page that supplied the form, then check the redirect back and the errors that the user sees.

::include[../../../go/examples/shop/docs/testing/resources/tests/validation_test.go#testing/resources/5]{meta='title="tests/validation_test.go"'}

## Assert on the save's toast

Use the same client through the redirect, so the destination receives the flashed `toasts` array. The category test checks the status and the title with `halogentest.AssertNotified`, and the slug in storage. `AssertNotNotified` checks that a rejected save leaves the form with its errors alone.

## Catch a stale save

Keep the Edit page's `record.version` for two submissions. The test saves Japan first, then submits Thailand with the earlier version. The conflict shows Japan as the stored value, and the database agrees.

::include[../../../go/examples/shop/docs/testing/resources/tests/conflict_test.go#testing/resources/6]{meta='title="tests/conflict_test.go"'}

## Test the View page

Read the page's infolist with `ReadInfolist`, or its read-only form with `ReadFormPage`. A staff member sees this order's number and may open Edit.

::include[../../../go/examples/shop/docs/testing/resources/tests/view_test.go#testing/resources/7]{meta='title="tests/view_test.go"'}

`AssertInfolistEntryHidden` passes for an entry that the page hides or leaves out for this user. Test access to the record apart, a record outside the user's scope included.

## Test the trash

Delete a product on a resource that has a [TrashedFilter](../../resources/soft-deletes.md#trashed-filter). Check that the ordinary list leaves it out, that `filter[trashed]=0` finds it in the trash, and that `filter[trashed]=1` shows it beside the active products. Run `restore` and `force-delete` as an admin and as a staff member. Check the deletion time after a restore, and the row's absence after a permanent delete.

## Test a relation manager

Name the manager with `halogentest.NewRelationManager(record, relation)`, the owner's record URL and the relation, such as `NewRelationManager("/admin/orders/10263", "items")`. `Page(browser)` opens its tab, and `halogentest.ReadRelationManager(t, response, "items")` returns its table, which has [a list's assertions](tables.md#search-sort-and-filter-the-list): `AssertCanSeeTableRecords` for the items' keys, `AssertRecordAllowed` for what the user may do with one and `AssertRecordActionVisible` for its row's actions.

Send an update through the same manager with an item key of another order. Check that the request fails and that the other order's item keeps its values. The related resource's policy and scope still apply.

## Test a nested resource

For an items resource nested under Orders, give `ResourceAt` the full list path, such as `/admin/orders/10263/order-items`. Keep the parent's route key in the path for the pages, writes and actions. Open a child under its own order, then under another order, and check for a `404`.

To check the count of items in the parent's sub-navigation, request `subNavigationBadges` with `ReloadOnly` on the parent's page.

## Open a create page with values

Open the order form with a customer chosen, through `fill[customer_id]` in Create's query string. The value shows as the field's default. The server still checks the customer when the user submits the form.

::include[../../../go/examples/shop/docs/testing/resources/tests/create_test.go#testing/resources/8]{meta='title="tests/create_test.go"'}

## See also

- **How-to** [Test forms](forms.md)
- **Explanation** [Types, boot checks and request checks](../../getting-started/how-it-works.md#type-safety)
- **Explanation** [The life of a write](../../getting-started/how-it-works.md#writes)
