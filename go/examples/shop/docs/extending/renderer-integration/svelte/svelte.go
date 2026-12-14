// Package svelte holds the shape of a renderer's package, of the Go
// edition's page "Package and register a renderer"
// (docs/go/extending/renderer-integration.md). Its bundle holds only the
// files that boot a panel, with no page, so it doesn't conform.
package svelte

//#region extending/renderer-integration/1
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

// Svelte draws a panel's pages with Svelte and Inertia's Svelte adapter.
type Svelte struct{}

// New returns the Svelte renderer.
func New() *Svelte { return &Svelte{} }

// ID names the renderer as its asset modules' target.
func (*Svelte) ID() string { return "svelte" }

// Bundle returns the embedded bundle, with what the import map and the
// generators read of it.
func (s *Svelte) Bundle() halogen.RendererBundle {
	files, _ := fs.Sub(dist, "dist")
	read := func(file string) string {
		stub, _ := stubs.ReadFile("stubs/" + file)
		return string(stub)
	}

	return halogen.RendererBundle{
		ID:         s.ID(),
		Package:    "svelte-halogen",
		Stylesheet: "svelte-halogen/app.css",
		Assets:     files,
		SharedModules: []halogen.SharedModule{
			{Specifier: "svelte", Entry: "runtime/svelte.js"},
			{Specifier: "@inertiajs/svelte", Entry: "runtime/inertia-svelte.js"},
		},
		Extension: "svelte",
		Pages:     "src/pages",
		Stubs: map[string]string{
			"component.field":        read("component.field.svelte.stub"),
			"component.column":       read("component.column.svelte.stub"),
			"component.entry":        read("component.entry.svelte.stub"),
			"page.custom":            read("page.custom.svelte.stub"),
			"extensions.vite.config": read("extensions.vite.config.stub"),
			"theme.css":              read("theme.css.stub"),
		},
	}
}

// Register serves the bundle at /vendor/halogen-svelte/.
func (s *Svelte) Register(app *laravel.Registrar) error {
	app.Assets("halogen-svelte", s.Bundle().Assets)
	return nil
}

//#endregion extending/renderer-integration/1
