package console

import (
	"context"
	"flag"
	"fmt"
	"go/token"
	"maps"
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

const halogenModule = "halogenhq.dev/halogen"

// As @halogenhq/conformance's plugin entry documents them.
const elementCasesPackages = "@halogenhq/conformance @halogenhq/core @inertiajs/core vitest @testing-library/dom axe-core jsdom"

// makePluginCommand is make:halogen-plugin, which writes a plugin with its asset
// module, for the panel's renderer or with --element as custom elements: in
// the plugins package beside the panel, with the test that a panel with it
// boots, or with --module, as a repository of its own under packages/, whose
// Go module other applications install with go get.
type makePluginCommand struct {
	dir        string
	module     bool
	vendor     string
	repository string
	migration  bool
	element    bool
}

// Name returns the command's name.
func (*makePluginCommand) Name() string { return "make:halogen-plugin" }

// Description returns the command's summary.
func (*makePluginCommand) Description() string { return "Create a plugin of the panel" }

// Arguments declares NAME, the plugin.
func (*makePluginCommand) Arguments() []laravel.Argument {
	return []laravel.Argument{{Name: "NAME", Description: "The plugin, such as Redirects", Required: true}}
}

// Flags declares --dir, the panel's package directory, and --module with
// its --vendor, --repository and --migration, and --element.
func (m *makePluginCommand) Flags(flags *flag.FlagSet) {
	flags.StringVar(&m.dir, "dir", panelDir, "The panel's package directory, whose plugins package holds the plugin, and the ID of the panel whose renderer its module is built for")
	flags.BoolVar(&m.module, "module", false, "Make the plugin a repository under packages/, with its Go module in go/, its frontend in ui/ and its CI, release and compatibility workflows, for other applications to install")
	flags.StringVar(&m.vendor, "vendor", "", "With --module, the vendor of a community plugin, which names it <vendor>-halogen-<name> rather than halogen-<name>")
	flags.StringVar(&m.repository, "repository", "", "With --module, the URL of the plugin's repository, whose go/ directory the module path names")
	flags.BoolVar(&m.migration, "migration", false, "With --module, a migration of the plugin's own table, which the plugin installs, and CI that runs the tests on SQLite, PostgreSQL, MySQL and MariaDB")
	flags.BoolVar(&m.element, "element", false, "Write the plugin's asset module as custom elements, which every renderer hosts, with a render hook's notice")
}

type plugin struct {
	name, snake, kebab, title string
}

func pluginNamed(name string) plugin {
	name = str.Studly(name)

	return plugin{name: name, snake: str.Snake(name), kebab: str.Kebab(name), title: str.Headline(name)}
}

// Run writes the plugin.
func (m *makePluginCommand) Run(ctx context.Context, c *console.Console) error {
	p := pluginNamed(c.Args[0])
	if !token.IsExported(p.name) || !token.IsIdentifier(p.name) {
		return console.Usagef("%q isn't an exported Go type, such as Redirects", c.Args[0])
	}
	if !m.module && (m.vendor != "" || m.repository != "" || m.migration) {
		return console.Usagef("--vendor, --repository and --migration make a plugin module: pass --module")
	}
	// The plugin's test boots it on the panel's renderer, which a module
	// that isn't custom elements is built for too.
	renderer, err := panelRenderer(ctx, m.dir)
	if err != nil {
		return err
	}
	base := config.From(ctx).App.BasePath
	if m.module {
		return m.makeModule(ctx, c, base, p, renderer)
	}

	return m.makeInApplication(c, base, p, renderer)
}

func (m *makePluginCommand) makeInApplication(c *console.Console, base string, p plugin, renderer halogen.Renderer) error {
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
	if err := m.writeBundle(c, base, p, p.kebab, renderer, bundleFiles{module: bundle, notice: notice, schema: props, types: "../../../../resources/js/halogen/" + p.kebab + "-notice.schema"}); err != nil {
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

// bundleFiles are where a plugin's asset module goes, with its custom
// elements' notice, the schema of the notice's props, and the path of the
// schema's types from the notice.
type bundleFiles struct {
	module, notice, schema, types string
}

func (m *makePluginCommand) writeBundle(c *console.Console, base string, p plugin, id string, renderer halogen.Renderer, files bundleFiles) error {
	stub := "plugin/module.renderer.js.stub"
	if m.element {
		stub = "plugin/module.element.js.stub"
	}
	module, err := neutralStub(base, stub, map[string]string{
		"plugin": p.name, "title": p.title, "kebab": p.kebab, "id": id, "renderer_id": renderer.Bundle().ID,
	})
	if err != nil {
		return err
	}
	if err := create(filepath.Join(base, files.module), []byte(module)); err != nil {
		return err
	}
	c.Successf("Created `%s`.", files.module)
	if !m.element {
		return nil
	}
	name := p.name + "Notice"
	element, err := neutralStub(base, "element.hook.js.stub", map[string]string{
		"name": name, "tag": p.kebab + "-notice", "types": files.types, "props": name + "Props", "title": p.title,
	})
	if err != nil {
		return err
	}
	if err := create(filepath.Join(base, files.notice), []byte(element)); err != nil {
		return err
	}
	c.Successf("Created `%s`.", files.notice)
	if err := write(base, files.schema, "component.schema.json.stub", map[string]any{"Name": name, "Props": name + "Props"}); err != nil {
		return err
	}
	c.Successf("Created `%s`.", files.schema)

	return nil
}

func (m *makePluginCommand) makeModule(ctx context.Context, c *console.Console, base string, p plugin, renderer halogen.Renderer) error {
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
	files := append(append(repositoryFiles(root), uiFiles(root)...),
		[2]string{at("go/go.mod"), "plugin.module.go.mod.stub"},
		[2]string{at("go/README.md"), "plugin.module.readme.md.stub"},
		[2]string{at(".github/workflows/go.yml"), "plugin.module.ci.yml.stub"},
		[2]string{at(".github/workflows/ui.yml"), "plugin/ui.yml.stub"},
		[2]string{at(".github/workflows/compatibility.yml"), "plugin/compatibility.yml.stub"})
	// The elements in ui, or the build of the renderer's module there, and
	// the module's copy.
	bundleIn := func(directory, dist string) bundleFiles {
		return bundleFiles{
			module: at(directory + "/" + dist + "/" + p.kebab + ".js"),
			notice: at(directory + "/" + dist + "/" + p.kebab + "-notice.js"),
			schema: at(directory + "/resources/js/halogen/" + p.kebab + "-notice.schema.json"),
			types:  "../resources/js/halogen/" + p.kebab + "-notice.schema",
		}
	}
	source, embedded := bundleIn("ui", "src"), bundleIn("go", "dist")
	entry, vite := at("ui/src/"+p.kebab+".ts"), at("ui/vite.config.ts")
	paths := []string{embedded.module}
	if m.element {
		files = append(files,
			[2]string{at("ui/package.json"), "plugin/package.element.json.stub"},
			[2]string{at("ui/tests/elements.test.ts"), "plugin/elements.test.ts.stub"})
		paths = append(paths, embedded.notice, embedded.schema, source.module, source.notice, source.schema)
	} else {
		files = append(files,
			[2]string{at("ui/package.json"), "plugin/package.renderer.json.stub"},
			[2]string{entry, "plugin/entry.ts.stub"})
		paths = append(paths, vite)
	}
	for _, file := range append(goFiles, files...) {
		paths = append(paths, file[0])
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
	values := map[string]string{
		"name":            name,
		"kind":            "plugin",
		"module":          modulePath,
		"package":         pkg,
		"plugin":          p.name,
		"title":           p.title,
		"snake":           p.snake,
		"kebab":           p.kebab,
		"env":             strings.ToUpper(p.snake),
		"renderer_id":     renderer.Bundle().ID,
		"bundle":          "src",
		"readme_database": "",
		"engines":         "",
		"repository_url":  "https://" + repositoryPath,
		"advisory_check":  " `halogen:doctor --advisories` then warns applications on an affected version.",
		"renderers":       "",
		"mode":            "",
	}
	addRequirement(values)
	testJob, frontend := "plugin.module.ci.test.yml.stub", "plugin/contributing.element.md.stub"
	if m.migration {
		testJob = "plugin.module.ci.test.engines.yml.stub"
		values["readme_database"] = "\nThen run `laravel migrate`, which creates the plugin's table.\n"
		values["engines"] = fmt.Sprintf("\nDATABASE_URL=mysql://root@127.0.0.1/%s go test ./...\nDATABASE_URL=mariadb://root@127.0.0.1/%s go test ./...", p.snake, p.snake)
	}
	if !m.element {
		frontend = "plugin/contributing.renderer.md.stub"
		values["bundle"] = "dist"
		// The check runs on every renderer by default, which custom elements take.
		values["renderers"] = "\n      renderers: " + renderer.Bundle().ID
	}
	if err := addParts(base, values, map[string][]string{
		"test_job":                   {testJob},
		"contributing_tests":         {"plugin.module.contributing.md.stub", "plugin.module.contributing.databases.md.stub"},
		"frontend":                   {frontend},
		"copies":                     {"plugin/package.copy.json.stub"},
		"compatibility_languages":    {"plugin.module.compatibility.yml.stub"},
		"dependabot_languages":       uiDependabot,
		"contributing_release":       {"plugin.module.contributing.release.md.stub"},
		"contributing_first_release": {"plugin.module.contributing.first-release.md.stub"},
		"release_checks":             {"plugin.module.release.check.yml.stub"},
		"release_jobs":               {"plugin.module.release.yml.stub"},
	}); err != nil {
		return err
	}
	if err := writeFiles(c, base, files, values); err != nil {
		return err
	}
	if m.element {
		if err := m.writeBundle(c, base, p, id, renderer, source); err != nil {
			return err
		}
	}
	if err := m.writeBundle(c, base, p, id, renderer, embedded); err != nil {
		return err
	}
	if m.element {
		c.Infof("Install the packages of the element cases, then run them: `cd %s/ui && npm install --save-dev %s && npm test`.", root, elementCasesPackages)
		c.Infof("Copy the elements into the module after each change: `cd %s/ui && npm run build`.", root)
	} else {
		build, err := viteConfig(base, renderer, moduleBuild{
			entry:       "src/" + p.kebab + ".ts",
			outDir:      "dist",
			fileName:    p.kebab + ".js",
			buildScript: "build",
			watchScript: "watch",
		})
		if err != nil {
			return err
		}
		if err := create(filepath.Join(base, vite), []byte(build)); err != nil {
			return err
		}
		c.Successf("Created `%s`.", vite)
		// The copy takes the schemas' directory, which holds none yet.
		for _, directory := range []string{"ui", "go"} {
			if err := create(filepath.Join(base, at(directory+"/resources/js/halogen/.gitkeep")), nil); err != nil {
				return err
			}
		}
		packages := append([]string{renderer.Bundle().Package}, importedPackages(build)...)
		c.Infof("Install the renderer's package and the build's, then build the module and copy it into the Go module: `cd %s/ui && npm install --save-dev %s && npm run build`.", root, strings.Join(packages, " "))
		c.Warnf("Build the plugin's components for %s from `%s`, register each with `registerHalogenComponent` from `@halogenhq/core/registry`, and list it in the module's `.Components(...)`.", renderer.Bundle().ID, entry)
	}
	c.Infof("Resolve the module's dependencies: `cd %s/go && go mod tidy`.", root)
	c.Infof("Use it in the application with `go get %s`, or while you develop it, `go mod edit -replace %s=./%s/go` and `go mod tidy`.", modulePath, modulePath, root)
	c.Infof("List it with `.Plugins(%s.New[models.User]())` on the panel.", pkg)
	c.Warnf("Publish %s from %s, where its workflows run. A tag vX.Y.Z there releases every language's package, the Go module by a tag go/vX.Y.Z of its own.", root, m.repository)

	return nil
}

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

// repositoryFiles are the files of a repository that a plugin, a theme and
// an icon set have the same, whichever languages it holds, but for the parts
// that each language adds to them.
func repositoryFiles(root string) [][2]string {
	return [][2]string{
		{root + "/README.md", "plugin/readme.md.stub"},
		{root + "/CHANGELOG.md", "plugin/changelog.md.stub"},
		{root + "/CONTRIBUTING.md", "plugin/contributing.md.stub"},
		{root + "/SECURITY.md", "plugin/security.md.stub"},
		{root + "/LICENSE", "plugin/license.stub"},
		{root + "/.github/dependabot.yml", "plugin/dependabot.yml.stub"},
		{root + "/.github/workflows/release.yml", "plugin/release.yml.stub"},
		{root + "/.github/workflows/zizmor.yml", "plugin/zizmor.yml.stub"},
	}
}

// uiFiles are the files of a repository whose frontend is in ui/, a
// plugin's or a theme's, that its languages have the same.
func uiFiles(root string) [][2]string {
	return [][2]string{
		{root + "/stylelint.config.mjs", "plugin/stylelint.config.mjs.stub"},
		{root + "/ui/.gitignore", "plugin/gitignore.stub"},
	}
}

// uiDependabot is what dependabot updates of a repository whose frontend is
// in ui/: the Go module's dependencies and the npm package's.
var uiDependabot = []string{"plugin.module.dependabot.yml.stub", "plugin/dependabot.ui.yml.stub"}

// addParts fills each key of parts with its stubs, and the README's table of
// languages and SECURITY.md's list of advisory databases with Go's.
func addParts(base string, values map[string]string, parts map[string][]string) error {
	values["language"] = "go"
	parts["readme_languages"] = []string{"plugin.module.readme.language.md.stub"}
	parts["advisory_languages"] = []string{"plugin.module.security.md.stub"}
	filled := map[string]string{}
	for key, names := range parts {
		var texts []string
		for _, name := range names {
			text, err := neutralStub(base, name, values)
			if err != nil {
				return err
			}
			texts = append(texts, strings.TrimSuffix(text, "\n"))
		}
		separator := "\n"
		if key == "release_jobs" {
			separator = "\n\n"
		}
		filled[key] = strings.Join(texts, separator)
	}
	maps.Copy(values, filled)

	return nil
}

func writeFiles(c *console.Console, base string, files [][2]string, values map[string]string) error {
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

	return nil
}

// addRequirement fills what go.mod requires and the README's table names.
func addRequirement(values map[string]string) {
	values["require"], values["halogen_version"] = "", "vX.Y.Z"
	if version := halogenVersion(); version != "" {
		values["require"] = "\nrequire " + halogenModule + " " + version + "\n"
		values["halogen_version"] = version
	}
}

// halogenVersion is the version of Halogen that the binary was built with. A
// module that a replace directive or a workspace points at a directory
// records none.
func halogenVersion() string {
	info, ok := debug.ReadBuildInfo()
	if !ok {
		return ""
	}
	for _, module := range append([]*debug.Module{&info.Main}, info.Deps...) {
		if module.Path == halogenModule && module.Replace == nil && strings.HasPrefix(module.Version, "v") {
			return module.Version
		}
	}

	return ""
}
