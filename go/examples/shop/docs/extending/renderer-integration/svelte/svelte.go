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
	"halogenhq.dev/halogen/schema"
)

//go:embed all:dist
var dist embed.FS

//go:embed stubs
var stubs embed.FS

// Svelte draws a panel's pages with Svelte and Inertia's Svelte adapter.
type Svelte struct{}

// New returns the Svelte renderer.
func New() *Svelte { return &Svelte{} }

// ID names the asset modules' target and the vendor namespace.
func (*Svelte) ID() string { return "svelte" }

// Package returns the npm package that a theme installs.
func (*Svelte) Package() string { return "svelte-halogen" }

// Stylesheet returns the stylesheet inside that package.
func (*Svelte) Stylesheet() string { return "svelte-halogen/app.css" }

// Schema returns the schema version that the bundle draws.
func (*Svelte) Schema() int { return schema.VersionNumber }

// Assets returns the embedded bundle.
func (*Svelte) Assets() fs.FS {
	files, _ := fs.Sub(dist, "dist")
	return files
}

// SharedModules returns the import map's specifiers, each with its entry.
func (*Svelte) SharedModules() []halogen.SharedModule {
	return []halogen.SharedModule{
		{Specifier: "svelte", Entry: "runtime/svelte.js"},
		{Specifier: "@inertiajs/svelte", Entry: "runtime/inertia-svelte.js"},
	}
}

// Extension returns the extension of the pages and generated components.
func (*Svelte) Extension() string { return "svelte" }

// Pages returns the directory of the pages' sources, as the manifest keys them.
func (*Svelte) Pages() string { return "src/pages" }

// Stubs returns the generator templates, by the contract's names.
func (*Svelte) Stubs() map[string]string {
	read := func(file string) string {
		stub, _ := stubs.ReadFile("stubs/" + file)
		return string(stub)
	}

	return map[string]string{
		"component.field":        read("component.field.svelte.stub"),
		"component.column":       read("component.column.svelte.stub"),
		"component.entry":        read("component.entry.svelte.stub"),
		"page.custom":            read("page.custom.svelte.stub"),
		"extensions.vite.config": read("extensions.vite.config.stub"),
		"theme.css":              read("theme.css.stub"),
	}
}

// Register serves the bundle at /vendor/halogen-svelte/.
func (s *Svelte) Register(app *laravel.Registrar) error {
	app.Assets("halogen-svelte", s.Assets())
	return nil
}

//#endregion extending/renderer-integration/1
