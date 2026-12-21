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
)

// makeRelationManagerCommand is make:halogen-relation-manager, which writes the
// relation manager of a has_many, has_many_through, morph_many,
// belongs_to_many, morph_to_many or morphed_by_many relation of a model of
// the application's models package, under its resource's edit page, with the
// rows' edit and delete, or for a relation with a join table their attach and
// detach. With --generate, its form, its table and its filters come from the
// related model and its table in the database, as make:halogen-resource
// writes a resource's, and otherwise it has an empty form and the key's
// column.
type makeRelationManagerCommand struct {
	dir      string
	generate bool
}

// Name returns the command's name.
func (*makeRelationManagerCommand) Name() string { return "make:halogen-relation-manager" }

// Description returns the command's summary.
func (*makeRelationManagerCommand) Description() string {
	return "Create a relation manager of a model's relation, under its resource's edit page"
}

// Arguments declares MODEL, the model that owns the relation, and
// RELATION, its field.
func (*makeRelationManagerCommand) Arguments() []laravel.Argument {
	return []laravel.Argument{
		{Name: "MODEL", Description: "The model that owns the relation, such as User", Required: true},
		{Name: "RELATION", Description: "The relation's field, such as Posts", Required: true},
	}
}

// Flags declares --dir, the panel's package directory, and --generate, -G
// for short.
func (m *makeRelationManagerCommand) Flags(flags *flag.FlagSet) {
	flags.StringVar(&m.dir, "dir", panelDir, "The panel's package directory")
	generateFlag(flags, &m.generate, "Write the form's fields, the table's columns and its filters from the related model and its table in the database")
}

// Run writes the relation manager.
func (m *makeRelationManagerCommand) Run(ctx context.Context, c *console.Console) error {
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
	manager, err := newRelationManager(ctx, models, owner, relation, m.generate)
	if err != nil {
		return err
	}
	if err := manager.write(c, base, module, m.dir); err != nil {
		return err
	}
	c.Infof("List it with `.RelationManagers(%s())` on the %s resource, beside a resource of the related model in the panel.", manager.function, strings.ToLower(str.Headline(owner)))

	return nil
}

type relationManagerStub struct {
	function, related, title string
	many                     bool
	owner, relation          string
	body                     generated
}

func newRelationManager(ctx context.Context, models map[string]modelStruct, owner, relation string, fill bool) (*relationManagerStub, error) {
	model, ok := models[owner]
	if !ok {
		return nil, fmt.Errorf("the models package declares no %s struct", owner)
	}
	i := slices.IndexFunc(model.fields, func(field modelField) bool { return field.name == relation })
	if i < 0 {
		return nil, fmt.Errorf("%s has no field %s", owner, relation)
	}
	field := model.fields[i]
	if !field.isManaged() {
		return nil, fmt.Errorf("%s.%s isn't a relation whose records a manager lists: tag it model:\"has_many\", model:\"has_many_through\", model:\"morph_many\", model:\"belongs_to_many\", model:\"morph_to_many\" or model:\"morphed_by_many\"", owner, relation)
	}
	related, ok := models[field.goType]
	if !ok {
		return nil, fmt.Errorf("the models package declares no %s struct, which %s.%s relates to", field.goType, owner, relation)
	}
	manager := &relationManagerStub{
		function: owner + relation,
		owner:    owner,
		relation: relation,
		related:  field.goType,
		many:     field.isJoined(),
		body:     generated{columns: []string{`table.NewTextColumn(&r.ID).Label("ID").Sortable()`}},
	}
	// An Order's Items take the name of the OrderItem resource.
	for name := range models {
		if str.Plural(name) == manager.function {
			manager.function += "Manager"
			break
		}
	}
	if title := titleColumn(related); title != "" {
		manager.title = related.fields[slices.IndexFunc(related.fields, func(field modelField) bool { return field.column == title })].name
	}
	if fill {
		table, err := readTable(ctx, related.table)
		if err != nil {
			return nil, err
		}
		manager.body = generate(models, related, table, "r", field.filled()...)
	}

	return manager, nil
}

func (m *relationManagerStub) write(c *console.Console, base, module, dir string) error {
	source, err := render(base, "relation_manager.go.stub", m.data(module, dir))
	if err != nil {
		return err
	}
	file := str.Snake(m.function) + ".go"
	display := filepath.ToSlash(filepath.Join(dir, file))
	err = create(filepath.Join(base, dir, file), source)
	if exists(err) {
		return fmt.Errorf("a relation manager is at `%s` already", display)
	}
	if err != nil {
		return err
	}
	m.body.report(c, m.related)
	c.Successf("Relation manager created at `%s`.", display)
	if m.title == "" {
		c.Warnf("%s has no name or title column to show its records by: name one with RecordTitleAttribute before adding an attach or an associate.", m.related)
	}

	return nil
}

func (m *relationManagerStub) data(module, dir string) map[string]any {
	return map[string]any{
		"Package":      dir,
		"Module":       module,
		"Function":     m.function,
		"Owner":        m.owner,
		"OwnerLabel":   strings.ToLower(str.Headline(m.owner)),
		"Relation":     m.relation,
		"Label":        strings.ToLower(str.Headline(m.relation)),
		"Related":      m.related,
		"RelatedLabel": strings.ToLower(str.Headline(m.related)),
		"Title":        m.title,
		"Many":         m.many,
		"Fields":       m.body.fields,
		"Columns":      m.body.columns,
		"Filters":      m.body.filters,
	}
}
