package halogentest

import (
	"io/fs"
	"testing/fstest"

	laravel "go.laravel.com"
)

// FixtureNamespace is the vendor namespace that the fixture's bundle is served under, at
// /vendor/halogen-fixture/.
const FixtureNamespace = "halogen-fixture"

// fixtureManifest is the Vite manifest of the fixture's bundle: an entry of each bundle file and of
// each shared module, as the Rust kit's fixture renderer has, and an app.js that imports no chunk.
const fixtureManifest = `{
  "src/app.js": { "file": "app.js", "name": "app", "src": "src/app.js", "isEntry": true },
  "src/app.css": { "file": "app.css", "name": "stylesheet", "src": "src/app.css", "isEntry": true },
  "src/fonts.css": { "file": "fonts.css", "name": "fonts", "src": "src/fonts.css", "isEntry": true },
  "src/core.js": { "file": "runtime/halogen-core.js", "name": "runtime/halogen-core", "src": "src/core.js", "isEntry": true },
  "src/registry.js": { "file": "runtime/halogen-core-registry.js", "name": "runtime/halogen-core-registry", "src": "src/registry.js", "isEntry": true },
  "src/inertia.js": { "file": "runtime/inertia-core.js", "name": "runtime/inertia-core", "src": "src/inertia.js", "isEntry": true },
  "src/fixture.js": { "file": "runtime/fixture.js", "name": "runtime/fixture", "src": "src/fixture.js", "isEntry": true }
}
`

// FixtureRenderer is a renderer over a static bundle, which proves that a panel assumes nothing of
// a framework: an empty module for each file of the bundle and each shared entry, a stylesheet and
// a manifest. A test of the module that draws no page lists it where an application lists its
// renderer. It is never offered to hosts.
type FixtureRenderer struct {
	assets fstest.MapFS
}

// NewFixtureRenderer returns the fixture renderer.
func NewFixtureRenderer() *FixtureRenderer {
	file := func(content string) *fstest.MapFile { return &fstest.MapFile{Data: []byte(content), Mode: 0o644} }

	return &FixtureRenderer{assets: fstest.MapFS{
		"app.js":                           file("// The fixture's script, which boots no panel: the tests read only that the page links it.\n"),
		"app.css":                          file(":root { --background: #ffffff; --foreground: #000000; }\n"),
		"fonts.css":                        file("/* The fixture's fonts, of which it has none. */\n"),
		"manifest.json":                    file(fixtureManifest),
		"runtime/halogen-core.js":          file("export {};\n"),
		"runtime/halogen-core-registry.js": file("export {};\n"),
		"runtime/inertia-core.js":          file("export {};\n"),
		"runtime/fixture.js":               file("export {};\n"),
	}}
}

// ID returns "fixture", which names the bundle's vendor namespace.
func (*FixtureRenderer) ID() string {
	return "fixture"
}

// Assets returns the fixture's bundle.
func (r *FixtureRenderer) Assets() fs.FS {
	return r.assets
}

// Register serves the bundle at /vendor/halogen-fixture/.
func (r *FixtureRenderer) Register(app *laravel.Registrar) error {
	app.Assets(FixtureNamespace, r.assets)

	return nil
}
