// Package svelte is Halogen's Svelte renderer: the bundle that @halogenhq/svelte builds, embedded in
// the module, which a panel serves with no Node. dist is CI's copy of packages/svelte's dist/panel,
// mcp of its dist/mcp and stubs of its generator stubs.
package svelte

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
const ID = "svelte"

// Namespace is the vendor namespace that the bundle is served under, at /vendor/halogen-svelte/,
// with each file's content hash as its ?id=.
const Namespace = "halogen-" + ID

// Svelte draws a panel's pages with Svelte 5, Inertia's Svelte adapter and shadcn-svelte's components on UI
// SDK. A panel chooses it with Renderer, and serves its bundle.
type Svelte struct{}

// New returns the Svelte renderer.
func New() *Svelte {
	return &Svelte{}
}

// ID returns the renderer's ID, by which a host's asset module names it as its target, as in
// halogen.NewAssetModule(svelte.New(), url).
func (*Svelte) ID() string {
	return ID
}

// Bundle returns the built bundle, with app.js, app.css, fonts.css, Vite's manifest.json,
// version.json and an entry of each shared module, Halogen's and Svelte's, and what a host's
// components, pages, asset module and theme are written with: @halogenhq/svelte, its app.css, the
// extension svelte and the generators' stubs. UI SDK isn't among the shared modules: a host composes the primitives
// that @halogenhq/svelte exports, which run on the panel's one copy of UI SDK's core.
func (*Svelte) Bundle() halogen.RendererBundle {
	return halogen.RendererBundle{
		ID:         ID,
		Package:    "@halogenhq/svelte",
		Stylesheet: "@halogenhq/svelte/app.css",
		Assets:     assets(),
		SharedModules: []halogen.SharedModule{
			{Specifier: "svelte", Entry: "runtime/svelte.js"},
			{Specifier: "svelte/animate", Entry: "runtime/svelte-animate.js"},
			{Specifier: "svelte/attachments", Entry: "runtime/svelte-attachments.js"},
			{Specifier: "svelte/easing", Entry: "runtime/svelte-easing.js"},
			{Specifier: "svelte/events", Entry: "runtime/svelte-events.js"},
			{Specifier: "svelte/internal/client", Entry: "runtime/svelte-internal-client.js"},
			{Specifier: "svelte/internal/disclose-version", Entry: "runtime/svelte-internal-disclose-version.js"},
			{Specifier: "svelte/internal/flags/async", Entry: "runtime/svelte-internal-flags-async.js"},
			{Specifier: "svelte/internal/flags/custom-renderer", Entry: "runtime/svelte-internal-flags-custom-renderer.js"},
			{Specifier: "svelte/internal/flags/legacy", Entry: "runtime/svelte-internal-flags-legacy.js"},
			{Specifier: "svelte/internal/flags/tracing", Entry: "runtime/svelte-internal-flags-tracing.js"},
			{Specifier: "svelte/internal/init-operations", Entry: "runtime/svelte-internal-init-operations.js"},
			{Specifier: "svelte/legacy", Entry: "runtime/svelte-legacy.js"},
			{Specifier: "svelte/motion", Entry: "runtime/svelte-motion.js"},
			{Specifier: "svelte/reactivity", Entry: "runtime/svelte-reactivity.js"},
			{Specifier: "svelte/reactivity/window", Entry: "runtime/svelte-reactivity-window.js"},
			{Specifier: "svelte/store", Entry: "runtime/svelte-store.js"},
			{Specifier: "svelte/transition", Entry: "runtime/svelte-transition.js"},
			{Specifier: "@inertiajs/svelte", Entry: "runtime/inertia-svelte.js"},
			{Specifier: "@halogenhq/svelte", Entry: "runtime/halogen-svelte.js"},
		},
		Extension: "svelte",
		Pages:     "src/pages",
		Stubs: map[string]string{
			"component.field":        stub("component.field.svelte.stub"),
			"component.column":       stub("component.column.svelte.stub"),
			"component.entry":        stub("component.entry.svelte.stub"),
			"page.custom":            stub("page.custom.svelte.stub"),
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

// Register serves the bundle at /vendor/halogen-svelte/.
func (r *Svelte) Register(app *laravel.Registrar) error {
	r.Bundle().Serve(app)

	return nil
}
