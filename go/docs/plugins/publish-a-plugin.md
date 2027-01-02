# Publishing a Plugin

Turn a plugin into a package that works in other applications, test it, release it and add it to the plugin directory.

## Introduction

A plugin inside your application only works there. To share it, put it in a Go module of its own. Such a plugin doesn't know the application that installs it, so it can't use your `User` model or your tables.

This page assumes that you know how to [build a plugin](build-a-plugin.md). It uses two examples: Maintenance banner, which shows a message above every page, and Announcements, which has a table.

## Creating the package

This command writes a complete repository under `packages/`:

```shell
laravel make:halogen-plugin MaintenanceBanner --module --element --repository https://github.com/acme/halogen-maintenance-banner
```

Replace the address with your own repository. The Go module is in `go/`, and its path ends in `/go`, and the source of the JavaScript is in `ui/`. The repository also has tests and workflows for GitHub.

You may change what the command writes:

| Option | Does |
|---|---|
| `--element` | Write a [custom element](../customization/custom-elements.md), which works with every renderer. Without it, the component is for the renderer of your panel alone. |
| `--vendor acme` | Put your name in front of the package's name. |
| `--migration` | Add a migration, for a plugin with a table. The workflow then runs the tests on SQLite, PostgreSQL, MySQL and MariaDB. |

To try the plugin in your application while you write it, [install it from this directory](index.md#install).

## Working with any application

The plugin must accept any user model. Give it a type parameter for the user.

A plugin also says which version of Halogen's schema it was built for. Write the number in `Schema` yourself, and don't read it from Halogen. The number is about your JavaScript, which stays the same when an application updates Halogen. Only a plugin without JavaScript may use `schema.VersionNumber`.

### Showing a message above every page

Maintenance banner reads its message from the environment, and shows it with a component of its own:

```go title="go/plugin.go"
import (
	"context"
	"embed"
	"io/fs"

	laravel "go.laravel.com"
	"go.laravel.com/auth"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/schema"
)

//go:embed all:dist
var dist embed.FS

// bundle is what the panel serves at /vendor/maintenance-banner/. fs.Sub
// fails only on a path that isn't valid, which this one is.
var bundle, _ = fs.Sub(dist, "dist")

// Config is what each deployment sets.
type Config struct {
	// Message is the banner's text, from MAINTENANCE_BANNER_MESSAGE. An
	// empty one hides the banner.
	Message string
}

// NoticeProps is what the MaintenanceBannerNotice element receives.
type NoticeProps struct {
	Message string `json:"message"`
}

// Plugin shows a banner above each signed-in page's heading, on the panels
// whose users are U.
type Plugin[U auth.Authenticatable] struct{}

// New returns the plugin, which a panel lists with Plugins.
func New[U auth.Authenticatable]() *Plugin[U] {
	return &Plugin[U]{}
}

// ID returns the plugin's ID, which names its vendor namespace.
func (*Plugin[U]) ID() string { return "maintenance-banner" }

// Schema returns the schema version that the bundle in dist implements.
func (*Plugin[U]) Schema() int { return 1 }

// Install reads the message, once for the application.
func (*Plugin[U]) Install(app *laravel.Registrar) error {
	app.Services(&Config{Message: app.Env().String("MAINTENANCE_BANNER_MESSAGE", "")})

	return nil
}

// Register adds the banner and the module that draws it.
func (*Plugin[U]) Register(panel *halogen.Panel[U]) {
	panel.
		RenderHooks(halogen.For[U]().NewRenderHook(schema.RenderHookContentBefore, "MaintenanceBannerNotice").
			VisibleFor(hasMessage[U]).
			PropsFunc(func(ctx context.Context, _ *U, _ halogen.HookPage) (any, error) {
				return NoticeProps{Message: laravel.ServicesOf[*Config](ctx).Message}, nil
			})).
		AssetModules(halogen.NewEmbeddedAssetModule(halogen.CustomElements{}, "maintenance-banner", bundle, "maintenance-banner.js").
			Components("MaintenanceBannerNotice").
			Stylesheets("maintenance-banner.css").
			Schema(1))
}

func hasMessage[U auth.Authenticatable]() auth.Ability[U] {
	return func(ctx context.Context, _ *U) error {
		return auth.Allow(laravel.ServicesOf[*Config](ctx).Message != "")
	}
}

```

The application sets the message in `MAINTENANCE_BANNER_MESSAGE`. If it is empty, there is no banner.

The command writes an element that shows a fixed text. Change it to show the message:

```js {title="ui/src/maintenance-banner-notice.js"}
#render() {
    if (!this.isConnected || !this.#props) return;
    const text = this.querySelector('p') ?? this.appendChild(document.createElement('p'));
    text.className = 'maintenance-banner-notice';
    text.textContent = this.#props.message;
}
```

Then describe the message in a JSON Schema:

```json {title="ui/resources/js/halogen/maintenance-banner-notice.schema.json"}
{
  "title": "MaintenanceBannerNoticeProps",
  "type": "object",
  "properties": { "message": { "type": "string" } },
  "required": ["message"],
  "additionalProperties": false
}
```

The plugin lists a stylesheet, so create it too. The application doesn't start if it is missing:

```css {title="ui/src/maintenance-banner.css"}
.maintenance-banner-notice {
    padding: calc(var(--spacing) * 4);
    background-color: var(--muted);
}
```

### Asking the user model something

Sometimes you need to know more about the user. Announcements must know who may publish, and only the application can answer that. Describe the question in an interface, and use it in your policies:

```go title="go/plugin.go"

// User is what the announcements need from the application's user.
type User interface {
	auth.Authenticatable
	// CanPublishAnnouncements reports whether the user may publish
	// announcements to the staff.
	CanPublishAnnouncements() bool
}

// Announcement is a message to the staff.
type Announcement struct {
	model.Model

	ID        int64     `json:"id"`
	Title     string    `json:"title"`
	CreatedAt time.Time `json:"created_at"`
	UpdatedAt time.Time `json:"updated_at"`
}

// ViewAny lets the whole team list the announcements.
func ViewAny[U User]() auth.Ability[U] {
	return func(context.Context, *U) error { return nil }
}

// Create lets the users who may publish add an announcement.
func Create[U User]() auth.Ability[U] {
	return func(_ context.Context, user *U) error {
		return auth.Allow((*user).CanPublishAnnouncements())
	}
}

// Update lets the users who may publish edit an announcement.
func Update[U User](*Announcement) auth.Ability[U] {
	return Create[U]()
}

// Delete lets the users who may publish delete an announcement.
func Delete[U User](*Announcement) auth.Ability[U] {
	return Create[U]()
}

// Announcements is the resource of the staff's announcements.
func Announcements[U User]() *halogen.Resource[Announcement, U] {
	return halogen.For[U]().NewResource[Announcement]().
		Policy(halogen.Policy[Announcement, U]{ViewAny: ViewAny[U], Create: Create[U], Update: Update[U], Delete: Delete[U]}).
		Form(func(a *Announcement) *form.Form {
			return form.New(form.NewTextInput(&a.Title).Required())
		}).
		Table(func(a *Announcement) *table.Table {
			return table.New(table.NewTextColumn(&a.Title).Searchable())
		})
}

// Plugin adds the announcements to the panels whose users are U.
type Plugin[U User] struct{}

// New returns the plugin, which a panel lists with Plugins.
func New[U User]() *Plugin[U] {
	return &Plugin[U]{}
}

// ID returns the plugin's ID.
func (*Plugin[U]) ID() string { return "announcements" }

// Schema returns the schema version that the plugin was written for.
func (*Plugin[U]) Schema() int { return 1 }

// Install adds the announcements' table to the application's migrations.
func (*Plugin[U]) Install(app *laravel.Registrar) error {
	app.Migrations(migrations.All...)

	return nil
}

// Register adds the resource.
func (*Plugin[U]) Register(panel *halogen.Panel[U]) {
	panel.Resources(Announcements[U]())
}

```

The application then writes the method on its own `User` model. Explain in your README what the method must return.

### Using a model of the application

A plugin may also manage a table that the application already has, such as its tags.

Go can't describe the fields of a model that you don't know, so take the finished resource as an argument of your constructor. The application writes the resource for its own model, and your plugin adds it to the panel with the rest.

## Adding tables

Put your migrations in a package of the module, and pass them to `app.Migrations` in `Install`, as the example above does:

```go title="go/migrations/migrations.go"
import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/schema"
)

// All are the plugin's migrations, in order.
var All = []db.Migration{
	{Name: "2026_12_01_090000_create_announcements_table", Run: createAnnouncementsTable},
}

func createAnnouncementsTable(ctx context.Context) error {
	return schema.Create(ctx, "announcements", func(table *schema.Blueprint) {
		table.ID()
		table.String("title")
		table.Timestamps()
	})
}

```

Don't add a foreign key to a table of the application, because you don't know its name or when it is created. The application may add the key in a migration of its own, after both tables exist:

```go title="database/migrations/migrations.go"
import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/schema"
)

// All are the application's migrations, in order.
var All = []db.Migration{
	{Name: "2026_12_12_090000_constrain_redirects_to_posts", Run: constrainRedirectsToPosts},
}

func constrainRedirectsToPosts(ctx context.Context) error {
	return schema.Alter(ctx, "redirects", func(table *schema.Blueprint) {
		table.Foreign("post_id").References("posts", "id").CascadeOnDelete()
	})
}

```

The application also chooses its database, so your tables must work on SQLite, PostgreSQL, MySQL and MariaDB. Leave the driver out of your package.

## Building the JavaScript

The packages that you need in `ui/` depend on the kind of component. For a custom element in plain JavaScript, you only need them to run its tests. If it imports a library, [set up its build](build-a-plugin.md#bundling-a-library) too:

```shell
cd ui
npm install --save-dev @halogenhq/conformance @halogenhq/core @inertiajs/core vitest @testing-library/dom axe-core jsdom
npm test
```

For a component of the panel's renderer, you need these to build it:

```sh tab="React" tab-group="renderer"
npm install --save-dev @halogenhq/react @vitejs/plugin-react vite
```

```sh tab="Svelte" tab-group="renderer"
npm install --save-dev @halogenhq/svelte @sveltejs/vite-plugin-svelte vite
```

```sh tab="Vue" tab-group="renderer"
npm install --save-dev @halogenhq/vue @vitejs/plugin-vue typescript@6 vite
```

Then copy the result into the module. If the plugin has a component to build, this command builds it first:

```shell
npm run build
```

Commit the copied files, so that an application can install the plugin without Node.

Embed the directory with `all:dist`, because Go leaves out files that start with a dot or an underscore otherwise. Also commit the JSON Schemas that the build copies to `go/resources/js/halogen`. The conformance test reads them, and fails if one is missing.

## Testing the package

The repository has a test that runs `halogentest.AssertPluginConforms` on a small application. Add tests for your own pages and routes, as [Testing Plugins & APIs](../testing/plugins-and-apis.md) shows.

Then check the module on its own, in `go/`:

```shell
go mod tidy
go vet ./...
go test ./...
```

You may develop against a version of Halogen that isn't released yet, using a `replace` line in `go.mod`. Remove it before you release, and test again with a version that everyone can install.

### Checking new releases of Halogen

The `compatibility` workflow tests your plugin with each release of Halogen that it supports, on each pull request and every week. If your component is written for one renderer, the `renderers` input names it: `react`, `vue` or `svelte`. The command fills it in for you. A custom element doesn't need it.

The workflow creates your plugin by itself. If the plugin asks the user model something, give it a user to work with:

```go title="go/plugin.go"

// CheckUser is the user whom the plugin directory's check signs in.
type CheckUser struct{ ID int64 }

// AuthIdentifier returns the user's key.
func (CheckUser) AuthIdentifier() string { return "1" }

// AuthPassword returns no password: the check signs in without one.
func (CheckUser) AuthPassword() string { return "" }

// AuthRememberToken returns no token.
func (CheckUser) AuthRememberToken() string { return "" }

// CanPublishAnnouncements lets the check's user publish.
func (CheckUser) CanPublishAnnouncements() bool { return true }

```

Then name that user in `.github/workflows/compatibility.yml`:

```yaml
plugin: announcements.New[announcements.CheckUser]
```

The workflow calls this function without arguments. If yours needs one, add a second function that doesn't.

## Releasing the plugin

A Go module needs no registry. The `release` workflow adds a second tag for the module, such as `go/v0.1.0`, and `go get` finds it.

For every release:

1. Add a section for the version to `CHANGELOG.md`, such as `## [0.1.0]`. The workflow stops without it.
2. Check that `go.mod` has no `replace` line.
3. Push a tag with the version, such as `v0.1.0`.

Then install the release in another application, to see that it works for someone else.

## Listing the plugin in the directory

The [plugin directory](https://halogenhq.dev/plugins) helps people find your plugin. To add yours, open a pull request in its [repository](https://github.com/halogenhq/plugins), with a `listing.toml` and a screenshot at least 1440 pixels wide.

Your README should say:

- how to install the plugin, and what the user model needs,
- which releases of Halogen and which renderers it supports,
- which licence it has,
- which data it sends to other services, if any.

Add a few screenshots, because most people look at those first.

If you fix a security problem later, add it to `advisories.toml` in the same repository, with the versions that have the problem and the one that fixes it. Also report it to the Go vulnerability database, so that other tools find it.

People who run `halogen:doctor --advisories` then learn that they must update.
