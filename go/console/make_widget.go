package console

import (
	"context"
	"flag"
	"fmt"
	"go/token"
	"path/filepath"
	"slices"
	"strconv"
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
// records the overview counts, and the chart per day of the last 30 by their
// created_at, or else their first time field; or with --table five records of
// the --model's resource, the latest when the model has a created_at. The
// overview counts each model of a repeated --model. A count and a chart are
// for the users whom the model's resource lets list its records.
type makeWidgetCommand struct {
	dir    string
	models []string
	stats  bool
	chart  bool
	table  bool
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
	flags.Func("model", "The `type` in the models package whose records the widget counts or lists, such as Order. The figures count several: repeat it for each", func(name string) error {
		m.models = append(m.models, name)

		return nil
	})
	flags.StringVar(&m.dir, "dir", panelDir, "The panel's package directory")
}

// Run writes the widget.
func (m *makeWidgetCommand) Run(ctx context.Context, c *console.Console) error {
	name := c.Args[0]
	if !token.IsExported(name) || !token.IsIdentifier(name) {
		return console.Usagef("%q isn't an exported Go type: name the widget, such as OrdersOverview", name)
	}
	var models []string
	for _, model := range m.models {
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
	if m.table && len(models) == 0 {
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
	var lists []modelList
	if len(models) > 0 && !m.table {
		if lists, err = m.lists(base, models); err != nil {
			return err
		}
	}
	data := statsData(module, name, lists)
	data["Chart"], data["Label"] = m.chart, str.UpperFirst(names.LabelsOf(name).Model)
	stub, visible := "widget.go.stub", ""
	switch {
	case m.table:
		model, err := modelNamed(filepath.Join(base, "models"), models[0])
		if err != nil {
			return err
		}
		stub = "widget.table.go.stub"
		plural := names.LabelsOf(models[0]).Plural
		data["Model"], data["Plural"], data["Label"] = models[0], plural, str.UpperFirst(plural)
		if created, ok := model.createdAt(); ok {
			data["Sort"], data["Date"], data["Label"] = created.name, created.goType, "Latest "+plural
		}
	case m.chart && len(models) > 0:
		model, err := modelNamed(filepath.Join(base, "models"), models[0])
		if err != nil {
			return err
		}
		date, ok := model.dateField()
		if !ok {
			return fmt.Errorf("%s has no time field to chart its records by", models[0])
		}
		data["DateField"], data["Date"] = date.name, date.goType
		// The chart's placement asks in place of its content, which would leave an empty card.
		data["Checked"] = false
		data["Headline"] = str.UpperFirst(names.LabelsOf(models[0]).Plural)
		if lists[0].ability != "" {
			visible = ".VisibleFor(" + lists[0].ability + ")"
		}
	}
	file := filepath.Join(m.dir, "widgets", fileStem(name, "widget")+".go")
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
	c.Infof("Place it with `halogenwidgets.New(widgets.%s{})%s%s` in a dashboard's Widgets, or a resource's HeaderWidgets or FooterWidgets, where `halogenwidgets` is `halogenhq.dev/halogen/widgets`.", name, visible, span)

	return nil
}

// lists returns the models with the abilities that list them, as the panel's resources declare them.
func (m *makeWidgetCommand) lists(base string, models []string) ([]modelList, error) {
	resources, err := listedModels(filepath.Join(base, m.dir))
	if err != nil {
		return nil, err
	}
	lists := make([]modelList, len(models))
	for i, model := range models {
		lists[i].model = model
		at := slices.IndexFunc(resources, func(list modelList) bool { return list.model == model })
		if at < 0 {
			continue
		}
		lists[i] = resources[at]
		if !lists[i].isCallable() || m.chart && lists[i].guests {
			return nil, fmt.Errorf("the widgets package can't ask who may list the %s: the resource's ViewAny isn't a function that it can import. Declare it in the policies package first, such as `policies.ViewAny%s`", names.LabelsOf(model).Plural, model)
		}
	}

	return lists, nil
}

type modelCount struct {
	Model, Var string
	// The ability that lists the model's records, "" when no resource of the panel says who may.
	Ability string
}

// countsOf returns the plural labels of the lists' models, as a sentence lists them, and what an overview counts of
// each.
func countsOf(lists []modelList) (string, []modelCount) {
	var plurals []string
	var counts []modelCount
	for i, list := range lists {
		name := str.Camel(list.model) + "Count"
		if slices.ContainsFunc(counts, func(count modelCount) bool { return count.Var == name }) {
			name += strconv.Itoa(i + 1)
		}
		plurals = append(plurals, names.LabelsOf(list.model).Plural)
		counts = append(counts, modelCount{Model: list.model, Var: name, Ability: list.ability})
	}
	if last := len(plurals) - 1; last > 0 {
		return strings.Join(plurals[:last], ", ") + " and " + plurals[last], counts
	}

	return strings.Join(plurals, ""), counts
}

// statsData is what the widget stub writes the counts of the lists from.
func statsData(module, widget string, lists []modelList) map[string]any {
	data := map[string]any{"Module": module, "Widget": widget, "Chart": false, "Model": "", "Checked": false}
	var policies []string
	for _, list := range lists {
		data["Model"] = list.model
		if list.ability != "" {
			data["Checked"] = true
			policies = append(policies, list.spec)
		}
	}
	slices.Sort(policies)
	data["Policies"] = slices.Compact(policies)
	data["Plural"], data["Counts"] = countsOf(lists)

	return data
}

func modelNamed(dir, name string) (modelStruct, error) {
	models, err := readModels(dir)
	if err != nil {
		return modelStruct{}, err
	}
	model, ok := models[name]
	if !ok {
		return modelStruct{}, fmt.Errorf("the models package declares no %s struct: write it in `models`, or check the name's spelling", name)
	}

	return model, nil
}

func (f modelField) isTime() bool {
	return f.relation == "" && strings.TrimPrefix(f.goType, "*") == "time.Time"
}

func (m modelStruct) createdAt() (modelField, bool) {
	i := slices.IndexFunc(m.fields, func(field modelField) bool { return field.column == "created_at" && field.isTime() })
	if i < 0 {
		return modelField{}, false
	}

	return m.fields[i], true
}

// created_at, or else the model's first time field.
func (m modelStruct) dateField() (modelField, bool) {
	if created, ok := m.createdAt(); ok {
		return created, true
	}
	i := slices.IndexFunc(m.fields, modelField.isTime)
	if i < 0 {
		return modelField{}, false
	}

	return m.fields[i], true
}
