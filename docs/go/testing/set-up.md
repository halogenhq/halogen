---
title: Set up tests
description: Configure isolated databases, contract checks and authenticated requests for panel tests.
type: how-to
related:
  - testing/index
  - testing/reference
  - getting-started/how-it-works
prerequisites:
  - testing/index
---

Build feature tests with one database per test and users whose roles match your policies. [Install Halogen](../../getting-started/installation.md) before you configure the test application.

## Import the test packages [#import-the-preludes]

A panel test imports your application's `tests` package, whose `tests.New(t)` boots the application for one test through Laravel Go's `laraveltest`, and Halogen's `halogentest`. `ActingAs` returns a client that sends its requests as the user. The response has Laravel's assertions: `AssertOK` checks its status, and `AssertProp` a prop of the page at its dotted path. `halogentest.ReadList` checks that the page is a resource's list and returns its table's assertions.

::include[../../../go/examples/shop/docs/testing/set-up/tests/orders_test.go#testing/set-up/1]{meta='title="tests/orders_test.go"'}

Paths are the panel's own: Shop's admin panel is at `/admin`, and its orders list at `/admin/orders`. `halogentest`'s functions take the response and the test's `t`. They fail the test with what they expected and what the page holds.

Keep `AssertInertia` for the pages of your application. It also looks for the component's file in `resources/js/pages`, the directory of the pages in Laravel Go's skeleton. A panel's pages come with its renderer, so there it fails with `the Inertia page "Halogen/Resources/Index" has no file in …/resources/js/pages`. [The readers](reference.md#assertions-on-a-page) tell a panel's pages apart.

## Check every page against the contract

`halogentest` checks every page that it reads against `contract/v1`, with nothing to configure. It checks a full visit's props against its component's definition, a partial reload's props one at a time, the flash, the validation errors and the JSON that the endpoints answer. A failure names the page's component and each rule that it breaks.

The contract's files are embedded in the module that your `go.mod` requires, so the checks match the Halogen version that your application runs on. Only your `_test.go` files import `halogentest`, so your application's binary leaves the checks out.

`halogentest` also stands in for an outside party that signs what the panel verifies. `NewFakeIdentityProvider` signs an organization's ID-JAGs for [enterprise-managed authorization](../../integrations/oauth.md). `NewFakeAuthenticator` answers [passkey](../../users-and-access/mfa.md#offer-passkeys) ceremonies.

## Give each test its own database

`tests.New` passes `laraveltest.RefreshDatabase`, so each test runs on a database of its own with the migrations applied. `laraveltest.SeedOnce("database")` seeds each copy once for the tests of a package. `APP_ENV=testing` is set for every test. Shop runs on SQLite in memory unless `DATABASE_URL` names another database.

::include[../../../go/examples/shop/tests/tests.go#testing/set-up/3]{meta='title="tests/tests.go"'}

On PostgreSQL and MySQL, each test binary claims a numbered copy beside the database that `DATABASE_URL` names, such as `shop_test_1` beside `shop`. The database user needs permission to create databases. On SQLite, each client gets a database in memory. The [testing guide](https://laravel.com/go/docs/0.x/testing#refreshing-the-database) lists the environment that a test application usually pins, such as four bcrypt rounds and the synchronous queue. Run the tests from the application's root:

```shell
go test ./...
```

## Make a user of each role

Create records through factories and set the values that your assertions depend on. Shop's user factory makes an admin, and the `factories.Staff` state makes a member of the staff. Leave out `ActingAs` to send a guest's request.

::include[../../../go/examples/shop/docs/testing/set-up/tests/customers_test.go#testing/set-up/5]{meta='title="tests/customers_test.go"'}

The record assertions take the record's route key, the customer's ID here. A list shows its first page, so a test of one record searches for it or sorts it first. Test the [delete request](authorization.md) on its own.

## Pass the second factor and the tenant

A login alone doesn't pass the panel's multi-factor challenge. When a test exercises a protected feature rather than the challenge, give the client a context in which the user passed it. Call `client.WithContext` with a function that returns `halogentest.WithMultiFactorChallengePassed(ctx, &user)`. Leave the challenge in place for [account tests](accounts.md).

A panel with tenants takes the tenant in the path, such as `/shops/{tenant}/orders` with a store's slug in place of `{tenant}`, once the user is a member. Another panel answers at its own path. Keep repeated session setup in a helper of your `tests` package.

## Start from the generated tests

The [generators](../../reference/commands.md) write their tests beside the panel's package, `admin` unless `--dir` names another. Use them as a starting point, then add the roles that your policies deny and the assertions of your own rules. The generated resource and action tests create records with your factories, and the generator warns when it can't find one.

| Command | Test file and purpose |
|---|---|
| `halogen:install` | `admin/panel_test.go`: [check that the panel boots](smoke-tests.md#check-that-the-panel-boots) |
| `make:halogen-panel` | `<panel>/panel_test.go`: the same check for another panel |
| `make:halogen-resource` | `admin/<resource>_test.go`: a [smoke test](smoke-tests.md) and a [schema snapshot](authorization.md#keep-each-roles-view-in-a-snapshot) |
| `make:halogen-action` | `admin/<action>_test.go`: run a record action, a bulk action with `--bulk`, or a page's action with `--page` |
| `make:halogen-page` | `admin/<page>_test.go`: open the page and, with `--form`, submit its form, for a schema, `--form` or `--read-only` page |
| `make:halogen-plugin` | `admin/plugins/<plugin>_test.go`: [check the plugin's contract](extensions.md#check-a-plugin) with `AssertPluginConforms` |

## Put each test where its feature lives

Keep order lists, shipping actions and their policy decisions together in `tests/orders_test.go`, or in a package per area as your application grows. Test your configuration and your domain rules. Halogen's own suites cover the shared submission, pagination and serialization machinery. For a plugin, a store or a renderer of your own, [test server extensions and stores](extensions.md).

## See also

- Explanation: [Types, boot checks and request checks](../../getting-started/how-it-works.md#type-safety)
- Testing: [Smoke-test every resource](smoke-tests.md)
- Testing: [Test resource pages and writes](resources.md)
- Testing: [Test server extensions and stores](extensions.md)
