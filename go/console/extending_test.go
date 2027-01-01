package console

import (
	"os"
	"os/exec"
	"path/filepath"
	"strings"
	"testing"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
)

func TestMakeComponentWritesEachKindForTheRendererOrAsACustomElement(t *testing.T) {
	client, base := application(t)

	client.Command("make:halogen-component MapPicker").AssertSuccessful().
		AssertErrorOutputContains("Created `resources/js/halogen/components/map-picker.js`.").
		AssertErrorOutputContains("Created `vite.halogen.config.ts`.").
		AssertErrorOutputContains("Added `build:halogen`, `watch:halogen`, `types:halogen` to the scripts of `package.json`.").
		AssertErrorOutputContains("`npm install --save-dev @halogenhq/fixture vite json-schema-to-typescript`").
		AssertErrorOutputContains("Added `npm run build:halogen` to `build` in `package.json`.").
		AssertErrorOutputContains("Registered MapPicker in `resources/js/halogen-extensions.ts`.").
		AssertErrorOutputContains("`.AssetModules(halogen.NewAssetModule(halogentest.New(), \"/build/halogen-extensions/extensions.js\").Components(\"MapPicker\"))`").
		AssertErrorOutputContains("Use it as `MapPicker(&p.Field)`.")
	assertHolds(t, read(t, base, "admin/map_picker.go"),
		`"halogenhq.dev/halogen/form"`,
		"func MapPicker[V any](field *V) *form.CustomField {",
		`form.NewCustomField(field, "MapPicker").Props(MapPickerProps{})`,
	)
	assertHolds(t, read(t, base, "resources/js/halogen/map-picker.schema.json"), `"title": "MapPickerProps"`, `"MapPickerValue": {`)
	assertHolds(t, read(t, base, "resources/js/halogen/components/map-picker.js"), "The control of the `MapPicker` field.")
	assertHolds(t, read(t, base, "vite.halogen.config.ts"),
		"external: ['@halogenhq/core', '@halogenhq/core/registry', '@inertiajs/core', '@tiptap/core', '@halogenhq/fixture']",
		"outDir: 'public/build/halogen-extensions'",
		"fileName: () => 'extensions.js'",
		"manifest: 'manifest.json'",
	)
	client.Command("make:halogen-component Location --column").AssertSuccessful()
	assertHolds(t, read(t, base, "admin/location.go"), `table.NewCustomColumn(field, "Location").Props(LocationProps{})`)
	client.Command("make:halogen-component rating-stars --entry").AssertSuccessful()
	assertHolds(t, read(t, base, "admin/rating_stars.go"), "func RatingStars[V any](field *V) *entries.CustomEntry {")
	if got, want := read(t, base, "resources/js/halogen-extensions.ts"),
		"// Registers the application's components and pages with the panel, which loads the built module with\n"+
			"// AssetModules.\n"+
			"import { registerHalogenComponent } from '@halogenhq/core/registry';\n\n"+
			"registerHalogenComponent('MapPicker', () => import('./halogen/components/map-picker'));\n"+
			"registerHalogenComponent('Location', () => import('./halogen/components/location'));\n"+
			"registerHalogenComponent('RatingStars', () => import('./halogen/components/rating-stars'));\n"; got != want {
		t.Errorf("the module is\n%s\nnot\n%s", got, want)
	}

	client.Command("make:halogen-component NextMeetup --widget --element").AssertSuccessful().
		AssertErrorOutputContains("`.AssetModules(halogen.NewAssetModule(halogen.CustomElements{}, \"/halogen/elements.js\").Components(\"NextMeetup\"))`")
	assertHolds(t, read(t, base, "admin/next_meetup.go"), `func (NextMeetupProps) Component() string { return "NextMeetup" }`)
	assertHolds(t, read(t, base, "public/halogen/components/next-meetup.js"), "customElements.define('app-next-meetup', NextMeetup);", "import('../../../resources/js/halogen/next-meetup.schema')", "text.textContent = 'Next Meetup';")
	if source := read(t, base, "public/halogen/components/next-meetup.js"); strings.Contains(source, "{{") {
		t.Errorf("the component keeps a placeholder:\n%s", source)
	}
	client.Command("make:halogen-component DeadlineBanner --hook --element").AssertSuccessful()
	assertHolds(t, read(t, base, "admin/deadline_banner.go"), "func DeadlineBanner(hook schema.RenderHook) *halogen.RenderHook[models.User] {")
	assertHolds(t, read(t, base, "public/halogen/elements.js"),
		"import { registerHalogenElement } from '@halogenhq/core/registry';",
		"registerHalogenElement('NextMeetup', 'app-next-meetup', () => import('./components/next-meetup.js'));",
		"registerHalogenElement('DeadlineBanner', 'app-deadline-banner', () => import('./components/deadline-banner.js'));",
	)

	client.Command("make:halogen-component Rating --hook").AssertFailed().AssertErrorOutputContains("--hook writes a custom element")
	client.Command("make:halogen-component Rating --entry --column").AssertFailed().AssertErrorOutputContains("one kind of component")
	client.Command("make:halogen-component MapPicker --element").AssertFailed().AssertErrorOutputContains("is there already")
}

// partRenderer writes components in files that are no scripts.
type partRenderer struct{ *halogentest.FixtureRenderer }

func (r partRenderer) Bundle() halogen.RendererBundle {
	bundle := r.FixtureRenderer.Bundle()
	bundle.Extension = "part"

	return bundle
}

func TestAComponentThatIsNoScriptIsImportedWithItsExtension(t *testing.T) {
	module := assetModule{renderer: partRenderer{halogentest.NewFixtureRenderer()}}
	call := module.call(registration{name: "MapPicker", file: module.file("components", "map-picker")})
	if want := "registerHalogenComponent('MapPicker', () => import('./halogen/components/map-picker.part'));"; call != want {
		t.Errorf("the module registers it with %s, not %s", call, want)
	}
}

func TestTheGeneratorsNeedAPanel(t *testing.T) {
	client, _ := applicationOf(t, New[operator]())

	client.Command("make:halogen-component MapPicker").AssertFailed().AssertErrorOutputContains("list the application's panels among its packages")
	client.Command("make:halogen-component Badge --hook --element").AssertSuccessful()
}

func TestTheModuleKeepsTheImportsAndTheIndentationOfItsFiles(t *testing.T) {
	source := "// The host's components.\nimport { registerHalogenPage } from '@halogenhq/core/registry';\nimport './theme';\n\nregisterHalogenPage('Reports', () => import('./halogen/pages/reports'));\n"
	got := registerIn(source, "registerHalogenComponent", "registerHalogenComponent('Map', () => import('./halogen/components/map'));")
	want := "// The host's components.\nimport { registerHalogenComponent, registerHalogenPage } from '@halogenhq/core/registry';\nimport './theme';\n\n" +
		"registerHalogenPage('Reports', () => import('./halogen/pages/reports'));\nregisterHalogenComponent('Map', () => import('./halogen/components/map'));\n"
	if got != want {
		t.Errorf("the module is\n%s\nnot\n%s", got, want)
	}

	client, base := application(t)
	manifest := "{\n    \"name\": \"app\",\n    \"scripts\": {\n        \"dev\": \"vite\",\n        \"build\": \"vite build\"\n    },\n    \"devDependencies\": {}\n}\n"
	if err := os.WriteFile(filepath.Join(base, "package.json"), []byte(manifest), 0o644); err != nil {
		t.Fatal(err)
	}
	client.Command("make:halogen-page Reports --custom").AssertSuccessful()
	want = "{\n    \"name\": \"app\",\n    \"scripts\": {\n        \"dev\": \"vite\",\n        \"build\": \"vite build && npm run build:halogen\",\n" +
		"        \"build:halogen\": \"vite build --config vite.halogen.config.ts\",\n        \"watch:halogen\": \"vite build --config vite.halogen.config.ts --watch\",\n" +
		"        \"types:halogen\": \"json2ts -i \\\"resources/js/halogen/*.schema.json\\\" -o resources/js/halogen --unreachableDefinitions\"\n    },\n    \"devDependencies\": {}\n}\n"
	if got := read(t, base, "package.json"); got != want {
		t.Errorf("package.json is\n%s\nnot\n%s", got, want)
	}
}

func TestMakePluginWritesAPluginWithItsModuleAndItsTest(t *testing.T) {
	client, base := application(t)

	client.Command("make:halogen-plugin seo-tools").AssertSuccessful().
		AssertErrorOutputContains("Created `admin/plugins/seo_tools/dist/seo-tools.js`.").
		AssertErrorOutputContains("Created `admin/plugins/seo_tools_test.go`, whose TestSeoToolsConforms fails on what keeps the plugin from conforming with the panel's renderer.").
		AssertErrorOutputContains("List it with `.Plugins(plugins.SeoTools{})` on the panel.")
	assertHolds(t, read(t, base, "admin/plugins/seo_tools.go"),
		"package plugins",
		"//go:embed all:seo_tools/dist\nvar seoToolsDist embed.FS",
		`var seoToolsBundle, _ = fs.Sub(seoToolsDist, "seo_tools/dist")`,
		`func (SeoTools) ID() string { return "seo-tools" }`,
		"func (SeoTools) Schema() int { return 1 }",
		`module := halogen.NewEmbeddedAssetModule(halogentest.New(), "seo-tools", seoToolsBundle, "seo-tools.js").Schema(1)`,
		"panel.AssetModules(module)",
		`"halogenhq.dev/halogen/halogentest"`,
	)
	assertHolds(t, read(t, base, "admin/plugins/seo_tools/dist/seo-tools.js"), "at `/vendor/seo-tools/`.", "Built for the `fixture` renderer")
	assertHolds(t, read(t, base, "admin/plugins/seo_tools_test.go"),
		"package plugins_test",
		`"app/admin/plugins"`,
		"Plugins(plugins.SeoTools{})",
		`halogentest.AssertPluginConforms(t, panel, "seo-tools", os.DirFS("../../resources/js/halogen"))`,
	)

	client.Command("make:halogen-plugin Uptime --element").AssertSuccessful().
		AssertErrorOutputContains("Created `admin/plugins/uptime/dist/uptime-notice.js`.").
		AssertErrorOutputContains("Created `resources/js/halogen/uptime-notice.schema.json`.")
	assertHolds(t, read(t, base, "admin/plugins/uptime.go"),
		`halogen.NewEmbeddedAssetModule(halogen.CustomElements{}, "uptime", uptimeBundle, "uptime.js")`,
		`RenderHooks(halogen.For[models.User]().NewRenderHook(schema.RenderHookSidebarNavEnd, "UptimeNotice").Props(UptimeNoticeProps{}))`,
		`AssetModules(module.Components("UptimeNotice"))`,
		"type UptimeNoticeProps struct{}",
	)
	assertHolds(t, read(t, base, "admin/plugins/uptime/dist/uptime.js"), "registerHalogenElement('UptimeNotice', 'uptime-notice', () => import('./uptime-notice.js'));")
	assertHolds(t, read(t, base, "admin/plugins/uptime/dist/uptime-notice.js"), "customElements.define('uptime-notice', UptimeNotice);", "import('../../../../resources/js/halogen/uptime-notice.schema').UptimeNoticeProps")
	assertHolds(t, read(t, base, "admin/plugins/uptime_test.go"), `"halogenhq.dev/halogen/halogentest"`, "Renderer(halogentest.New())")

	client.Command("make:halogen-plugin Uptime --element").AssertFailed().AssertErrorOutputContains("is there already")
	client.Command("make:halogen-plugin Links --migration").AssertFailed().AssertErrorOutputContains("pass --module")
}

func TestMakePluginWritesAModuleOfItsOwn(t *testing.T) {
	client, base := application(t)

	client.Command("make:halogen-plugin LinkChecker --module --vendor Acme --repository https://github.com/acme/acme-halogen-link-checker --migration").AssertSuccessful().
		AssertErrorOutputContains("Created `packages/acme-halogen-link-checker/go/plugin.go`.").
		AssertErrorOutputContains("`cd packages/acme-halogen-link-checker/ui && npm install --save-dev @halogenhq/fixture vite && npm run build`").
		AssertErrorOutputContains("`cd packages/acme-halogen-link-checker/go && go mod tidy`").
		AssertErrorOutputContains("`go get github.com/acme/acme-halogen-link-checker/go`").
		AssertErrorOutputContains("List it with `.Plugins(linkchecker.New[models.User]())` on the panel.")
	root := "packages/acme-halogen-link-checker/"
	assertHolds(t, read(t, base, root+"go/go.mod"), "module github.com/acme/acme-halogen-link-checker/go\n\ngo 1.27.5\n")
	assertHolds(t, read(t, base, root+"go/plugin.go"),
		"package linkchecker",
		`"github.com/acme/acme-halogen-link-checker/go/migrations"`,
		"type Plugin[U auth.Authenticatable] struct{}",
		"func New[U auth.Authenticatable]() *Plugin[U] {",
		`func (*Plugin[U]) ID() string { return "acme-halogen-link-checker" }`,
		"func (*Plugin[U]) Install(app *laravel.Registrar) error {",
		"app.Services(configFrom(app.Env()))",
		"return laravel.ServicesOf[*Config](ctx)",
		"app.Migrations(migrations.All...)",
		`module := halogen.NewEmbeddedAssetModule(halogen.RendererID("fixture"), "acme-halogen-link-checker", bundle, "link-checker.js").Schema(1)`,
		"func (*Plugin[U]) Register(panel *halogen.Panel[U]) {",
		"from env.Bool(\"LINK_CHECKER_ENABLED\", true)",
	)
	assertHolds(t, read(t, base, root+"go/plugin_test.go"),
		"package linkchecker_test",
		`linkchecker "github.com/acme/acme-halogen-link-checker/go"`,
		"Drivers:  []db.Driver{sqlite.Driver, postgres.Driver, mysql.Driver},",
		`newApp(t).Get("/vendor/acme-halogen-link-checker/link-checker.js").AssertOK()`,
		`halogentest.AssertPluginConforms(t, panel(), "acme-halogen-link-checker", os.DirFS("resources/js/halogen"))`,
	)
	migrations, err := filepath.Glob(filepath.Join(base, root+"go/migrations/*_create_link_checker_table.go"))
	if err != nil || len(migrations) != 1 {
		t.Fatalf("the migrations are %v", migrations)
	}
	name := strings.TrimSuffix(filepath.Base(migrations[0]), ".go")
	assertHolds(t, read(t, base, root+"go/migrations/migrations.go"), `{Name: "`+name+`", Run: createLinkCheckerTable},`)
	assertHolds(t, read(t, base, root+"go/migrations/"+name+".go"), `schema.Create(ctx, "link_checker", func(table *schema.Blueprint) {`, `name.Collation("utf8mb4_bin")`)
	assertHolds(t, read(t, base, root+".github/workflows/go.yml"),
		"    working-directory: go\n",
		"name: test (${{ matrix.name }})",
		"url: mariadb://root:password@127.0.0.1:3306/plugin",
		"run: go run golang.org/x/vuln/cmd/govulncheck@v1.11.0 ./...",
	)
	assertHolds(t, read(t, base, root+".github/workflows/ui.yml"),
		"run: npm run build",
		"changed=$(git status --porcelain --ignored --untracked-files=all -- rust go php)",
		"run: npx --yes stylelint@18.2.0 --allow-empty-input '**/*.css'\n",
	)
	assertHolds(t, read(t, base, root+".github/dependabot.yml"), "  - package-ecosystem: gomod\n    directory: /go\n", "      default-days: 7\n  - package-ecosystem: npm\n    directory: /ui\n")
	assertHolds(t, read(t, base, root+".github/workflows/compatibility.yml"),
		"uses: halogenhq/plugins/.github/workflows/compatibility.yml@v2 ",
		"      language: go\n      package: github.com/acme/acme-halogen-link-checker/go\n      plugin: linkchecker.New\n      renderers: fixture\n",
	)
	assertHolds(t, read(t, base, root+".github/workflows/release.yml"),
		"tags: ['v*']",
		"  go:\n    needs: check\n",
		`-f "ref=refs/tags/go/$TAG" -f "sha=$GITHUB_SHA"`,
		`GOPROXY=proxy.golang.org go list -m "github.com/acme/acme-halogen-link-checker/go@$TAG"`,
	)
	assertHolds(t, read(t, base, root+"ui/vite.config.ts"), "outDir: 'dist'", "entry: 'src/link-checker.ts'", "fileName: () => 'link-checker.js'")
	assertHolds(t, read(t, base, root+"ui/package.json"),
		`"name": "acme-halogen-link-checker"`,
		`"build": "vite build && npm run copy:rust --if-present && npm run copy:go --if-present && npm run copy:php --if-present"`,
		`"copy:go": "rm -rf ../go/dist ../go/resources/js && cp -R dist ../go/dist && cp -R resources/js ../go/resources/js"`,
	)
	assertHolds(t, read(t, base, root+"README.md"),
		"| Go | `go get github.com/acme/acme-halogen-link-checker/go` | [Guide](go/README.md) |",
		"(https://github.com/acme/acme-halogen-link-checker/issues)",
	)
	assertHolds(t, read(t, base, root+"CONTRIBUTING.md"),
		"DATABASE_URL=mariadb://root@127.0.0.1/link_checker go test ./...\n```",
		"components for the `fixture` renderer",
		"npm run watch -- --outDir ../go/dist",
		"The workflow tags the module `go/v1.2.3`",
	)
	assertHolds(t, read(t, base, root+"SECURITY.md"),
		"(https://github.com/acme/acme-halogen-link-checker/security/advisories/new)",
		"`halogen:doctor --advisories`",
		"- **Go:** report it to the [Go vulnerability database]",
	)
	assertHolds(t, read(t, base, root+"go/README.md"), "go get github.com/acme/acme-halogen-link-checker/go", "Plugins(linkchecker.New[models.User]())", "\n```\n\nThen run `laravel migrate`, which creates the plugin's table.\n\nThe panel")
	assertHolds(t, read(t, base, root+"LICENSE"), "Copyright (c) The acme-halogen-link-checker contributors")

	client.Command("make:halogen-plugin Redirects --module --element --repository github.com/halogenhq/halogen-redirects").AssertSuccessful()
	root = "packages/halogen-redirects/"
	assertHolds(t, read(t, base, root+"go/plugin.go"),
		`func (*Plugin[U]) ID() string { return "redirects" }`,
		`halogen.NewEmbeddedAssetModule(halogen.CustomElements{}, "redirects", bundle, "redirects.js")`,
		"type NoticeProps struct{}",
	)
	assertHolds(t, read(t, base, root+"go/dist/redirects-notice.js"), "import('../resources/js/halogen/redirects-notice.schema').RedirectsNoticeProps")
	for _, file := range []string{"src/redirects.js", "src/redirects-notice.js", "resources/js/halogen/redirects-notice.schema.json"} {
		if source, embedded := read(t, base, root+"ui/"+file), read(t, base, root+"go/"+strings.Replace(file, "src/", "dist/", 1)); source != embedded {
			t.Errorf("the module's copy of ui/%s is\n%s\nnot\n%s", file, embedded, source)
		}
	}
	assertHolds(t, read(t, base, root+"ui/tests/elements.test.ts"), "load: () => import('../src/redirects.js'),")
	assertHolds(t, read(t, base, root+"ui/package.json"), `"test": "vitest run"`, "cp -R src ../go/dist")
	assertHolds(t, read(t, base, root+".github/workflows/go.yml"), "name: test (${{ matrix.database }})")
	if compatibility := read(t, base, root+".github/workflows/compatibility.yml"); !strings.HasSuffix(compatibility, "      plugin: redirects.New\n") {
		t.Errorf("custom elements are checked on every renderer:\n%s", compatibility)
	}

	client.Command("make:halogen-plugin Feeds --module").AssertFailed().AssertErrorOutputContains("--module needs --repository")
}

func TestMakeThemeCompilesTheRenderersStylesheetOrWritesAThemeModule(t *testing.T) {
	client, base := application(t)

	client.Command("make:halogen-theme").AssertSuccessful().
		AssertErrorOutputContains("`npm install --save-dev tailwindcss @tailwindcss/cli @halogenhq/fixture`").
		AssertErrorOutputContains("Set it with `.Theme(\"/build/halogen/theme.css\")` on the panel.")
	assertHolds(t, read(t, base, "resources/css/halogen/theme.css"), "@import '@halogenhq/fixture/app.css';", "npm run build:halogen-theme")
	client.Command("make:halogen-theme").AssertFailed().AssertErrorOutputContains("is there already")

	client.Command("make:halogen-theme Soft --module --repository https://github.com/halogenhq/halogen-soft-theme").AssertSuccessful()
	root := "packages/halogen-soft-theme/"
	assertHolds(t, read(t, base, root+"go/theme.go"), "package softtheme", "func New() *halogen.Theme {", `return halogen.NewTheme("soft-theme", 3, files)`)
	assertHolds(t, read(t, base, root+"go/theme_test.go"), `softtheme "github.com/halogenhq/halogen-soft-theme/go"`, "ThemePreset(softtheme.New())",
		"halogentest.AssertThemeConforms(t, softtheme.New(), ")
	assertHolds(t, read(t, base, root+"go/dist/theme.css"), "The Soft theme", ":root {")
	if source, embedded := read(t, base, root+"ui/src/theme.css"), read(t, base, root+"go/dist/theme.css"); source != embedded {
		t.Errorf("the module's copy of ui/src/theme.css is\n%s\nnot\n%s", embedded, source)
	}
	assertHolds(t, read(t, base, root+"ui/package.json"), `"./theme.css": "./src/theme.css"`, `"repository": "https://github.com/halogenhq/halogen-soft-theme"`, `"copy:go": "rm -rf ../go/dist && cp -R src ../go/dist"`)
	assertHolds(t, read(t, base, root+"ui/README.md"), "@import '@halogenhq/fixture/app.css';\n@import 'halogen-soft-theme/theme.css';")
	assertHolds(t, read(t, base, root+"go/README.md"), "ThemePreset(softtheme.New())")
	assertHolds(t, read(t, base, root+"CONTRIBUTING.md"), "The build copies `ui/src/` into `go/dist/`.", "**npm:** set the version in `ui/package.json`", "npm publish --access public")
	assertHolds(t, read(t, base, root+".github/workflows/ui.yml"), "run: npx --yes stylelint@18.2.0 'ui/src/**/*.css'\n")
	assertHolds(t, read(t, base, root+".github/workflows/release.yml"), "  go:\n    needs: check\n", "  npm:\n    needs: check\n", "package-manager-cache: false", "ui/package.json is at $version")
	assertHolds(t, read(t, base, root+"stylelint.config.mjs"), "ignoreProperties: ['/^--/']")
	assertHolds(t, read(t, base, root+".github/workflows/compatibility.yml"),
		"      language: go\n      package: github.com/halogenhq/halogen-soft-theme/go\n      plugin: softtheme.New\n      mode: theme\n",
		"checks the theme as the directory's own runs do")
	requireHalogen(t, filepath.Join(base, root, "go"), "github.com/halogenhq/halogen-soft-theme/go")
	compiles(t, filepath.Join(base, root, "go"))

	client.Command("make:halogen-theme Soft").AssertFailed().AssertErrorOutputContains("with --module")
	client.Command("make:halogen-theme --module").AssertFailed().AssertErrorOutputContains("name it")
}

func TestMakeIconSetWritesAnIconSetModule(t *testing.T) {
	client, base := application(t)

	client.Command("make:halogen-icon-set PhosphorIcons --repository https://github.com/halogenhq/halogen-phosphor-icons").AssertSuccessful().
		AssertErrorOutputContains("Add it with `.IconSet(phosphoricons.New())` on the panel.")
	root := "packages/halogen-phosphor-icons/"
	assertHolds(t, read(t, base, root+"go/icon_set.go"), "package phosphoricons", "func New() *halogen.IconSet {",
		`halogen.NewIconSet("phosphor-icons", drawings)`,
		`Bell      schema.Icon = "custom:phosphor-icons-bell"`,
		"schema.IconAliasTopbarOpenDatabaseNotificationsButton: Bell,")
	assertHolds(t, read(t, base, root+"go/icon_set_test.go"), `phosphoricons "github.com/halogenhq/halogen-phosphor-icons/go"`,
		"halogentest.AssertIconSetConforms(t, phosphoricons.New())", "IconSet(phosphoricons.New())")
	assertHolds(t, read(t, base, root+"go/icons.json"), `"phosphor-icons-dashboard": [["rect", {"x": "4", "y": "4", "width": "16", "height": "16", "rx": "2"}]],`)
	assertHolds(t, read(t, base, root+"go/README.md"), "IconSet(phosphoricons.New())", "phosphoricons.Bell")
	assertHolds(t, read(t, base, root+"README.md"), "The Phosphor icon set for your [Halogen]")
	assertHolds(t, read(t, base, root+"CONTRIBUTING.md"), "## Draw the icons", "starts with `phosphor-icons-`")
	assertHolds(t, read(t, base, root+"CHANGELOG.md"), "- The Phosphor icon set.")
	assertHolds(t, read(t, base, root+".github/workflows/compatibility.yml"),
		"      language: go\n      package: github.com/halogenhq/halogen-phosphor-icons/go\n      plugin: phosphoricons.New\n      mode: icon-set\n",
		"checks the icon set as the directory's own runs do")
	assertHolds(t, read(t, base, root+".github/workflows/release.yml"), "  go:\n    needs: check\n")
	dependabot := read(t, base, root+".github/dependabot.yml")
	assertHolds(t, dependabot, "directory: /go")
	for _, file := range []string{"stylelint.config.mjs", "ui/.gitignore", ".github/workflows/ui.yml"} {
		if _, err := os.Stat(filepath.Join(base, root, file)); err == nil {
			t.Errorf("the icon set, which has no frontend, has %s", file)
		}
	}
	if strings.Contains(dependabot, "npm") {
		t.Errorf("dependabot updates an npm package that the set doesn't have:\n%s", dependabot)
	}
	requireHalogen(t, filepath.Join(base, root, "go"), "github.com/halogenhq/halogen-phosphor-icons/go")
	compiles(t, filepath.Join(base, root, "go"))

	client.Command("make:halogen-icon-set Lucent --vendor Acme --repository https://github.com/acme/acme-halogen-lucent-icons").AssertSuccessful()
	assertHolds(t, read(t, base, "packages/acme-halogen-lucent-icons/go/icon_set.go"), `halogen.NewIconSet("acme-halogen-lucent-icons", drawings)`)
	client.Command("make:halogen-icon-set PhosphorIcons --repository https://github.com/halogenhq/halogen-phosphor-icons").AssertFailed().AssertErrorOutputContains("is there already")
	client.Command("make:halogen-icon-set Other").AssertFailed().AssertErrorOutputContains("needs --repository")
	client.Command("make:halogen-icon-set").AssertFailed().AssertErrorOutputContains("name it")
}

func TestMakePageWritesEachKindOfPage(t *testing.T) {
	client, base := application(t)

	client.Command("make:halogen-page Reports").AssertSuccessful().
		AssertErrorOutputContains("Created `admin/reports_test.go`, which opens the page.").
		AssertErrorOutputContains("List it with `.Pages(ReportsPage())` on the panel.")
	assertHolds(t, read(t, base, "admin/reports.go"), `halogen.NewPage[struct{}]("Reports", viewPanel)`)
	assertHolds(t, read(t, base, "admin/reports_test.go"), `client.ActingAs(&user).Get("/admin/reports")`, `AssertProp("page.title", "Reports")`)

	client.Command("make:halogen-page Settings --form").AssertSuccessful()
	assertHolds(t, read(t, base, "admin/settings.go"), "type Settings struct {", "SubmitFunc(func(context.Context, *models.User, Settings) (*halogen.Notification, error) {")
	assertHolds(t, read(t, base, "admin/settings_test.go"),
		`AssertProp("page.submit", true)`,
		`AssertProp("record.title", "Settings")`,
		`PatchJSON("/admin/settings", map[string]any{"title": "Settings"})`,
		`halogentest.AssertNotified(t, saved, schema.StatusSuccess, "Saved")`,
	)
	client.Command("make:halogen-page Status --read-only").AssertSuccessful()
	assertHolds(t, read(t, base, "admin/status.go"), "form.New(entries.NewTextEntry(&p.Title))")
	assertHolds(t, read(t, base, "admin/status_test.go"), `AssertProp("page.form.components.0.name", "title")`)

	client.Command("make:halogen-page Profile --profile").AssertSuccessful().AssertErrorOutputContains("Set it with `.Profile(ProfilePage())` on the panel.")
	assertHolds(t, read(t, base, "admin/profile.go"), "form.NewTextInput(&p.CurrentPassword).Password().CurrentPassword()", "form.NewAIAccess()", `values["email"], values["email_verified_at"] = profile.Email, nil`)
	client.Command("make:halogen-page SignUp --registration").AssertSuccessful().AssertErrorOutputContains("Set it with `.Registration(SignUpPage())` on the panel.")
	assertHolds(t, read(t, base, "admin/sign_up.go"), "return accounts.NewRegistration(signUpForm, signUpAccount)", "UniqueIn(func(u *models.User) *string { return &u.Email })")

	if err := os.MkdirAll(filepath.Join(base, "models"), 0o755); err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(filepath.Join(base, "models/team.go"), []byte("package models\n\ntype Team struct {\n\tID uint64\n\tName string\n\tSlug string\n}\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	client.Command("make:halogen-page RegisterTeam --tenant-registration --model Team").AssertSuccessful().
		AssertErrorOutputContains("Set it with `.TenantRegistration(RegisterTeamPage())` on the panel.")
	assertHolds(t, read(t, base, "admin/register_team.go"), `halogen.NewPage[NewTeam]("Register team", policies.CreateTeam)`, `model.Attach(ctx, &tenant, user)`)
	client.Command("make:halogen-page Team --tenant-profile").AssertSuccessful()
	assertHolds(t, read(t, base, "admin/team.go"), `Slug("team")`, "tenancy.Key[uint64](ctx)", "policies.UpdateTeam(&tenant)(ctx, user)")

	client.Command("make:halogen-page Map --custom --element").AssertSuccessful()
	assertHolds(t, read(t, base, "public/halogen/pages/map.js"), "customElements.define('app-map-page', Map);")
	assertHolds(t, read(t, base, "public/halogen/elements.js"), "registerHalogenElement('Map', 'app-map-page', () => import('./pages/map.js'));")

	client.Command("make:halogen-page Other --form --read-only").AssertFailed().AssertErrorOutputContains("one kind of page")
	client.Command("make:halogen-page Other --element").AssertFailed().AssertErrorOutputContains("pass --custom")
	client.Command("make:halogen-page Other --model Team").AssertFailed().AssertErrorOutputContains("tenant page's model")
}

// A renamed call of the model package may keep its text valid and stop compiling in the host.
func TestTheTenantPagesThatMakePageWritesCompile(t *testing.T) {
	client, base := application(t)
	write := hostOf(t, base)
	write("models/team.go", `package models

type Team struct {
	ID    uint64
	Name  string
	Slug  string
	Users []User `+"`model:\"belongs_to_many\"`"+`
}
`)
	write("policies/team.go", `package policies

import (
	"context"

	"go.laravel.com/auth"

	"app/models"
)

func CreateTeam() auth.Ability[models.User] {
	return func(context.Context, *models.User) error { return nil }
}

func UpdateTeam(*models.Team) auth.Ability[models.User] {
	return CreateTeam()
}
`)

	client.Command("make:halogen-page RegisterTeam --tenant-registration --model Team").AssertSuccessful()
	client.Command("make:halogen-page Team --tenant-profile").AssertSuccessful()

	compiles(t, base)
}

// hostOf makes a module of base with the users' model, and returns what writes another file of it.
func hostOf(t *testing.T, base string) func(path, source string) {
	t.Helper()
	write := func(path, source string) {
		t.Helper()
		if err := os.MkdirAll(filepath.Dir(filepath.Join(base, path)), 0o755); err != nil {
			t.Fatal(err)
		}
		if err := os.WriteFile(filepath.Join(base, path), []byte(source), 0o644); err != nil {
			t.Fatal(err)
		}
	}
	requireHalogen(t, base, "app")
	write("models/user.go", `package models

import "strconv"

type User struct {
	ID    int64
	Name  string
	Email string
}

func (u User) AuthIdentifier() string  { return strconv.FormatInt(u.ID, 10) }
func (User) AuthPassword() string      { return "" }
func (User) AuthRememberToken() string { return "" }
`)

	return write
}

func TestTheResourcesAndActionsThatTheGeneratorsWriteCompile(t *testing.T) {
	client, base := application(t)
	write := hostOf(t, base)
	write("models/tag.go", "package models\n\ntype TagID uint64\n\ntype Tag struct {\n\tID TagID\n\tTitle string\n}\n")
	write("policies/tag.go", "package policies\n\nimport \"app/models\"\n\nfunc IsPinned(tag *models.Tag) bool { return tag.ID == 1 }\n")
	write("models/experiment.go", "package models\n\ntype ABTest struct {\n\tID uint64\n}\n\ntype PostMeta struct {\n\tID uint64\n}\n\ntype Post_Meta struct {\n\tID uint64\n}\n")
	write("models/blog_post.go", "package models\n\nimport \"time\"\n\ntype BlogPost struct {\n\tID uint64\n\tTitle string\n\tCreatedAt time.Time\n\tTags []Tag `model:\"belongs_to_many\"`\n}\n")

	client.Command("halogen:install --renderer react").AssertSuccessful()
	client.Command("make:halogen-action Publish --model BlogPost").AssertSuccessful().
		AssertErrorOutputContains("Nobody passes `UpdateBlogPost` until you write the rules.")
	assertHolds(t, read(t, base, "policies/blog_post.go"), `return auth.Deny("Nobody may change blog posts yet.")`)
	client.Command("make:halogen-action ArchiveSelected --model BlogPost --bulk --input").AssertSuccessful().
		AssertErrorOutputMissing("policies/")
	client.Command("make:halogen-action RebuildIndex --page Reports --input").AssertSuccessful()
	client.Command("make:halogen-resource BlogPost --view").AssertSuccessful().
		AssertErrorOutputContains("Nobody passes `ViewAnyBlogPost`, `CreateBlogPost`, `DeleteBlogPost`, `ViewBlogPost` until you write the rules.")
	client.Command("make:halogen-resource Tag").AssertSuccessful().
		AssertErrorOutputContains("Policy written to `policies/tag.go`.")
	client.Command("make:halogen-resource ABTest").AssertSuccessful().
		AssertErrorOutputContains("Policy written to `policies/ab_test_policy.go`.")
	client.Command("make:halogen-dashboard Home --home").AssertSuccessful()
	client.Command("make:halogen-dashboard Reports").AssertSuccessful()
	for _, widget := range []string{"Figures", "Counted --model BlogPost --model Tag --model PostMeta --model Post_Meta", "Trend --chart", "Latest --table --model BlogPost", "NewestTags --table --model Tag"} {
		client.Command("make:halogen-widget " + widget).AssertSuccessful()
	}
	client.Command("make:halogen-widget PostsPerDay --chart --model BlogPost").AssertSuccessful()
	client.Command("make:halogen-widget Both --chart --model BlogPost --model Tag").AssertFailed()
	for _, registered := range []string{
		"relation-manager BlogPost Tags", "exporter BlogPost --xlsx", "importer BlogPost", "page Newsletter --form", "page Profile --profile",
		"page Calendar --custom --element", "component Rating --element", "plugin Redirects --element", "theme",
	} {
		client.Command("make:halogen-" + registered).AssertSuccessful().
			AssertErrorOutputMissing("List it with").AssertErrorOutputMissing("Set it with").AssertErrorOutputMissing("Load the module with")
	}

	compiles(t, base)
}

// requireHalogen writes the go.mod of the module name at dir, which requires what this module does, where the test's
// build found it, and this module's source.
func requireHalogen(t *testing.T, dir, name string) {
	t.Helper()
	module, err := filepath.Abs("..")
	if err != nil {
		t.Fatal(err)
	}
	for file, source := range map[string]string{
		"go.mod": strings.Replace(read(t, module, "go.mod"), "module halogenhq.dev/halogen\n", "module "+name+"\n", 1) +
			"\nrequire halogenhq.dev/halogen v0.0.0\n\nreplace halogenhq.dev/halogen => " + module + "\n",
		"go.sum": read(t, module, "go.sum"),
	} {
		if err := os.WriteFile(filepath.Join(dir, file), []byte(source), 0o644); err != nil {
			t.Fatal(err)
		}
	}
}

func compiles(t *testing.T, dir string) {
	t.Helper()
	build := exec.Command("go", "build", "./...")
	build.Dir = dir
	build.Env = append(os.Environ(), "GOFLAGS=-mod=mod", "GOWORK=off")
	if output, err := build.CombinedOutput(); err != nil {
		t.Fatalf("the generated files don't compile: %v\n%s", err, output)
	}
}

func TestMakeActionWritesEachKindWithTheTestThatRunsIt(t *testing.T) {
	client, base := application(t)

	client.Command("make:halogen-action Publish --model BlogPost").AssertSuccessful().
		AssertErrorOutputContains("Created `admin/publish_test.go`, which runs the action.").
		AssertErrorOutputContains("List it with `.RecordActions(action.NewRecordAction(Publish{}))` on the resource.").
		AssertErrorOutputContains("give BlogPost a factory")
	assertHolds(t, read(t, base, "admin/publish_test.go"),
		"func TestPublishRunsOnABlogPost(t *testing.T) {",
		"record := client.Create(factories.BlogPost)",
		`list := "/admin/blog-posts"`,
		`halogentest.CallAction(client.ActingAs(&user).From(list).Client, list+"/"+fmt.Sprint(key), "publish", nil).AssertOK()`,
		`key, err := model.RouteKey(&record, "")`,
		`halogentest.AssertNotified(t, ran, schema.StatusSuccess, "Done")`,
	)
	client.Command("make:halogen-action ArchiveSelected --model BlogPost --bulk").AssertSuccessful()
	assertHolds(t, read(t, base, "admin/archive_selected_test.go"),
		"func TestArchiveSelectedRunsOnTheSelectedBlogPosts(t *testing.T) {",
		`ran := halogentest.CallBulkAction(client.ActingAs(&user).From(list).Client, list, "archive-selected", []any{key}, nil).AssertOK()`,
		`halogentest.AssertNotified(t, ran, schema.StatusSuccess, "Archive selected: done for 1")`,
	)
	client.Command("make:halogen-action RebuildIndex --page Reports --input").AssertSuccessful().
		AssertErrorOutputContains("List it with `.HeaderActions(action.NewPageAction(RebuildIndex{}))` on the Reports page.")
	assertHolds(t, read(t, base, "admin/rebuild_index.go"),
		"func (RebuildIndex) Definition(d *action.Definition[struct{}, RebuildIndexInput]) *action.Definition[struct{}, RebuildIndexInput] {",
		"func (RebuildIndex) Authorize(ctx context.Context, user *models.User) error {",
		"func (RebuildIndex) Handle(context.Context, *models.User, RebuildIndexInput) (*action.Result, error) {",
	)
	assertHolds(t, read(t, base, "admin/rebuild_index_test.go"),
		`page := "/admin/reports"`,
		`halogentest.CallResourceAction(client.ActingAs(&user).From(page).Client, page, "rebuild-index", nil).AssertOK()`,
	)

	client.Command("make:halogen-action Publish --model BlogPost").AssertFailed().AssertErrorOutputContains("is there already")
	client.Command("make:halogen-action Refresh --page Reports --bulk").AssertFailed().AssertErrorOutputContains("leave out --model and --bulk")
}
