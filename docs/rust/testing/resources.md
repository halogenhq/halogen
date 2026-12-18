---
title: Test resource pages and writes
description: Visit resource pages and verify writes, validation, conflicts, relationships and nested records.
type: how-to
related:
  - testing/index
  - testing/forms
  - concepts/type-safety
  - concepts/writes
prerequisites:
  - testing/set-up
---

Use the [panel test kit](set-up.md) to visit a resource as a particular user. Check the response they receive. After a write, read the record again to verify the stored values.

## Open a page

Call `index` for the list, `create` for Create, `edit` for Edit and `show` for View. A single record takes its route key. Shop uses the order number, the product slug or the customer ID.

The first test searches for `87301`, a number that no seeded order has, and finds that order alone, without `20417`. Then it opens the order's Edit page.

::include[../../../rust/examples/shop/docs/testing/tests/samples/resources.rs#testing/resources/1]{meta='title="tests/orders.rs"'}

Cloning the panel before setting the search keeps that query off the Edit request. The list assertion checks the number column, the count and both keys. The Edit assertion checks the component, the `Order::number` field and the pending status.

## Assert on a page

`assert_halogen()` gives you an `AssertableHalogenPage`. With [contract checks](set-up.md#check-every-page-against-the-contract) enabled, it validates the props too.

`resource::<OrderResource>()` checks that the page belongs to the resource and types it by `Order` from then on. The table, form and entry assertions then take the model's columns, such as `Order::number`, and a column of another model doesn't compile. Inspect other props by path with `has`, `has_count`, `equals` and `missing`. Use `reload_only` for deferred values.

## Read a failure

Read the status and message first. In this failure a policy refused Edit, so the response holds the error component.

```text
403 Forbidden: Only an admin changes the catalog.
`Halogen/Error` at /admin/products/aria-headphones/edit

expected the Halogen page `Halogen/Resources/Edit`, but it's `Halogen/Error`

props, without panel, head:
{
  "auth": { … },
  "error": { "message": "Only an admin changes the catalog.", "status": 403 },
  …
}
```

The report skips large shared props. Follow a redirect before checking the destination. For a missing component, compare the expected name with the names that the assertion found.

## Create, save and delete a record

Build `FormData` with the model's columns. Create Mai as an admin, find her by email and use her ID for the other requests. The delete runs `halogen::action::DeleteAction` with empty input.

::include[../../../rust/examples/shop/docs/testing/tests/samples/resources.rs#testing/resources/3]{meta='title="tests/customers.rs"'}

`submitted()` reads what the Edit page's form submits as it opens: the name, email and country that a save requires, with the record's version. The rename changes the name on it and sends the rest as the browser does. Use `_section` for a section's save, `autosave` for a background save without a success toast and `_another` for another create.

Check the redirects against the user's access and the resource's settings. This test expects Edit after the rename and the list after the delete. Query the customer after each step to check what was stored.

## Save from a simple resource's modal

Categories open in a modal on the list. Expect `?edit=<key>` for Edit or `?create=1` for Create. The example creates **Turntables**, a category that the seed doesn't hold, and renames it **Record players**.

::include[../../../rust/examples/shop/docs/testing/tests/samples/resources.rs#testing/resources/4]{meta='title="tests/categories.rs"'}

Check the modal's name at `recordModal.record.name` on Index. Submit both the name and the slug, set the list as the referring page and follow the redirect back to it.

## Check validation errors

Send a blank email twice. The first request expects a JSON response with status `422` and an error on `email`. The second uses `submitted_from` to check the redirect back to Create.

::include[../../../rust/examples/shop/docs/testing/tests/samples/resources.rs#testing/resources/5]{meta='title="tests/customers.rs"'}

Carry the redirect's cookies into the next visit and check the error on `Customer::email`. Supply a valid country if the email should be the only error. To check the contract's JSON error as well, use `assert_halogen_invalid([Customer::email])`.

## Assert on the save's toast

The category test calls `assert_notified` to find **Category saved** with `Status::Success` in the flashed `toasts` array. The invalid customer submission uses `assert_not_notified()`, so the field errors show on their own.

## Catch a stale save

Keep the version you read from Edit. Change the shipping country from Vietnam to Japan in another write. Submit Thailand with the original version.

::include[../../../rust/examples/shop/docs/testing/tests/samples/resources.rs#testing/resources/6]{meta='title="tests/orders.rs"'}

The second write must change the [record's version](../resources/stale-saves.md). Follow the redirect and check for Japan at `conflict.theirs.shipping_country`. Fetch the order again to verify that the stale request left the stored country as it was. A form read with `submitted()` carries the version it opened with, so a save of it overtaken by another conflicts the same way.

## Test the View page

Pass the order number to `show::<OrderResource>`. When you choose a fixture outside the seed, use that number in the entry's assertion too.

::include[../../../rust/examples/shop/docs/testing/tests/samples/resources.rs#testing/resources/7]{meta='title="tests/orders.rs"'}

Check the number's state, the shipment time's entry and the visible `EditAction`. The entry assertions take a column, or an `EntryName`: `EntryName::relationship(Order::customer, Customer::name)` for a relationship's entry, `EntryName::computed("margin")` for the entry that `TextEntry::computed("margin", ..)` declares on a product, and `EntryName::related_value("reorder_below")` for the entry of a related value, named after the form's field. For a hidden entry, `assert_infolist_entry_hidden` also accepts an entry absent from the user's schema. Check access to the record in a separate request.

## Test the trash

Soft-delete a record. Verify that it leaves the ordinary list and shows with the trash filter. Run `RestoreAction` and `ForceDeleteAction` as both an allowed and a denied user. Check the deletion timestamp after a restore and the row's absence after a permanent delete.

## Test a relation manager

Start with `relation_manager::<R, M>(key)` on the owner. Test the list, the form and the actions under the related resource's policy and scope. Submit a change to an item of another order and check that its stored values stay.

## Test a nested resource

Call `under::<OrderResource>(&order.number)` before building a [nested request](../resources/nested-resources.md). The parent applies to pages, writes, actions, inline edits, exports, saved views and uploads. The assertion accepts a bound slug such as `orders/10263/order-items`.

Visit an item through the wrong order and check for `404`. To verify the parent's item count, call `reload_only(&["subNavigationBadges"])` on the parent page.

## Open a create page with values

Build the Create URL inside the panel's `scope`, which resolves the panel and the tenant as a request does. Pass the customer to `OrderResource::create_url_with` through `Order::customer_id` and open the link as staff.

::include[../../../rust/examples/shop/docs/testing/tests/samples/resources.rs#testing/resources/8]{meta='title="tests/orders.rs"'}

Check the customer that Create selects with `form_field(Order::customer_id)`. The server still checks the customer's key when the user submits the form.

## See also

- **Explanation** [Types, boot checks and request checks](../concepts/type-safety.md)
- **Testing** [Test forms](forms.md)
- **Testing** [Smoke-test every resource](smoke-tests.md)
- **Reference** [Testing helpers and assertions](reference.md)
