---
title: Test authorization
description: Prove each role sees the permitted schema and cannot change forbidden records.
type: how-to
related:
  - testing/index
  - getting-started/how-it-works
prerequisites:
  - testing/set-up
---

Shop lets staff read the catalog and reserves changes for admins. [Create users for both roles](set-up.md#make-a-user-of-each-role). Check the controls the panel offers, then send the underlying requests.

## Log in as each role

Use `acting_as` on each request. Search for **Cedar** to bring the product onto the first page. Its slug identifies the row and the Edit URL. The database lookup uses its ID.

::include[../../../rust/examples/shop/docs/testing/tests/samples/authorization.rs#testing/authorization/1]{meta='title="tests/products.rs"'}

Staff see the product with `canCreate` set to false. Edit returns `403`. For the update, `from` supplies the list URL. Following the redirect exposes the policy's danger toast. The last assertion proves the name stayed intact.

## Check what each record allows

Pass a `RecordAbility` and the route key to `assert_record_allowed` or `assert_record_forbidden`. Check `View`, `Update` and `Delete` independently. Check restore and permanent deletion as actions on a trashed row.

A record outside the query scope and a denial through `Access::deny_as_not_found` both give `404`. For a locked save, check the `409` and lock reason.

## Check fields and actions per role

Check whether `visible_for` removes a field from the schema and whether `editable_for` makes it read-only. [Submit the form](forms.md) with a value for the protected field. Read the stored value to verify that Halogen ignored the change.

Check hidden and disabled triggers, then [call the action](actions.md) as the same user and expect `403`.

## Keep each role's view in a snapshot

Import `Role` alongside `User`. Give `assert_schema_snapshot::<OrderResource>` the user and the matching role. Shop uses one test for each role so a failure identifies whose form or table changed.

::include[../../../rust/examples/shop/tests/schema_snapshots.rs#testing/authorization/2]{meta='title="tests/schema_snapshots.rs"'}

The role must serialize as a string. The helper compares the visible form and table with `tests/snapshots/<slug>.<role>.json`. It writes missing or changed files and fails the test. Review the diff before rerunning.

Snapshots omit relationship option records and mask secrets, signatures, timestamps, computed defaults and the application URL. They run outside a page request and tenant context. Keep separate HTTP assertions for access to individual records.

## Check who enters the panel

Open the dashboard as an admitted user, a refused user and a guest. Expect `403` for the refused user and a login redirect for the guest. If the panel allows [guest reads](accounts.md#test-what-a-guest-reaches), verify those reads and try each write anonymously.

## See also

- **Explanation** [Types, boot checks and request checks](../../getting-started/how-it-works.md#type-safety)
- **Testing** [Smoke-test every resource](../testing/smoke-tests.md)
- **Reference** [Testing helpers and assertions](../testing/reference.md)
