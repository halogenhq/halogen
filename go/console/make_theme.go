package console

import (
	"context"
	"flag"
	"go/token"
	"path"
	"path/filepath"
	"strconv"
	"strings"

	laravel "go.laravel.com"
	"go.laravel.com/config"
	"go.laravel.com/console"
	"go.laravel.com/str"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/internal/bundle"
)

const (
	themeEntry  = "resources/css/halogen/theme.css"
	themeOutput = "public/build/halogen/theme.css"
	themeURL    = "/build/halogen/theme.css"
)

// makeThemeCommand is make:halogen-theme, which writes the panel's theme: the
// Tailwind entry that compiles the renderer's stylesheet with the
// application's components' utilities, which the panel loads in place of
// its own with Theme, or with --module NAME, a theme's repository under
// packages/, whose module any application's panel layers over its renderer.
type makeThemeCommand struct {
	dir        string
	module     bool
	vendor     string
	repository string
}

// Name returns the command's name.
func (*makeThemeCommand) Name() string { return "make:halogen-theme" }

// Description returns the command's summary.
func (*makeThemeCommand) Description() string { return "Create the panel's theme, or a theme module" }

// Arguments declares NAME, the theme of a module.
func (*makeThemeCommand) Arguments() []laravel.Argument {
	return []laravel.Argument{{Name: "NAME", Description: "With --module, the theme, such as Soft"}}
}

// Flags declares --dir, the ID of the panel whose renderer the theme
// compiles, and --module with its --vendor and --repository.
func (m *makeThemeCommand) Flags(flags *flag.FlagSet) {
	flags.StringVar(&m.dir, "dir", panelDir, "The ID of the panel whose renderer's stylesheet the theme compiles")
	flags.BoolVar(&m.module, "module", false, "Make the theme a repository under packages/, with its Go module in go/, its npm package in ui/ and its CI, release and compatibility workflows, for other applications to install")
	flags.StringVar(&m.vendor, "vendor", "", "With --module, the vendor of a community theme, which names it <vendor>-halogen-<name>-theme rather than halogen-<name>-theme")
	flags.StringVar(&m.repository, "repository", "", "With --module, the URL of the theme's repository, whose go/ directory the module path names")
}

// Run writes the theme.
func (m *makeThemeCommand) Run(ctx context.Context, c *console.Console) error {
	switch {
	case m.module && len(c.Args) == 0:
		return console.Usagef("--module makes the theme NAME: name it, such as make:halogen-theme Soft --module")
	case !m.module && len(c.Args) > 0:
		return console.Usagef("make:halogen-theme writes the panel's own theme with no NAME, or the theme module NAME with --module")
	case !m.module && (m.vendor != "" || m.repository != ""):
		return console.Usagef("--vendor and --repository make a theme module: pass --module")
	}
	renderer, err := panelRenderer(ctx, m.dir)
	if err != nil {
		return err
	}
	base := config.From(ctx).App.BasePath
	if m.module {
		return m.makeModule(c, base, c.Args[0], renderer)
	}
	if err := missing(base, themeEntry); err != nil {
		return err
	}
	stub, err := rendererStub(base, renderer, "theme.css")
	if err != nil {
		return err
	}
	theme := renderStub(stub, map[string]string{"stylesheet": renderer.Bundle().Stylesheet, "build": "npm run build:halogen-theme"})
	if err := create(filepath.Join(base, themeEntry), []byte(theme)); err != nil {
		return err
	}
	c.Successf("Theme created at `%s`.", themeEntry)
	build := "tailwindcss -i " + themeEntry + " -o " + themeOutput
	scripts := packageScripts{
		scripts:  [][2]string{{"build:halogen-theme", build + " --minify"}, {"watch:halogen-theme", build + " --watch"}},
		build:    "build:halogen-theme",
		packages: []string{"tailwindcss", "@tailwindcss/cli", renderer.Bundle().Package},
	}
	if err := scripts.write(c, base); err != nil {
		return err
	}

	return line{method: "Theme", item: strconv.Quote(themeURL), isSingle: true}.addToPanel(c, base, m.dir)
}

func (m *makeThemeCommand) makeModule(c *console.Console, base, name string, renderer halogen.Renderer) error {
	theme := strings.TrimSuffix(str.Studly(name), "Theme")
	if !token.IsIdentifier(theme) {
		return console.Usagef("%q isn't a theme's name, such as Soft", name)
	}
	kebab := str.Kebab(theme)
	if m.repository == "" {
		return console.Usagef("--module needs --repository, the URL of the theme's repository, such as https://github.com/acme/acme-halogen-%s-theme: the module path is its go/ directory", kebab)
	}
	repositoryPath, err := repositoryPath(m.repository)
	if err != nil {
		return err
	}
	// An official theme is halogen-<name>-theme, a community one
	// <vendor>-halogen-<name>-theme, and its ID, which names the namespace
	// of its files, is the name without halogen-.
	module := "halogen-" + kebab + "-theme"
	if m.vendor != "" {
		module = str.Kebab(m.vendor) + "-halogen-" + kebab + "-theme"
	}
	pkg := strings.ReplaceAll(str.Snake(theme), "_", "") + "theme"
	modulePath := repositoryPath + "/go"
	root := path.Join("packages", module)
	at := func(file string) string { return path.Join(root, file) }
	goFiles := [][2]string{{at("go/theme.go"), "theme.module.go.stub"}, {at("go/theme_test.go"), "theme.module_test.go.stub"}}
	files := append(append(repositoryFiles(root), uiFiles(root)...),
		[2]string{at("go/go.mod"), "plugin.module.go.mod.stub"},
		[2]string{at("go/README.md"), "theme.module.readme.md.stub"},
		[2]string{at("go/dist/theme.css"), "plugin/theme.css.stub"},
		[2]string{at("ui/package.json"), "plugin/theme.package.json.stub"},
		[2]string{at("ui/README.md"), "plugin/theme.package.readme.md.stub"},
		[2]string{at("ui/src/theme.css"), "plugin/theme.css.stub"},
		[2]string{at(".github/workflows/go.yml"), "module.ci.yml.stub"},
		[2]string{at(".github/workflows/ui.yml"), "plugin/theme.ui.yml.stub"},
		[2]string{at(".github/workflows/compatibility.yml"), "plugin/compatibility.yml.stub"})
	var paths []string
	for _, file := range append(goFiles, files...) {
		paths = append(paths, file[0])
	}
	if err := missing(base, paths...); err != nil {
		return err
	}
	data := map[string]any{
		"Package":        pkg,
		"ModulePath":     modulePath,
		"Title":          str.Headline(theme),
		"ID":             strings.TrimPrefix(module, "halogen-"),
		"Contract":       bundle.ThemeContract,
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
		"name":            module,
		"kind":            "theme",
		"module":          modulePath,
		"package":         pkg,
		"id":              strings.TrimPrefix(module, "halogen-"),
		"title":           str.Headline(theme),
		"repository_json": "\n    \"repository\": \"" + m.repository + "\",",
		"stylesheet":      renderer.Bundle().Stylesheet,
		"renderers":       "",
		"repository_url":  "https://" + repositoryPath,
		"advisory_check":  "",
		"mode":            "\n      mode: theme",
	}
	addRequirement(values)
	if err := addParts(base, values, map[string][]string{
		"frontend":                   {"plugin/contributing.theme.md.stub"},
		"contributing_tests":         {"plugin.module.contributing.md.stub"},
		"contributing_release":       {"plugin.module.contributing.release.md.stub", "plugin/theme.contributing.release.md.stub"},
		"contributing_first_release": {"plugin.module.contributing.first-release.md.stub", "plugin/theme.contributing.first-release.md.stub"},
		"copies":                     {"plugin/theme.package.copy.json.stub"},
		"compatibility_languages":    {"plugin.module.compatibility.yml.stub"},
		"dependabot_languages":       uiDependabot,
		"release_checks":             {"plugin.module.release.check.yml.stub", "plugin/theme.release.check.yml.stub"},
		"release_jobs":               {"plugin.module.release.yml.stub", "plugin/theme.release.yml.stub"},
	}); err != nil {
		return err
	}
	if err := writeFiles(c, base, files, values); err != nil {
		return err
	}
	c.Infof("Resolve the module's dependencies: `cd %s/go && go mod tidy`.", root)
	c.Infof("Use it in the application with `go get %s`, or while you develop it, `go mod edit -replace %s=./%s/go` and `go mod tidy`.", modulePath, modulePath, root)
	c.Warnf("Publish %s from %s, where its workflows run. A tag vX.Y.Z there releases every language's package, the Go module by a tag go/vX.Y.Z of its own, and the npm package, whose first version goes out by hand.", root, m.repository)

	return nil
}
