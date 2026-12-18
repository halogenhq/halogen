// Package example is the Media library plugin of Halogen panels, a Go module
// that embeds its asset module, so that an application installs it with
// go get and its panel's Plugins, with no Node:
//
//	.Plugins(example.New[models.User]())
package example

import (
	"context"
	"embed"
	"io/fs"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/config"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/schema"

	"github.com/halogenhq/halogen-media-library/go/migrations"
)

//go:embed all:dist
var dist embed.FS

// bundle is the plugin's asset module and the files it imports, which the
// panel serves at /vendor/example/. fs.Sub fails only on a path that isn't
// valid, which this one is.
var bundle, _ = fs.Sub(dist, "dist")

// Config is the plugin's settings of the deployment, which Install reads
// from the application's environment, each field from a variable of its
// own, such as MEDIA_LIBRARY_ENABLED, for every panel of the application.
type Config struct{}

// configFrom reads the plugin's settings from env, a field such as Enabled
// from env.Bool("MEDIA_LIBRARY_ENABLED", true).
func configFrom(*config.Env) *Config {
	return &Config{}
}

// ConfigOf returns the plugin's settings of ctx's application.
func ConfigOf(ctx context.Context) *Config {
	return laravel.ServicesOf[*Config](ctx)
}

// Plugin is the Media library plugin of panels whose users are U. Its setters
// hold what an application decides in code for one panel.
type Plugin[U auth.Authenticatable] struct{}

// New returns the plugin, which a panel lists with Plugins.
func New[U auth.Authenticatable]() *Plugin[U] {
	return &Plugin[U]{}
}

// ID returns the plugin's ID, unique among a panel's plugins, which names
// its asset module's vendor namespace.
func (*Plugin[U]) ID() string { return "example" }

// Schema returns the version of the schema that the bundle in dist was
// built for, which its asset module lists too.
func (*Plugin[U]) Schema() int { return 1 }

// Install reads the plugin's settings from the application's environment
// into its services, which ConfigOf reads, and adds its migrations to the application's,
// once for the application, whichever of its panels list the plugin.
func (*Plugin[U]) Install(app *laravel.Registrar) error {
	app.Services(configFrom(app.Env()))
	app.Migrations(migrations.All...)

	return nil
}

// Register adds what the plugin brings to panel with the panel's own
// setters, such as Resources, CustomPages and RenderHooks.
func (*Plugin[U]) Register(panel *halogen.Panel[U]) {
	module := halogen.NewEmbeddedAssetModule(halogen.CustomElements{}, "example", bundle, "example.js").Schema(1)
	panel.
		RenderHooks(halogen.For[U]().NewRenderHook(schema.RenderHookSidebarNavEnd, "MediaLibraryNotice").Props(NoticeProps{})).
		AssetModules(module.Components("MediaLibraryNotice"))
}

// NoticeProps is what the MediaLibraryNotice element receives as props, which
// resources/js/halogen/media-library-notice.schema.json describes as
// MediaLibraryNoticeProps.
type NoticeProps struct{}
