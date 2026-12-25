# halogen-redirects

A [Halogen](https://github.com/halogenhq/halogen) plugin that keeps a renamed post's old link. A post's link follows its title, so the plugin saves the old link as a redirect to the new one when the title changes. Your website calls `halogen_redirects::answer` where it has no page, and the plugin gives it the redirect to answer with.

This is [The Forge](../../README.md)'s own plugin, and an example of a plugin crate with a model. It isn't on crates.io. To write yours, see [Building a plugin](../../../../../docs/plugins/build-a-plugin.md).

## What it adds

- A **Redirects** resource with its model, migration and policy. Each kept link holds the key of its post.
- **Check a link**, a page that tells you where a link leads. Paste the whole link or its path.
- A link to the website's Search Console property, for the editors.
- A banner on a post's edit page. It tells the writer that a rename breaks no link, and lists the old links that still lead to the post.
- A notice at the end of the sidebar, for the editors, with the number of redirects that lead nowhere. It downloads their list as a CSV file from `GET {panel}/redirects/broken-links`.
- Listeners that run in the transaction of the save. They keep a renamed post's old link, and refuse a new post whose link already leads elsewhere.

The custom elements are plain ES modules in `dist`, which the crate embeds. Every renderer hosts them, and your application builds nothing.

## Installation

The Forge takes the crate from its path:

```toml
[dependencies]
halogen-redirects = { path = "plugins/redirects" }
```

Say who keeps the links, and which resource holds the posts:

```rust
use std::collections::HashMap;

use halogen_redirects::{PostLinks, RedirectsUser};
use laravel::db::{self, col};
use laravel::str::Str;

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

    async fn link_ending(id: i64, title: &str) -> laravel::Result<String> {
        let publication: Option<String> = db::table("posts")
            .join("publications", col("publications.id").eq(col("posts.publication_id")))
            .filter(col("posts.id").eq(id))
            .value("publications.slug")
            .await?;
        Ok(format!("{}/{}", publication.unwrap_or_default(), title.slug()))
    }

    async fn link_endings() -> laravel::Result<Vec<String>> {
        let posts = db::table("posts")
            .join("publications", col("publications.id").eq(col("posts.publication_id")))
            .select(["publications.slug as publication", "posts.slug as slug"])
            .get::<(String, String)>()
            .await?;
        Ok(posts
            .into_iter()
            .map(|(publication, slug)| format!("{publication}/{slug}"))
            .collect())
    }

    async fn titles(ids: Vec<i64>) -> laravel::Result<HashMap<i64, String>> {
        let titles = db::table("posts")
            .select(["id", "title"])
            .filter(col("id").is_in(ids))
            .get::<(i64, String)>()
            .await?;
        Ok(titles.into_iter().collect())
    }
}
```

`link_ending` says what follows the post path in a post's link. The Forge serves a post at `/read/forge/a-headline`, so the ending holds the publication's slug too. `link_endings` lists the endings of all posts, which tells the plugin which redirects lead nowhere.

Then add the plugin to the panel:

```rust
Panel::new(AdminPolicy::view_panel)
    .resource::<PostResource>()
    .plugin_with(Redirects::<PostResource>::default().cluster::<WebsiteCluster>())
```

`cluster::<C>()` puts the redirects and **Check a link** in one of your clusters, and the Search Console link in that cluster's sidebar group. `navigation_group(Desk::Administration)` puts all three in a sidebar group. Without either, they come first in the sidebar.

The panel adds the plugin's `ServiceProvider`, with its settings, migration and listeners. The `redirects` table lives in your application's database, on PostgreSQL, MySQL, MariaDB or SQLite.

## Answer the old links

Call `answer` from your fallback route, and from the page of a post when no post is there to show:

```rust
pub async fn missing(request: Request) -> laravel::Result<Response> {
    let uri = request.uri();
    halogen_redirects::answer(uri.path(), uri.query())
        .await?
        .ok_or_else(|| laravel::abort(404))
}
```

```rust
route.get("/read/{publication}/{slug}", posts::show);
route.fallback(posts::missing);
```

- The redirect answers with its own status: 301, 302 or 308.
- The reader's query string goes along. If the redirect's address has a query string, the reader's comes after it.
- The plugin finds an old link with or without its trailing slash, and however its letters are encoded.
- A page of your website wins, since you ask the plugin only where you have none.
- A redirect that leads to itself, in a circle or to another website isn't followed.
- The panel answers its own addresses, and never with a redirect of the plugin.

## Constrain the posts' keys

The plugin doesn't know your posts table, so its migration leaves `post_id` without a foreign key. Add the key in a migration of your own that sorts after the plugin's. The database then removes a deleted post's kept links and leaves the redirects that the editors wrote:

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
| `REDIRECTS_POST_PATH` | `/read/` | Where your website serves a post, before its ending. The application doesn't boot with a path that doesn't start and end with a slash, or with one under the panel's own path |
| `REDIRECTS_SEARCH_CONSOLE_PROPERTY` | `https://theforge.example/` | The Search Console property that the editors' link opens |

## Development

The crate names no database driver, since the application chooses one. The tests enable all of them. To build the crate alone, name one, as docs.rs does:

```shell
cargo clippy -p halogen-redirects --all-targets --features laravel-rust/database-sqlite -- -D warnings
cargo package -p halogen-redirects --list --allow-dirty
```

The tests run on SQLite in memory, or on the database that `DATABASE_URL` names. CI runs them on all four engines:

```shell
cargo test -p halogen-redirects
DATABASE_URL=postgres://127.0.0.1/redirects cargo test -p halogen-redirects
DATABASE_URL=mysql://root:password@127.0.0.1:3306/redirects cargo test -p halogen-redirects
DATABASE_URL=mariadb://root:password@127.0.0.1:3306/redirects cargo test -p halogen-redirects
```

- `tests/migrations` creates a posts table and adds the foreign key above, as your application does.
- The tests sign in users of their own, `Staff`, who are an editor, a viewer and a writer.
- `assert_plugin_conforms_in` checks the banner's props against `resources/js/halogen/redirects-notice.schema.json`. An application's conformance test finds the schemas through the plugin's `MANIFEST_DIR`.
- On MySQL and MariaDB the migration gives the paths the `utf8mb4_bin` collation, so `/Rust` and `/rust` are two links on every engine.

`dist`, `lang/vi.json` and the props' schemas in `resources/js/halogen` are copies of [`examples/forge/plugins/redirects`](../../../../../examples/forge/plugins/redirects). Change them there, then build the stylesheet, check the elements and write the copies, at the repository's root:

```shell
npm run build --workspace halogen-redirects
npm test --workspace halogen-redirects
node scripts/copies.mjs copy examples/forge/plugins/redirects
```

## License

Licensed under either of the [Apache License, Version 2.0](LICENSE-APACHE) or the [MIT license](LICENSE-MIT), at your option.
