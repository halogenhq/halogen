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

// MakeWidget is make:halogen-widget, which writes a widget into the panel's
// widgets package: a stats overview, or with --chart a chart, each over a
// model of the application's models package with --model, which counts the
// records that the user may list, and a chart of them per day of the last
// 30 by their created_at, or else their first time field; or with --table
// a table of the records of the --model's resource.
type MakeWidget struct {
	dir   string
	model string
	stats bool
	chart bool
	table bool
}

// Name returns the command's name.
func (*MakeWidget) Name() string { return "make:halogen-widget" }

// Description returns the command's summary.
func (*MakeWidget) Description() string {
	return "Create a widget of stats, a chart or a table for a dashboard or a resource's page"
}

// Arguments declares NAME, the widget's type.
func (*MakeWidget) Arguments() []laravel.Argument {
	return []laravel.Argument{{Name: "NAME", Description: "The widget's type, such as OrdersOverview", Required: true}}
}

// Flags declares --stats, --chart, --table, --model and --dir, the panel's
// package directory.
func (m *MakeWidget) Flags(flags *flag.FlagSet) {
	flags.BoolVar(&m.stats, "stats", false, "Write a stats overview, the default")
	flags.BoolVar(&m.chart, "chart", false, "Write a chart")
	flags.BoolVar(&m.table, "table", false, "Write a table of the records of the --model's resource")
	flags.StringVar(&m.model, "model", "", "The model's type in the models package whose records the widget counts or lists, such as Order")
	flags.StringVar(&m.dir, "dir", panelDir, "The panel's package directory")
}

// Run writes the widget.
func (m *MakeWidget) Run(ctx context.Context, c *console.Console) error {
	name := c.Args[0]
	if !token.IsExported(name) || !token.IsIdentifier(name) {
		return console.Usagef("%q isn't an exported Go type: name the widget, such as OrdersOverview", name)
	}
	if m.model != "" && (!token.IsExported(m.model) || !token.IsIdentifier(m.model)) {
		return console.Usagef("--model %q isn't an exported Go type, such as Order", m.model)
	}
	kinds := 0
	for _, kind := range []bool{m.stats, m.chart, m.table} {
		if kind {
			kinds++
		}
	}
	if kinds > 1 {
		return console.Usagef("pass one of --stats, --chart and --table")
	}
	if m.table && m.model == "" {
		return console.Usagef("a table widget lists a model's records: name it with --model")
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
		"Module": module,
		"Widget": name,
		"Label":  str.Headline(name),
		"Chart":  m.chart,
		"Model":  m.model,
	}
	if m.model != "" {
		plural := str.Plural(str.Headline(m.model))
		data["Headline"], data["Plural"] = plural, strings.ToLower(plural)
		if m.chart {
			field, goType, err := dateField(filepath.Join(base, "models"), m.model)
			if err != nil {
				return err
			}
			data["DateField"], data["Date"] = field, goType
		}
	}
	stub := "widget.go.stub"
	if m.table {
		stub = "widget.table.go.stub"
	}
	source, err := render(base, stub, data)
	if err != nil {
		return err
	}
	file := str.Snake(name) + ".go"
	display := filepath.ToSlash(filepath.Join(m.dir, "widgets", file))
	err = create(filepath.Join(base, m.dir, "widgets", file), source)
	if exists(err) {
		return fmt.Errorf("a widget is at `%s` already", display)
	}
	if err != nil {
		return err
	}
	c.Successf("Widget created at `%s`.", display)
	c.Infof("Place it with `widgets.New(widgets.%s{})` in a dashboard's Widgets, or a resource's HeaderWidgets or FooterWidgets.", name)

	return nil
}

// dateField returns the field of the model named name, in the models
// directory dir, that a chart of its records buckets them by, created_at
// or else its first time field, with its type.
func dateField(dir, name string) (string, string, error) {
	models, err := readModels(dir)
	if err != nil {
		return "", "", err
	}
	model, ok := models[name]
	if !ok {
		return "", "", fmt.Errorf("the models package declares no %s struct", name)
	}
	var first *modelField
	for i, field := range model.fields {
		if field.relation != "" || strings.TrimPrefix(field.goType, "*") != "time.Time" {
			continue
		}
		if field.column == "created_at" {
			return field.name, field.goType, nil
		}
		if first == nil {
			first = &model.fields[i]
		}
	}
	if first == nil {
		return "", "", fmt.Errorf("%s has no time field to chart its records by", name)
	}

	return first.name, first.goType, nil
}
