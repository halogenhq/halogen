---
title: Test authorization
description: Check what each role sees, send a forbidden request and verify the stored record stays unchanged.
type: how-to
related:
  - testing/index
  - forms/field-authorization
  - users-and-access/panel-access
  - testing/reference
prerequisites:
  - testing/set-up
---

A staff member can read the catalog. Only an admin can change it. Test both the controls the panel offers and the HTTP requests behind them. Start with a [test client](index.md) and the application's user factory.

## Log in as each role

Use `ActingAs` to send requests as the factory's user. Shop searches for a specific product so the test never depends on its position in the list.

::include[../../../go/examples/shop/docs/testing/authorization/tests/products_test.go#testing/authorization/1]{meta='title="tests/products_test.go"'}

The Edit page refuses access with `403`. The denied save returns to the list with the policy's explanation. `From` supplies that return address. Read the product again to check the denial left the name intact.

## Check what each record allows

`halogentest.ReadList(t, page)` reads the abilities that the list grants each record. Chain `AssertRecordAllowed(ability, key)` and `AssertRecordForbidden(ability, key)` with a `schema.RecordAbility` and the record's route key. Check `RecordAbilityView`, `RecordAbilityUpdate` and `RecordAbilityDelete` separately. For restore and permanent deletion, check the record actions on a trashed row. A relation manager's table, read with `ReadRelationManager`, has the same assertions for the related records.

A record outside the query scope and a policy that returns `auth.DenyAsNotFound()` both produce `404`. For a locked save, check the `409` response and the reason for the lock.

## Check fields and actions per role

Read the form with `halogentest.ReadFormPage`. Check `AssertFormFieldDoesNotExist` for a field withheld by `VisibleFor` and `AssertFormFieldReadOnly` for one protected by `EditableFor`. Submit a value for the protected field and verify the database value. [Test forms](forms.md) covers the error bag.

On a row, `AssertRecordActionHidden(key, name)` and `AssertRecordActionDisabled(key, name, tooltip)` check the trigger that the role sees. A record page's header has `halogentest.AssertRecordActionHidden(t, page, name)` and `halogentest.AssertRecordActionDisabled(t, page, name, tooltip)`. Then send the action request with `CallAction` as the same user and check the refusal.

## Keep each role's view in a snapshot

`AssertSchemaSnapshot` visits the resource list as the user, under their default tenant when the panel has tenants. It compares the resource schema with `testdata/snapshots/<slug>.<role>.json` beside the test. Give it the panel ID and a role with a string representation.

::include[../../../go/examples/shop/docs/testing/authorization/tests/schema_test.go#testing/authorization/2]{meta='title="tests/schema_test.go"'}

A missing or changed snapshot is written to disk and fails the test. Review the diff before rerunning and committing it. The snapshot excludes relationship filter choices and masks secrets, signatures, timestamps, the application URL and computed defaults.

Two roles can have identical schemas and different permissions on an order. Keep the record assertions alongside the snapshots.

## Check who enters the panel

Test [panel admission](../users-and-access/panel-access.md) with an admitted user and a refused one. The second receives `403`. A guest normally redirects to login. With `GuestAccess()`, visit each public list and View page anonymously and verify that guests can't write.

## See also

- Explanation: [Types and boot checks](../concepts/type-safety.md)
- How-to: [Control field access](../forms/field-authorization.md)
- How-to: [Edit records in the table](../tables/editable-cells.md)
