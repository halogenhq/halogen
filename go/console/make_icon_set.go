package console

import (
	"context"
	"flag"
	"go/token"
	"path"
	"strings"

	laravel "go.laravel.com"
	"go.laravel.com/config"
	"go.laravel.com/console"
	"go.laravel.com/str"
)

// makeIconSetCommand is make:halogen-icon-set, which writes the repository
// of an icon set NAME under packages/, whose module any application's panel
// adds with IconSet: its drawings, a square for each place where a panel
// shows an icon of its own until the author draws it, its tests and its
// CI, release and compatibility workflows.
type makeIconSetCommand struct {
	dir        string
	vendor     string
	repository string
}

// Name returns the command's name.
func (*makeIconSetCommand) Name() string { return "make:halogen-icon-set" }

// Description returns the command's summary.
func (*makeIconSetCommand) Description() string { return "Create an icon set module" }

// Arguments declares NAME, the icon set.
func (*makeIconSetCommand) Arguments() []laravel.Argument {
	return []laravel.Argument{{Name: "NAME", Description: "The icon set, such as Phosphor"}}
}

// Flags declares --dir, the ID of the panel whose renderer the set's tests
// draw with, --vendor and --repository.
func (m *makeIconSetCommand) Flags(flags *flag.FlagSet) {
	flags.StringVar(&m.dir, "dir", panelDir, "The ID of the panel whose renderer the set's tests draw with")
	flags.StringVar(&m.vendor, "vendor", "", "The vendor of a community icon set, which names it <vendor>-halogen-<name>-icons rather than halogen-<name>-icons")
	flags.StringVar(&m.repository, "repository", "", "The URL of the set's repository, whose go/ directory the module path names")
}

// Run writes the icon set.
func (m *makeIconSetCommand) Run(ctx context.Context, c *console.Console) error {
	if len(c.Args) == 0 {
		return console.Usagef("make:halogen-icon-set makes the icon set NAME: name it, such as make:halogen-icon-set Phosphor")
	}
	set := strings.TrimSuffix(str.Studly(c.Args[0]), "Icons")
	if !token.IsIdentifier(set) {
		return console.Usagef("%q isn't an icon set's name, such as Phosphor", c.Args[0])
	}
	kebab := str.Kebab(set)
	if m.repository == "" {
		return console.Usagef("make:halogen-icon-set needs --repository, the URL of the set's repository, such as https://github.com/acme/acme-halogen-%s-icons: the module path is its go/ directory", kebab)
	}
	repositoryPath, err := repositoryPath(m.repository)
	if err != nil {
		return err
	}
	renderer, err := panelRenderer(ctx, m.dir)
	if err != nil {
		return err
	}
	base := config.From(ctx).App.BasePath
	// An official set is halogen-<name>-icons, a community one
	// <vendor>-halogen-<name>-icons, and its ID, which starts the name of
	// each of its icons, is the name without halogen-.
	module := "halogen-" + kebab + "-icons"
	if m.vendor != "" {
		module = str.Kebab(m.vendor) + "-halogen-" + kebab + "-icons"
	}
	id := strings.TrimPrefix(module, "halogen-")
	pkg := strings.ReplaceAll(str.Snake(set), "_", "") + "icons"
	modulePath := repositoryPath + "/go"
	root := path.Join("packages", module)
	at := func(file string) string { return path.Join(root, file) }
	goFiles := [][2]string{{at("go/icon_set.go"), "icon_set.module.go.stub"}, {at("go/icon_set_test.go"), "icon_set.module_test.go.stub"}}
	files := append(repositoryFiles(root),
		[2]string{at("go/go.mod"), "plugin.module.go.mod.stub"},
		[2]string{at("go/README.md"), "icon_set.module.readme.md.stub"},
		[2]string{at("go/icons.json"), "plugin/icons.json.stub"},
		[2]string{at(".github/workflows/go.yml"), "module.ci.yml.stub"},
		[2]string{at(".github/workflows/compatibility.yml"), "plugin/compatibility.yml.stub"})
	var paths []string
	for _, file := range append(goFiles, files...) {
		paths = append(paths, file[0])
	}
	if err := missing(base, paths...); err != nil {
		return err
	}
	title := str.Headline(set)
	data := map[string]any{
		"Package":        pkg,
		"ModulePath":     modulePath,
		"Title":          title,
		"ID":             id,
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
		"name":           module,
		"kind":           "icon set",
		"module":         modulePath,
		"package":        pkg,
		"id":             id,
		"title":          title,
		"renderers":      "",
		"repository_url": "https://" + repositoryPath,
		"advisory_check": "",
		"mode":           "\n      mode: icon-set",
	}
	addRequirement(values)
	if err := addParts(base, values, map[string][]string{
		"frontend":                   {"plugin/contributing.icon-set.md.stub"},
		"contributing_tests":         {"plugin.module.contributing.md.stub"},
		"contributing_release":       {"plugin.module.contributing.release.md.stub"},
		"contributing_first_release": {"plugin.module.contributing.first-release.md.stub"},
		"compatibility_languages":    {"plugin.module.compatibility.yml.stub"},
		"dependabot_languages":       {"plugin.module.dependabot.yml.stub"},
		"release_checks":             {"plugin.module.release.check.yml.stub"},
		"release_jobs":               {"plugin.module.release.yml.stub"},
	}); err != nil {
		return err
	}
	if err := writeFiles(c, base, files, values); err != nil {
		return err
	}
	c.Infof("Resolve the module's dependencies: `cd %s/go && go mod tidy`.", root)
	c.Infof("Use it in the application with `go get %s`, or while you develop it, `go mod edit -replace %s=./%s/go` and `go mod tidy`.", modulePath, modulePath, root)
	c.Infof("Add it with `.IconSet(%s.New())` on the panel.", pkg)
	c.Warnf("Draw each icon of %s/go/icons.json, a square until you do. Publish %s from %s, where its workflows run. A tag vX.Y.Z there releases every language's package, the Go module by a tag go/vX.Y.Z of its own.", root, root, m.repository)

	return nil
}
