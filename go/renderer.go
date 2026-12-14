package halogen

import (
	"fmt"
	"io/fs"
	"reflect"
	"slices"
	"strings"

	"halogenhq.dev/halogen/internal/bundle"
	"halogenhq.dev/halogen/schema"
)

// Renderer draws a panel's pages in the browser from the schema and props
// that the panel sends: a bundle that a renderer's package embeds, with what
// the import map and Halogen's generators need to know of it. The
// application lists the renderer in laravel.Options.Packages, which serves
// its bundle at /vendor/halogen-<id>/, and a panel chooses it with
// Panel.Renderer.
type Renderer interface {
	// ID names the renderer, a plain name such as "fixture": its asset
	// modules' target, and its bundle's vendor namespace, halogen-fixture.
	ID() string
	// Package returns its npm package, which a host's theme and asset module
	// import, such as @example/fixture-renderer.
	Package() string
	// Stylesheet returns the stylesheet that a host's theme imports, a file
	// of its Package, such as @example/fixture-renderer/app.css.
	Stylesheet() string
	// Schema returns the schema version that its bundle renders, the
	// schema.VersionNumber of the Halogen that built it.
	Schema() int
	// Assets returns its built bundle: app.js, app.css, fonts.css, Vite's
	// manifest.json and an entry of each shared module, Halogen's and its
	// own, beside the chunks they load.
	Assets() fs.FS
	// SharedModules returns its framework's bare specifiers that a host's
	// asset module imports, beside HalogenModules, and the bundle's entry
	// that the import map resolves each one to.
	SharedModules() []SharedModule
	// Extension returns the file extension of its components and pages,
	// such as js.
	Extension() string
	// Pages returns the directory of its pages' sources as its Vite manifest
	// keys them, such as src/pages: the page Halogen/Resources/Index is the
	// manifest's entry src/pages/Resources/Index.js, which the root view
	// preloads with the first page.
	Pages() string
	// Stubs returns its generator stubs, by the names of StubNames.
	Stubs() map[string]string
}

// SharedModule is a bare specifier of the panel's import map and the entry
// of the renderer's bundle that it resolves to.
type SharedModule struct {
	Specifier string
	Entry     string
}

// HalogenModules are Halogen's bare specifiers, which every renderer's
// bundle provides, and the bundle's entry that the import map resolves each
// one to, so that a host's asset module shares the panel's one core, one
// registry and one Inertia router. A renderer adds its framework's own.
var HalogenModules = []SharedModule{
	{"@halogenhq/core", "runtime/halogen-core.js"},
	{"@halogenhq/core/registry", "runtime/halogen-core-registry.js"},
	{"@inertiajs/core", "runtime/inertia-core.js"},
}

// StubNames are the names of the stubs that every renderer has, which the
// generators write from.
var StubNames = []string{
	"component.field",
	"component.column",
	"component.entry",
	"page.custom",
	"extensions.vite.config",
	"theme.css",
}

// vendorNamespace returns the namespace that the application serves the
// renderer's bundle under.
func vendorNamespace(renderer Renderer) string {
	return "halogen-" + renderer.ID()
}

// typeName returns the name of value's type without its package or a
// pointer, such as FixtureRenderer, which the boot's problems name it by.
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

// rendererProblems returns what keeps renderer from serving a panel: an ID
// that isn't a plain name, another schema version, and a file of the
// contract or a shared module's entry that its bundle lacks.
func rendererProblems(renderer Renderer) []error {
	id, name := renderer.ID(), typeName(renderer)
	if !bundle.IsPlainName(id) {
		return []error{fmt.Errorf("the renderer %s's ID %q isn't a plain name, such as fixture, which its vendor namespace needs", name, id)}
	}
	var problems []error
	if built := renderer.Schema(); built != schema.VersionNumber {
		problems = append(problems, fmt.Errorf("the renderer %s (%s) was built for schema version %d, but this Halogen's is version %d: update it to a release built for version %d", id, name, built, schema.VersionNumber, schema.VersionNumber))
	}
	var missing []string
	for _, file := range bundle.Files {
		if !bundle.HasFile(renderer.Assets(), file) {
			missing = append(missing, file)
		}
	}
	for _, module := range slices.Concat(HalogenModules, renderer.SharedModules()) {
		if !bundle.HasFile(renderer.Assets(), module.Entry) {
			missing = append(missing, module.Entry+", the entry of "+module.Specifier)
		}
	}
	if len(missing) > 0 {
		problems = append(problems, fmt.Errorf("the renderer %s (%s)'s bundle has no %s: build it, and embed the directory that holds it", id, name, strings.Join(missing, ", ")))
	}
	if len(problems) == 0 {
		if _, err := bundle.Read(renderer); err != nil {
			problems = append(problems, fmt.Errorf("the renderer %s (%s): %w", id, name, err))
		}
	}

	return problems
}
