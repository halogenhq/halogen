package console

import (
	"context"
	"flag"
	"go/token"
	"path/filepath"

	laravel "go.laravel.com"
	"go.laravel.com/config"
	"go.laravel.com/console"
	"go.laravel.com/str"
)

// MakeComponent is make:halogen-component, which writes an entry, with
// --entry, or a render hook, with --hook, whose component is the host's own:
// the constructor that the panel's declarations call, the props that the
// component receives, and the component's <name>.schema.json, which
// describes them.
type MakeComponent struct {
	dir   string
	entry bool
	hook  bool
}

// Name returns the command's name.
func (*MakeComponent) Name() string { return "make:halogen-component" }

// Description returns the command's summary.
func (*MakeComponent) Description() string {
	return "Create an entry or a render hook whose component is the application's own"
}

// Arguments declares NAME, the component.
func (*MakeComponent) Arguments() []laravel.Argument {
	return []laravel.Argument{{Name: "NAME", Description: "The component, such as RatingStars", Required: true}}
}

// Flags declares --entry, --hook and --dir, the panel's package directory.
func (m *MakeComponent) Flags(flags *flag.FlagSet) {
	flags.BoolVar(&m.entry, "entry", false, "Make an entry of an infolist")
	flags.BoolVar(&m.hook, "hook", false, "Make a render hook's component")
	flags.StringVar(&m.dir, "dir", panelDir, "The panel's package directory")
}

// Run writes the component's constructor and props, and its schema.
func (m *MakeComponent) Run(ctx context.Context, c *console.Console) error {
	if m.entry == m.hook {
		return console.Usagef("make:halogen-component writes an entry or a render hook's component: pass --entry or --hook")
	}
	name := str.Studly(c.Args[0])
	if !token.IsExported(name) || !token.IsIdentifier(name) {
		return console.Usagef("%q isn't an exported Go type, such as RatingStars", c.Args[0])
	}
	if !token.IsIdentifier(m.dir) || token.IsKeyword(m.dir) {
		return console.Usagef("--dir %q isn't a Go package name, such as admin", m.dir)
	}
	base := config.From(ctx).App.BasePath
	module, err := modulePath(base)
	if err != nil {
		return err
	}
	data := map[string]any{
		"Package": m.dir,
		"Module":  module,
		"Name":    name,
		"Kebab":   str.Kebab(name),
		"Props":   name + "Props",
		"Entry":   m.entry,
	}
	file := filepath.Join(m.dir, str.Snake(name)+".go")
	schema := filepath.Join("resources", "js", "halogen", str.Kebab(name)+".schema.json")
	if err := missing(base, file, schema); err != nil {
		return err
	}
	if err := write(base, file, "component.go.stub", data); err != nil {
		return err
	}
	c.Successf("Component created at `%s`.", filepath.ToSlash(file))
	if err := write(base, schema, "component.schema.json.stub", data); err != nil {
		return err
	}
	c.Successf("Its props' schema created at `%s`.", filepath.ToSlash(schema))
	if m.entry {
		c.Infof("Use it as `%s(&p.Field)` in an infolist.", name)
	} else {
		c.Infof("List it with `.RenderHooks(%s(schema.RenderHookBodyEnd))` on the panel, in the place that it renders in.", name)
	}
	c.Warnf("Describe `%sProps` in %s, from which `npx json2ts -i 'resources/js/halogen/*.schema.json' -o resources/js/halogen` generates its TypeScript, register the `%s` component in the panel's asset module, and check its props with `halogentest.AssertCustomProps`.", name, filepath.ToSlash(schema), name)

	return nil
}
