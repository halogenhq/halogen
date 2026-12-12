// Package react is Halogen's React renderer: the bundle that @halogenhq/react builds, embedded in
// the module, which a panel serves with no Node. dist is CI's copy of packages/react's dist/panel,
// and stubs the generators' stubs of rust/halogen-react, which the tests hold equal.
package react

import (
	"embed"
	"io/fs"
	"net/http"
	"strings"

	"go.laravel.com"
	"go.laravel.com/config"
	"go.laravel.com/routing"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/schema"
)

//go:embed all:dist
var dist embed.FS

//go:embed stubs
var stubs embed.FS

// Namespace is the vendor namespace that the bundle is served under, at /vendor/halogen-react/,
// with each file's content hash as its ?id=.
const Namespace = "halogen-react"

// React draws a panel's pages with React 19, Inertia's React adapter and shadcn's components on UI
// SDK. A panel chooses it, and the application registers it as a package, which serves its bundle.
type React struct{}

// New returns the React renderer.
func New() *React {
	return &React{}
}

// ID returns the renderer's ID, which names its vendor namespace and its asset modules' target.
func (*React) ID() string {
	return "react"
}

// Package returns the npm package that a host's theme and asset module import.
func (*React) Package() string {
	return "@halogenhq/react"
}

// Stylesheet returns the stylesheet that a host's theme imports, a file of [React.Package].
func (*React) Stylesheet() string {
	return "@halogenhq/react/app.css"
}

// Schema returns the schema version that the bundle renders, the one that this module writes.
func (*React) Schema() int {
	return schema.VersionNumber
}

// Assets returns the built bundle: app.js, app.css, fonts.css, Vite's manifest.json and an entry
// of each shared module, Halogen's and React's.
func (*React) Assets() fs.FS {
	files, err := fs.Sub(dist, "dist")
	if err != nil {
		panic(err)
	}

	return files
}

// SharedModules returns React's own bare specifiers, beside [halogen.HalogenModules], and the
// bundle's entry of each. UI SDK isn't among them: a host composes the primitives that
// @halogenhq/react exports, which run on the panel's one copy of UI SDK's core.
func (*React) SharedModules() []halogen.SharedModule {
	return []halogen.SharedModule{
		{Specifier: "react", Entry: "runtime/react.js"},
		{Specifier: "react/jsx-runtime", Entry: "runtime/react-jsx-runtime.js"},
		{Specifier: "react-dom", Entry: "runtime/react-dom.js"},
		{Specifier: "@inertiajs/react", Entry: "runtime/inertia-react.js"},
		{Specifier: "@halogenhq/react", Entry: "runtime/halogen-react.js"},
		{Specifier: "@tiptap/core", Entry: "runtime/tiptap-core.js"},
	}
}

// Extension returns tsx, the extension of a host's components and pages.
func (*React) Extension() string {
	return "tsx"
}

// Pages returns src/pages, where the bundle's manifest keys the panel's pages.
func (*React) Pages() string {
	return "src/pages"
}

// Stubs returns the generators' stubs of a host's components and pages, its asset module's Vite
// config and its theme, by [halogen.StubNames]' names.
func (*React) Stubs() map[string]string {
	read := func(file string) string {
		stub, err := stubs.ReadFile("stubs/" + file)
		if err != nil {
			panic(err)
		}
		return string(stub)
	}

	return map[string]string{
		"component.field":        read("component.field.tsx.stub"),
		"component.column":       read("component.column.tsx.stub"),
		"component.entry":        read("component.entry.tsx.stub"),
		"page.custom":            read("page.custom.tsx.stub"),
		"extensions.vite.config": read("extensions.vite.config.stub"),
		"theme.css":              read("theme.css.stub"),
	}
}

// Register serves the bundle at /vendor/halogen-react/, which an application may override file by
// file in public/vendor/halogen-react/. The chunks under assets/, whose names carry their content's
// hash, are cached for good: the entry imports them by name, with no ?id= that would make the
// application's asset route cache them so, and a new build names them anew (LG6).
func (r *React) Register(app *laravel.Registrar) error {
	assets := r.Assets()
	app.Assets(Namespace, assets)
	prefix := "/vendor/" + Namespace + "/"
	chunks := http.StripPrefix(prefix, http.FileServerFS(assets))
	app.Bare(func(route *routing.Router, _ *config.Config) {
		route.Handle("GET "+prefix+"assets/{chunk...}", http.HandlerFunc(func(w http.ResponseWriter, req *http.Request) {
			if _, err := fs.Stat(assets, strings.TrimPrefix(req.URL.Path, prefix)); err == nil {
				w.Header().Set("Cache-Control", "public, max-age=31536000, immutable")
			}
			chunks.ServeHTTP(w, req)
		}))
	})

	return nil
}
