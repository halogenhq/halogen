---
title: Test authorization
description: Check what each role sees, send a forbidden request and verify the stored record stays unchanged.
type: how-to
related:
  - testing/index
  - users-and-access/authorization
  - users-and-access
  - testing/reference
prerequisites:
  - testing/set-up
---

Shop lets staff read the catalog and keeps changes for admins. Test both the controls the panel offers and the HTTP requests behind them. [Make a user of each role](set-up.md#make-a-user-of-each-role) with the application's factories, then send each request from a [test client](index.md) acting as that user.

## Log in as each role

`ActingAs` sends the requests as the factory's user. The test searches for **Cedar**, so it never depends on the product's place in the list.

::include[../../../go/examples/shop/docs/testing/authorization/tests/products_test.go#testing/authorization/1]{meta='title="tests/products_test.go"'}

Staff get the list with `canCreate` set to false. The Edit page answers `403`. `From` gives the save the list as its return address, and the denied save goes back there with the policy's message in a danger toast. Reading the product again shows that its name stayed intact.

## Check what each record allows

`halogentest.ReadList(t, page)` reads the abilities that the list grants each record. `AssertRecordAllowed(ability, key)` and `AssertRecordForbidden(ability, key)` take a `schema.RecordAbility` and the record's route key. Check `RecordAbilityView`, `RecordAbilityUpdate` and `RecordAbilityDelete` one at a time. Restore and permanent deletion are record actions, so check them on a trashed row.

A relation manager's table, which `ReadRelationManager` reads, has the same assertions for its related records.

A record outside the resource's query scope answers `404`, and so does a policy that returns `auth.DenyAsNotFound()`. A locked save answers `409` with the lock's reason.

## Check fields and actions per role

`halogentest.ReadFormPage` reads the form. `AssertFormFieldDoesNotExist` checks a field that `VisibleFor` withholds, and `AssertFormFieldReadOnly` one that `EditableFor` protects. [Submit the form](forms.md) with a value for the protected field, then read the stored record to check that Halogen ignored it.

On a row, `AssertRecordActionHidden(key, name)` and `AssertRecordActionDisabled(key, name, tooltip)` check the trigger that the role sees. On a record page's header, `halogentest.AssertRecordActionHidden(t, page, name)` and `halogentest.AssertRecordActionDisabled(t, page, name, tooltip)` do. Then [call the action](actions.md) with `CallAction` as the same user and check the refusal.

## Keep each role's view in a snapshot

`AssertSchemaSnapshot` opens the resource's list as the user, under their default tenant in a panel with tenants. It compares the resource's schema, its form and its table, with `testdata/snapshots/<slug>.<role>.json` beside the test. Give it the panel's ID, the resource, the user and a role whose type is a string.

::include[../../../go/examples/shop/docs/testing/authorization/tests/schema_test.go#testing/authorization/2]{meta='title="tests/schema_test.go"'}

A missing or changed snapshot is written to disk and fails the test. Review the diff before you run the test again and commit the file. The snapshot leaves out a relationship filter's options, which are records rather than what the role may see. It masks the application's URL, timestamps, tokens, passwords, secrets, signatures and the defaults that a `DefaultFunc` computes.

Two roles can share one schema and still differ on an order. Keep the record assertions beside the snapshots.

## Check who enters the panel

Test [panel admission](../../users-and-access/index.md#panel-access) with an admitted user, a refused user and a guest. The refused user gets `403`, and the guest a redirect to the login page. With `GuestAccess()`, [test what a guest reaches](accounts.md#test-what-a-guest-reaches): each public list and View page, and every write refused.

## See also

- Testing: [Smoke-test every resource](smoke-tests.md)
- Testing: [Test accounts](accounts.md)
- Explanation: [Types and boot checks](../../getting-started/how-it-works.md#type-safety)
- How-to: [Control field access](../../users-and-access/authorization.md#field-authorization)
