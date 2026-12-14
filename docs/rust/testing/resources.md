---
title: Test resource pages and writes
description: Visit resource pages and verify writes, validation, conflicts, relationships and nested records.
type: how-to
related:
  - testing/index
  - concepts/type-safety
  - concepts/writes
prerequisites:
  - testing/set-up
---

Use the [panel test kit](set-up.md) to visit a resource as a particular user. Check the response they receive. After a write, read the record again to verify the stored values.

## Open a page

Call `index` for the list, `create` for Create, `edit` for Edit and `show` for View. A single record takes its route key. Shop uses the order number, product slug or customer ID.

The first test searches for `87301`, a number that no seeded order has, and finds that order alone, without `20417`. Then it opens the order's Edit page.

::include[../../../rust/examples/shop/docs/testing/tests/samples/resources.rs#testing/resources/1]{meta='title="tests/orders.rs"'}

Cloning the panel before setting the search keeps that query off the Edit request. The list assertion checks the number column, count and both keys. The Edit assertion checks the component, field and pending status.

## Assert on a page

`assert_halogen()` gives you an `AssertableHalogenPage`. With [contract checks](set-up.md#check-every-page-against-the-contract) enabled, it validates the props too.

Use `resource::<OrderResource>()` to check a typed column such as `Order::number`. Check form fields by name and values by path. Inspect other props with `has`, `has_count`, `equals` and `missing`. Use `reload_only` for deferred values.

## Read a failure

Read the status and message first. In this failure a policy refused Edit, so the response contains the error component.

```text
403 Forbidden: Only an admin changes the catalog.
`Halogen/Error` at /admin/products/aria-headphones/edit

expected the Halogen page `Halogen/Resources/Edit`, but it's `Halogen/Error`

props, without translations, panel, head:
{
  "auth": { … },
  "error": { "message": "Only an admin changes the catalog.", "status": 403 },
  …
}
```

The report skips large shared props. Follow a redirect before checking the destination. For a missing component, compare the expected name with the names the assertion found.

## Create, save and delete a record

Build `FormData` with the model's columns. Create Mai as an admin, find her by email and use her ID for the remaining requests. The delete runs `halogen::action::DeleteAction` with empty input.

::include[../../../rust/examples/shop/docs/testing/tests/samples/resources.rs#testing/resources/3]{meta='title="tests/customers.rs"'}

`edit_of` fills the form as the Edit page opens it, with the name, email and country that a save requires, and the rename changes the name on it. Use `_section` for a section save, `autosave` for a background save without a success toast and `_another` for another create.

Check the redirects against the user's access and the resource's settings. This test expects Edit after the rename and the list after deletion. Query the customer after each step to check persistence too.

## Save from a simple resource's modal

Categories open in a modal on the list. Expect `?edit=<key>` for Edit or `?create=1` for Create. The example creates **Turntables**, a category that the seed doesn't hold, and renames it **Record players**.

::include[../../../rust/examples/shop/docs/testing/tests/samples/resources.rs#testing/resources/4]{meta='title="tests/categories.rs"'}

Check the modal's name at `recordModal.record.name` on Index. Submit both the name and slug, set the list as the referring page and follow the redirect back to it.

## Check validation errors

Send a blank email twice. The first request expects a JSON response with status `422` and an error on `email`. The second uses `submitted_from` to check the redirect back to Create.

::include[../../../rust/examples/shop/docs/testing/tests/samples/resources.rs#testing/resources/5]{meta='title="tests/customers.rs"'}

Carry the redirect cookies into the next visit. Check the error on `Customer::email`. Supply a valid country if email should be the only error. To check the JSON error contract as well, use `assert_halogen_invalid(&["email"])`.

## Assert on the save's toast

The category test calls `assert_notified` to find **Category saved** with `Status::Success` in the flashed `toasts` array. The invalid customer submission uses `assert_not_notified()`. The field errors should appear on their own.

## Catch a stale save

Keep the version you read from Edit. Change the shipping country from Vietnam to Japan in another write. Submit Thailand with the original version.

::include[../../../rust/examples/shop/docs/testing/tests/samples/resources.rs#testing/resources/6]{meta='title="tests/orders.rs"'}

The second write must change the [record version](../resources/stale-saves.md). Follow the redirect and check for Japan at `conflict.theirs.shipping_country`. Fetch the order again to verify that the stale request left the stored country intact.

## Test the View page

Pass the order number to `show::<OrderResource>`. When choosing a fixture outside the seed, use that number in the entry assertion too.

::include[../../../rust/examples/shop/docs/testing/tests/samples/resources.rs#testing/resources/7]{meta='title="tests/orders.rs"'}

Check the number's state, the shipment time entry and the visible `EditAction`. For a hidden entry, `assert_infolist_entry_hidden` also accepts an entry absent from the user's schema. Check access to the record in a separate request.

## Test the trash

Soft-delete a record. Verify that it leaves the ordinary list and appears with the trash filter. Run `RestoreAction` and `ForceDeleteAction` as both an allowed and a denied user. Check the deletion timestamp after recovery and the row's absence after permanent deletion.

## Test a relation manager

Start with `relation_manager::<R, M>(key)` on the owner. Test the list, form and actions under the related resource's policy and scope. Submit a change to an item from another order and check that its stored values survive.

## Test a nested resource

Call `under::<OrderResource>(&order.number)` before building a [nested request](../resources/nested-resources.md). The parent applies to pages, writes, actions, inline edits, exports, saved views and uploads. The assertion accepts a bound slug such as `orders/10263/order-items`.

Visit an item through the wrong order and check for `404`. To verify the parent's item count, call `reload_only(&["subNavigationBadges"])` on the parent page.

## Open a create page with values

Build the Create URL inside the panel's `scope`. Halogen uses that scope to resolve the panel and tenant. Pass the customer to `OrderResource::create_url_with` through `Order::customer_id` and open the link as staff.

::include[../../../rust/examples/shop/docs/testing/tests/samples/resources.rs#testing/resources/8]{meta='title="tests/orders.rs"'}

Check the initial customer selection on Create. The server still checks the customer's key when the user submits the form.

## See also

- **Explanation** [Types, boot checks and request checks](../concepts/type-safety.md)
- **Testing** [Smoke-test every resource](../testing/smoke-tests.md)
- **Reference** [Testing helpers and assertions](../testing/reference.md)
