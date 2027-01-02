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

// makeExporterCommand is make:halogen-exporter, which writes the export of a
// model's resource: a CSV file of the records that its list selects, or
// with --xlsx an Excel workbook.
type makeExporterCommand struct {
	dir      string
	workbook bool
}

// Name returns the command's name.
func (*makeExporterCommand) Name() string { return "make:halogen-exporter" }

// Description returns the command's summary.
func (*makeExporterCommand) Description() string {
	return "Create the export of a model's resource, a CSV file or an Excel workbook of its list"
}

// Arguments declares MODEL, the model whose resource exports.
func (*makeExporterCommand) Arguments() []laravel.Argument {
	return []laravel.Argument{{Name: "MODEL", Description: "The model whose resource exports, such as Post", Required: true}}
}

// Flags declares --dir, the panel's package directory, and --xlsx.
func (m *makeExporterCommand) Flags(flags *flag.FlagSet) {
	flags.StringVar(&m.dir, "dir", panelDir, "The panel's package directory")
	flags.BoolVar(&m.workbook, "xlsx", false, "Write an Excel workbook, which the queue writes, beside the CSV file")
}

// Run writes the export.
func (m *makeExporterCommand) Run(ctx context.Context, c *console.Console) error {
	model := c.Args[0]
	if !token.IsExported(model) || !token.IsIdentifier(model) {
		return console.Usagef("%q isn't an exported Go type, such as Post", model)
	}
	if !token.IsIdentifier(m.dir) || token.IsKeyword(m.dir) {
		return console.Usagef("--dir %q isn't a Go package name, such as admin", m.dir)
	}
	base := config.From(ctx).App.BasePath
	module, err := modulePath(base)
	if err != nil {
		return err
	}
	models, err := readModels(filepath.Join(base, "models"))
	if err != nil {
		return err
	}
	data, err := exporterData(models, model)
	if err != nil {
		return err
	}
	data["Package"], data["Module"], data["Workbook"] = m.dir, module, m.workbook
	function := data["Function"].(string)
	source, err := render(base, "exporter.go.stub", data)
	if err != nil {
		return err
	}
	file := str.Snake(function) + ".go"
	display := filepath.ToSlash(filepath.Join(m.dir, file))
	err = create(filepath.Join(base, m.dir, file), source)
	if exists(err) {
		return fmt.Errorf("an export is at `%s` already", display)
	}
	if err != nil {
		return err
	}
	c.Successf("Export created at `%s`.", display)

	return line{method: "Export", item: function, isSingle: true}.addToResource(c, base, m.dir, model)
}

func exporterData(models map[string]modelStruct, model string) (map[string]any, error) {
	if _, ok := models[model]; !ok {
		return nil, fmt.Errorf("the models package declares no %s struct: write it in `models`, or check the name's spelling", model)
	}

	return map[string]any{
		"Model":    model,
		"Function": model + "Export",
		"Label":    strings.ToLower(str.Headline(model)),
	}, nil
}
