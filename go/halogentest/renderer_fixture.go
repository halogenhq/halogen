package halogentest

import (
	"fmt"
	"maps"
	"strings"
	"testing/fstest"

	laravel "go.laravel.com"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/schema"
)

// fixtureNamespace is the vendor namespace that the fixture's bundle is served under, at
// /vendor/halogen-fixture/.
const fixtureNamespace = "halogen-fixture"

// The Rust kit's fixture renderer has the same manifest.
const fixtureManifest = `{
  "src/app.js": { "file": "app.js", "name": "app", "src": "src/app.js", "isEntry": true, "imports": ["_shell.js"] },
  "src/app.css": { "file": "app.css", "name": "stylesheet", "src": "src/app.css", "isEntry": true },
  "src/fonts.css": { "file": "fonts.css", "name": "fonts", "src": "src/fonts.css", "isEntry": true },
  "src/core.js": { "file": "runtime/halogen-core.js", "name": "runtime/halogen-core", "src": "src/core.js", "isEntry": true },
  "src/registry.js": { "file": "runtime/halogen-core-registry.js", "name": "runtime/halogen-core-registry", "src": "src/registry.js", "isEntry": true },
  "src/inertia.js": { "file": "runtime/inertia-core.js", "name": "runtime/inertia-core", "src": "src/inertia.js", "isEntry": true },
  "src/tiptap.js": { "file": "runtime/tiptap-core.js", "name": "runtime/tiptap-core", "src": "src/tiptap.js", "isEntry": true },
  "src/fixture.js": { "file": "runtime/fixture.js", "name": "runtime/fixture", "src": "src/fixture.js", "isEntry": true },
  "_shell.js": { "file": "assets/shell.js", "name": "shell" },
  "_form.js": { "file": "assets/form.js", "name": "form", "imports": ["_shell.js"] },
  "src/pages/Auth/Login.js": { "file": "assets/Auth-Login.js", "name": "Login", "src": "src/pages/Auth/Login.js", "isDynamicEntry": true, "imports": ["_shell.js", "_form.js"] },
  "src/pages/Auth/RequestPasswordReset.js": { "file": "assets/Auth-RequestPasswordReset.js", "name": "RequestPasswordReset", "src": "src/pages/Auth/RequestPasswordReset.js", "isDynamicEntry": true, "imports": ["_shell.js", "_form.js"] },
  "src/pages/Auth/ResetPassword.js": { "file": "assets/Auth-ResetPassword.js", "name": "ResetPassword", "src": "src/pages/Auth/ResetPassword.js", "isDynamicEntry": true, "imports": ["_shell.js", "_form.js"] },
  "src/pages/Auth/Register.js": { "file": "assets/Auth-Register.js", "name": "Register", "src": "src/pages/Auth/Register.js", "isDynamicEntry": true, "imports": ["_shell.js", "_form.js"] },
  "src/pages/Auth/EmailVerificationPrompt.js": { "file": "assets/Auth-EmailVerificationPrompt.js", "name": "EmailVerificationPrompt", "src": "src/pages/Auth/EmailVerificationPrompt.js", "isDynamicEntry": true, "imports": ["_shell.js", "_form.js"] },
  "src/pages/Auth/MultiFactorChallenge.js": { "file": "assets/Auth-MultiFactorChallenge.js", "name": "MultiFactorChallenge", "src": "src/pages/Auth/MultiFactorChallenge.js", "isDynamicEntry": true, "imports": ["_shell.js", "_form.js"] },
  "src/pages/Auth/SetUpRequiredMultiFactorAuthentication.js": { "file": "assets/Auth-SetUpRequiredMultiFactorAuthentication.js", "name": "SetUpRequiredMultiFactorAuthentication", "src": "src/pages/Auth/SetUpRequiredMultiFactorAuthentication.js", "isDynamicEntry": true, "imports": ["_shell.js", "_form.js"] },
  "src/pages/Auth/ConfirmPassword.js": { "file": "assets/Auth-ConfirmPassword.js", "name": "ConfirmPassword", "src": "src/pages/Auth/ConfirmPassword.js", "isDynamicEntry": true, "imports": ["_shell.js", "_form.js"] },
  "src/pages/Dashboard.js": { "file": "assets/Dashboard.js", "name": "Dashboard", "src": "src/pages/Dashboard.js", "isDynamicEntry": true, "imports": ["_shell.js"] },
  "src/pages/Error.js": { "file": "assets/Error.js", "name": "Error", "src": "src/pages/Error.js", "isDynamicEntry": true, "imports": ["_shell.js"] },
  "src/pages/Pages/Show.js": { "file": "assets/Pages-Show.js", "name": "Show", "src": "src/pages/Pages/Show.js", "isDynamicEntry": true, "imports": ["_shell.js"] },
  "src/pages/Resources/Index.js": { "file": "assets/Resources-Index.js", "name": "Index", "src": "src/pages/Resources/Index.js", "isDynamicEntry": true, "imports": ["_shell.js"] },
  "src/pages/Resources/Create.js": { "file": "assets/Resources-Create.js", "name": "Create", "src": "src/pages/Resources/Create.js", "isDynamicEntry": true, "imports": ["_shell.js"] },
  "src/pages/Resources/Edit.js": { "file": "assets/Resources-Edit.js", "name": "Edit", "src": "src/pages/Resources/Edit.js", "isDynamicEntry": true, "imports": ["_shell.js"] },
  "src/pages/Resources/View.js": { "file": "assets/Resources-View.js", "name": "View", "src": "src/pages/Resources/View.js", "isDynamicEntry": true, "imports": ["_shell.js"] },
  "src/pages/Resources/Related.js": { "file": "assets/Resources-Related.js", "name": "Related", "src": "src/pages/Resources/Related.js", "isDynamicEntry": true, "imports": ["_shell.js"] },
  "src/pages/Activity/Index.js": { "file": "assets/Activity-Index.js", "name": "Index", "src": "src/pages/Activity/Index.js", "isDynamicEntry": true, "imports": ["_shell.js"] },
  "src/pages/OAuth/Authorize.js": { "file": "assets/OAuth-Authorize.js", "name": "Authorize", "src": "src/pages/OAuth/Authorize.js", "isDynamicEntry": true, "imports": ["_shell.js"] },
  "src/pages/Screens/Index.js": { "file": "assets/Screens-Index.js", "name": "Index", "src": "src/pages/Screens/Index.js", "isDynamicEntry": true, "imports": ["_shell.js"] },
  "src/pages/Screens/Show.js": { "file": "assets/Screens-Show.js", "name": "Show", "src": "src/pages/Screens/Show.js", "isDynamicEntry": true, "imports": ["_shell.js"] }
}
`

// The Rust kit's fixture has the same stubs.
var fixtureStubs = map[string]string{
	"component.field":  "/** The control of the `{{ name }}` field. */\nexport default function {{ name }}(props) {\n    return props.value;\n}\n",
	"component.column": "/** A cell of the `{{ name }}` column. */\nexport default function {{ name }}(props) {\n    return String(props.value ?? '');\n}\n",
	"component.entry":  "/** The `{{ name }}` entry. */\nexport default function {{ name }}(props) {\n    return String(props.value ?? '');\n}\n",
	"page.custom":      "/** The `{{ name }}` page. */\nexport default function {{ name }}(props) {\n    return JSON.stringify(props.props);\n}\n",
	"extensions.vite.config": "// Builds the asset module `{{ entry }}` into `{{ out_dir }}` with `npm run {{ build_script }}`.\n" +
		"import { defineConfig } from 'vite';\n\nexport default defineConfig({\n    publicDir: false,\n    build: {\n" +
		"        outDir: '{{ out_dir }}',\n        emptyOutDir: true,\n        manifest: 'manifest.json',\n" +
		"        lib: { entry: '{{ entry }}', formats: ['es'], fileName: () => '{{ file_name }}' },\n" +
		"        rolldownOptions: { external: [{{ external }}] },\n    },\n});\n",
	"theme.css": "/* The panel's stylesheet, which Panel.Theme loads in place of the fixture's own. Build it with `{{ build }}`. */\n\n@import '{{ stylesheet }}';\n",
}

// FixtureRenderer is a renderer over a static bundle, which proves that a panel assumes nothing of
// a framework: an empty module for each file of the bundle and each shared entry, a chunk of each
// of Halogen's pages, a module of the SSR server's that draws no page, a stylesheet, a manifest, the
// schema version and a stub of each of the contract's names. The panel of a test that draws no page
// chooses it. It is never offered to hosts.
type FixtureRenderer struct {
	assets fstest.MapFS
}

// NewFixtureRenderer returns the fixture renderer.
func NewFixtureRenderer() *FixtureRenderer {
	file := func(content string) *fstest.MapFile { return &fstest.MapFile{Data: []byte(content), Mode: 0o644} }
	assets := fstest.MapFS{
		"app.js":                           file("// The fixture's script, which boots no panel: the tests read only that the page links it.\n"),
		"app.css":                          file(":root { --background: #ffffff; --foreground: #000000; }\n"),
		"fonts.css":                        file("/* The fixture's fonts, of which it has none. */\n"),
		"manifest.json":                    file(fixtureManifest),
		"version.json":                     file(fmt.Sprintf("{\"schema\": %d}\n", schema.VersionNumber)),
		"ssr.js":                           file("export async function render() {\n    return null;\n}\n\nexport async function serve() {}\n"),
		"runtime/halogen-core.js":          file("export {};\n"),
		"runtime/halogen-core-registry.js": file("export {};\n"),
		"runtime/inertia-core.js":          file("export {};\n"),
		"runtime/tiptap-core.js":           file("export {};\n"),
		"runtime/fixture.js":               file("export {};\n"),
		"assets/shell.js":                  file(""),
		"assets/form.js":                   file(""),
	}
	for _, page := range schema.PageComponents() {
		name := strings.ReplaceAll(strings.TrimPrefix(string(page), "Halogen/"), "/", "-")
		assets["assets/"+name+".js"] = file("")
	}

	return &FixtureRenderer{assets: assets}
}

// ID returns "fixture", the renderer's ID, by which an asset module names it as its target.
func (*FixtureRenderer) ID() string {
	return "fixture"
}

// Bundle returns the fixture's bundle, of the npm package @halogenhq/fixture, which no registry
// holds, with one bare specifier beside Halogen's, its components and pages in js and Halogen's
// pages keyed under src/pages.
func (r *FixtureRenderer) Bundle() halogen.RendererBundle {
	return halogen.RendererBundle{
		ID:            r.ID(),
		Package:       "@halogenhq/fixture",
		Stylesheet:    "@halogenhq/fixture/app.css",
		Assets:        r.assets,
		SharedModules: []halogen.SharedModule{{Specifier: "@halogenhq/fixture", Entry: "runtime/fixture.js"}},
		Extension:     "js",
		Pages:         "src/pages",
		Stubs:         maps.Clone(fixtureStubs),
	}
}

// Register serves the bundle at /vendor/halogen-fixture/.
func (r *FixtureRenderer) Register(app *laravel.Registrar) error {
	app.Assets(fixtureNamespace, r.assets)

	return nil
}
