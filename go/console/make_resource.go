package console

import (
	"context"
	"flag"
	"fmt"
	"go/token"
	"path/filepath"
	"strings"

	laravel "go.laravel.com"
	"go.laravel.com/config"
	"go.laravel.com/console"
	"go.laravel.com/str"
)

// MakeResource is make:halogen-resource, which writes a resource over a
// model of the application's models package: with --generate, its form's
// fields and its table's columns from the model's fields and its table's
// columns in the database, and otherwise an empty form and the key's
// column.
type MakeResource struct {
	dir      string
	generate bool
}

// Name returns the command's name.
func (*MakeResource) Name() string { return "make:halogen-resource" }

// Description returns the command's summary.
func (*MakeResource) Description() string { return "Create a resource over a model" }

// Arguments declares MODEL, the model's type.
func (*MakeResource) Arguments() []laravel.Argument {
	return []laravel.Argument{{Name: "MODEL", Description: "The model's type in the models package, such as Post", Required: true}}
}

// Flags declares --dir, the panel's package directory, and --generate.
func (m *MakeResource) Flags(flags *flag.FlagSet) {
	flags.StringVar(&m.dir, "dir", panelDir, "The panel's package directory")
	flags.BoolVar(&m.generate, "generate", false, "Write the form's fields and the table's columns from the model and its table in the database")
}

// Run writes the resource.
func (m *MakeResource) Run(ctx context.Context, c *console.Console) error {
	modelName := c.Args[0]
	if !token.IsExported(modelName) || !token.IsIdentifier(modelName) {
		return console.Usagef("%q isn't an exported Go type, such as Post", modelName)
	}
	if !token.IsIdentifier(m.dir) || token.IsKeyword(m.dir) {
		return console.Usagef("--dir %q isn't a Go package name, such as admin", m.dir)
	}
	base := config.From(ctx).App.BasePath
	module, err := modulePath(base)
	if err != nil {
		return err
	}
	function := str.Plural(modelName)
	data := map[string]any{
		"Package":  m.dir,
		"Module":   module,
		"Model":    modelName,
		"Function": function,
		"Label":    strings.ToLower(str.Headline(modelName)),
		"Fields":   []string{},
		"Columns":  []string{`table.NewTextColumn(&p.ID).Label("ID").Sortable()`},
	}
	if m.generate {
		generated, err := generate(ctx, filepath.Join(base, "models"), modelName)
		if err != nil {
			return err
		}
		data["Fields"], data["Columns"] = generated.fields, generated.columns
		for _, skipped := range generated.skipped {
			c.Warnf("The %s column is left out: no field of Halogen's edits its type, %s, yet.", skipped.column, skipped.goType)
		}
	}
	source, err := render(base, "resource.go.stub", data)
	if err != nil {
		return err
	}
	file := str.Snake(function) + ".go"
	display := filepath.ToSlash(filepath.Join(m.dir, file))
	err = create(filepath.Join(base, m.dir, file), source)
	if exists(err) {
		return fmt.Errorf("a resource is at `%s` already", display)
	}
	if err != nil {
		return err
	}
	c.Successf("Resource created at `%s`.", display)
	c.Warnf("Its policy lets every panel user view, create, edit and delete every %s: narrow it to the application's rules before you deploy.", data["Label"])
	c.Infof("List it with `.Resources(%s())` on the panel.", function)

	return nil
}
