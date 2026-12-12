package console

import (
	"context"
	"flag"
	"fmt"
	"go/token"
	"os"
	"path"
	"path/filepath"
	"strings"

	laravel "go.laravel.com"
	"go.laravel.com/config"
	"go.laravel.com/console"
	"go.laravel.com/str"
)

// MakePanel is make:halogen-panel, which writes another panel beside the
// admin panel, at /<id>, in a package of its own, with the test that it
// boots, as halogen:install writes the admin panel.
type MakePanel struct {
	renderer string
	force    bool
}

// Name returns the command's name.
func (*MakePanel) Name() string { return "make:halogen-panel" }

// Description returns the command's summary.
func (*MakePanel) Description() string { return "Create another panel" }

// Arguments declares the panel's name.
func (*MakePanel) Arguments() []laravel.Argument {
	return []laravel.Argument{{Name: "NAME", Description: "The panel, such as Write, whose kebab case is its ID and path", Required: true}}
}

// Flags declares --renderer, the import path of the renderer's package, and
// --force, and -F for short, which replaces the panel's file.
func (m *MakePanel) Flags(flags *flag.FlagSet) {
	flags.StringVar(&m.renderer, "renderer", "", "The import path of the renderer's package, whose New the panel draws with")
	flags.BoolVar(&m.force, "force", false, "Replace the existing panel file")
	flags.BoolVar(&m.force, "F", false, "Replace the existing panel file")
}

// Run writes the panel's package and says how to list it.
func (m *MakePanel) Run(ctx context.Context, c *console.Console) error {
	name := str.Studly(c.Args[0])
	pkg := strings.ReplaceAll(str.Snake(name), "_", "")
	if !token.IsIdentifier(pkg) || token.IsKeyword(pkg) || pkg == "_" {
		return console.Usagef("%q can't name a Go package, such as write", c.Args[0])
	}
	if pkg == panelDir {
		return console.Usagef("%q can't name another panel: halogen:install writes the admin panel", c.Args[0])
	}
	renderer := path.Base(m.renderer)
	if m.renderer == "" || !token.IsIdentifier(renderer) || token.IsKeyword(renderer) {
		return console.Usagef("--renderer names the import path of the renderer's package, which the application lists in its Packages")
	}
	base := config.From(ctx).App.BasePath
	module, err := modulePath(base)
	if err != nil {
		return err
	}
	id := str.Kebab(name)
	data := map[string]any{
		"Package":      pkg,
		"ID":           id,
		"Title":        str.Headline(name),
		"Module":       module,
		"Renderer":     m.renderer,
		"RendererName": renderer,
	}
	source, err := render(base, "panel.go.stub", data)
	if err != nil {
		return err
	}
	file := filepath.Join(pkg, "panel.go")
	target := filepath.Join(base, file)
	err = create(target, source)
	if exists(err) {
		if !m.force {
			return fmt.Errorf("`%s` is there already: %w", filepath.ToSlash(file), err)
		}
		err = os.WriteFile(target, source, 0o644)
	}
	if err != nil {
		return err
	}
	c.Successf("Created the %s panel in `%s`.", str.Headline(name), filepath.ToSlash(file))
	test := filepath.Join(pkg, "panel_test.go")
	if err := write(base, test, "panel_test.go.stub", data); err == nil {
		c.Successf("Created `%s`, whose TestThePanelBoots fails on what would stop the panel from booting.", filepath.ToSlash(test))
	} else if !exists(err) {
		return err
	}
	c.Infof("List it with `%s.Panel()` in Packages in `bootstrap/app.go`, after `%s.New()`, which the application lists once for every panel, and pass it to `console.Commands` beside the admin panel.", pkg, renderer)
	c.Warnf("The panel lets in whom viewPanel admits, nobody outside local development and tests: give it a rule of its own in `%s`, then open /%s.", filepath.ToSlash(file), id)

	return nil
}
