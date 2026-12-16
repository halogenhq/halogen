package halogen

import (
	"encoding/json/v2"
	"errors"
	"fmt"
	"io/fs"
	"reflect"
	"slices"
	"strings"

	laravel "go.laravel.com"

	"halogenhq.dev/halogen/internal/bundle"
	"halogenhq.dev/halogen/schema"
)

// Renderer draws a panel's pages in the browser from the schema and props
// that the panel sends. A panel chooses it with Panel.Renderer, and registers
// it as the package that serves its bundle at /vendor/halogen-<id>/.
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
	// it, app.js.br beside app.js, for the renderer's own route to serve.
	//
	// A renderer that renders on the server, for Panel.SSR, has ssr.js as
	// well: one ES module that runs on Node with no other package, and reads
	// halogen.json beside itself, where halogen:ssr writes messages, the
	// catalog at each panel.catalogUrl, and versions, the asset version of
	// each panel. It exports serve({ host, port }), which starts Inertia's SSR
	// server on 127.0.0.1:13714 unless told otherwise, and render(page), which
	// answers Inertia's { head, body }, or null for a page that it leaves to
	// the browser.
	Assets fs.FS
	// SharedModules are its framework's bare specifiers that a host's asset
	// module imports, beside HalogenModules, and the bundle's entry that the
	// import map resolves each one to.
	SharedModules []SharedModule
	// Extension is the file extension of its components and pages, such as
	// js.
	Extension string
	// Pages is the directory of its pages' sources as its Vite manifest keys
	// them, such as src/pages: the page Halogen/Resources/Index is the
	// manifest's entry src/pages/Resources/Index.js, which the root view
	// preloads when the panel opens on it, and prefetches otherwise.
	Pages string
	// Stubs are its generator stubs, by the names of StubNames.
	Stubs map[string]string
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
// registry, one Inertia router and one TipTap core. A renderer adds its
// framework's own.
var HalogenModules = []SharedModule{
	{"@halogenhq/core", "runtime/halogen-core.js"},
	{"@halogenhq/core/registry", "runtime/halogen-core-registry.js"},
	{"@inertiajs/core", "runtime/inertia-core.js"},
	{"@tiptap/core", "runtime/tiptap-core.js"},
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
	for _, module := range slices.Concat(HalogenModules, b.SharedModules) {
		if !bundle.HasFile(b.Assets, module.Entry) {
			missing = append(missing, module.Entry+", the entry of "+module.Specifier)
		}
	}
	if len(missing) > 0 {
		problems = append(problems, fmt.Errorf("the renderer %s's bundle has no %s: build it, and embed the directory that holds it", b.ID, strings.Join(missing, ", ")))
	}
	if len(problems) == 0 {
		if _, err := bundle.Read(b.Assets, b.Pages, b.Extension); err != nil {
			problems = append(problems, fmt.Errorf("the renderer %s: %w", b.ID, err))
		}
	}

	return errors.Join(problems...)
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

func (p *panel) rendererProblems() []error {
	err := p.rendererBundle.Check()
	if err == nil {
		return nil
	}
	var problems []error
	for _, problem := range unjoin(err) {
		problems = append(problems, fmt.Errorf("halogen: the %s panel: %w", p.id, problem))
	}

	return problems
}

func unjoin(err error) []error {
	if joined, ok := err.(joinedError); ok {
		return joined.Unwrap()
	}

	return []error{err}
}

// What errors.Join returns implements it.
type joinedError interface {
	Unwrap() []error
}
