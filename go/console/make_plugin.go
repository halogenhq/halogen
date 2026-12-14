package console

import (
	"context"
	"flag"
	"fmt"
	"go/token"
	"net/url"
	"path"
	"path/filepath"
	"runtime/debug"
	"strings"

	laravel "go.laravel.com"
	"go.laravel.com/config"
	"go.laravel.com/console"
	"go.laravel.com/date"
	"go.laravel.com/str"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/schema"
)

// halogenModule is the module path of Halogen's Go edition, which a plugin
// module requires.
const halogenModule = "halogenhq.dev/halogen"

// elementCasesPackages are the packages that a plugin's element cases run
// on, as @halogenhq/conformance's plugin entry documents them.
const elementCasesPackages = "@halogenhq/conformance @halogenhq/core @inertiajs/core vitest @testing-library/dom axe-core jsdom"

// MakePlugin is make:halogen-plugin, which writes a plugin with its asset
// module, for the panel's renderer or with --element as custom elements: in
// the plugins package beside the panel, with the test that a panel with it
// boots, or with --module, as a Go module of its own under packages/, which
// other applications install with go get.
type MakePlugin struct {
	panels     panels
	dir        string
	module     bool
	vendor     string
	repository string
	migration  bool
	element    bool
}

// Name returns the command's name.
func (*MakePlugin) Name() string { return "make:halogen-plugin" }

// Description returns the command's summary.
func (*MakePlugin) Description() string { return "Create a plugin of the panel" }

// Arguments declares NAME, the plugin.
func (*MakePlugin) Arguments() []laravel.Argument {
	return []laravel.Argument{{Name: "NAME", Description: "The plugin, such as Redirects", Required: true}}
}

// Flags declares --dir, the panel's package directory, and --module with
// its --vendor, --repository and --migration, and --element.
func (m *MakePlugin) Flags(flags *flag.FlagSet) {
	flags.StringVar(&m.dir, "dir", panelDir, "The panel's package directory, whose plugins package holds the plugin, and the ID of the panel whose renderer its module is built for")
	flags.BoolVar(&m.module, "module", false, "Make the plugin a Go module under packages/, with its tests, CI and release workflows, for other applications to install")
	flags.StringVar(&m.vendor, "vendor", "", "With --module, the vendor of a community plugin, which names it <vendor>-halogen-<name> rather than halogen-<name>")
	flags.StringVar(&m.repository, "repository", "", "With --module, the URL of the plugin's repository, whose go/ directory the module path names")
	flags.BoolVar(&m.migration, "migration", false, "With --module, a migration of the plugin's own table, which the plugin installs, and CI that runs the tests on SQLite, PostgreSQL, MySQL and MariaDB")
	flags.BoolVar(&m.element, "element", false, "Write the plugin's asset module as custom elements, which every renderer hosts, with a render hook's notice")
}

// plugin is the plugin's names, from the name that the command takes.
type plugin struct {
	name, snake, kebab, title string
}

func pluginNamed(name string) plugin {
	name = str.Studly(name)

	return plugin{name: name, snake: str.Snake(name), kebab: str.Kebab(name), title: str.Headline(name)}
}

// Run writes the plugin.
func (m *MakePlugin) Run(ctx context.Context, c *console.Console) error {
	p := pluginNamed(c.Args[0])
	if !token.IsExported(p.name) || !token.IsIdentifier(p.name) {
		return console.Usagef("%q isn't an exported Go type, such as Redirects", c.Args[0])
	}
	if !m.module && (m.vendor != "" || m.repository != "" || m.migration) {
		return console.Usagef("--vendor, --repository and --migration make a plugin module: pass --module")
	}
	// The plugin's test boots it on the panel's renderer, which a module
	// that isn't custom elements is built for too.
	renderer, err := m.panels.renderer(m.dir)
	if err != nil {
		return err
	}
	base := config.From(ctx).App.BasePath
	if m.module {
		return m.makeModule(ctx, c, base, p, renderer)
	}

	return m.makeInApplication(c, base, p, renderer)
}

// makeInApplication writes the plugin in <dir>/plugins/<name>.go, with its
// asset module in <name>/dist beside it and the test that a panel with it
// boots.
func (m *MakePlugin) makeInApplication(c *console.Console, base string, p plugin, renderer halogen.Renderer) error {
	if !token.IsIdentifier(m.dir) || token.IsKeyword(m.dir) {
		return console.Usagef("--dir %q isn't a Go package name, such as admin", m.dir)
	}
	module, err := modulePath(base)
	if err != nil {
		return err
	}
	file := filepath.Join(m.dir, "plugins", p.snake+".go")
	test := filepath.Join(m.dir, "plugins", p.snake+"_test.go")
	dist := path.Join(m.dir, "plugins", p.snake, "dist")
	bundle := path.Join(dist, p.kebab+".js")
	files := []string{file, test, bundle}
	notice, props := path.Join(dist, p.kebab+"-notice.js"), path.Join("resources/js/halogen", p.kebab+"-notice.schema.json")
	if m.element {
		files = append(files, notice, props)
	}
	if err := missing(base, files...); err != nil {
		return err
	}
	data := map[string]any{
		"Module":         module,
		"Package":        m.dir,
		"Plugin":         p.name,
		"Title":          p.title,
		"ID":             p.kebab,
		"Snake":          p.snake,
		"Kebab":          p.kebab,
		"Var":            str.Camel(p.name),
		"Schema":         schema.VersionNumber,
		"Element":        m.element,
		"Target":         rendererExpression(renderer),
		"RendererImport": rendererImport(renderer),
		"Renderer":       rendererExpression(renderer),
	}
	if m.element {
		data["Target"] = "halogen.CustomElements{}"
	}
	if err := write(base, file, "plugin.go.stub", data); err != nil {
		return err
	}
	c.Successf("Plugin created at `%s`.", filepath.ToSlash(file))
	if err := m.writeBundle(c, base, p, p.kebab, bundle, notice, props, "../../../../resources/js/halogen/"+p.kebab+"-notice.schema", renderer); err != nil {
		return err
	}
	if err := write(base, test, "plugin_test.go.stub", data); err != nil {
		return err
	}
	c.Successf("Created `%s`, whose Test%sConforms fails on what keeps the plugin from conforming with the panel's renderer.", filepath.ToSlash(test), p.name)
	c.Infof("List it with `.Plugins(plugins.%s{})` on the panel.", p.name)
	if !m.element {
		c.Warnf("Build the plugin's components for %s into `%s`, register each in `%s` with `registerHalogenComponent` from `@halogenhq/core/registry`, and list it in the module's `.Components(...)`.", renderer.Bundle().ID, dist, bundle)
	}

	return nil
}

// writeBundle writes the plugin's asset module at bundle, which the panel
// serves under namespace and which registers nothing yet for renderer, or
// with --element, registers the render hook's notice, the custom element at
// notice whose props the schema at props describes, which the element's
// types import by types.
func (m *MakePlugin) writeBundle(c *console.Console, base string, p plugin, namespace, bundle, notice, props, types string, renderer halogen.Renderer) error {
	header := fmt.Sprintf("// The %s plugin's asset module, which the plugin embeds with the files it imports, and which the panel serves\n// at `/vendor/%s/`.", p.title, namespace)
	if !m.element {
		source := fmt.Sprintf("%s Built for the panel's renderer, %s, it registers each component that the plugin renders\n// with `registerHalogenComponent` from `@halogenhq/core/registry`.\n", header, renderer.Bundle().ID)
		if err := create(filepath.Join(base, bundle), []byte(source)); err != nil {
			return err
		}
		c.Successf("Created `%s`.", bundle)
		return nil
	}
	name := p.name + "Notice"
	source := fmt.Sprintf("%s A plain ES module that imports no framework, so that the plugin runs on\n// whatever renderer draws the panel, which loads each element's module the first time a page shows it.\n"+
		"import { registerHalogenElement } from '@halogenhq/core/registry';\n\nregisterHalogenElement('%s', '%s-notice', () => import('./%s-notice.js'));\n", header, name, p.kebab, p.kebab)
	if err := create(filepath.Join(base, bundle), []byte(source)); err != nil {
		return err
	}
	c.Successf("Created `%s`.", bundle)
	element, err := neutralStub(base, "element.hook.js.stub", map[string]string{
		"name": name, "tag": p.kebab + "-notice", "types": types, "props": name + "Props", "title": p.title,
	})
	if err != nil {
		return err
	}
	if err := create(filepath.Join(base, notice), []byte(element)); err != nil {
		return err
	}
	c.Successf("Created `%s`.", notice)
	if err := write(base, props, "component.schema.json.stub", map[string]any{"Name": name, "Props": name + "Props"}); err != nil {
		return err
	}
	c.Successf("Created `%s`.", props)

	return nil
}

// makeModule writes the plugin as a repository of its own in packages/:
// the Go module in go/, which embeds the asset module in go/dist and is
// released by its go/vX.Y.Z tags, its tests, the frontend that builds the
// asset module in ui/, its README, changelog and licence, and its CI and
// release workflows.
func (m *MakePlugin) makeModule(ctx context.Context, c *console.Console, base string, p plugin, renderer halogen.Renderer) error {
	if m.repository == "" {
		return console.Usagef("--module needs --repository, the URL of the plugin's repository, such as https://github.com/acme/acme-halogen-%s: the module path is its go/ directory", p.kebab)
	}
	repositoryPath, err := repositoryPath(m.repository)
	if err != nil {
		return err
	}
	// An official plugin is halogen-<name>, a community plugin
	// <vendor>-halogen-<name>, and the plugin's ID and namespace are the
	// name without halogen-, which keeps /vendor/{id}/ unique.
	name := "halogen-" + p.kebab
	if m.vendor != "" {
		name = str.Kebab(m.vendor) + "-halogen-" + p.kebab
	}
	id := strings.TrimPrefix(name, "halogen-")
	pkg := strings.ReplaceAll(p.snake, "_", "")
	if token.IsKeyword(pkg) {
		return console.Usagef("the plugin's package would be %q, a Go keyword: name the plugin otherwise", pkg)
	}
	modulePath := repositoryPath + "/go"
	root := path.Join("packages", name)
	at := func(file string) string { return path.Join(root, file) }
	migration := ""
	if m.migration {
		migration = date.Now(ctx).UTC().Format("2006_01_02_150405") + "_create_" + p.snake + "_table"
	}
	goFiles := [][2]string{
		{at("go/plugin.go"), "plugin.module.go.stub"},
		{at("go/plugin_test.go"), "plugin.module_test.go.stub"},
	}
	if m.migration {
		goFiles = append(goFiles,
			[2]string{at("go/migrations/migrations.go"), "plugin.module.migrations.go.stub"},
			[2]string{at("go/migrations/" + migration + ".go"), "plugin.module.migration.go.stub"})
	}
	files := [][2]string{
		{at("go/go.mod"), "plugin.module.go.mod.stub"},
		{at("README.md"), "plugin.module.readme.md.stub"},
		{at("CHANGELOG.md"), "plugin.module.changelog.md.stub"},
		{at("LICENSE"), "plugin.module.license.stub"},
		{at(".gitignore"), "plugin.module.gitignore.stub"},
		{at(".github/dependabot.yml"), "plugin.module.dependabot.yml.stub"},
		{at(".github/workflows/ci.yml"), "plugin.module.ci.yml.stub"},
		{at(".github/workflows/release.yml"), "plugin.module.release.yml.stub"},
		{at("ui/package.json"), "plugin.module.package.json.stub"},
	}
	if m.element {
		files = append(files, [2]string{at("ui/tests/elements.test.ts"), "plugin.module.elements.test.ts.stub"})
	}
	bundle := at("go/dist/" + p.kebab + ".js")
	notice, props := at("go/dist/"+p.kebab+"-notice.js"), at("go/resources/js/halogen/"+p.kebab+"-notice.schema.json")
	entry, vite := at("ui/src/"+p.kebab+".ts"), at("ui/vite.config.ts")
	paths := []string{bundle}
	for _, file := range append(goFiles, files...) {
		paths = append(paths, file[0])
	}
	if m.element {
		paths = append(paths, notice, props)
	} else {
		paths = append(paths, entry, vite)
	}
	if err := missing(base, paths...); err != nil {
		return err
	}

	data := map[string]any{
		"Package":        pkg,
		"ModulePath":     modulePath,
		"Plugin":         p.name,
		"Title":          p.title,
		"ID":             id,
		"Kebab":          p.kebab,
		"Env":            strings.ToUpper(p.snake),
		"Schema":         schema.VersionNumber,
		"Element":        m.element,
		"Migration":      migration,
		"Table":          p.snake,
		"RendererID":     renderer.Bundle().ID,
		"RendererImport": rendererImport(renderer),
		"Renderer":       rendererExpression(renderer),
	}
	for _, file := range goFiles {
		if err := write(base, file[0], file[1], data); err != nil {
			return err
		}
		c.Successf("Created `%s`.", file[0])
	}
	version, minor := halogenVersion()
	values := map[string]string{
		"name":            name,
		"module":          modulePath,
		"package":         pkg,
		"plugin":          p.name,
		"title":           p.title,
		"snake":           p.snake,
		"env":             strings.ToUpper(p.snake),
		"module_file":     p.kebab + ".js",
		"halogen_minor":   minor,
		"require":         "",
		"readme_installs": "",
		"readme_database": "",
		"readme_engines":  "",
	}
	if version != "" {
		values["require"] = "\nrequire " + halogenModule + " " + version + "\n"
	}
	testJob := "plugin.module.ci.test.yml.stub"
	if m.migration {
		testJob = "plugin.module.ci.test.engines.yml.stub"
		values["readme_installs"] = " and its migrations"
		values["readme_database"] = "\n## Migrations\n\nThe plugin's tables come from its migrations in `go/migrations`, which `Install` adds to the application's, so the application's `migrate` creates them with its own, in the order of their names. They run on the application's engine, whichever it is, and CI runs the tests on SQLite, PostgreSQL, MySQL and MariaDB.\n"
		values["readme_engines"] = fmt.Sprintf("\nDATABASE_URL=mysql://root@127.0.0.1/%s go test ./...\nDATABASE_URL=mariadb://root@127.0.0.1/%s go test ./...", p.snake, p.snake)
	}
	if values["test_job"], err = neutralStub(base, testJob, nil); err != nil {
		return err
	}
	var build string
	if m.element {
		values["scripts"] = `        "test": "vitest run"`
		values["frontend_steps"] = "\n      - name: Check the custom elements against the element contract\n        run: npm test"
		values["bundle_check"] = "its custom elements pass the element contract's cases"
		values["readme_frontend"] = "\nThe custom elements in `go/dist` are plain ES modules, which need no build. Their cases run against the element contract with `@halogenhq/conformance`:\n\n```shell\ncd ui\nnpm install\nnpm test\n```\n"
	} else {
		if build, err = viteConfig(base, renderer, moduleBuild{
			entry:       "src/" + p.kebab + ".ts",
			outDir:      "../go/dist",
			fileName:    p.kebab + ".js",
			buildScript: "build",
			watchScript: "watch",
		}); err != nil {
			return err
		}
		values["scripts"] = "        \"build\": \"vite build --config vite.config.ts\",\n        \"watch\": \"vite build --config vite.config.ts --watch\""
		values["frontend_steps"] = "\n      - run: npm run build\n      - name: Check that the bundle is the one that its sources build\n        run: git diff --exit-code -- ../go/dist"
		values["bundle_check"] = "its sources rebuild it as it is committed"
		values["readme_frontend"] = fmt.Sprintf("\nThe asset module's source is `ui/src/%s.ts`, which Vite builds into `go/dist` with the renderer's configuration, `ui/vite.config.ts`. Rebuild it after each change, and commit `go/dist`, which the module embeds and CI checks against its sources:\n\n```shell\ncd ui\nnpm install\nnpm run build\n```\n", p.kebab)
	}
	for _, file := range files {
		text, err := neutralStub(base, file[1], values)
		if err != nil {
			return err
		}
		if err := create(filepath.Join(base, file[0]), []byte(text)); err != nil {
			return err
		}
		c.Successf("Created `%s`.", file[0])
	}
	if err := m.writeBundle(c, base, p, id, bundle, notice, props, "../resources/js/halogen/"+p.kebab+"-notice.schema", renderer); err != nil {
		return err
	}
	if m.element {
		c.Infof("Install the packages of the element cases, then run them: `cd %s/ui && npm install --save-dev %s && npm test`.", root, elementCasesPackages)
	} else {
		if err := create(filepath.Join(base, vite), []byte(build)); err != nil {
			return err
		}
		c.Successf("Created `%s`.", vite)
		source := fmt.Sprintf("// The %s plugin's asset module for %s, which `npm run build` bundles into `go/dist/%s.js`: it\n// registers each component that the plugin renders with `registerHalogenComponent` from `@halogenhq/core/registry`.\nexport {};\n", p.title, renderer.Bundle().ID, p.kebab)
		if err := create(filepath.Join(base, entry), []byte(source)); err != nil {
			return err
		}
		c.Successf("Created `%s`.", entry)
		packages := append([]string{renderer.Bundle().Package}, importedPackages(build)...)
		c.Infof("Install the renderer's package and the build's, then build the module: `cd %s/ui && npm install --save-dev %s && npm run build`.", root, strings.Join(packages, " "))
		c.Warnf("Build the plugin's components for %s from `%s`, register each with `registerHalogenComponent` from `@halogenhq/core/registry`, and list it in the module's `.Components(...)`.", renderer.Bundle().ID, entry)
	}
	c.Infof("Resolve the module's dependencies: `cd %s/go && go mod tidy`.", root)
	c.Infof("Use it in the application with `go get %s`, or while you develop it, `go mod edit -replace %s=./%s/go` and `go mod tidy`.", modulePath, modulePath, root)
	c.Infof("List it with `.Plugins(%s.New[models.User]())` on the panel.", pkg)
	c.Warnf("Publish %s from %s, where its CI and release workflows run, and release it with a tag go/vX.Y.Z at the major and minor version of its other editions.", root, m.repository)

	return nil
}

// repositoryPath returns the import path of the repository at link, such
// as github.com/acme/acme-halogen-redirects for
// https://github.com/acme/acme-halogen-redirects.git, whose go/ directory a
// plugin's or a theme's module path names.
func repositoryPath(link string) (string, error) {
	parsed, err := url.Parse(link)
	if err != nil || parsed.Scheme != "" && parsed.Host == "" {
		return "", console.Usagef("--repository %q isn't a repository's URL, such as https://github.com/acme/acme-halogen-redirects", link)
	}
	at := parsed.Host + parsed.Path
	if parsed.Scheme == "" {
		at = link
	}

	return strings.TrimSuffix(strings.Trim(at, "/"), ".git"), nil
}

// halogenVersion returns the version of halogenhq.dev/halogen that the
// running application was built with and its major and minor version, or
// no version and x.y when the build doesn't record one, as for a module
// that a replace directive or a workspace points at a directory.
func halogenVersion() (version, minor string) {
	info, ok := debug.ReadBuildInfo()
	if !ok {
		return "", "x.y"
	}
	modules := append([]*debug.Module{&info.Main}, info.Deps...)
	for _, module := range modules {
		if module.Path != halogenModule || module.Replace != nil || !strings.HasPrefix(module.Version, "v") {
			continue
		}
		if parts := strings.SplitN(strings.TrimPrefix(module.Version, "v"), ".", 3); len(parts) == 3 {
			return module.Version, parts[0] + "." + parts[1]
		}
	}

	return "", "x.y"
}
