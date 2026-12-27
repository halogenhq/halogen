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
	"strings"
	"sync"

	laravel "go.laravel.com"
	"go.laravel.com/config"
	"go.laravel.com/console"
	"go.laravel.com/str"

	"halogenhq.dev/halogen/internal/names"
)

// makeResourceCommand is make:halogen-resource, which writes a resource over a
// model of the application's models package, or with --all over each model
// that has none: with --generate, its form's fields, its table's columns and
// its filters from the model's fields and its table's columns and unique
// indexes in the database, with a relation manager of each relation whose
// records it lists, and otherwise an empty form and the key's column.
// Beside it, it writes the functions of the model's policy that the policies
// package lacks, once it has asked who may manage the records, and the resource's smoke and snapshot tests.
type makeResourceCommand struct {
	dir                  string
	generate             bool
	simple               bool
	view                 bool
	all                  bool
	recordTitleAttribute string
}

// Name returns the command's name.
func (*makeResourceCommand) Name() string { return "make:halogen-resource" }

// Description returns the command's summary.
func (*makeResourceCommand) Description() string { return "Create a resource over a model" }

// Arguments declares MODEL, the model's type, which --all leaves out.
func (*makeResourceCommand) Arguments() []laravel.Argument {
	return []laravel.Argument{{Name: "MODEL", Description: "The model's type in the models package, such as Post"}}
}

// Flags declares --dir, the panel's package directory, --generate, -G for
// short, --simple, --view, --record-title-attribute and --all.
func (m *makeResourceCommand) Flags(flags *flag.FlagSet) {
	flags.StringVar(&m.dir, "dir", panelDir, "The panel's package directory")
	generateFlag(flags, &m.generate, "Write the form's fields, the table's columns and its filters from the model and its table in the database, and a relation manager of each relation whose records a manager lists")
	flags.BoolVar(&m.simple, "simple", false, "Make a simple resource, whose list creates and edits the records in modals, with no create or edit page")
	flags.BoolVar(&m.view, "view", false, "Authorize the View page with a View ability of its own, rather than with Update")
	flags.BoolVar(&m.all, "all", false, "Create a resource for each model of the models package that has none yet")
	flags.StringVar(&m.recordTitleAttribute, "record-title-attribute", "", "The model's column that labels its records, such as title, rather than a name or title column")
}

// Run writes the resource, or each one of --all.
func (m *makeResourceCommand) Run(ctx context.Context, c *console.Console) error {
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
		panel, err := readResources(base, m.dir, c.Args[0])
		if err != nil {
			return err
		}

		return m.make(ctx, c, base, c.Args[0], panel, func() (bool, error) { return asksWho(ctx, c, names.LabelsOf(c.Args[0]).Plural) })
	}
	models, err := readModels(filepath.Join(base, "models"))
	if err != nil {
		return err
	}
	isOpen := sync.OnceValues(func() (bool, error) { return asksWho(ctx, c, "the records") })
	var lacking []string
	for _, name := range slices.Sorted(maps.Keys(models)) {
		if !isModel(models[name]) || declaresFunction(filepath.Join(base, m.dir), str.Plural(name)) {
			continue
		}
		// A resource that names one that can't be written would stop the panel.
		if m.generate {
			if _, err := readTable(ctx, models[name].table); err != nil {
				return fmt.Errorf("the %s resource: %w", name, err)
			}
		}
		lacking = append(lacking, name)
	}
	panel, err := readResources(base, m.dir, lacking...)
	if err != nil {
		return err
	}
	for _, name := range lacking {
		if err := m.make(ctx, c, base, name, panel, isOpen); err != nil {
			return fmt.Errorf("the %s resource: %w", name, err)
		}
	}
	if len(lacking) == 0 {
		c.Success("Every model has a resource already.")
	}

	return nil
}

// asksWho reports whether the policy that the command writes lets every
// panel user manage records, rather than nobody, as it does without an
// answer.
func asksWho(ctx context.Context, c *console.Console, records string) (bool, error) {
	return c.Select(ctx, "Who may view, create, update and delete "+records+"?", []console.Item[bool]{
		{Value: false, Label: "Nobody, until you write the policy"},
		{Value: true, Label: "Everyone who may open the panel"},
	}, console.Default(false))
}

func isModel(model modelStruct) bool {
	return slices.ContainsFunc(model.fields, func(field modelField) bool { return field.name == "ID" })
}

func (m *makeResourceCommand) make(ctx context.Context, c *console.Console, base, modelName string, panel resources, asksOpen func() (bool, error)) error {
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
		"Var":      str.Camel(modelName),
		"Label":    labels.Model,
		"Plural":   labels.Plural,
		"Slug":     labels.Slug,
		"Fields":   []string{},
		"Columns":  []string{`table.NewTextColumn(&p.ID).Label("ID").Sortable()`},
		"Filters":  []string{},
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
		data["Title"] = fmt.Sprintf("func(p *models.%s) *%s { return &p.%s }", modelName, title.goType, title.name)
		if strings.TrimPrefix(title.goType, "*") == "string" && !title.hidden {
			data["Searched"] = title.name
		}
	} else if m.recordTitleAttribute != "" {
		return console.Usagef("%s has no column %s to label its records by", modelName, m.recordTitleAttribute)
	}
	var body generated
	var managers []*relationManagerStub
	var unmanaged []modelField
	if m.generate {
		model, ok := models[modelName]
		if !ok {
			return fmt.Errorf("the models package declares no %s struct", modelName)
		}
		table, err := readTable(ctx, model.table)
		if err != nil {
			return err
		}
		body = generate(models, model, table, panel, "p")
		for _, field := range model.fields {
			if !field.isManaged() {
				continue
			}
			if !panel.have(field.goType) {
				unmanaged = append(unmanaged, field)
				continue
			}
			manager, err := newRelationManager(ctx, models, modelName, field.name, panel, true)
			if err != nil {
				return err
			}
			managers = append(managers, manager)
		}
		var lists []string
		for _, manager := range managers {
			lists = append(lists, manager.function+"()")
		}
		data["Fields"], data["Columns"], data["Filters"], data["Managers"] = body.fields, body.columns, body.filters, lists
	}
	stem := filepath.Join(m.dir, fileStem(function, "resource"))
	resource, err := drafted(base, stem+".go", "resource.go.stub", data)
	if err != nil {
		return err
	}
	display := filepath.ToSlash(resource.file)
	if missing(base, resource.file) != nil {
		return fmt.Errorf("a resource is at `%s` already", display)
	}
	abilities := policyAbilities(modelName, m.view)
	policy, err := draftPolicy(base, module, modelName, abilities, true)
	if err != nil {
		return err
	}
	if policy.functions != "" {
		isOpen, err := asksOpen()
		if err != nil {
			return err
		}
		if isOpen {
			if policy, err = draftPolicy(base, module, modelName, abilities, false); err != nil {
				return err
			}
		}
	}
	data["Denies"] = policy.denies && policy.functions != ""
	tested, err := drafted(base, stem+"_test.go", "resource_test.go.stub", data)
	if err != nil {
		return err
	}
	lists := make([]draft, len(managers))
	for i, manager := range managers {
		if lists[i], err = manager.draft(base, module, m.dir); err != nil {
			return err
		}
		if err := missing(base, lists[i].file); err != nil {
			return err
		}
	}
	for i, manager := range managers {
		if err := manager.create(c, base, lists[i]); err != nil {
			return err
		}
	}
	body.report(c, modelName, panel)
	for _, field := range unmanaged {
		c.Warnf("The panel has no resource of %s, so the resource has no manager of %s. Run `%s`, then `%s`.", field.goType, field.name, panel.command("halogen-resource", field.goType), panel.command("halogen-relation-manager", modelName, field.name))
	}
	if err := resource.create(base); err != nil {
		return err
	}
	c.Successf("Resource created at `%s`.", display)
	if err := policy.write(c, base); err != nil {
		return err
	}
	test := tested.file
	err = tested.create(base)
	switch {
	case err == nil:
		c.Successf("Created `%s`, whose first run writes the schema's snapshot for you to review and commit.", filepath.ToSlash(test))
		if data["Denies"] == true {
			c.Warn("Its tests are skipped while the policy refuses everyone: write the policy, then remove `t.Skip`.")
		}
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
	listed, err := registerOnPanel(base, m.dir, "Resources", function)
	if err != nil {
		return err
	}
	if !listed {
		c.Infof("List it with `.Resources(%s())` on the panel.", function)
		return nil
	}
	c.Successf("Listed it in the panel's Resources in `%s`.", filepath.ToSlash(filepath.Join(m.dir, "panel.go")))

	return nil
}

func recordTitle(models map[string]modelStruct, name, column string) (modelField, bool) {
	if column == "" {
		title, _ := models[name].titleField()
		column = title.column
	}
	for _, field := range models[name].fields {
		if field.column == column && column != "" && field.relation == "" {
			return field, true
		}
	}

	return modelField{}, false
}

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
