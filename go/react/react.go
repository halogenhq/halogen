// Package react is Halogen's React renderer: the bundle that @halogenhq/react builds, embedded in
// the module, which a panel serves with no Node. dist is CI's copy of packages/react's dist/panel,
// and stubs CI's copy of packages/react's generator stubs, which the tests hold equal.
package react

import (
	"bytes"
	"embed"
	"io/fs"
	"net/http"
	"net/url"
	"strconv"
	"strings"
	"time"

	"github.com/klauspost/compress/gzhttp"
	laravel "go.laravel.com"
	"go.laravel.com/config"
	"go.laravel.com/routing"
	"go.laravel.com/view"
	"go.laravel.com/web"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/internal/bundle"
)

//go:embed all:dist
var dist embed.FS

//go:embed stubs
var stubs embed.FS

// ID is the renderer's ID, which names its vendor namespace and its asset modules' target.
const ID = "react"

// Namespace is the vendor namespace that the bundle is served under, at /vendor/halogen-react/,
// with each file's content hash as its ?id=.
const Namespace = "halogen-" + ID

// React draws a panel's pages with React 19, Inertia's React adapter and shadcn's components on UI
// SDK. A panel chooses it, and the application registers it as a package, which serves its bundle.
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
			{Specifier: "@tiptap/core", Entry: "runtime/tiptap-core.js"},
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

// Register serves the bundle at /vendor/halogen-react/ through a route of its own, which answers
// before the framework's asset route and which no file of the application's
// public/vendor/halogen-react/ shadows. A browser that accepts Brotli gets the copy that the build
// compressed, and any other a file that the route compresses with gzip. The chunks under assets/,
// whose names carry their content's hash, are cached for good at any URL, since the entry imports
// them by name with no ?id= (LG6); any other file is cached for good at the ?id= that
// view.VendorAsset gives it, and revalidated elsewhere.
func (*React) Register(app *laravel.Registrar) error {
	files := assets()
	app.Assets(Namespace, files)
	// Bodies from 32 bytes compress, as tower-http's default, so the icons' chunks do, which the
	// build leaves alone. A WOFF2 font is Brotli already.
	compress, err := gzhttp.NewWrapper(
		gzhttp.EnableZstd(false),
		gzhttp.MinSize(32),
		gzhttp.ContentTypeFilter(func(contentType string) bool {
			return !strings.HasPrefix(contentType, "font/") && gzhttp.DefaultContentTypeFilter(contentType)
		}),
	)
	if err != nil {
		return err
	}
	app.Bare(func(route *routing.Router, _ *config.Config) {
		route.Get("/vendor/"+Namespace+"/{file...}", func(req *web.Request) *web.Response {
			name := req.PathValue("file")
			contents, compressed := bundle.Brotli(files, name, req.Header)
			if !compressed {
				var err error
				if contents, err = fs.ReadFile(files, name); err != nil {
					return web.Abort(http.StatusNotFound)
				}
			}
			versioned, _ := url.Parse(view.VendorAsset(req, Namespace, name))
			id := versioned.Query().Get("id")
			cache := "no-cache"
			if strings.HasPrefix(name, "assets/") || id != "" && req.URL.Query().Get("id") == id {
				cache = "public, max-age=31536000, immutable"
			}

			return web.WrapHandler(compress(http.HandlerFunc(func(w http.ResponseWriter, hr *http.Request) {
				// Weak, since the compressed body and the plain one are the same file.
				w.Header().Set("ETag", `W/"`+id+`"`)
				w.Header().Set("Cache-Control", cache)
				if compressed {
					// ServeContent leaves the length of an encoded body to the handler.
					w.Header().Set("Content-Encoding", "br")
					w.Header().Set("Content-Length", strconv.Itoa(len(contents)))
				}
				http.ServeContent(w, hr, name, time.Time{}, bytes.NewReader(contents))
			})))(req)
		})
	})

	return nil
}
