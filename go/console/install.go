package console

import (
	"context"
	"flag"
	"go/token"
	"os"
	"path"
	"path/filepath"

	"go.laravel.com/config"
	"go.laravel.com/console"
)

// Install is halogen:install, which writes the application's admin panel
// for its models.User, drawn by the renderer package that --renderer names,
// once.
type Install struct {
	dir      string
	renderer string
}

// Name returns the command's name.
func (*Install) Name() string { return "halogen:install" }

// Description returns the command's summary.
func (*Install) Description() string { return "Create the admin panel" }

// Flags declares --dir, the panel's package directory, and --renderer, the
// import path of the renderer's package.
func (i *Install) Flags(flags *flag.FlagSet) {
	flags.StringVar(&i.dir, "dir", panelDir, "The panel's package directory, which is also its path")
	flags.StringVar(&i.renderer, "renderer", "", "The import path of the renderer's package, whose New the panel draws with")
}

// Run writes the panel's package and says how to list it.
func (i *Install) Run(ctx context.Context, c *console.Console) error {
	if !token.IsIdentifier(i.dir) || token.IsKeyword(i.dir) {
		return console.Usagef("--dir %q isn't a Go package name, such as admin", i.dir)
	}
	name := path.Base(i.renderer)
	if i.renderer == "" || !token.IsIdentifier(name) || token.IsKeyword(name) {
		return console.Usagef("--renderer names the import path of the renderer's package, which the application lists in its Packages")
	}
	base := config.From(ctx).App.BasePath
	module, err := modulePath(base)
	if err != nil {
		return err
	}
	source, err := render("panel.go.stub", map[string]string{
		"Package":      i.dir,
		"Module":       module,
		"Renderer":     i.renderer,
		"RendererName": name,
	})
	if err != nil {
		return err
	}
	display := filepath.ToSlash(filepath.Join(i.dir, "panel.go"))
	err = create(filepath.Join(base, i.dir, "panel.go"), source)
	if exists(err) {
		c.Warnf("The panel is at `%s` already.", display)
		return nil
	}
	if err != nil {
		return err
	}
	c.Successf("Panel created at `%s`.", display)
	// The console keeps standard input only when it's a terminal, and a test answers through its own reader.
	if _, ok := c.Input.(*os.File); ok {
		offerStar(ctx, c)
	}
	c.Infof("List it with `Packages: []laravel.Package{%s.New(), %s.Panel()}` in `bootstrap/app.go`, then add a resource with `make:halogen-resource` and a user with `make:halogen-user`.", name, i.dir)

	return nil
}
