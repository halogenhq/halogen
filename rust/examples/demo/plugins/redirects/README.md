# halogen-redirects

The Redirects plugin of [Halogen](https://github.com/halogenhq/halogen) panels: a renamed post keeps its old link. A post's link follows its title, so each rename moves the post, and the plugin keeps the old link as a redirect to the new one, which the website answers with. Editors manage the redirects, add their own and check where a reader's link leads.

It is The Forge's plugin, a crate of its workspace that shows how a plugin crate with models of its own is laid out. A plugin that `make:halogen-plugin --crate` writes is a repository, which holds such a crate in `rust/` and its frontend in `ui/`. This one is a part of Halogen's repository, so [`examples/forge/plugins/redirects`](../../../../../examples/forge/plugins/redirects) holds the frontend that its three languages share, and it carries Halogen's version. Halogen's release publishes only the crates that Halogen ships, so it is `publish = false`.

## What it adds

- The `Redirect` resource, with its model, its migration, its policy and a column of the post that each kept link belongs to, by the post's key.
- The Check a link page, which tells where a link leads, pasted whole or as its path.
- A link to the website's Search Console property, for the editors.
- A banner under the heading of a post's edit page, which tells the writer that a rename breaks no link and lists the old links that still lead to that post.
- The editors' notice at the end of the sidebar's navigation of the redirects that lead nowhere, with their list as a CSV file at `GET {panel}/redirects/broken-links`.
- The listeners that keep a renamed post's old link and refuse a new post a link that leads elsewhere, in the save's transaction.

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

Then add the plugin to the panel. `cluster::<C>()` files the redirects and Check a link in one of the application's clusters, under its path and in its sub-navigation, and the link to Search Console under the cluster's sidebar group:

```rust
Panel::new(AdminPolicy::view_panel)
    .resource::<PostResource>()
    .plugin_with(Redirects::<PostResource>::default().cluster::<WebsiteCluster>())
```

`navigation_group(Desk::Administration)` files all three under a sidebar group instead. Without either, they lead the sidebar.

The plugin ships a `ServiceProvider` with its settings, its migration and its listeners, and the panel adds it, so the application lists its panels alone. The `redirects` table runs on the application's database, whichever of PostgreSQL, MySQL, MariaDB and SQLite it is: the crate names no driver, and the application's driver feature completes the one that its models need.

## Constrain the posts' keys

A kept link holds its post's key in `post_id`, which the plugin's migration leaves without a foreign key, since the plugin doesn't know the application's posts table. Add the foreign key in a migration of the application's, which sorts after the plugin's, so that the database removes a deleted post's kept links and leaves the editors' own redirects:

```rust
use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("redirects", |table| {
            table
                .foreign(["post_id"])
                .references("posts", ["id"])
                .cascade_on_delete();
        })
        .await
}
```

Then run the migrations:

```shell
cargo run -- migrate
```

## Configuration

| Variable | Default | What it sets |
|---|---|---|
| `REDIRECTS_POST_PATH` | `/posts/` | Where the website serves a post, before its slug. The boot refuses a path that doesn't end before a slug, or one under the panel's own path |
| `REDIRECTS_SEARCH_CONSOLE_PROPERTY` | `https://theforge.example/` | The website's Search Console property, which the editors' link opens |

## Compatibility

| halogen | halogen-redirects |
|---|---|
| 0.5 | 0.5 |

## Development

The crate builds beside a database driver, which an application chooses: laravel-rust's `database` feature needs one to compile. The tests' dev-dependencies enable SQLite's, PostgreSQL's and MySQL's, which serves MariaDB too, docs.rs builds with `laravel-rust/database-sqlite`, and a lone build names one:

```shell
cargo clippy -p halogen-redirects --all-targets --features laravel-rust/database-sqlite -- -D warnings
cargo package -p halogen-redirects --list --allow-dirty
```

The tests in `tests/plugin.rs` run on an in-memory SQLite database, or on the database that `DATABASE_URL` names. CI runs them on all four engines:

```shell
cargo test -p halogen-redirects
DATABASE_URL=postgres://127.0.0.1/redirects cargo test -p halogen-redirects
DATABASE_URL=mysql://root:password@127.0.0.1:3306/redirects cargo test -p halogen-redirects
DATABASE_URL=mariadb://root:password@127.0.0.1:3306/redirects cargo test -p halogen-redirects
```

The migration gives the paths the `utf8mb4_bin` collation on MySQL and MariaDB, whose default collations ignore case and accents, so `/Rust` and `/rust` stay two links on every engine. The tests' fixture migrations in `tests/migrations` create a posts table and add the foreign key above, as an application does.

The tests sign in users of their own, `Staff`, an editor, a viewer and a writer, for whom the tests implement `RedirectsUser` as an application does for its `User`. `assert_plugin_conforms_in` among them checks the banner's props against `resources/js/halogen/redirects-notice.schema.json`, which the plugin's `MANIFEST_DIR` points an application's conformance test to as well.

`dist`, `lang/vi.json` and the props' schemas in `resources/js/halogen` are copies of `examples/forge/plugins/redirects`. Change them there. Tailwind compiles the stylesheet, `@halogenhq/conformance` checks the custom elements against the element contract, and the last command writes every language's copies:

```shell
npm run build --workspace halogen-redirects
npm test --workspace halogen-redirects
node scripts/copies.mjs copy examples/forge/plugins/redirects
```

## License

Licensed under either of the [Apache License, Version 2.0](LICENSE-APACHE) or the [MIT license](LICENSE-MIT), at your option.
