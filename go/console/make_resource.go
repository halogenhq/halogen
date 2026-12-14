package console

import (
	"context"
	"flag"
	"fmt"
	"go/ast"
	"go/parser"
	"go/token"
	"maps"
	"path/filepath"
	"slices"

	laravel "go.laravel.com"
	"go.laravel.com/config"
	"go.laravel.com/console"
	"go.laravel.com/str"

	"halogenhq.dev/halogen/internal/names"
)

// MakeResource is make:halogen-resource, which writes a resource over a
// model of the application's models package, or with --all over each model
// that has none: with --generate, its form's fields and its table's columns
// from the model's fields and its table's columns and unique indexes in the
// database, with a relation manager of each has_many and belongs_to_many
// relation, and otherwise an empty form and the key's column. Beside it, it
// writes the resource's smoke and snapshot tests.
type MakeResource struct {
	dir                  string
	generate             bool
	simple               bool
	view                 bool
	all                  bool
	recordTitleAttribute string
}

// Name returns the command's name.
func (*MakeResource) Name() string { return "make:halogen-resource" }

// Description returns the command's summary.
func (*MakeResource) Description() string { return "Create a resource over a model" }

// Arguments declares MODEL, the model's type, which --all leaves out.
func (*MakeResource) Arguments() []laravel.Argument {
	return []laravel.Argument{{Name: "MODEL", Description: "The model's type in the models package, such as Post"}}
}

// Flags declares --dir, the panel's package directory, --generate,
// --simple, --view, --record-title-attribute and --all.
func (m *MakeResource) Flags(flags *flag.FlagSet) {
	flags.StringVar(&m.dir, "dir", panelDir, "The panel's package directory")
	flags.BoolVar(&m.generate, "generate", false, "Write the form's fields and the table's columns from the model and its table in the database, and a relation manager of each has_many and belongs_to_many relation")
	flags.BoolVar(&m.simple, "simple", false, "Make a simple resource, whose list creates and edits the records in modals, with no create or edit page")
	flags.BoolVar(&m.view, "view", false, "Authorize the View page with a View ability of its own, rather than with Update")
	flags.BoolVar(&m.all, "all", false, "Create a resource for each model of the models package that has none yet")
	flags.StringVar(&m.recordTitleAttribute, "record-title-attribute", "", "The model's column that labels its records, such as title, rather than a name or title column")
}

// Run writes the resource, or each one of --all.
func (m *MakeResource) Run(ctx context.Context, c *console.Console) error {
	if !token.IsIdentifier(m.dir) || token.IsKeyword(m.dir) {
		return console.Usagef("--dir %q isn't a Go package name, such as admin", m.dir)
	}
	base := config.From(ctx).App.BasePath
	switch {
	case m.all && (len(c.Args) > 0 || m.recordTitleAttribute != ""):
		return console.Usagef("--all writes a resource for every model that has none, and takes no MODEL or --record-title-attribute")
	case !m.all && len(c.Args) == 0:
		return console.Usagef("name the model, such as make:halogen-resource Post, or pass --all")
	case !m.all:
		return m.make(ctx, c, base, c.Args[0])
	}
	models, err := readModels(filepath.Join(base, "models"))
	if err != nil {
		return err
	}
	written := 0
	for _, name := range slices.Sorted(maps.Keys(models)) {
		if !isModel(models[name]) || declaresFunction(filepath.Join(base, m.dir), str.Plural(name)) {
			continue
		}
		if err := m.make(ctx, c, base, name); err != nil {
			return fmt.Errorf("the %s resource: %w", name, err)
		}
		written++
	}
	if written == 0 {
		c.Success("Every model has a resource already.")
	}

	return nil
}

// isModel reports whether model is one of Laravel for Go's models, a struct
// with an ID.
func isModel(model modelStruct) bool {
	return slices.ContainsFunc(model.fields, func(field modelField) bool { return field.name == "ID" })
}

// make writes the resource over modelName, with its tests and, with
// --generate, its relation managers.
func (m *MakeResource) make(ctx context.Context, c *console.Console, base, modelName string) error {
	if !token.IsExported(modelName) || !token.IsIdentifier(modelName) {
		return console.Usagef("%q isn't an exported Go type, such as Post", modelName)
	}
	module, err := modulePath(base)
	if err != nil {
		return err
	}
	function := str.Plural(modelName)
	labels := names.LabelsOf(modelName)
	data := map[string]any{
		"Package":  m.dir,
		"Module":   module,
		"Model":    modelName,
		"Function": function,
		"Label":    labels.Model,
		"Plural":   labels.Plural,
		"Slug":     labels.Slug,
		"Fields":   []string{},
		"Columns":  []string{`table.NewTextColumn(&p.ID).Label("ID").Sortable()`},
		"Simple":   m.simple,
		"View":     m.view,
		"Managers": []string{},
	}
	// A models package that doesn't parse leaves the record's title to the
	// panel, unless the command names one.
	models, err := readModels(filepath.Join(base, "models"))
	if err != nil && (m.generate || m.recordTitleAttribute != "") {
		return err
	}
	if title, ok := recordTitle(models, modelName, m.recordTitleAttribute); ok {
		data["Title"] = title
	} else if m.recordTitleAttribute != "" {
		return console.Usagef("%s has no column %s to label its records by", modelName, m.recordTitleAttribute)
	}
	if m.generate {
		generated, err := generate(ctx, filepath.Join(base, "models"), modelName)
		if err != nil {
			return err
		}
		data["Fields"], data["Columns"], data["Schema"] = generated.fields, generated.columns, generated.schema
		for _, skipped := range generated.skipped {
			c.Warnf("The %s column is left out: no field of Halogen's edits its type, %s, yet.", skipped.column, skipped.goType)
		}
		var managers []string
		for _, relation := range generated.relations {
			manager, err := writeRelationManager(c, base, module, m.dir, models, modelName, relation)
			if err != nil {
				return err
			}
			managers = append(managers, manager+"()")
		}
		data["Managers"] = managers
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
	test := filepath.Join(m.dir, str.Snake(function)+"_test.go")
	err = write(base, test, "resource_test.go.stub", data)
	switch {
	case err == nil:
		c.Successf("Created `%s`, whose first run writes the schema's snapshot for you to review and commit.", filepath.ToSlash(test))
		for _, factory := range slices.Compact([]string{"User", modelName}) {
			if !declares(filepath.Join(base, "database", "factories"), factory) {
				c.Warnf("`%s` creates its %s records with `factories.%s`: give %s a factory before you run it.", filepath.ToSlash(test), factory, factory, factory)
			}
		}
	case exists(err):
		c.Infof("`%s` is there already.", filepath.ToSlash(test))
	default:
		return err
	}
	c.Infof("List it with `.Resources(%s())` on the panel.", function)

	return nil
}

// recordTitle returns the function over the field of models' name whose
// column is column, or else its name or title column, that labels its
// records, such as func(p *models.Post) *string { return &p.Title }.
func recordTitle(models map[string]modelStruct, name, column string) (string, bool) {
	if column == "" {
		column = titleColumn(models[name])
	}
	for _, field := range models[name].fields {
		if field.column == column && column != "" && field.relation == "" {
			return fmt.Sprintf("func(p *models.%s) *%s { return &p.%s }", name, field.goType, field.name), true
		}
	}

	return "", false
}

// declaresFunction reports whether a Go file of the package in dir declares
// the function name, as a resource's constructor.
func declaresFunction(dir, name string) bool {
	files, _ := filepath.Glob(filepath.Join(dir, "*.go"))
	for _, path := range files {
		file, err := parser.ParseFile(token.NewFileSet(), path, nil, parser.SkipObjectResolution)
		if err != nil {
			continue
		}
		for _, decl := range file.Decls {
			if function, ok := decl.(*ast.FuncDecl); ok && function.Recv == nil && function.Name.Name == name {
				return true
			}
		}
	}

	return false
}

// declares reports whether a Go file of the package in dir declares name at
// its top level, as a factory's variable.
func declares(dir, name string) bool {
	files, _ := filepath.Glob(filepath.Join(dir, "*.go"))
	for _, path := range files {
		file, err := parser.ParseFile(token.NewFileSet(), path, nil, parser.SkipObjectResolution)
		if err != nil {
			continue
		}
		for _, decl := range file.Decls {
			general, ok := decl.(*ast.GenDecl)
			if !ok || general.Tok != token.VAR {
				continue
			}
			for _, spec := range general.Specs {
				for _, ident := range spec.(*ast.ValueSpec).Names {
					if ident.Name == name {
						return true
					}
				}
			}
		}
	}

	return false
}
