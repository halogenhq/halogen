# halogen-settings

Typed groups of settings for a [Halogen](https://github.com/halogenhq/halogen) panel's settings page and your application's own code, in one table behind the application's cache, with their secrets encrypted.

## Installation

The crate has no release yet, so add it to your application from its repository:

```shell
cargo add halogen-settings --git https://github.com/halogenhq/halogen-settings
```

Add the plugin to the panel, in `src/admin/mod.rs`. It brings the `halogen_settings` table's migration, which `migrate` runs with yours:

```rust
use halogen_settings::SettingsPlugin;

Panel::new(AdminPolicy::view_panel).plugin::<SettingsPlugin>()
```

## A group

A group is a struct of yours that derives `halogen::Input`, with its defaults in `Default`:

```rust
use halogen::form::Secret;
use halogen::Input;
use serde::{Deserialize, Serialize};

#[derive(Input, Serialize, Deserialize)]
pub struct PaymentSettings {
    pub provider: String,
    pub api_key: Secret,
}

impl Default for PaymentSettings {
    fn default() -> Self {
        Self { provider: "stripe".to_owned(), api_key: Secret::default() }
    }
}

impl halogen_settings::Settings for PaymentSettings {
    const GROUP: &'static str = "payments";
}
```

The group is one row, whose values are the struct's JSON. A field that the row doesn't hold takes its default, so a field that you add needs no migration. A value that the struct no longer declares stays in the row.

A `Secret` is stored encrypted with the application's key, in the table and in the cache, and decrypted with a key of `APP_PREVIOUS_KEYS` too. Your code reads it with `expose()`.

## The page

A schema page edits the group through its `Store`, and keeps its own policy, form and actions:

```rust
use halogen::form::{Form, TextInput};
use halogen_settings::Store;

#[halogen::page(policy = AdminPolicy::view_settings, store = Store<PaymentSettings>)]
impl halogen::Page for PaymentsPage {
    fn components(form: Form<PaymentSettings>) -> Form<PaymentSettings> {
        form.components((TextInput::new(PaymentSettings::provider), TextInput::new(PaymentSettings::api_key)))
    }

    async fn authorize_submit(user: &User) -> laravel::Result<Access> {
        Ok(AdminPolicy::update_settings(user))
    }
}
```

The page never sends the key to the browser, and a blank input keeps it. Each save is checked against the group's revision, read with its row locked, so a save that another overtook writes nothing, and the form merges the other save's values with the user's. The activity log records each save, with the key masked.

Under a panel with tenants, `TenantStore<PaymentSettings, Team>` gives each tenant a group of its own, which starts from the struct's defaults.

## In your code

```rust
use halogen_settings::Settings;

let payments = PaymentSettings::load().await?;
let client = Gateway::new(&payments.provider, payments.api_key.expose());
```

`load_tenant(team.id)` reads a tenant's group, and `save` and `save_tenant` write one. A request reads a group from the cache once, and the database only when the cache lacks it. A save puts the group in the cache once its transaction commits.

## Tests

The tests run on SQLite, or on the database that `DATABASE_URL` names:

```shell
cargo test --features database-sqlite
```

## License

Licensed under the [MIT license](LICENSE).
