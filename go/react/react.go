// Package react is Halogen's React renderer: the bundle that @halogenhq/react builds, embedded in
// the module, which a panel serves with no Node. dist is CI's copy of packages/react's dist/panel,
// mcp of its dist/mcp and stubs of its generator stubs.
package react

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

//go:embed mcp/screen.html
var screenDocument string

// ID is the renderer's ID, which names its vendor namespace and its asset modules' target.
const ID = "react"

// Namespace is the vendor namespace that the bundle is served under, at /vendor/halogen-react/,
// with each file's content hash as its ?id=.
const Namespace = "halogen-" + ID

// React draws a panel's pages with React 19, Inertia's React adapter and shadcn's components on UI
// SDK. A panel chooses it with Renderer, and serves its bundle.
type React struct{}

// New returns the React renderer.
func New() *React {
	return &React{}
}

// ID returns the renderer's ID, by which a host's asset module names it as its target, as in
// halogen.NewAssetModule(react.New(), url).
func (*React) ID() string {
	return ID
}

// Bundle returns the built bundle, with app.js, app.css, fonts.css, Vite's manifest.json,
// version.json and an entry of each shared module, Halogen's and React's, and what a host's
// components, pages, asset module and theme are written with: @halogenhq/react, its app.css, tsx
// and the generators' stubs. UI SDK isn't among the shared modules: a host composes the primitives
// that @halogenhq/react exports, which run on the panel's one copy of UI SDK's core.
func (*React) Bundle() halogen.RendererBundle {
	return halogen.RendererBundle{
		ID:         ID,
		Package:    "@halogenhq/react",
		Stylesheet: "@halogenhq/react/app.css",
		Assets:     assets(),
		SharedModules: []halogen.SharedModule{
			{Specifier: "react", Entry: "runtime/react.js"},
			{Specifier: "react/jsx-runtime", Entry: "runtime/react-jsx-runtime.js"},
			{Specifier: "react-dom", Entry: "runtime/react-dom.js"},
			{Specifier: "@inertiajs/react", Entry: "runtime/inertia-react.js"},
			{Specifier: "@halogenhq/react", Entry: "runtime/halogen-react.js"},
		},
		Extension: "tsx",
		Pages:     "src/pages",
		Stubs: map[string]string{
			"component.field":        stub("component.field.tsx.stub"),
			"component.column":       stub("component.column.tsx.stub"),
			"component.entry":        stub("component.entry.tsx.stub"),
			"page.custom":            stub("page.custom.tsx.stub"),
			"extensions.vite.config": stub("extensions.vite.config.stub"),
			"theme.css":              stub("theme.css.stub"),
		},
		ScreenDocument: screenDocument,
	}
}

func assets() fs.FS {
	files, err := fs.Sub(dist, "dist")
	if err != nil {
		panic(err)
	}

	return files
}

func stub(file string) string {
	content, err := stubs.ReadFile("stubs/" + file)
	if err != nil {
		panic(err)
	}

	return string(content)
}

// Register serves the bundle at /vendor/halogen-react/.
func (r *React) Register(app *laravel.Registrar) error {
	r.Bundle().Serve(app)

	return nil
}
