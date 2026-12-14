package halogen_test

import (
	"regexp"
	"strings"
	"testing"
	"testing/fstest"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	infolist "halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"
)

// testModule returns an embedded asset module of target, an empty one,
// which a test lists its components in.
func testModule(target halogen.ModuleTarget) *halogen.AssetModule {
	return halogen.NewEmbeddedAssetModule(target, "tests", fstest.MapFS{"tests.js": {Data: []byte("export {};\n")}}, "tests.js")
}

// banner is a plugin of these tests whose render hook a module of its own
// draws.
type banner struct {
	modules []*halogen.AssetModule
}

func (banner) ID() string  { return "banner" }
func (banner) Schema() int { return schema.VersionNumber }
func (b banner) Register(panel *halogen.Panel[user]) {
	panel.RenderHooks(halogen.NewRenderHook[user](schema.RenderHookBodyEnd, "BannerNotice").Props(map[string]string{"text": "Moved"}))
	panel.AssetModules(b.modules...)
}

func TestAnAssetModuleLoadsItsChunksFromItsManifestAtTheirContentHashes(t *testing.T) {
	renderer := halogentest.NewFixtureRenderer()
	files := fstest.MapFS{
		"extensions.js": {Data: []byte(`import { registerHalogenPage } from '@halogenhq/core/registry';
import { label } from './shared-B1x2.js';
registerHalogenPage('Reports', () => import('./reports-C3y4.js'));
export { label };
`)},
		"shared-B1x2.js":  {Data: []byte(`export const label = 'Reports';`)},
		"reports-C3y4.js": {Data: []byte(`import { label } from './shared-B1x2.js'; export default label;`)},
		"manifest.json": {Data: []byte(`{
  "resources/js/extensions.ts": { "file": "extensions.js", "isEntry": true, "imports": ["_shared-B1x2.js"], "dynamicImports": ["resources/js/reports.ts"] },
  "_shared-B1x2.js": { "file": "shared-B1x2.js" },
  "resources/js/reports.ts": { "file": "reports-C3y4.js", "isDynamicEntry": true, "imports": ["_shared-B1x2.js"] }
}`)},
		"extensions.css": {Data: []byte(`.report { color: red; }`)},
	}
	panel := halogen.NewPanel("admin", everyone()).Renderer(renderer).AssetModules(
		halogen.NewEmbeddedAssetModule(renderer, "reports", files, "extensions.js").Stylesheets("extensions.css"),
	)
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel, renderer}})
	body := client.Get("/admin/login").AssertOK().Body
	for _, want := range []*regexp.Regexp{
		regexp.MustCompile(`<script type="importmap" nonce="[^"]+">\{"imports":\{"@halogenhq/core":"[^"]*/vendor/halogen-fixture/runtime/halogen-core\.js\?id=[^"]+"`),
		regexp.MustCompile(`"@halogenhq/fixture":"[^"]*/vendor/halogen-fixture/runtime/fixture\.js\?id=[^"]+"`),
		regexp.MustCompile(`"[^"]*/vendor/reports/shared-B1x2\.js":"[^"]*/vendor/reports/shared-B1x2\.js\?id=[^"]+"`),
		regexp.MustCompile(`"[^"]*/vendor/reports/reports-C3y4\.js":"[^"]*/vendor/reports/reports-C3y4\.js\?id=[^"]+"`),
		regexp.MustCompile(`<link rel="modulepreload" href="[^"]*/vendor/reports/extensions\.js\?id=[^"]+" nonce="[^"]+"><link rel="modulepreload" href="[^"]*/vendor/reports/shared-B1x2\.js\?id=[^"]+" nonce="[^"]+">`),
		regexp.MustCompile(`<link rel="stylesheet" href="[^"]*/vendor/reports/extensions\.css\?id=[^"]+">`),
		regexp.MustCompile(`"assetModules":\["[^"]*/vendor/reports/extensions\.js\?id=[^"]+"\]`),
	} {
		if !want.MatchString(body) {
			t.Errorf("the page doesn't hold %s:\n%s", want, body)
		}
	}
	if strings.Contains(body, "manifest.json") || strings.Contains(body, `modulepreload" href="http://localhost/vendor/reports/reports-`) {
		t.Errorf("the page loads the manifest or preloads a chunk that the module imports with import():\n%s", body)
	}
	client.Get("/vendor/reports/reports-C3y4.js").AssertOK()
}

func TestAModuleWithoutAManifestIsOneFile(t *testing.T) {
	renderer := halogentest.NewFixtureRenderer()
	files := fstest.MapFS{
		"redirects.js":        {Data: []byte(`import './redirects-notice.js';`)},
		"redirects-notice.js": {Data: []byte(`export {};`)},
	}
	panel := halogen.NewPanel("admin", everyone()).Renderer(renderer).AssetModules(
		halogen.NewEmbeddedAssetModule(renderer, "redirects", files, "redirects.js"),
	)
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel, renderer}})
	body := client.Get("/admin/login").AssertOK().Body
	if !regexp.MustCompile(`<link rel="modulepreload" href="[^"]*/vendor/redirects/redirects\.js\?id=[^"]+"`).MatchString(body) {
		t.Errorf("the page doesn't load the module at its hash:\n%s", body)
	}
	if strings.Contains(body, "redirects-notice.js") {
		t.Errorf("the page maps or preloads a file that a module without a manifest imports:\n%s", body)
	}
	client.Get("/vendor/redirects/redirects-notice.js").AssertOK()
}

func TestAPanelWithoutAssetModulesHasNoImportMap(t *testing.T) {
	body := guestClient(t).Get("/admin/login").AssertOK().Body
	if strings.Contains(body, "importmap") || strings.Contains(body, "assetModules") {
		t.Errorf("a panel without modules loads an import map:\n%s", body)
	}
}

func TestTheBootRefusesWhatTheAssetModulesCantLoad(t *testing.T) {
	renderer := halogentest.NewFixtureRenderer()
	other := otherRenderer{halogentest.NewFixtureRenderer()}
	panel := halogen.NewPanel("admin", everyone()).Renderer(renderer).
		RenderHooks(halogen.NewRenderHook[user](schema.RenderHookBodyEnd, "ForgeBanner")).
		Pages(halogen.NewPage[preferences, user]("Preferences", everyone).Form(func(p *preferences) *form.Form {
			return form.New(infolist.NewCustomEntry(&p.Theme, "ThemeSwatch"))
		})).
		AssetModules(
			halogen.NewAssetModule(renderer, "build/extensions.js"),
			halogen.NewEmbeddedAssetModule(renderer, "halogen-tools", fstest.MapFS{}, "tools.js"),
			halogen.NewEmbeddedAssetModule(renderer, "tools", fstest.MapFS{}, "tools.js"),
			testModule(other).Components("ForgeClock"),
			testModule(renderer).Components("ForgeClock").Schema(schema.VersionNumber+1),
			testModule(halogen.CustomElements{}).Components("ForgeClock"),
			halogen.NewEmbeddedAssetModule(renderer, "stray", fstest.MapFS{
				"stray.js":      {Data: []byte("export {};\n")},
				"manifest.json": {Data: []byte(`{"src/app.ts": {"file": "app.js", "isEntry": true}}`)},
			}, "stray.js"),
		)
	err := panel.Check()
	for _, want := range []string{
		`the asset module stray/stray.js has a manifest.json beside it with no entry whose file is stray.js: build it with the renderer's extensions.vite.config`,
		`the asset module "build/extensions.js" isn't a path of the public directory`,
		`the embedded asset module's namespace "halogen-tools" isn't a plain name of its own`,
		`the embedded asset module tools/tools.js isn't in its bundle`,
		`the admin panel's asset module tests/tests.js is written for the renderer other (otherRenderer), but the panel's renderer is fixture (FixtureRenderer)`,
		`the admin panel's asset module tests/tests.js lists schema version 2, but this Halogen's is version 1`,
		`the admin panel's asset module tests/tests.js and asset module tests/tests.js both list ForgeClock`,
		`the admin panel's bodyEnd render hook renders the component ForgeBanner, which none of the panel's asset modules lists: register it in one, and list it, as in NewAssetModule(renderer, url).Components("ForgeBanner")`,
		`the admin panel's preferences page renders the component ThemeSwatch, which none of the panel's asset modules lists`,
	} {
		if err == nil || !strings.Contains(err.Error(), want) {
			t.Errorf("the boot doesn't refuse with %q:\n%v", want, err)
		}
	}
}

func TestAPluginsCustomElementsStandInOnlyForARendererThatItHasNoModuleOf(t *testing.T) {
	renderer := halogentest.NewFixtureRenderer()
	elements := testModule(halogen.CustomElements{}).Components("BannerNotice").Schema(schema.VersionNumber)
	if err := halogen.NewPanel("admin", everyone()).Renderer(renderer).Plugins(banner{[]*halogen.AssetModule{elements}}).Check(); err != nil {
		t.Errorf("a plugin's custom elements don't draw its component: %v", err)
	}

	ownModule := halogen.NewEmbeddedAssetModule(renderer, "banner", fstest.MapFS{"banner.js": {}}, "banner.js").Schema(schema.VersionNumber)
	err := halogen.NewPanel("admin", everyone()).Renderer(renderer).Plugins(banner{[]*halogen.AssetModule{elements, ownModule}}).Check()
	want := "the admin panel's banner plugin's bodyEnd render hook renders the component BannerNotice, which its asset modules for the renderer fixture don't list"
	if err == nil || !strings.Contains(err.Error(), want) {
		t.Errorf("the boot doesn't refuse with %q:\n%v", want, err)
	}

	unversioned := testModule(halogen.CustomElements{}).Components("BannerNotice")
	err = halogen.NewPanel("admin", everyone()).Renderer(renderer).Plugins(banner{[]*halogen.AssetModule{unversioned}}).Check()
	want = "the admin panel's banner plugin's asset module tests/tests.js doesn't say which schema version its bundle was built for: list it, as in Schema(1)"
	if err == nil || !strings.Contains(err.Error(), want) {
		t.Errorf("the boot doesn't refuse with %q:\n%v", want, err)
	}
}

func TestPanelsThatLoadOnePluginsBundleServeItOnce(t *testing.T) {
	renderer := halogentest.NewFixtureRenderer()
	bundle := fstest.MapFS{"banner.js": {Data: []byte("export {};\n")}}
	panel := func(id string) *halogen.Panel[user] {
		module := halogen.NewEmbeddedAssetModule(renderer, "banner", bundle, "banner.js").Components("BannerNotice").Schema(schema.VersionNumber)
		return halogen.NewPanel(id, everyone()).Renderer(renderer).Plugins(banner{[]*halogen.AssetModule{module}})
	}
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel("admin"), panel("write"), renderer}})
	for _, path := range []string{"/admin/login", "/write/login"} {
		if body := client.Get(path).AssertOK().Body; !strings.Contains(body, "/vendor/banner/banner.js?id=") {
			t.Errorf("%s doesn't load the plugin's module:\n%s", path, body)
		}
	}
	client.Get("/vendor/banner/banner.js").AssertOK()

	// Another owner's bundle can't take the namespace.
	host := halogen.NewPanel("reports", everyone()).Renderer(renderer).
		AssetModules(halogen.NewEmbeddedAssetModule(renderer, "banner", fstest.MapFS{"reports.js": {}}, "reports.js"))
	_, err := laravel.New(laravel.Options{Packages: []laravel.Package{panel("admin"), host, renderer}})
	if err == nil || !strings.Contains(err.Error(), "the assets namespace banner is already taken by another package") {
		t.Errorf("two owners serve one namespace: %v", err)
	}
}

func TestAModuleOfThePublicDirectoryMustBeBuilt(t *testing.T) {
	renderer := halogentest.NewFixtureRenderer()
	panel := halogen.NewPanel("admin", everyone()).Renderer(renderer).AssetModules(halogen.NewAssetModule(renderer, "/build/missing.js"))
	_, err := laravel.New(laravel.Options{Packages: []laravel.Package{panel, renderer}})
	if err == nil || !strings.Contains(err.Error(), "the asset module /build/missing.js isn't in the public directory") {
		t.Errorf("the panel registers a module that isn't built: %v", err)
	}
}

// otherRenderer is a renderer other than the panel's, over the fixture's
// bundle.
type otherRenderer struct {
	*halogentest.FixtureRenderer
}

func (otherRenderer) ID() string { return "other" }
