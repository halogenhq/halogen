---
title: Smoke-test every resource
description: Exercise basic resource access and writes for each role, nested resources under a parent record included, then check panel boot.
type: how-to
related:
  - testing/index
  - getting-started/how-it-works
prerequisites:
  - testing/set-up
---

Give each resource a [test application](set-up.md), a factory and a user with full access. Include a user for each role that faces restrictions.

## Smoke-test a resource

Pass an async factory to `assert_resource_smoke::<R>`. Shop tests orders and products separately. Each test creates an admin and a staff member, then supplies a closure that can create as many records as the check needs.

::include[../../../rust/examples/shop/docs/testing/tests/samples/smoke_tests.rs#testing/smoke-tests/1]{meta='title="tests/smoke.rs"'}

The helper tries each sortable column in both directions, applies filters and opens each tab. It visits Create and Edit, submits the Edit values, deletes the record and creates another from its values. For a simple resource it opens the list modals.

Each session passes the second factor. On a tenant panel, create records in the allowed user's default tenant.

## Check what each role is refused

The third argument lists users who must each lack at least one ability. Staff can work on orders but can't delete them. They can read products but can't change the catalog.

The helper checks denied pages and writes against the policy. A refusal can give a `403`, a hidden record can give a `404` and a refused write can redirect with a toast. Add [authorization tests](authorization.md) for specific rules about stored values.

## Read a failure

Start with the operation in the failure. Here the resource accepted the visit but rejected the values from Edit.

```text
the `orders` smoke test failed at an update with the edit page's input, which answered 422
```

Compare the factory values with the form's required fields and validation rules. If a denied user passes every policy check, check the factory's role and the policy registration.

## Smoke-test a nested resource [#smoke-test-what-the-call-cant-reach]

A [nested resource](../../resources/relation-managers.md#nested-resources) needs a parent route key. Call `assert_nested_resource_smoke::<OrderItemResource>(&app, &admin, &order.number, denied, item).await?` with users the policy restricts. Use an empty array if there are none.

Build each item with `OrderItem::factory().for_(OrderItem::order, &order)`. All requests go to `/admin/orders/{order}/order-items`. An item from another order gives a `404`. The top-level helper panics on a nested resource and names the call to use.

## Check that the panel boots

Call `assert_panel_boots` for each panel. Shop imports the framework prelude and passes the panel from `app::admin::panel()` directly. The test runs inside the application so checks can read configured assets, disks and plugin sections.

::include[../../../rust/examples/shop/tests/panel_boots.rs#testing/smoke-tests/3]{meta='title="tests/panel_boots.rs"'}

The report groups declaration problems. Two resources using the same URL give this [boot error](../../reference/boot-errors.md).

```text
the panel at `/admin` can't boot:
- OrderResource and ArchivedOrderResource share the slug `orders`, so only the first would be reachable: give each its own
```

## Compare the resources with the database

Boot checks don't read your tables. After migrations, run `halogen:doctor --strict` to catch missing tables, nullability mismatches and missing indexes on the paths the command checks. Strict mode makes a finding fail the command.

::include[../../../rust/examples/shop/docs/testing/tests/samples/smoke_tests.rs#testing/smoke-tests/5]{meta='title="tests/doctor.rs"'}

## See also

- **Explanation** [Types, boot checks and request checks](../../getting-started/how-it-works.md#type-safety)
- **How-to** [Nest a resource under its parent](../../resources/relation-managers.md#nested-resources)
- **Testing** [Test resource pages and writes](resources.md)
- **Reference** [Testing helpers and assertions](reference.md)
