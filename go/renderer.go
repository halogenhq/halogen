package halogen

import (
	"crypto/sha256"
	"encoding/hex"
	"encoding/json/v2"
	"fmt"
	"io/fs"
	"reflect"
	"slices"
	"strings"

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

// BundleFiles are the files that every renderer's bundle builds, by these
// names: the script that boots the panel, its stylesheet, the fonts'
// stylesheet and Vite's manifest of every chunk.
var BundleFiles = []string{entryFile, "app.css", "fonts.css", "manifest.json"}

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

// entryFile is the bundle's entry, which the root view loads.
const entryFile = "app.js"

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

// IsPlainName reports whether name is a plain name, such as redirects, which
// a renderer's ID and an asset module's namespace must be: letters, digits,
// dashes and underscores, which Laravel's vendor namespaces take.
func IsPlainName(name string) bool {
	return name != "" && !strings.ContainsFunc(name, func(r rune) bool { return !isWordRune(r) && r != '-' })
}

// isWordRune reports whether r is an ASCII letter, a digit or an
// underscore.
func isWordRune(r rune) bool {
	return r >= 'a' && r <= 'z' || r >= 'A' && r <= 'Z' || r >= '0' && r <= '9' || r == '_'
}

// PageEntry returns the key of Vite's manifest of the page component of a
// renderer, such as src/pages/Resources/Index.js for Halogen/Resources/Index,
// and false for a page outside Halogen's.
func PageEntry(renderer Renderer, component string) (string, bool) {
	name, ok := strings.CutPrefix(component, "Halogen/")
	if !ok {
		return "", false
	}

	return renderer.Pages() + "/" + name + "." + renderer.Extension(), true
}

// rendererProblems returns what keeps renderer from serving a panel: an ID
// that isn't a plain name, another schema version, and a file of the
// contract or a shared module's entry that its bundle lacks.
func rendererProblems(renderer Renderer) []error {
	id, name := renderer.ID(), typeName(renderer)
	if !IsPlainName(id) {
		return []error{fmt.Errorf("the renderer %s's ID %q isn't a plain name, such as fixture, which its vendor namespace needs", name, id)}
	}
	var problems []error
	if built := renderer.Schema(); built != schema.VersionNumber {
		problems = append(problems, fmt.Errorf("the renderer %s (%s) was built for schema version %d, but this Halogen's is version %d: update it to a release built for version %d", id, name, built, schema.VersionNumber, schema.VersionNumber))
	}
	var missing []string
	for _, file := range BundleFiles {
		if !hasFile(renderer.Assets(), file) {
			missing = append(missing, file)
		}
	}
	for _, module := range slices.Concat(HalogenModules, renderer.SharedModules()) {
		if !hasFile(renderer.Assets(), module.Entry) {
			missing = append(missing, module.Entry+", the entry of "+module.Specifier)
		}
	}
	if len(missing) > 0 {
		problems = append(problems, fmt.Errorf("the renderer %s (%s)'s bundle has no %s: build it, and embed the directory that holds it", id, name, strings.Join(missing, ", ")))
	}
	if len(problems) == 0 {
		if _, err := readBundle(renderer); err != nil {
			problems = append(problems, fmt.Errorf("the renderer %s (%s): %w", id, name, err))
		}
	}

	return problems
}

// hasFile reports whether files holds a file at name.
func hasFile(files fs.FS, name string) bool {
	info, err := fs.Stat(files, name)

	return err == nil && !info.IsDir()
}

// contentHash returns the first 16 hex digits of content's SHA-256.
func contentHash(content []byte) string {
	sum := sha256.Sum256(content)

	return hex.EncodeToString(sum[:])[:16]
}

// manifestChunk is a chunk of Vite's build manifest, with what Vite's
// backend integration guide reads of it to preload a page.
type manifestChunk struct {
	File    string   `json:"file"`
	IsEntry bool     `json:"isEntry"`
	Imports []string `json:"imports"`
}

// rendererBundle is a renderer's bundle as the panel reads it once, when it
// registers: its content hash and its Vite manifest, by each chunk's key.
type rendererBundle struct {
	renderer Renderer
	hash     string
	manifest map[string]manifestChunk
	entry    manifestChunk
}

// readBundle reads renderer's bundle: the hash of its files, and its
// manifest with the entry that boots the panel.
func readBundle(renderer Renderer) (*rendererBundle, error) {
	hash := sha256.New()
	for _, name := range BundleFiles {
		content, err := fs.ReadFile(renderer.Assets(), name)
		if err != nil {
			return nil, fmt.Errorf("its bundle has no %s: %w", name, err)
		}
		hash.Write(content)
	}
	content, err := fs.ReadFile(renderer.Assets(), "manifest.json")
	if err != nil {
		return nil, fmt.Errorf("its bundle has no manifest.json: %w", err)
	}
	read := &rendererBundle{renderer: renderer, hash: hex.EncodeToString(hash.Sum(nil))[:16]}
	if err := json.Unmarshal(content, &read.manifest); err != nil {
		return nil, fmt.Errorf("its manifest.json isn't a Vite manifest: %w", err)
	}
	for _, chunk := range read.manifest {
		if chunk.IsEntry && chunk.File == entryFile {
			read.entry = chunk
			return read, nil
		}
	}

	return nil, fmt.Errorf("its manifest.json has no entry of %s", entryFile)
}

// preloads returns the files of the bundle that the first page of component
// loads before it paints, in the order that Vite's backend integration guide
// preloads them: the chunks that the entry imports, then for one of
// Halogen's pages, the page's chunk and the chunks it imports, each once. The
// error page adds none, since its layout depends on whether the panel admits
// the user, and neither does a host's page, whose chunks its own build holds.
func (b *rendererBundle) preloads(component string) []string {
	var files []string
	b.imported(b.entry, &files)
	if component == string(schema.PageComponentError) {
		return files
	}
	key, ok := PageEntry(b.renderer, component)
	if !ok {
		return files
	}
	page, ok := b.manifest[key]
	if !ok || slices.Contains(files, page.File) {
		return files
	}
	files = append(files, page.File)
	b.imported(page, &files)

	return files
}

// imported adds the file of each chunk that chunk imports, directly or
// through another chunk, to files, each once. A chunk that it imports
// dynamically loads later, and an entry, the script's or a shared module's,
// loads at its versioned URL; neither is one of them.
func (b *rendererBundle) imported(chunk manifestChunk, files *[]string) {
	for _, name := range chunk.Imports {
		imported, ok := b.manifest[name]
		if !ok || imported.IsEntry || slices.Contains(*files, imported.File) {
			continue
		}
		*files = append(*files, imported.File)
		b.imported(imported, files)
	}
}
