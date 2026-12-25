# redirects

A [Halogen](https://github.com/halogenhq/halogen) plugin that keeps a renamed post's old link. A post's link follows its title, so the plugin saves the old link as a redirect to the new one when the title changes. Your website calls `redirects.Answer` where it has no page, and the plugin gives it the redirect to answer with.

This is [The Forge](../../README.md)'s own plugin, and an example of a plugin module with a model. It isn't published: The Forge's `go.mod` replaces its path with this directory. It has the ID, schema version, settings and components of [the Rust crate](../../../../../rust/examples/demo/plugins/redirects/README.md). To write yours, see [Building a plugin](../../../../../docs/plugins/build-a-plugin.md).

## What it adds

- A **Redirects** resource with its model, migration and policy. Each kept link holds the key of its post.
- **Check a link**, a page that tells you where a link leads. Paste the whole link or its path.
- A link to the website's Search Console property, for the editors.
- A banner on a post's edit page. It tells the writer that a rename breaks no link, and lists the old links that still lead to the post.
- A notice at the end of the sidebar, for the editors, with the number of redirects that lead nowhere. It downloads their list as a CSV file from `GET {panel}/redirects/broken-links`.
- Listeners that run in the transaction of the save. They keep a renamed post's old link, and refuse a new post whose link already leads elsewhere.

The custom elements are plain ES modules in `dist`, which the module embeds. Every renderer hosts them, and your application builds nothing and needs no Node.

## Installation

Say who keeps the links, with two methods on your user:

```go
func (u User) CanKeepLinks() bool { return u.Role.CanEdit() }

func (u User) CanReadLinks() bool { return u.Role.CanEdit() || u.Role == RoleViewer }
```

Say which field a post's link follows, how the link ends, and which links your website serves:

```go
type postLinks struct{}

func (postLinks) TitleField() string { return "title" }

func (postLinks) LinkEnding(ctx context.Context, id int64, title string) (string, error) {
	publication, err := db.Table("posts").Join("publications", "publications.id", "=", "posts.publication_id").
		WhereEq("posts.id", id).Value[string](ctx, "publications.slug")

	return publication + "/" + models.Slug(title), err
}

func (postLinks) LinkEndings(ctx context.Context) ([]string, error) {
	posts, err := db.Table("posts").Join("publications", "publications.id", "=", "posts.publication_id").
		Select("publications.slug as publication", "posts.slug as slug").Get[struct{ Publication, Slug string }](ctx)
	endings := make([]string, len(posts))
	for i, post := range posts {
		endings[i] = post.Publication + "/" + post.Slug
	}

	return endings, err
}

func (postLinks) Titles(ctx context.Context, ids []int64) (map[int64]string, error) {
	posts, err := db.Table("posts").Select("id", "title").WhereIn("id", ids).Get[struct {
		ID    int64
		Title string
	}](ctx)
	if err != nil {
		return nil, err
	}
	titles := make(map[int64]string, len(posts))
	for _, post := range posts {
		titles[post.ID] = post.Title
	}

	return titles, nil
}
```

`LinkEnding` says what follows the post path in a post's link. The Forge serves a post at `/read/forge/a-headline`, so the ending holds the publication's slug too. Slug the title as your application does, so that a kept link is the one that the website serves: `str.Slug` splits a word where Laravel's `Str::slug` drops the character (LG14). `LinkEndings` lists the endings of all posts, which tells the plugin which redirects lead nowhere.

Then add the plugin to the panel, over the resource of the posts as the panel registers it:

```go
posts := Posts()
halogen.NewPanel("admin", policies.ViewPanel).
	DatabaseTransactions().
	Resources(posts).
	Plugins(redirects.New[models.User](posts, postLinks{}).Cluster(Website))
```

`Cluster` puts the redirects and **Check a link** in one of your clusters, and the Search Console link in that cluster's sidebar group. `NavigationGroup("Administration")` puts all three in a sidebar group. Without either, they come first in the sidebar.

The panel installs the plugin's settings, migration and listeners, once for the application however many of its panels add the plugin.

A listener answers 409 to a title whose link is another post's old link or an editor's redirect. The save is rolled back if the panel's writes run in a transaction, as `DatabaseTransactions` makes them.

The `redirects` table lives in your application's database, on PostgreSQL, MySQL, MariaDB or SQLite. The module imports no driver. Your application lists its own in `laravel.Options.Drivers`.

## Answer the old links

Call `Answer` from your fallback route, and from the page of a post when no post is there to show:

```go
func Missing(r *web.Request) *web.Response {
	redirect, err := redirects.Answer(r)
	if err != nil {
		return web.Fail(err)
	}
	if redirect == nil {
		return web.Abort(http.StatusNotFound)
	}

	return redirect
}
```

```go
route.Get("/read/{publication}/{post:slug}", posts.Show).Name("posts.show")
route.Fallback(posts.Missing)
```

- The redirect answers with its own status: 301, 302 or 308.
- The reader's query string goes along. If the redirect's address has a query string, the reader's comes after it.
- The plugin finds an old link with or without its trailing slash, and however its letters are encoded.
- A page of your website wins, since you ask the plugin only where you have none.
- A redirect that leads to itself, in a circle or to another website isn't followed.
- The panel answers its own addresses, and never with a redirect of the plugin.

## Constrain the posts' keys

The plugin doesn't know your posts table, so its migration leaves `post_id` without a foreign key. Add the key in a migration of your own that sorts after the plugin's. The database then removes a deleted post's kept links and leaves the redirects that the editors wrote:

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
| `REDIRECTS_POST_PATH` | `/read/` | Where your website serves a post, before its ending. The application doesn't start with a path that doesn't start and end with a slash, or with one under the panel's own path |
| `REDIRECTS_SEARCH_CONSOLE_PROPERTY` | `https://theforge.example/` | The Search Console property that the editors' link opens |

The plugin reads them when it installs. Your code reads them with `laravel.ServicesOf[*redirects.Config]`. If two panels add the plugin, they share the settings of the first, and only its path is checked.

## Development

The tests run on SQLite in memory, or on the PostgreSQL, MySQL or MariaDB database that `DATABASE_URL` names:

```shell
go vet ./...
go test ./...
DATABASE_URL=postgres://127.0.0.1/redirects go test ./...
DATABASE_URL=mysql://root:password@127.0.0.1:3306/redirects go test ./...
```

- The fixtures create a posts table and add the foreign key above, as your application does.
- `halogentest.AssertPluginConforms` checks the props of the banner and the notice against `resources/js/halogen`.
- On MySQL and MariaDB the migration gives the paths the `utf8mb4_bin` collation, so `/Rust` and `/rust` are two links on every engine.

`dist`, `lang/vi.json` and the props' schemas in `resources/js/halogen` are copies of [`examples/forge/plugins/redirects`](../../../../../examples/forge/plugins/redirects). Change them there, then run `npm run build --workspace halogen-redirects` and `node scripts/copies.mjs copy examples/forge/plugins/redirects` at the repository's root.

## License

Licensed under either of the [Apache License, Version 2.0](LICENSE-APACHE) or the [MIT license](LICENSE-MIT), at your option.
