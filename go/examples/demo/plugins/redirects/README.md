# redirects

The Redirects plugin of [Halogen](https://github.com/halogenhq/halogen) panels, for Laravel for Go: a renamed post keeps its old link. A post's link follows its title, so each rename moves the post, and the plugin keeps the old link as a redirect to the new one, which the website answers with. Editors manage the redirects, add their own and check where a reader's link leads.

It is The Forge's plugin, the Go half of the Rust crate `halogen-redirects` in `rust/examples/demo/plugins/redirects`, with the same ID, schema version, settings, components and wire. It shows how a plugin module with a model of its own is laid out. A plugin that `make:halogen-plugin --module` writes is a repository, which holds such a module in `go/` and its frontend in `ui/`. Halogen's release tags only the modules that Halogen ships, so this one is never published, and its module path is a local one that The Forge's `go.mod` replaces with this directory.

## What it adds

- The `Redirect` resource, with its model, its migration, its policy and a column of the post that each kept link belongs to, by the post's key.
- The Check a link page, which tells where a link leads, pasted whole or as its path.
- A link to the website's Search Console property, for the editors.
- A banner under the heading of a post's edit page, which tells the writer that a rename breaks no link and lists the old links that still lead to that post.
- The editors' notice at the end of the sidebar's navigation of the redirects that lead nowhere, with their list as a CSV file at `GET {panel}/redirects/broken-links`.
- The listeners that keep a renamed post's old link and refuse a new post a link that leads elsewhere, in the save's transaction.

Its custom elements are plain ES modules in `dist/`, which every renderer hosts. They are built once, in the Rust crate, and this module embeds a copy of them, so an application builds nothing and needs no Node. The Forge's tests check that the copy and the props' schemas in `resources/js/halogen` equal the crate's.

## Installation

Say who keeps the links, with two methods on the application's user:

```go
func (u User) CanKeepLinks() bool { return u.Role.CanEdit() }

func (u User) CanReadLinks() bool { return u.Role.CanEdit() || u.Role == RoleViewer }
```

Say which field a post's link follows, how the website slugs a title and which posts it serves:

```go
type postLinks struct{}

func (postLinks) TitleField() string { return "title" }

func (postLinks) Slug(title string) string { return models.Slug(title) }

func (postLinks) Slugs(ctx context.Context) ([]string, error) {
	return model.Query[models.Post]().Pluck[string](ctx, "slug")
}
```

The plugin takes the application's slug rule rather than `str.Slug`, which splits a word where Laravel's `Str::slug` drops the character (LG14 in Halogen's roadmap), so a kept link is the one that the website serves.

Then add the plugin to the panel, over the resource of the posts as the panel registers it. The panel takes its access ability as the policy's function, `policies.ViewPanel`. `Cluster` files the redirects and Check a link in one of the application's clusters, under its path and in its sub-navigation, and the link to Search Console under the cluster's sidebar group:

```go
posts := Posts()
halogen.NewPanel("admin", policies.ViewPanel).
	DatabaseTransactions().
	Resources(posts).
	Plugins(redirects.New[models.User](posts, postLinks{}).Cluster(Website))
```

`NavigationGroup("Administration")` files all three under a sidebar group instead. Without either, they lead the sidebar.

The panel installs the plugin's migration, its settings and its listeners in the application, once whichever of its panels add the plugin. A listener refuses a title whose link is another post's old link or an editor's redirect with a 409, which rolls the save back when the panel's writes run in a transaction, as `DatabaseTransactions` makes them. The `redirects` table runs on the application's database, whichever of PostgreSQL, MySQL, MariaDB and SQLite it is: the module imports no driver, and the application lists its own in `laravel.Options.Drivers`.

## Constrain the posts' keys

A kept link holds its post's key in `post_id`, which the plugin's migration leaves without a foreign key, since the plugin doesn't know the application's posts table. Add the foreign key in a migration of the application's, which sorts after the plugin's, so that the database removes a deleted post's kept links and leaves the editors' own redirects:

```go
{Name: "2026_12_12_090000_constrain_redirects_to_posts", Run: func(ctx context.Context) error {
	return schema.Alter(ctx, "redirects", func(table *schema.Blueprint) {
		table.Foreign("post_id").References("posts", "id").CascadeOnDelete()
	})
}},
```

Then run the migrations:

```shell
laravel migrate
```

## Configuration

| Variable | Default | What it sets |
|---|---|---|
| `REDIRECTS_POST_PATH` | `/posts/` | Where the website serves a post, before its slug. The application doesn't start with a path that doesn't end before a slug, or with one under the panel's own path |
| `REDIRECTS_SEARCH_CONSOLE_PROPERTY` | `https://theforge.example/` | The website's Search Console property, which the editors' link opens |

The plugin reads them as it installs, and its pages, its listeners and its notices read them with `laravel.ServicesOf[*redirects.Config]`. The check against the panel's path runs for the panel whose plugin installed: a second panel that adds the plugin with a value of its own shares the first one's settings, and its path isn't checked.

## Development

The tests run on an in-memory SQLite database, or on the PostgreSQL, MySQL or MariaDB database that `DATABASE_URL` names:

```shell
go vet ./...
go test ./...
DATABASE_URL=postgres://127.0.0.1/redirects go test ./...
DATABASE_URL=mysql://root:password@127.0.0.1:3306/redirects go test ./...
```

The migration gives the paths the `utf8mb4_bin` collation on MySQL and MariaDB, whose default collations ignore case and accents, so `/Rust` and `/rust` stay two links on every engine. The tests' fixtures create a posts table and add the foreign key above, as an application does, and `halogentest.AssertPluginConforms` checks the banner's and the notice's props against `resources/js/halogen`.

The stylesheet and the custom elements are the Rust crate's: change them there, run its `npm run build`, and copy `dist/` and the `*.schema.json` files of `resources/js/halogen` here.

## License

Licensed under either of the [Apache License, Version 2.0](LICENSE-APACHE) or the [MIT license](LICENSE-MIT), at your option.
