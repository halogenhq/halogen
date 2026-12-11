// Package react is Halogen's React renderer: the bundle that @halogenhq/react builds, embedded in
// the module, which a panel serves with no Node. dist is CI's copy of packages/react's dist/panel.
package react

import (
	"embed"
	"io/fs"
	"net/http"
	"strings"

	"go.laravel.com"
	"go.laravel.com/config"
	"go.laravel.com/routing"
)

//go:embed all:dist
var dist embed.FS

// Namespace is the vendor namespace that the bundle is served under, at /vendor/halogen-react/,
// with each file's content hash as its ?id=.
const Namespace = "halogen-react"

// SharedModule is a bare specifier of the import map and the bundle's entry that it resolves to.
type SharedModule struct {
	Specifier string
	Entry     string
}

// HalogenModules are Halogen's bare specifiers, which every renderer's bundle provides, and the
// bundle's entry that the import map resolves each one to, so that a host's asset module shares the
// panel's one core, one registry and one Inertia router: the import map's neutral half.
var HalogenModules = []SharedModule{
	{"@halogenhq/core", "runtime/halogen-core.js"},
	{"@halogenhq/core/registry", "runtime/halogen-core-registry.js"},
	{"@inertiajs/core", "runtime/inertia-core.js"},
}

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

// Schema returns the schema version that the bundle renders.
func (*React) Schema() int {
	return 1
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

// SharedModules returns React's own bare specifiers, beside [HalogenModules], and the bundle's
// entry of each. UI SDK isn't among them: a host composes the primitives that @halogenhq/react
// exports, which run on the panel's one copy of UI SDK's core.
func (*React) SharedModules() []SharedModule {
	return []SharedModule{
		{"react", "runtime/react.js"},
		{"react/jsx-runtime", "runtime/react-jsx-runtime.js"},
		{"react-dom", "runtime/react-dom.js"},
		{"@inertiajs/react", "runtime/inertia-react.js"},
		{"@halogenhq/react", "runtime/halogen-react.js"},
		{"@tiptap/core", "runtime/tiptap-core.js"},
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
