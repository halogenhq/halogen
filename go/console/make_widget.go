package console

import (
	"context"
	"flag"
	"fmt"
	"go/token"
	"path/filepath"
	"slices"
	"strings"

	laravel "go.laravel.com"
	"go.laravel.com/config"
	"go.laravel.com/console"
	"go.laravel.com/str"

	"halogenhq.dev/halogen/internal/names"
)

// makeWidgetCommand is make:halogen-widget, which writes a widget into the panel's
// widgets package: a stats overview, or with --chart a chart, each empty
// until --model names a model of the application's models package, whose
// records that the user may list the overview counts, and the chart per day
// of the last 30 by their created_at, or else their first time field; or
// with --table the newest records of the --model's resource. The overview
// counts several models, as in --model Order,Customer.
type makeWidgetCommand struct {
	dir   string
	model string
	stats bool
	chart bool
	table bool
}

// Name returns the command's name.
func (*makeWidgetCommand) Name() string { return "make:halogen-widget" }

// Description returns the command's summary.
func (*makeWidgetCommand) Description() string {
	return "Create a widget of stats, a chart or a table for a dashboard or a resource's page"
}

// Arguments declares NAME, the widget's type.
func (*makeWidgetCommand) Arguments() []laravel.Argument {
	return []laravel.Argument{{Name: "NAME", Description: "The widget's type, such as OrdersOverview", Required: true}}
}

// Flags declares --stats, --chart, --table, --model and --dir, the panel's
// package directory.
func (m *makeWidgetCommand) Flags(flags *flag.FlagSet) {
	flags.BoolVar(&m.stats, "stats", false, "Write a stats overview, the default")
	flags.BoolVar(&m.chart, "chart", false, "Write a chart")
	flags.BoolVar(&m.table, "table", false, "Write a table of the records of the --model's resource")
	flags.StringVar(&m.model, "model", "", "The model's type in the models package whose records the widget counts or lists, such as Order. The figures count several, as in Order,Customer")
	flags.StringVar(&m.dir, "dir", panelDir, "The panel's package directory")
}

// Run writes the widget.
func (m *makeWidgetCommand) Run(ctx context.Context, c *console.Console) error {
	name := c.Args[0]
	if !token.IsExported(name) || !token.IsIdentifier(name) {
		return console.Usagef("%q isn't an exported Go type: name the widget, such as OrdersOverview", name)
	}
	var models []string
	for model := range strings.SplitSeq(m.model, ",") {
		if model = strings.TrimSpace(model); model == "" && m.model == "" {
			break
		}
		if !token.IsExported(model) || !token.IsIdentifier(model) {
			return console.Usagef("--model %q isn't an exported Go type, such as Order", model)
		}
		if !slices.Contains(models, model) {
			models = append(models, model)
		}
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
	if len(models) > 1 && (m.chart || m.table) {
		return console.Usagef("a chart and a table read one model's records: pass one --model")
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
		"Label":  str.UpperFirst(names.LabelsOf(name).Model),
		"Chart":  m.chart,
		"Model":  m.model,
	}
	stub := "widget.go.stub"
	switch {
	case m.table:
		stub = "widget.table.go.stub"
		field, goType, err := newestField(filepath.Join(base, "models"), m.model)
		if err != nil {
			return err
		}
		data["Sort"], data["Date"] = field, goType
	case m.chart && m.model != "":
		field, goType, err := dateField(filepath.Join(base, "models"), m.model)
		if err != nil {
			return err
		}
		data["DateField"], data["Date"] = field, goType
		data["Headline"] = str.UpperFirst(names.LabelsOf(m.model).Plural)
	}
	data["Plural"], data["Counts"] = countsOf(models)
	file := filepath.Join(m.dir, "widgets", str.Snake(name)+".go")
	display := filepath.ToSlash(file)
	err = write(base, file, stub, data)
	if exists(err) {
		return fmt.Errorf("a widget is at `%s` already", display)
	}
	if err != nil {
		return err
	}
	c.Successf("Widget created at `%s`.", display)
	// A table and an overview take the whole row, which one figure and five records leave mostly blank.
	span := ""
	if m.table || len(models) == 1 && !m.chart {
		span = ".ColumnSpan(1)"
	}
	c.Infof("Place it with `halogenwidgets.New(widgets.%s{})%s` in a dashboard's Widgets, or a resource's HeaderWidgets or FooterWidgets, where `halogenwidgets` is `halogenhq.dev/halogen/widgets`.", name, span)

	return nil
}

type modelCount struct{ Model, Var string }

// countsOf returns the plural labels of models, as a sentence lists them, and what an overview counts of each.
func countsOf(models []string) (string, []modelCount) {
	var plurals []string
	var counts []modelCount
	for _, model := range models {
		plurals = append(plurals, names.LabelsOf(model).Plural)
		counts = append(counts, modelCount{Model: model, Var: str.Camel(model) + "Count"})
	}
	if last := len(plurals) - 1; last > 0 {
		return strings.Join(plurals[:last], ", ") + " and " + plurals[last], counts
	}

	return strings.Join(plurals, ""), counts
}

// newestField returns the field that the newest records have the highest value of, and its type: created_at, or else
// the id. A model with neither, or with one of another package's type than time's, gives none.
func newestField(dir, name string) (string, string, error) {
	models, err := readModels(dir)
	if err != nil {
		return "", "", err
	}
	model, ok := models[name]
	if !ok {
		return "", "", fmt.Errorf("the models package declares no %s struct", name)
	}
	for _, column := range []string{"created_at", "id"} {
		for _, field := range model.fields {
			held := strings.TrimPrefix(field.goType, "*")
			if field.column == column && (held == "time.Time" || !strings.Contains(held, ".")) {
				return field.name, field.goType, nil
			}
		}
	}

	return "", "", nil
}

// created_at, or else the model's first time field.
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
