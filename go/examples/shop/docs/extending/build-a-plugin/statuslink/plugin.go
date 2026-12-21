// Package statuslink contains the examples for docs/extending/build-a-plugin.md.
package statuslink

//#region extending/build-a-plugin/reference-15
import (
	"go.laravel.com/auth"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/navigation"
	"halogenhq.dev/halogen/schema"
)

// Plugin links each panel that lists it to the shop's status page.
type Plugin[U auth.Authenticatable] struct{}

// New returns the plugin for the panels whose users are U.
func New[U auth.Authenticatable]() *Plugin[U] {
	return &Plugin[U]{}
}

func (*Plugin[U]) ID() string { return "status-link" }

func (*Plugin[U]) Schema() int { return 1 }

func (*Plugin[U]) Register(panel *halogen.Panel[U]) {
	panel.NavigationItems(navigation.NewItem("Status").
		URL("https://status.shop.example").
		Icon(schema.IconActivity).
		OpenURLInNewTab())
}

//#endregion extending/build-a-plugin/reference-15
