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

	"halogenhq.dev/halogen/schema"
)

// MakePlugin is make:halogen-plugin, which writes a plugin of the
// application's own in the plugins package beside its panel, which adds what
// it brings to the panels that list it.
type MakePlugin struct {
	dir string
}

// Name returns the command's name.
func (*MakePlugin) Name() string { return "make:halogen-plugin" }

// Description returns the command's summary.
func (*MakePlugin) Description() string { return "Create a plugin of the panel" }

// Arguments declares NAME, the plugin.
func (*MakePlugin) Arguments() []laravel.Argument {
	return []laravel.Argument{{Name: "NAME", Description: "The plugin, such as Redirects", Required: true}}
}

// Flags declares --dir, the panel's package directory, which holds the
// plugins package.
func (m *MakePlugin) Flags(flags *flag.FlagSet) {
	flags.StringVar(&m.dir, "dir", panelDir, "The panel's package directory, whose plugins package holds the plugin")
}

// Run writes the plugin.
func (m *MakePlugin) Run(ctx context.Context, c *console.Console) error {
	name := str.Studly(c.Args[0])
	if !token.IsExported(name) || !token.IsIdentifier(name) {
		return console.Usagef("%q isn't an exported Go type, such as Redirects", c.Args[0])
	}
	if !token.IsIdentifier(m.dir) || token.IsKeyword(m.dir) {
		return console.Usagef("--dir %q isn't a Go package name, such as admin", m.dir)
	}
	base := config.From(ctx).App.BasePath
	module, err := modulePath(base)
	if err != nil {
		return err
	}
	file := filepath.Join(m.dir, "plugins", str.Snake(name)+".go")
	err = write(base, file, "plugin.go.stub", map[string]any{
		"Module": module,
		"Plugin": name,
		"Title":  str.Headline(name),
		"ID":     str.Kebab(name),
		"Schema": schema.VersionNumber,
	})
	if err != nil {
		return err
	}
	c.Successf("Plugin created at `%s`.", filepath.ToSlash(file))
	c.Infof("List it with `.Plugins(plugins.%s{})` on the panel.", name)

	return nil
}
