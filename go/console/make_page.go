package console

import (
	"context"
	"flag"
	"fmt"
	"go/token"
	"os"
	"path/filepath"
	"strings"

	laravel "go.laravel.com"
	"go.laravel.com/config"
	"go.laravel.com/console"
	"go.laravel.com/str"
)

// MakePage is make:halogen-page, which with --custom writes a custom page,
// which a component of the host's asset module renders with the props that
// the page's Props returns, and the component's <name>.schema.json, which
// describes those props.
type MakePage struct {
	dir    string
	custom bool
}

// Name returns the command's name.
func (*MakePage) Name() string { return "make:halogen-page" }

// Description returns the command's summary.
func (*MakePage) Description() string { return "Create a page of the panel" }

// Arguments declares NAME, the page.
func (*MakePage) Arguments() []laravel.Argument {
	return []laravel.Argument{{Name: "NAME", Description: "The page, such as Reports", Required: true}}
}

// Flags declares --custom and --dir, the panel's package directory.
func (m *MakePage) Flags(flags *flag.FlagSet) {
	flags.BoolVar(&m.custom, "custom", false, "Make a custom page, which a component of the asset module renders with typed props")
	flags.StringVar(&m.dir, "dir", panelDir, "The panel's package directory")
}

// Run writes the page and its component's schema.
func (m *MakePage) Run(ctx context.Context, c *console.Console) error {
	if !m.custom {
		return console.Usagef("make:halogen-page writes a custom page: pass --custom")
	}
	name := strings.TrimSuffix(str.Studly(c.Args[0]), "Page")
	if !token.IsExported(name) || !token.IsIdentifier(name) {
		return console.Usagef("%q isn't an exported Go type, such as Reports", c.Args[0])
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
		"Page":    name + "Page",
		"Kebab":   str.Kebab(name),
		"Title":   str.Headline(name),
		"Props":   name + "Props",
	}
	file := filepath.Join(m.dir, str.Snake(name)+".go")
	schema := filepath.Join("resources", "js", "halogen", str.Kebab(name)+".schema.json")
	if err := missing(base, file, schema); err != nil {
		return err
	}
	if err := write(base, file, "custom_page.go.stub", data); err != nil {
		return err
	}
	c.Successf("Page created at `%s`.", filepath.ToSlash(file))
	if err := write(base, schema, "component.schema.json.stub", data); err != nil {
		return err
	}
	c.Successf("Its props' schema created at `%s`.", filepath.ToSlash(schema))
	c.Infof("List it with `.CustomPages(halogen.NewCustomPage(%sPage{}))` on the panel.", name)
	c.Warnf("Describe `%sProps` in %s, from which `npx json2ts -i 'resources/js/halogen/*.schema.json' -o resources/js/halogen` generates its TypeScript, and register the `%s` component in the panel's asset module.", name, filepath.ToSlash(schema), name)

	return nil
}

// missing returns an error that names the first of paths, relative to base,
// that is there already, which a generator never overwrites.
func missing(base string, paths ...string) error {
	for _, path := range paths {
		if _, err := os.Stat(filepath.Join(base, path)); err == nil {
			return fmt.Errorf("`%s` is there already", filepath.ToSlash(path))
		}
	}

	return nil
}

// write renders the stub name with data into the new file at path, relative
// to base, which a generator never overwrites.
func write(base, path, name string, data any) error {
	source, err := render(base, name, data)
	if err != nil {
		return err
	}
	err = create(filepath.Join(base, path), source)
	if exists(err) {
		return fmt.Errorf("`%s` is there already: %w", filepath.ToSlash(path), err)
	}

	return err
}
