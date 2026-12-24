// Package solid contains the examples for docs/customization/custom-components.md.
// Its bundle boots a panel but lacks the pages required for conformance.
package solid

//#region extending/asset-modules/renderer-integration-1
import (
	"embed"
	"io/fs"

	laravel "go.laravel.com"

	"halogenhq.dev/halogen"
)

//go:embed all:dist
var dist embed.FS

//go:embed stubs
var stubs embed.FS

// Solid draws a panel's pages with Solid and its Inertia adapter.
type Solid struct{}

// New returns the Solid renderer.
func New() *Solid { return &Solid{} }

// ID names the renderer as its asset modules' target.
func (*Solid) ID() string { return "solid" }

// Bundle returns the embedded bundle, with what the import map and the
// generators read of it.
func (s *Solid) Bundle() halogen.RendererBundle {
	files, _ := fs.Sub(dist, "dist")
	read := func(file string) string {
		stub, _ := stubs.ReadFile("stubs/" + file)
		return string(stub)
	}

	return halogen.RendererBundle{
		ID:         s.ID(),
		Package:    "solid-halogen",
		Stylesheet: "solid-halogen/app.css",
		Assets:     files,
		SharedModules: []halogen.SharedModule{
			{Specifier: "solid-js", Entry: "runtime/solid.js"},
			{Specifier: "inertia-adapter-solid", Entry: "runtime/inertia-solid.js"},
		},
		Extension: "tsx",
		Pages:     "src/pages",
		Stubs: map[string]string{
			"component.field":        read("component.field.tsx.stub"),
			"component.column":       read("component.column.tsx.stub"),
			"component.entry":        read("component.entry.tsx.stub"),
			"page.custom":            read("page.custom.tsx.stub"),
			"extensions.vite.config": read("extensions.vite.config.stub"),
			"theme.css":              read("theme.css.stub"),
		},
	}
}

// Register serves the bundle at /vendor/halogen-solid/.
func (s *Solid) Register(app *laravel.Registrar) error {
	s.Bundle().Serve(app)

	return nil
}

//#endregion extending/asset-modules/renderer-integration-1
