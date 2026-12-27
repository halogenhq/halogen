// Package vue is Halogen's Vue renderer: the bundle that @halogenhq/vue builds, embedded in
// the module, which a panel serves with no Node. dist is CI's copy of packages/vue's dist/panel,
// mcp of its dist/mcp and stubs of its generator stubs.
package vue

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
const ID = "vue"

// Namespace is the vendor namespace that the bundle is served under, at /vendor/halogen-vue/,
// with each file's content hash as its ?id=.
const Namespace = "halogen-" + ID

// Vue draws a panel's pages with Vue 3, Inertia's Vue adapter and shadcn-vue's components on UI
// SDK. A panel chooses it with Renderer, and serves its bundle.
type Vue struct{}

// New returns the Vue renderer.
func New() *Vue {
	return &Vue{}
}

// ID returns the renderer's ID, by which a host's asset module names it as its target, as in
// halogen.NewAssetModule(vue.New(), url).
func (*Vue) ID() string {
	return ID
}

// Bundle returns the built bundle, with app.js, app.css, fonts.css, Vite's manifest.json,
// version.json and an entry of each shared module, Halogen's and Vue's, and what a host's
// components, pages, asset module and theme are written with: @halogenhq/vue, its app.css, the
// extension vue and the generators' stubs. UI SDK isn't among the shared modules: a host composes the primitives
// that @halogenhq/vue exports, which run on the panel's one copy of UI SDK's core.
func (*Vue) Bundle() halogen.RendererBundle {
	return halogen.RendererBundle{
		ID:         ID,
		Package:    "@halogenhq/vue",
		Stylesheet: "@halogenhq/vue/app.css",
		Assets:     assets(),
		SharedModules: []halogen.SharedModule{
			{Specifier: "vue", Entry: "runtime/vue.js"},
			{Specifier: "@inertiajs/vue3", Entry: "runtime/inertia-vue3.js"},
			{Specifier: "@halogenhq/vue", Entry: "runtime/halogen-vue.js"},
		},
		Extension: "vue",
		Pages:     "src/pages",
		Stubs: map[string]string{
			"component.field":        stub("component.field.vue.stub"),
			"component.column":       stub("component.column.vue.stub"),
			"component.entry":        stub("component.entry.vue.stub"),
			"page.custom":            stub("page.custom.vue.stub"),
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

// Register serves the bundle at /vendor/halogen-vue/.
func (r *Vue) Register(app *laravel.Registrar) error {
	r.Bundle().Serve(app)

	return nil
}
