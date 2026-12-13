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

// MakeRelationManager is make:halogen-relation-manager, which writes the
// relation manager of a has_many or a belongs_to_many relation of a model
// of the application's models package, under its resource's edit page: its
// form and table over the related model's name or title, and the rows'
// edit and delete, or for a belongs_to_many their attach and detach.
type MakeRelationManager struct {
	dir string
}

// Name returns the command's name.
func (*MakeRelationManager) Name() string { return "make:halogen-relation-manager" }

// Description returns the command's summary.
func (*MakeRelationManager) Description() string {
	return "Create a relation manager of a model's relation, under its resource's edit page"
}

// Arguments declares MODEL, the model that owns the relation, and
// RELATION, its field.
func (*MakeRelationManager) Arguments() []laravel.Argument {
	return []laravel.Argument{
		{Name: "MODEL", Description: "The model that owns the relation, such as User", Required: true},
		{Name: "RELATION", Description: "The relation's field, such as Posts", Required: true},
	}
}

// Flags declares --dir, the panel's package directory.
func (m *MakeRelationManager) Flags(flags *flag.FlagSet) {
	flags.StringVar(&m.dir, "dir", panelDir, "The panel's package directory")
}

// Run writes the relation manager.
func (m *MakeRelationManager) Run(ctx context.Context, c *console.Console) error {
	owner, relation := c.Args[0], c.Args[1]
	for _, identifier := range []string{owner, relation} {
		if !token.IsExported(identifier) || !token.IsIdentifier(identifier) {
			return console.Usagef("%q isn't an exported Go name: name the model, such as User, and its relation's field, such as Posts", identifier)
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
	models, err := readModels(filepath.Join(base, "models"))
	if err != nil {
		return err
	}
	function, err := writeRelationManager(c, base, module, m.dir, models, owner, relation)
	if err != nil {
		return err
	}
	c.Infof("List it with `.RelationManagers(%s())` on the %s resource, beside a resource of the related model in the panel.", function, strings.ToLower(str.Headline(owner)))

	return nil
}

// writeRelationManager writes the relation manager of owner's relation in
// the panel's package dir and returns its constructor's name.
func writeRelationManager(c *console.Console, base, module, dir string, models map[string]modelStruct, owner, relation string) (string, error) {
	data, err := relationManagerData(models, owner, relation)
	if err != nil {
		return "", err
	}
	data["Package"], data["Module"] = dir, module
	source, err := render(base, "relation_manager.go.stub", data)
	if err != nil {
		return "", err
	}
	function := data["Function"].(string)
	file := str.Snake(function) + ".go"
	display := filepath.ToSlash(filepath.Join(dir, file))
	err = create(filepath.Join(base, dir, file), source)
	if exists(err) {
		return "", fmt.Errorf("a relation manager is at `%s` already", display)
	}
	if err != nil {
		return "", err
	}
	c.Successf("Relation manager created at `%s`.", display)
	if data["Title"] == "" {
		c.Warnf("%s has no name or title column to show its records by: name one with RecordTitleAttribute before adding an attach or an associate.", data["Related"])
	}

	return function, nil
}

// relationManagerData returns what the stub writes of the manager of
// owner's relation, a field of the models package's struct.
func relationManagerData(models map[string]modelStruct, owner, relation string) (map[string]any, error) {
	model, ok := models[owner]
	if !ok {
		return nil, fmt.Errorf("the models package declares no %s struct", owner)
	}
	var field *modelField
	for i := range model.fields {
		if model.fields[i].name == relation {
			field = &model.fields[i]
		}
	}
	if field == nil {
		return nil, fmt.Errorf("%s has no field %s", owner, relation)
	}
	if field.relation != "has_many" && field.relation != "belongs_to_many" {
		return nil, fmt.Errorf("%s.%s isn't a has_many or a belongs_to_many relation: tag it model:\"has_many\" or model:\"belongs_to_many\"", owner, relation)
	}
	related, ok := models[field.goType]
	if !ok {
		return nil, fmt.Errorf("the models package declares no %s struct, which %s.%s relates to", field.goType, owner, relation)
	}
	title := ""
	if column := titleColumn(related); column != "" {
		for _, f := range related.fields {
			if f.column == column {
				title = f.name
			}
		}
	}

	return map[string]any{
		"Function":     owner + relation,
		"Owner":        owner,
		"OwnerLabel":   strings.ToLower(str.Headline(owner)),
		"Relation":     relation,
		"Label":        strings.ToLower(str.Headline(relation)),
		"Related":      field.goType,
		"RelatedLabel": strings.ToLower(str.Headline(field.goType)),
		"Title":        title,
		"Many":         field.relation == "belongs_to_many",
	}, nil
}
