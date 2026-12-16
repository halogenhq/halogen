// Package maintenancebanner holds the maintenance banner as its own module
// ships it, of the Go edition's page "Package and publish a plugin"
// (docs/go/plugins/publish.md).
package maintenancebanner

//#region plugins/publish/6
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

//#endregion plugins/publish/6
