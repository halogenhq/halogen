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

// MakeExporter is make:halogen-exporter, which writes the export of a
// model's resource: a CSV file of the records that its list selects, or
// with --xlsx an Excel workbook, and with --generate a column for each of
// the model's own columns.
type MakeExporter struct {
	dir      string
	workbook bool
	generate bool
}

// Name returns the command's name.
func (*MakeExporter) Name() string { return "make:halogen-exporter" }

// Description returns the command's summary.
func (*MakeExporter) Description() string {
	return "Create the export of a model's resource, a CSV file or an Excel workbook of its list"
}

// Arguments declares MODEL, the model whose resource exports.
func (*MakeExporter) Arguments() []laravel.Argument {
	return []laravel.Argument{{Name: "MODEL", Description: "The model whose resource exports, such as Post", Required: true}}
}

// Flags declares --dir, the panel's package directory, --xlsx and
// --generate.
func (m *MakeExporter) Flags(flags *flag.FlagSet) {
	flags.StringVar(&m.dir, "dir", panelDir, "The panel's package directory")
	flags.BoolVar(&m.workbook, "xlsx", false, "Write an Excel workbook, which the queue writes, beside the CSV file")
	flags.BoolVar(&m.generate, "generate", false, "Export each of the model's own columns beside the table's")
}

// Run writes the export.
func (m *MakeExporter) Run(ctx context.Context, c *console.Console) error {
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
	data, err := exporterData(models, model, m.generate)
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
	c.Infof("Give it to the %s resource with `.Export(%s)`: its list's header shows the export.", data["Label"], function)

	return nil
}

// exporterData returns what the stub writes of the export of model's
// resource, with generate a column for each of the model's own columns.
func exporterData(models map[string]modelStruct, model string, generate bool) (map[string]any, error) {
	read, ok := models[model]
	if !ok {
		return nil, fmt.Errorf("the models package declares no %s struct", model)
	}
	var columns []string
	if generate {
		for _, field := range read.fields {
			if field.relation == "" && field.column != "id" && field.column != "password" && !unwritten[field.column] {
				columns = append(columns, fmt.Sprintf("export.NewColumn(&p.%s)", field.name))
			}
		}
	}

	return map[string]any{
		"Model":    model,
		"Function": model + "Export",
		"Label":    strings.ToLower(str.Headline(model)),
		"Columns":  columns,
	}, nil
}
