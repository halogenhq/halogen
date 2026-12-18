# halogen-media-library

The Media library plugin of [Halogen](https://github.com/halogenhq/halogen) panels.

## Installation

Add the crate to your application:

```shell
cargo add halogen-media-library
```

Then add the plugin to the panel, in `src/admin/mod.rs`:

```rust
Panel::new(AdminPolicy::view_panel)
    .plugin::<halogen_media_library::MediaLibrary>()
```

The panel brings the plugin's service provider, `MediaLibraryServiceProvider`, so the application lists no provider of it.

## Configuration

Each field of `MediaLibraryConfig` reads the environment variable that its `#[env(..)]` names, such as `MEDIA_LIBRARY_ENABLED`.

## Migrations

The plugin's tables come from its migrations in `database/migrations`, which the plugin registers, so the application's `migrate` creates them with its own, in the order of their names. They run on the application's engine, whichever it is, and its CI runs the tests on SQLite, PostgreSQL, MySQL and MariaDB.

## Compatibility

| halogen | halogen-media-library |
|---|---|
| 0.4 | 0.1 |

The `compatibility` workflow runs the [plugin directory](https://github.com/halogenhq/plugins)'s check on each of these Halogen releases.

## Development

`dist` and `resources/js` are copies of what `ui` builds. The tests run on SQLite, or on the database that `DATABASE_URL` names:

```shell
cd rust
cargo clippy --all-targets --features database-sqlite -- -D warnings
cargo test
DATABASE_URL=postgres://127.0.0.1/example cargo test
DATABASE_URL=mysql://root@127.0.0.1/example cargo test
DATABASE_URL=mariadb://root@127.0.0.1/example cargo test
```

halogen enables laravel-rust's `database` feature, which compiles only beside a driver, and leaves the driver to the application. The tests take SQLite's, PostgreSQL's and MySQL's, which serves MariaDB too, from the dev-dependencies, and a check of the crate alone takes SQLite's through the `database-sqlite` feature, as its workflows and docs.rs do.

crates.io trusts the `release` workflow once it has the crate, so publish the first version by hand with an API token, before its tag. Then name the repository, `release.yml` and the `release` environment as the crate's trusted publisher.

## License

Licensed under the [MIT license](LICENSE).
