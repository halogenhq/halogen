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

Run a resource smoke assertion for every role with different access. Complete [test setup](set-up.md) and give each model a factory first.

## Smoke-test a resource

`halogentest.AssertResourceSmoke(t, client, panel, resource, &user, create, denied...)` walks the resource as `user` in the panel whose ID is `panel`. It passes the second factor for every user it acts as, and in a panel with tenants it works under the user's default tenant. The policy must allow `user` every ability, and deny each denied user one at least. `create` makes a valid record for the write cycle, through the context that the test kit gives it.

::include[../../../go/examples/shop/docs/testing/smoke-tests/tests/smoke_test.go#testing/smoke-tests/1]{meta='title="tests/smoke_test.go"'}

As `user`, the assertion visits the list sorted by each sortable column both ways, with each filter applied and on each tab, then the create page and the record's edit page. It saves the record with the edit page's values, deletes it, checks that its edit page is a `404`, and creates a record from the deleted one's values. Every page it reads is checked against the contract.

## Check what each role is refused

Pass the users whom the policy denies after `create`. The assertion refuses each of them what the policy denies on a record that `create` makes: the list for `ViewAny`, the create page and a create for `Create`, the edit page and an update for `Update`, and the delete for `Delete`. A refused page answers `403`, or `404` when the policy hides the record, and a refused write answers `403` or `404`, or goes back with the panel's danger toast. Keep explicit tests for the forbidden changes that matter most to your domain.

## Read a failure

A smoke failure names the resource and the step. For a refused request it gives the status, the redirect and the start of the response's body. Check the factory, the policy's decisions and the resource's pages before you weaken a test. A denied user whom the policy allows everything fails before any request:

```text
the orders smoke test's denied user may do everything that the resource does
```

## Smoke-test a nested resource [#smoke-test-what-the-call-cant-reach]

A resource nested under a parent record with `ParentResource` has its pages under that record, so its smoke test names the record's route key: `halogentest.AssertNestedResourceSmoke(t, client, "admin", resource, &user, parentKey, create, denied...)` walks the list, the pages and the writes under the parent's path, such as `/admin/meetups/6/agenda-items`. `create` makes records of that parent, since a record of another is a `404` there. `AssertResourceSmoke` on a nested resource fails and names the nested call.

The smoke test of another panel names that panel's ID. Test the actions, filters and relationships of your own with focused requests.

## Check that the panel boots

`halogentest.AssertPanelBoots(t, panel)` runs the panel's boot checks without a request: every resource's form and table over its model, the policies, the navigation and the pages. Call it for each panel. A failure reports every problem it found together.

::include[../../../go/examples/shop/docs/testing/smoke-tests/tests/panel_test.go#testing/smoke-tests/3]{meta='title="tests/panel_test.go"'}

Registering Shop's orders resource a second time gives:

```text
the panel doesn't boot:
halogen: the admin panel has two resources with the slug orders: give one another with Slug
```

## Compare the resources with the database

The boot checks don't read the database. Run `halogen:doctor --strict` after the migrations. It checks each resource against its model's table: that the table and the columns its model reads exist, that each column's nullability matches its field, that a unique rule has a unique index, and that the columns its list sorts and relates by have indexes. `--strict` fails on any finding, and laraveltest's `Command` runs it in a test.

::include[../../../go/examples/shop/docs/testing/smoke-tests/tests/doctor_test.go#testing/smoke-tests/5]{meta='title="tests/doctor_test.go"'}

## See also

- Explanation: [Types, boot checks and request checks](../../getting-started/how-it-works.md#type-safety)
- Testing: [Test resource pages and writes](resources.md)
- Testing: [Keep each role's view in a snapshot](authorization.md#keep-each-roles-view-in-a-snapshot)
