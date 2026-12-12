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

// MakeAction is make:halogen-action, which writes an action over a model of
// the application's models package: a record action, or with --bulk an
// action on the records selected in a table, which the policy's Update
// authorizes, and with --input the modal that asks for its input.
type MakeAction struct {
	dir   string
	model string
	bulk  bool
	input bool
}

// Name returns the command's name.
func (*MakeAction) Name() string { return "make:halogen-action" }

// Description returns the command's summary.
func (*MakeAction) Description() string {
	return "Create an action of a resource's rows or of its table's selection"
}

// Arguments declares NAME, the action's type.
func (*MakeAction) Arguments() []laravel.Argument {
	return []laravel.Argument{{Name: "NAME", Description: "The action's type, such as Publish", Required: true}}
}

// Flags declares --model, --bulk, --input and --dir, the panel's package
// directory.
func (m *MakeAction) Flags(flags *flag.FlagSet) {
	flags.StringVar(&m.model, "model", "", "The model's type in the models package that the action runs on, such as Post")
	flags.BoolVar(&m.bulk, "bulk", false, "Run the action on the records selected in the resource's table")
	flags.BoolVar(&m.input, "input", false, "Give the action an input, which its modal asks for before it runs")
	flags.StringVar(&m.dir, "dir", panelDir, "The panel's package directory")
}

// Run writes the action.
func (m *MakeAction) Run(ctx context.Context, c *console.Console) error {
	name := c.Args[0]
	for _, identifier := range []string{name, m.model} {
		if !token.IsExported(identifier) || !token.IsIdentifier(identifier) {
			return console.Usagef("%q isn't an exported Go type: name the action, such as Publish, and its --model, such as Post", identifier)
		}
	}
	if !token.IsIdentifier(m.dir) || token.IsKeyword(m.dir) {
		return console.Usagef("--dir %q isn't a Go package name, such as admin", m.dir)
	}
	base := config.From(ctx).App.BasePath
	module, err := modulePath(base)
	if err != nil {
		return err
	}
	inputType := "struct{}"
	if m.input {
		inputType = name + "Input"
	}
	source, err := render(base, "action.go.stub", map[string]any{
		"Package":   m.dir,
		"Module":    module,
		"Action":    name,
		"Model":     m.model,
		"Label":     strings.ToLower(str.Headline(m.model)),
		"Bulk":      m.bulk,
		"Input":     m.input,
		"InputType": inputType,
	})
	if err != nil {
		return err
	}
	file := str.Snake(name) + ".go"
	display := filepath.ToSlash(filepath.Join(m.dir, file))
	err = create(filepath.Join(base, m.dir, file), source)
	if exists(err) {
		return fmt.Errorf("an action is at `%s` already", display)
	}
	if err != nil {
		return err
	}
	c.Successf("Action created at `%s`.", display)
	if m.bulk {
		c.Infof("List it with `.ToolbarActions(action.NewBulkAction(%s{}))` on the resource.", name)
	} else {
		c.Infof("List it with `.RecordActions(action.NewRecordAction(%s{}))` on the resource.", name)
	}

	return nil
}
