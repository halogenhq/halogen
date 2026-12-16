package console

import (
	"context"
	"flag"
	"go/token"
	"path"
	"path/filepath"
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

// MakeTheme is make:halogen-theme, which writes the panel's theme: the
// Tailwind entry that compiles the renderer's stylesheet with the
// application's components' utilities, which the panel loads in place of
// its own with Theme, or with --module NAME, a theme module under
// packages/, which any application's panel layers over its renderer.
type MakeTheme struct {
	dir        string
	module     bool
	vendor     string
	repository string
}

// Name returns the command's name.
func (*MakeTheme) Name() string { return "make:halogen-theme" }

// Description returns the command's summary.
func (*MakeTheme) Description() string { return "Create the panel's theme, or a theme module" }

// Arguments declares NAME, the theme of a module.
func (*MakeTheme) Arguments() []laravel.Argument {
	return []laravel.Argument{{Name: "NAME", Description: "With --module, the theme, such as Soft"}}
}

// Flags declares --dir, the ID of the panel whose renderer the theme
// compiles, and --module with its --vendor and --repository.
func (m *MakeTheme) Flags(flags *flag.FlagSet) {
	flags.StringVar(&m.dir, "dir", panelDir, "The ID of the panel whose renderer's stylesheet the theme compiles")
	flags.BoolVar(&m.module, "module", false, "Make the theme a Go module under packages/, with its tests, CI and release workflows and its npm package, for other applications to install")
	flags.StringVar(&m.vendor, "vendor", "", "With --module, the vendor of a community theme, which names it <vendor>-halogen-<name>-theme rather than halogen-<name>-theme")
	flags.StringVar(&m.repository, "repository", "", "With --module, the URL of the theme's repository, whose go/ directory the module path names")
}

// Run writes the theme.
func (m *MakeTheme) Run(ctx context.Context, c *console.Console) error {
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
	build := "npx @tailwindcss/cli -i " + themeEntry + " -o " + themeOutput + " --minify"
	theme := renderStub(stub, map[string]string{"stylesheet": renderer.Bundle().Stylesheet, "build": build})
	if err := create(filepath.Join(base, themeEntry), []byte(theme)); err != nil {
		return err
	}
	c.Successf("Theme created at `%s`.", themeEntry)
	c.Infof("Install Tailwind beside the renderer's package, then compile the theme into the public directory: `npm install --save-dev tailwindcss @tailwindcss/cli %s && %s`.", renderer.Bundle().Package, build)
	c.Infof("Load it with `.Theme(%q)` on the panel.", themeURL)

	return nil
}

func (m *MakeTheme) makeModule(c *console.Console, base, name string, renderer halogen.Renderer) error {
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
	files := [][2]string{
		{at("go/go.mod"), "plugin.module.go.mod.stub"},
		{at("go/dist/theme.css"), "theme.module.css.stub"},
		{at("package.json"), "theme.module.package.json.stub"},
		{at("README.md"), "theme.module.readme.md.stub"},
		{at("CHANGELOG.md"), "plugin.module.changelog.md.stub"},
		{at("LICENSE"), "plugin.module.license.stub"},
		{at(".gitignore"), "theme.module.gitignore.stub"},
		{at("stylelint.config.mjs"), "plugin.module.stylelint.config.mjs.stub"},
		{at(".github/dependabot.yml"), "theme.module.dependabot.yml.stub"},
		{at(".github/workflows/ci.yml"), "theme.module.ci.yml.stub"},
		{at(".github/workflows/release.yml"), "plugin.module.release.yml.stub"},
	}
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
	version, minor := halogenVersion()
	values := map[string]string{
		"name":          module,
		"module":        modulePath,
		"package":       pkg,
		"id":            strings.TrimPrefix(module, "halogen-"),
		"title":         str.Headline(theme),
		"repository":    m.repository,
		"stylesheet":    renderer.Bundle().Stylesheet,
		"halogen_minor": minor,
		"require":       "",
	}
	if version != "" {
		values["require"] = "\nrequire " + halogenModule + " " + version + "\n"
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
	c.Infof("Resolve the module's dependencies: `cd %s/go && go mod tidy`.", root)
	c.Infof("Use it in the application with `go get %s`, or while you develop it, `go mod edit -replace %s=./%s/go` and `go mod tidy`.", modulePath, modulePath, root)
	c.Warnf("Publish %s from %s, where its CI and release workflows run, and release it with a tag go/vX.Y.Z, which the Go module proxy fetches, with the npm package at the same version.", root, m.repository)

	return nil
}
