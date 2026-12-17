# halogen-health

The application's health checks on a page of a [Halogen](https://github.com/halogenhq/halogen) panel, over Spatie's [laravel-health](https://spatie.be/docs/laravel-health-rust). Each check has a card with its last result, a table keeps the runs before it, and **Run checks** runs them again. The sidebar counts the checks that need attention, and so does a card on the home dashboard.

## Installation

The crate has no release yet, so add it to your application from its repository:

```shell
cargo add halogen-health --git https://github.com/halogenhq/halogen-health
```

Say who sees the results, which name your services and may quote their errors:

```rust
impl halogen_health::HealthUser for User {
    fn can_view_health(&self) -> bool {
        self.is_admin()
    }
}
```

Whoever sees the results also runs the checks, unless you implement `can_run_health_checks`.

Then add the plugin to the panel with your checks, in `src/admin/mod.rs`:

```rust
use halogen_health::Health;
use halogen_health::spatie_health::Check;
use halogen_health::spatie_health::checks::{DebugModeCheck, UsedDiskSpaceCheck};

Panel::new(AdminPolicy::view_panel).plugin_with(
    Health::new(|health| {
        health.checks([
            DebugModeCheck::new().registered(),
            UsedDiskSpaceCheck::new().registered().label("Disk space"),
        ])?;
        Ok(())
    })
    .navigation_group("Administration"),
)
```

The panel brings laravel-health's service provider, with its commands and its `health_history` table, so your application lists no provider of it. Run `laravel migrate` to create the table.

## Schedule the checks

The page shows what the last run found. Schedule the runs in your application:

```rust
.with_schedule(|schedule, _| halogen_health::spatie_health::integration::register_schedule(schedule))
```

This runs `health:check` each minute, with the heartbeats that the queue's and the schedule's checks read.

## Configuration

laravel-health reads its settings from the environment, such as `HEALTH_NOTIFICATIONS_ENABLED` and `HEALTH_TO_ADDRESS`, and its [documentation](https://spatie.be/docs/laravel-health-rust) lists them with the checks. A run from the panel sends the same notifications as a scheduled one.

The table of runs reads `health_history`, which keeps five days. An application that configures a store of its own has an empty table, and its cards still show the last results.

`Health::cluster::<C>()` files the page in a cluster instead of a sidebar group. A home dashboard leaves the card out with `widgets.without::<HealthSummary<User>>()`.

## Compatibility

| halogen | halogen-health |
|---|---|
| 0.4, from 0.4.1 | 0.1 |

The `compatibility` workflow runs the [plugin directory](https://github.com/halogenhq/plugins)'s check on each of these Halogen releases.

## Development

The tests run on SQLite, or on the database that `DATABASE_URL` names:

```shell
cd rust
cargo clippy --all-targets --features database-sqlite -- -D warnings
cargo test
DATABASE_URL=postgres://127.0.0.1/health cargo test
DATABASE_URL=mysql://root@127.0.0.1/health cargo test
DATABASE_URL=mariadb://root@127.0.0.1/health cargo test
```

halogen enables laravel-rust's `database` feature, which compiles only beside a driver, and leaves the driver to the application. The tests take SQLite's, PostgreSQL's and MySQL's, which serves MariaDB too, from the dev-dependencies, and a check of the crate alone takes SQLite's through the `database-sqlite` feature, as its workflows and docs.rs do.

crates.io trusts the `release` workflow once it has the crate, so publish the first version by hand with an API token, before its tag. Then name the repository, `release.yml` and the `release` environment as the crate's trusted publisher.

## License

Licensed under the [MIT license](LICENSE).
