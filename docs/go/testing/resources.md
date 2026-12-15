---
title: Test resource pages and writes
description: Test what a user can open and save, then check storage after successful writes, rejected input and conflicting edits.
type: how-to
related:
  - testing/index
  - testing/forms
  - concepts/type-safety
  - concepts/writes
prerequisites:
  - testing/index
---

Start with [a panel test client](index.md). In Shop, `tests.New(t)` boots the application for a test. Create the user and records with factories, then make requests as that user. Check both the page the user receives and the values the application stores.

## Open a page

Visit the resource's list URL, append `/create` for Create or append the route key for View. Add `/edit` to the record URL for Edit. Shop routes orders by number, products by slug and customers by ID.

::include[../../../go/examples/shop/docs/testing/resources/tests/orders_test.go#testing/resources/1]{meta='title="tests/orders_test.go"'}

## Assert on a page

Check the status before the page component. Use `AssertInertia` and `AssertProp` for the component and individual props. Each kind of page has a reader in `halogentest` that checks it against the contract and names its columns, fields and entries: `ReadList` for a list, `ReadFormPage` for Create and Edit, `ReadInfolist` for View and `ReadRelationManager` for a relation manager's table.

Here the count and the two record assertions, chained on the list that `ReadList` returns, check that the search found the right order. The Edit assertions check both the value of `record.status` and the presence of the number field. Request deferred props separately with `ReloadOnly`.

## Read a failure

Start with the component and URL in the failure. A field assertion lists the fields Halogen found. If the list is empty, check which page the redirect reached and whether the acting user can see the field or its enclosing layout. If the page itself failed, check the response status and the policy's denial first.

## Create, save and delete a record

Pass the list path to `halogentest.ResourceAt`. Use `Store` to create the customer, read the Edit form's `Submitted()` values and change the name. Deletion runs through the record's `delete` action.

::include[../../../go/examples/shop/docs/testing/resources/tests/customers_test.go#testing/resources/3]{meta='title="tests/customers_test.go"'}

An ordinary save can redirect to Edit, depending on the resource's redirects and the user's access. Use `_another=1` for another create or `_section` for a section save. To test a background save, use `Autosave` and check that it leaves out the success toast.

## Save from a simple resource's modal

Shop edits categories on the list. Open it with `edit=<key>` and inspect `recordModal`. For a create modal use `create=1`. A successful save returns to the list.

::include[../../../go/examples/shop/docs/testing/resources/tests/categories_test.go#testing/resources/4]{meta='title="tests/categories_test.go"'}

## Check validation errors

Leave one required value blank. Check the JSON response for a `422` and the field name. For a form submission, call `SubmittedFrom` with the page that supplied the form. Check the redirect back and the errors the user sees.

::include[../../../go/examples/shop/docs/testing/resources/tests/validation_test.go#testing/resources/5]{meta='title="tests/validation_test.go"'}

## Assert on the save's toast

Use the same client through the redirect so the destination receives the flashed `toasts` array. The category test checks the status and title with `halogentest.AssertNotified` and verifies the slug in storage. Use `AssertNotNotified` when a rejected save should leave the form with errors alone.

## Catch a stale save

Keep the Edit page's `record.version` for two submissions. Save Japan first, then submit Thailand with the earlier version. The conflict should show Japan as the stored value and the database should agree.

::include[../../../go/examples/shop/docs/testing/resources/tests/conflict_test.go#testing/resources/6]{meta='title="tests/conflict_test.go"'}

## Test the View page

Check the View component, then read the infolist or the read-only form. A staff member can see this order's number and open Edit.

::include[../../../go/examples/shop/docs/testing/resources/tests/view_test.go#testing/resources/7]{meta='title="tests/view_test.go"'}

Use `AssertInfolistEntryHidden` for an entry the page hides or leaves out for this user. Test access to the record separately, including a record outside the user's scope.

## Test the trash

Delete a product on a resource that uses [TrashedFilter](../tables/trashed-filter.md#testing). Check that the ordinary list omits it, `filter[trashed]=0` finds it in the trash and `filter[trashed]=1` shows it alongside active products. Exercise `restore` and `force-delete` with both an admin and a staff member. Check the deletion time after recovery and the absence of the row after permanent deletion.

## Test a relation manager

Name the manager with `halogentest.NewRelationManager(record, relation)`, the owner's record URL and the relation, such as `NewRelationManager("/admin/orders/10263", "items")`. `Page(browser)` opens its tab, and `halogentest.ReadRelationManager(t, response, "items")` returns its table, which has [a list's assertions](tables.md#search-sort-and-filter-the-list): `AssertCanSeeTableRecords` for the items' keys, `AssertRecordAllowed` for what the user may do with one and `AssertRecordActionVisible` for its row's actions.

Send an update through the same manager with an item key from another order. Verify that the request fails and the other order's item keeps its values. The related resource's policy and scope still apply.

## Test a nested resource

For an items resource nested under Orders, give `ResourceAt` the full list path, such as `/admin/orders/10263/order-items`. Keep the parent's route key in the path for the pages, writes and actions. Open a child under its own order, then under another order and check for a `404`.

To check the item count in the parent's sub-navigation, request `subNavigationBadges` with `ReloadOnly` on the parent page.

## Open a create page with values

Open the order form with a customer selected. The initial value appears as the field's default. The server still checks the selected customer when the user submits the form.

::include[../../../go/examples/shop/docs/testing/resources/tests/create_test.go#testing/resources/8]{meta='title="tests/create_test.go"'}

## See also

- **How-to** [Test forms](forms.md)
- **Explanation** [Types, boot checks and request checks](../concepts/type-safety.md)
- **Explanation** [The life of a write](../concepts/writes.md)
