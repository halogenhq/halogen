---
title: Test resource pages and writes
description: Visit resource pages and verify writes, validation, conflicts, relationships and nested records.
type: how-to
related:
  - testing/index
  - testing/forms
  - getting-started/how-it-works
prerequisites:
  - testing/set-up
---

The [panel test kit](set-up.md) visits a resource as a particular user. Check the page that the user receives, and after a write, read the record again to check what was stored.

## Open a page

Call `index` for the list, `create` for Create, `edit` for Edit and `show` for View. A record's page takes its route key: Shop routes orders by number, products by slug and customers by ID.

The first test searches for `87301`, a number that no seeded order has, and finds that order alone, without `20417`. Then it opens the order's Edit page.

::include[../../../rust/examples/shop/docs/testing/tests/samples/resources.rs#testing/resources/1]{meta='title="tests/orders.rs"'}

Cloning the panel before the search keeps the query off the Edit request. The list's assertions check the number column, the count and both keys. The Edit assertions check the component, the `Order::number` field and the pending status.

## Assert on a page

`assert_halogen()` gives you an `AssertableHalogenPage`. With [contract checks](set-up.md#check-every-page-against-the-contract) turned on, it validates the props too.

`resource::<OrderResource>()` checks that the page belongs to the resource and types it by `Order` from then on. The table, form and entry assertions then take the model's columns, such as `Order::number`, and a column of another model doesn't compile. Read other props by path with `has`, `has_count`, `equals` and `missing`, and load deferred ones with `reload_only`.

## Read a failure

Read the status and the message first. In this failure a policy refused Edit, so the response holds the error component.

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

The report leaves out the large shared props, `panel` and `head`. Follow a redirect before you check its destination. For a missing component, compare the expected name with the names that the assertion found.

## Create, save and delete a record

Build `FormData` from the model's columns. The test creates Mai as an admin, finds her by email and uses her ID for the other requests. The delete runs `halogen::action::DeleteAction` with empty input.

::include[../../../rust/examples/shop/docs/testing/tests/samples/resources.rs#testing/resources/3]{meta='title="tests/customers.rs"'}

`submitted()` reads what the Edit page's form submits as it opens: the name, email and country that a save requires, with the record's version. The rename changes the name on it and sends the rest as the browser does. Add `_section` for a section's save and `_another` for another create, and call `autosave` for a background save without a success toast.

Check the redirects against the user's access and the resource's settings. This test expects Edit after the rename and the list after the delete. To check what was stored, query the customer after a step.

## Save from a simple resource's modal

Categories open in a modal on the list, so `edit_url` gives `?edit=<key>` and Create's gives `?create=1`. The test creates **Turntables**, a category that the seed doesn't hold, and renames it **Record players**.

::include[../../../rust/examples/shop/docs/testing/tests/samples/resources.rs#testing/resources/4]{meta='title="tests/categories.rs"'}

Check the modal's name at `recordModal.record.name` on Index. Submit both the name and the slug, set the list as the referring page and follow the redirect back to it.

## Check validation errors

Send a blank email twice. The first request expects a JSON response with status `422` and an error on `email`. The second sends the form `submitted_from` Create and expects the redirect back there with the errors.

::include[../../../rust/examples/shop/docs/testing/tests/samples/resources.rs#testing/resources/5]{meta='title="tests/customers.rs"'}

Carry the redirect's cookies into the next visit and check the error on `Customer::email`. Supply a valid country when the email should be the only error. `assert_halogen_invalid([Customer::email])` checks the contract's JSON error too.

## Assert on the save's toast

The category test calls `assert_notified` to find **Category saved** with `Status::Success` in the flashed `toasts` array. The invalid customer's submission uses `assert_not_notified()`, so the field errors show on their own.

## Catch a stale save

Keep the version that you read from Edit. Another write changes the shipping country from Vietnam to Japan, then the test submits Thailand with the version that it kept.

::include[../../../rust/examples/shop/docs/testing/tests/samples/resources.rs#testing/resources/6]{meta='title="tests/orders.rs"'}

The other write must change the [record's version](../../resources/lifecycle-hooks.md#stale-saves). Follow the redirect and check for Japan at `conflict.theirs.shipping_country`. Fetch the order again to check that the stale request left Japan stored. A form read with `submitted()` carries the version that it opened with, so a save of it that another overtook conflicts the same way.

## Test the View page

Pass the order number to `show::<OrderResource>`. When you choose a fixture outside the seed, use its number in the entry's assertion too.

::include[../../../rust/examples/shop/docs/testing/tests/samples/resources.rs#testing/resources/7]{meta='title="tests/orders.rs"'}

The test checks the number's state, the shipment time's entry and the visible `EditAction`. The entry assertions take a column or an `EntryName`:

- `EntryName::relationship(Order::customer, Customer::name)` for a relationship's entry.
- `EntryName::computed("margin")` for the entry that `TextEntry::computed("margin", ..)` declares on a product.
- `EntryName::related_value("reorder_below")` for the entry of a [related value](../../extending/custom-components.md#keep-a-related-value-in-your-own-tables), named after the form's field.

`assert_infolist_entry_hidden` also passes for an entry absent from the user's schema. Check access to the record in a separate request.

## Test the trash

Soft-delete a record. Check that it leaves the ordinary list and shows with the trash filter. Run `RestoreAction` and `ForceDeleteAction` as an allowed and as a denied user. Check the deletion timestamp after a restore, and the row's absence after a permanent delete.

## Test a relation manager

Start with `relation_manager::<R, M>(key)` on the owner. Test the list, the form and the actions under the related resource's policy and scope. Submit a change to an item of another order, and check that its stored values stay.

## Test a nested resource

Call `under::<OrderResource>(&order.number)` before you build a [nested request](../../resources/relation-managers.md#nested-resources). The parent applies to pages, writes, actions, inline edits, exports, saved views and uploads. The assertion accepts a bound slug such as `orders/10263/order-items`.

Visit an item through the wrong order and check for a `404`. To check the parent's count of items, call `reload_only(&["subNavigationBadges"])` on the parent's page.

## Open a create page with values

Build the Create URL inside the panel's `scope`, which resolves the panel and the tenant as a request does. Pass the customer to `OrderResource::create_url_with` through `Order::customer_id`, and open the link as staff.

::include[../../../rust/examples/shop/docs/testing/tests/samples/resources.rs#testing/resources/8]{meta='title="tests/orders.rs"'}

Check the customer that Create selects with `form_field(Order::customer_id)`. The server still checks the customer's key when the user submits the form.

## See also

- **Explanation** [Types, boot checks and request checks](../../getting-started/how-it-works.md#type-safety)
- **Testing** [Test forms](forms.md)
- **Testing** [Smoke-test every resource](smoke-tests.md)
- **Reference** [Testing helpers and assertions](reference.md)
