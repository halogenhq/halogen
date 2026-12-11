# halogen-redirects

The Redirects plugin of [Halogen](https://github.com/halogenhq/halogen) panels: a renamed post keeps its old link. A post's link follows its title, so each rename moves the post, and the plugin keeps the old link as a redirect to the new one, which the website answers with. Editors manage the redirects, add their own and check where a reader's link leads.

It is The Forge's plugin, the crate of the demo's workspace that shows how a plugin crate is laid out: `make:halogen-plugin --crate` writes the same layout. Halogen's release publishes only the crates that Halogen ships, so this one is `publish = false`, and everything else about it is ready to publish.

## What it adds

- The `Redirect` resource, with its model, its migration, its policy and a column of the post that each kept link belongs to.
- The Check a link page, which tells where a link leads, pasted whole or as its path.
- A link to the website's Search Console property, for the editors.
- A banner under the heading of a post's edit page, which tells the writer that a rename breaks no link and lists the old links that still lead to that post.
- The editors' notice at the end of the sidebar's navigation of the redirects that lead nowhere, with their list as a CSV file at `GET {panel}/redirects/broken-links`.
- The listeners that keep a renamed post's old link, refuse a new post a link that leads elsewhere and forget a deleted post's links, in the save's transaction.

Its custom elements are plain ES modules in `dist/`, which every renderer hosts, and the crate embeds them, so an application builds nothing.

## Installation

Add the crate:

```shell
cargo add halogen-redirects
```

Say who keeps the links, and which resource holds the posts:

```rust
use halogen_redirects::{PostLinks, RedirectsUser};

impl RedirectsUser for User {
    fn can_keep_links(&self) -> bool {
        self.role.can_edit()
    }

    fn can_read_links(&self) -> bool {
        self.role.can_edit() || self.role == Role::Viewer
    }
}

impl PostLinks for PostResource {
    const TITLE_FIELD: &'static str = "title";

    async fn slugs() -> laravel::Result<Vec<String>> {
        Post::query().pluck(Post::slug).await
    }
}
```

Then add the plugin to the panel, and run the migration:

```rust
Panel::new(AdminPolicy::view_panel)
    .resource::<PostResource>()
    .plugin_with(Redirects::<PostResource>::default().navigation_group(&Desk::Administration))
```

```shell
cargo run -- migrate
```

The panel adds the plugin's migration and listeners to the application, so the application registers no provider of the plugin's. The `redirects` table runs on the application's database, whichever of PostgreSQL, MySQL, MariaDB and SQLite it is: the crate names no driver, and the application's driver feature completes the one that its models need.

## Configuration

| Variable | Default | What it sets |
|---|---|---|
| `REDIRECTS_POST_PATH` | `/posts/` | Where the website serves a post, before its slug. The boot refuses a path that doesn't end before a slug, or one under the panel's own path |
| `REDIRECTS_SEARCH_CONSOLE_PROPERTY` | `https://theforge.example/` | The website's Search Console property, which the editors' link opens |

## Compatibility

| halogen | halogen-redirects |
|---|---|
| 0.2 | 0.1 |

## Development

The crate builds beside a database driver, which an application chooses: laravel-rust's `database` feature needs one to compile. The tests' dev-dependencies enable SQLite's, PostgreSQL's and MySQL's, which serves MariaDB too, docs.rs builds with `laravel-rust/database-sqlite`, and a lone build names one:

```shell
cargo clippy -p halogen-redirects --all-targets --features laravel-rust/database-sqlite -- -D warnings
cargo package -p halogen-redirects --list --allow-dirty
```

The tests run on an in-memory SQLite database, or on the database that `DATABASE_URL` names. CI runs them on all four engines:

```shell
cargo test -p halogen-redirects
DATABASE_URL=postgres://127.0.0.1/redirects cargo test -p halogen-redirects
DATABASE_URL=mysql://root:password@127.0.0.1:3306/redirects cargo test -p halogen-redirects
DATABASE_URL=mariadb://root:password@127.0.0.1:3306/redirects cargo test -p halogen-redirects
```

The migration gives the paths the `utf8mb4_bin` collation on MySQL and MariaDB, whose default collations ignore case and accents, so `/Rust` and `/rust` stay two links on every engine.

The tests sit in the library rather than in `tests/`, since they implement the plugin's `RedirectsUser` for Halogen's `FixtureUser`, which only the crate of the trait may do. `assert_plugin_conforms_in` among them checks the banner's props against `resources/js/halogen/redirects-notice.schema.json`, which the plugin's `MANIFEST_DIR` points an application's conformance test to as well.

The stylesheet compiles with Tailwind, and the custom elements are checked against the element contract with `@halogenhq/conformance`:

```shell
npm run build --workspace halogen-redirects
npm test --workspace halogen-redirects
```

## License

Licensed under either of the [Apache License, Version 2.0](LICENSE-APACHE) or the [MIT license](LICENSE-MIT), at your option.
