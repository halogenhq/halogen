package halogen

import (
	"encoding/json/v2"
	"errors"
	"fmt"
	"io/fs"
	"net/http"
	"net/url"
	"reflect"
	"strings"

	laravel "go.laravel.com"
	"go.laravel.com/config"
	"go.laravel.com/routing"
	"go.laravel.com/view"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bundle"
	"halogenhq.dev/halogen/internal/callsite"
	"halogenhq.dev/halogen/schema"
)

// Renderer draws a panel's pages in the browser from the schema and props
// that the panel sends. A panel chooses it with Panel.Renderer, and registers
// it as the package that serves its bundle at /vendor/halogen-<id>/, with
// RendererBundle.Serve.
type Renderer interface {
	laravel.Package
	// Bundle returns the renderer's built bundle, with what the import map
	// and Halogen's generators need to know of it.
	Bundle() RendererBundle
}

// RendererBundle is a renderer's built bundle, which its package embeds, and
// what the import map and Halogen's generators need to know of it.
type RendererBundle struct {
	// ID names the renderer, a plain name such as "fixture": its bundle's
	// vendor namespace, halogen-fixture, and the target of its asset modules.
	ID string
	// Package is its npm package, which a host's theme and asset module
	// import, such as @example/fixture-renderer.
	Package string
	// Stylesheet is the stylesheet that a host's theme imports, a file of its
	// Package, such as @example/fixture-renderer/app.css.
	Stylesheet string
	// Assets is the built bundle: app.js, app.css, fonts.css, Vite's
	// manifest.json, version.json with the schema version that
	// @halogenhq/core built it for, such as {"schema": 1}, and an entry of
	// each shared module, Halogen's and its own, beside the chunks they load.
	// A file may have the copy that the build compressed with Brotli beside
	// it, app.js.br beside app.js, which Serve sends to a browser that accepts
	// it.
	Assets fs.FS
	// SharedModules are its framework's bare specifiers that a host's asset
	// module imports, and the bundle's entry that the import map resolves each
	// one to. Every bundle also provides Halogen's own, so that a host's asset
	// module shares the panel's one core, one registry, one Inertia router and
	// one TipTap core: @halogenhq/core at runtime/halogen-core.js,
	// @halogenhq/core/registry at runtime/halogen-core-registry.js,
	// @inertiajs/core at runtime/inertia-core.js and @tiptap/core at
	// runtime/tiptap-core.js.
	SharedModules []SharedModule
	// Extension is the file extension of its components and pages, such as
	// js.
	Extension string
	// Pages is the directory of its pages' sources as its Vite manifest keys
	// them, such as src/pages: the page Halogen/Resources/Index is the
	// manifest's entry src/pages/Resources/Index.js, which the root view
	// preloads when the panel opens on it, and prefetches otherwise.
	Pages string
	// Stubs are its generator stubs by their names, which every renderer has:
	// component.field, component.column, component.entry, page.custom,
	// extensions.vite.config and theme.css.
	Stubs map[string]string
	// ScreenDocument is the HTML document that an AI client draws a screen
	// with, whole, with an empty <script type="application/json"></script>
	// for the panel's words. An MCP server of a renderer without one shows no
	// screens.
	ScreenDocument string
}

// SharedModule is a bare specifier of the panel's import map and the entry
// of the renderer's bundle that it resolves to.
type SharedModule struct {
	Specifier string
	Entry     string
}

// Halogen's own modules, then the renderer's.
func (b RendererBundle) modules() []SharedModule {
	var modules []SharedModule
	for _, module := range bundle.Modules {
		modules = append(modules, SharedModule(module))
	}

	return append(modules, b.SharedModules...)
}

// Check returns what keeps the bundle from serving a panel, joined, or nil:
// an ID that isn't a plain name, no assets, a version.json of another schema
// version or that doesn't say, a file of the contract or a shared module's
// entry that the bundle lacks, and a manifest with no entry of app.js.
// Register refuses a panel whose renderer's bundle fails it, and
// halogentest.AssertRendererConforms runs it with stricter checks of its own.
func (b RendererBundle) Check() error {
	if !bundle.IsPlainName(b.ID) {
		return fmt.Errorf("the renderer's ID %q isn't a plain name, such as fixture, which its vendor namespace needs", b.ID)
	}
	if b.Assets == nil {
		return fmt.Errorf("the renderer %s's bundle has no assets: build it, and embed the directory that holds it", b.ID)
	}
	var problems []error
	if content, err := fs.ReadFile(b.Assets, bundle.VersionFile); err == nil {
		var version struct {
			Schema *int `json:"schema"`
		}
		switch err := json.Unmarshal(content, &version); {
		case err != nil || version.Schema == nil:
			problems = append(problems, fmt.Errorf("the renderer %s's %s isn't {\"schema\": N}, the schema version that its build writes: rebuild it with the @halogenhq/core of this Halogen", b.ID, bundle.VersionFile))
		case *version.Schema != schema.VersionNumber:
			problems = append(problems, fmt.Errorf("the renderer %s was built for schema version %d, but this Halogen's is version %d: update it to a release built for version %d", b.ID, *version.Schema, schema.VersionNumber, schema.VersionNumber))
		}
	}
	var missing []string
	for _, file := range bundle.Files {
		if !bundle.HasFile(b.Assets, file) {
			missing = append(missing, file)
		}
	}
	for _, module := range b.modules() {
		if !bundle.HasFile(b.Assets, module.Entry) {
			missing = append(missing, module.Entry+", the entry of "+module.Specifier)
		}
	}
	if len(missing) > 0 {
		problems = append(problems, fmt.Errorf("the renderer %s's bundle has no %s: build it, and embed the directory that holds it", b.ID, strings.Join(missing, ", ")))
	}
	if b.ScreenDocument != "" && !strings.Contains(b.ScreenDocument, documentWords) {
		problems = append(problems, fmt.Errorf("the renderer %s's screen document has no place for the words: leave an empty %s in it", b.ID, documentWords))
	}
	if len(problems) == 0 {
		if _, err := bundle.Read(b.Assets, b.Pages, b.Extension); err != nil {
			problems = append(problems, fmt.Errorf("the renderer %s: %w", b.ID, err))
		}
	}

	return errors.Join(problems...)
}

// Serve serves the bundle at /vendor/halogen-<id>/, as a renderer's Register
// does, through a route of its own, which answers before the framework's asset
// route and which no file of the application's public/vendor/halogen-<id>/
// shadows. A browser that accepts Brotli gets the copy that the build
// compressed, and any other a file that the route compresses with gzip. The
// chunks under assets/, whose names carry their content's hash, are cached for
// good at any URL, since the entry imports them by name with no ?id= (LG6);
// any other file is cached for good at the ?id= that view.VendorAsset gives
// it, and revalidated elsewhere.
func (b RendererBundle) Serve(app *laravel.Registrar) {
	namespace := b.vendorNamespace()
	app.Assets(namespace, b.Assets)
	app.Bare(func(route *routing.Router, _ *config.Config) {
		route.Get("/vendor/"+namespace+"/{file...}", func(req *web.Request) *web.Response {
			name := req.PathValue("file")
			file := bundle.File{Name: name, NamedByContent: strings.HasPrefix(name, "assets/")}
			contents, compressed := bundle.Brotli(b.Assets, name, req.Header)
			if compressed {
				file.Encoding = "br"
			} else {
				var err error
				if contents, err = fs.ReadFile(b.Assets, name); err != nil {
					// Another server may have the file while a release goes out, or this one once it's up to date.
					return web.Abort(http.StatusNotFound).WithHeader("Cache-Control", "no-store")
				}
			}
			versioned, _ := url.Parse(view.VendorAsset(req, namespace, name))
			file.Contents, file.Hash = contents, versioned.Query().Get("id")

			return file.Serve(req)
		})
	})
}

func (b RendererBundle) vendorNamespace() string {
	return "halogen-" + b.ID
}

func typeName(value any) string {
	kind := reflect.TypeOf(value)
	for kind != nil && kind.Kind() == reflect.Pointer {
		kind = kind.Elem()
	}
	if kind == nil || kind.Name() == "" {
		return fmt.Sprintf("%T", value)
	}

	return kind.Name()
}

func (p *panel) rendererProblems() error {
	return callsite.Within("halogen: the "+p.id+" panel", p.rendererBundle.Check())
}
