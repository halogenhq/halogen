---
title: Set up tests
description: Configure isolated databases, contract checks, the test kit's fakes and authenticated requests for panel tests.
type: how-to
related:
  - testing/index
  - testing/reference
  - getting-started/how-it-works
prerequisites:
  - testing/index
---

After [installation](../../getting-started/installation.md), give each test an isolated application. Use the same roles, policies and seed data that your panel uses.

## Import the preludes

Bring `halogen::testing::prelude::*` and `laravel::testing::prelude::*` into your test module. Laravel Rust's prelude supplies the application, the HTTP requests and their assertions. Halogen's prelude adds the traits whose methods your tests call, such as `app.halogen()` and `assert_halogen()`, and `FormData`, the typed input of a write.

::include[../../../rust/examples/shop/docs/testing/tests/samples/set_up.rs#testing/set-up/1]{meta='title="tests/orders.rs"'}

The test opens the default panel's order list as a staff member. Checking the component identifies a List page. Checking `OrderResource` tells it apart from every other list, and types the page's column and field assertions by `Order`.

Import the kit's types and functions by their path: `halogen::testing::TestPanel`, `assert_resource_smoke`, `assert_write_event`, `ExportChoice` and the rest. `Outcome` comes from `halogen::action` and `SortDirection` from `halogen::table`. The [reference](reference.md#the-prelude) lists the prelude's traits.

## Check every page against the contract

Enable `contract-checks` on the development dependency. The installer sets this up. Match both version requirements to the release you use.

```toml {title="Cargo.toml"}
[dependencies]
halogen = "0.4"

[dev-dependencies]
halogen = { version = "0.4", features = ["contract-checks"] }
```

Halogen checks full pages, flash data, validation errors and the JSON its helpers read against the embedded contract. A failure names the test, the JSON path and the rule.

If you send partial reload headers yourself, use `assert_halogen_partial_reload()`. It checks each returned prop without requiring the rest of the page. The `reload_only` and `widget_data` helpers handle this for you.

Add the `testing` feature beside it when your tests stand in for an outside party that signs what the panel verifies. `FakeIdentityProvider` signs an organization's ID-JAGs for [enterprise-managed authorization](../../integrations/oauth.md), and with `passkeys`, `FakeAuthenticator` answers [passkey](../../users-and-access/mfa.md#offer-passkeys) ceremonies. Both live in `halogen::testing`.

```toml {title="Cargo.toml"}
[dev-dependencies]
halogen = { version = "0.4", features = ["contract-checks", "testing"] }
```

## Give each test its own database

`#[laravel::test]` calls `app::testing::create()`. Shop also exposes `create_with(panel: Panel<User>)` for tests that need different registrations. Both pass an application builder through the same `configure` function.

::include[../../../rust/examples/shop/src/testing.rs#testing/set-up/3]{meta='title="src/testing.rs"'}

Set the test connection in `.env.testing` or `.env`. Give the database user permission to create test databases where the engine requires it. `refresh_database()` isolates the tests and `seed_once` gives them the same starting records.

The fixed URL keeps redirect assertions reproducible, and passkeys take their relying party from it. Sessions and cache stay in memory. Jobs run during the request unless a fake intercepts them. Run the suite from the application crate.

```shell
cargo test
```

## Make a user of each role

`User::factory()` creates an admin. Use `staff()` for a staff member, or leave out `acting_as` for a guest. Compare the two signed-in users against the same customer.

::include[../../../rust/examples/shop/docs/testing/tests/samples/set_up.rs#testing/set-up/5]{meta='title="tests/customers.rs"'}

Searching by name brings the customer onto the first page beside any matching seed records. The staff member sees the row. Only the admin may delete it. Test the [delete request](authorization.md) separately.

## Pass the second factor and the tenant

`acting_as(&user)` sends a request as the user, and the panel's multi-factor challenge still stands between them and a page that needs it. For a user who has a second factor, or whom the panel requires to set one up, send `acting_as_past_challenge(&user)` instead. It acts as the user with the session that a passed challenge leaves. A `TestFormState` and a `TestFormAction` take it too. Leave the challenge in place for [account tests](accounts.md).

Create the user's membership before selecting `tenant(&store)`. Select another panel with `panel::<Warehouse>()`. An Inertia visit that sends `x-inertia-version` takes it from `app.halogen::<User>().asset_version().await`, the panel's asset version, with no extra visit.

## Start from the generated tests

The [generators](../../reference/commands.md) write tests under `tests/`. Supply the model factories that resource and action tests call. Check the generator's warnings if a factory is missing.

| Command | File | First check |
|---|---|---|
| `halogen:install` | `panel_boots.rs` | [Panel boot](smoke-tests.md#check-that-the-panel-boots) |
| `make:halogen-resource --generate` | `<records>_resource.rs` | [Smoke test](smoke-tests.md) and [schema snapshot](authorization.md#keep-each-roles-view-in-a-snapshot) |
| `make:halogen-action` | `<action>_action.rs` | Record, bulk (`--bulk`) or page (`--page`) action |
| `make:halogen-page` | `<page>_page.rs` | Page visit and, with `--form`, submission |
| `make:halogen-plugin` | `<plugin>_plugin.rs` | [Plugin contract](extensions.md#check-a-plugin) |

## Put each test where its feature lives

Keep the order list, shipping action and related policy tests together in `tests/orders.rs`. Share repeated session setup across modules. For a custom component, check the page that supplies its props and exercise the controls in a browser.

## See also

- **Explanation** [Types, boot checks and request checks](../../getting-started/how-it-works.md#type-safety)
- **Testing** [Smoke-test every resource](smoke-tests.md)
- **Reference** [Testing helpers and assertions](reference.md)
