package form

import (
	"context"
	"errors"
	"fmt"
	"reflect"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/schema"
)

// They load at once, with the parent that each sits under.
const treeOptionsLimit = 1000

// TreeSelect is a field that chooses a record of a related model whose
// records nest, such as a category under its parent, shown as a tree.
type TreeSelect struct {
	field[*TreeSelect]

	expanded     bool
	ignoreRecord bool
	optionsLimit int
	narrowed     bind.Narrowed
	source       func(probe *bind.Probe, column bind.Field) (selectSource, error)
	tree         func() (*bind.Tree, error)
}

// NewTreeSelect returns a choice of a record of the model that relation, a
// pointer to the probe's field of a belongs-to relationship, points to,
// whose key the column of field, the relationship's foreign key, holds. The
// records show by title, each under the record whose key parent holds, both
// pointers to columns of the relationship's record:
//
//	form.NewTreeSelect(&c.ParentID, &c.Parent, &c.Parent.Name, &c.Parent.ParentID)
//
// The options come from the field-options endpoint, each with its parent,
// within the scope of the related model's resource in the panel, and a write
// chooses one of them, or keeps the record's value. The tree loads the first
// 1,000 by title unless OptionsLimit sets another number.
func NewTreeSelect[V, R, T, P any](field *V, relation **R, title *T, parent *P) *TreeSelect {
	titleColumn, titleErr := bind.ColumnIn(*relation, title)
	parentColumn, parentErr := bind.ColumnIn(*relation, parent)
	t := &TreeSelect{optionsLimit: treeOptionsLimit}
	t.field = newField(t, field)
	t.source = func(probe *bind.Probe, column bind.Field) (selectSource, error) {
		if err := errors.Join(titleErr, parentErr); err != nil {
			return selectSource{}, err
		}
		found, err := probe.Relation(relation)
		if err != nil {
			return selectSource{}, err
		}
		if found.Kind != "belongs_to" || found.ForeignKey != column.Column {
			return selectSource{}, fmt.Errorf("the %s tree select writes a belongs_to relationship's foreign key, which %s's %s isn't", column.Column, probe.Model(), found.Name)
		}
		if t.ignoreRecord && reflect.TypeFor[R]() != probe.Type() {
			return selectSource{}, fmt.Errorf("the %s tree select leaves out the record being edited, which isn't among its options of another model, %s: drop IgnoreRecord", column.Column, reflect.TypeFor[R]())
		}
		choices := bind.Choices{Model: rows.ModelOf[R](), Title: titleColumn, Limit: max(t.optionsLimit, 1)}
		if err := t.narrowed.CheckRelated("the "+column.Column+" tree select's", "the relationship's", reflect.TypeFor[R]()); err != nil {
			return selectSource{}, err
		}
		if t.narrowed.IsSet() {
			choices.Narrow = t.narrowed.Apply
		}
		records, err := bind.NewRecords(choices)
		if err != nil {
			return selectSource{}, err
		}
		options, err := treeOptions(choices, records, parentColumn, t.ignoreRecord)
		if err != nil {
			return selectSource{}, err
		}
		relationship := &schema.Relationship{TitleAttribute: titleColumn, Preload: new(true)}
		if t.ignoreRecord {
			relationship.IgnoreRecord = new(true)
		}

		return selectSource{
			relationship: relationship,
			related:      reflect.TypeFor[R](),
			exists:       model.Exists[R](),
			options:      options,
			labels:       records.Labels,
			holds:        records.Holds,
		}, nil
	}
	t.tree = func() (*bind.Tree, error) { return bind.NewTree(rows.ModelOf[R](), parentColumn) }

	return t
}

// IgnoreRecord leaves the record being edited out of the options, with the
// records under it, so that a record can't sit under itself or under one of
// its own, such as a category under its subcategory, and refuses a save that
// puts it there. The related model must be the form's own.
func (t *TreeSelect) IgnoreRecord() *TreeSelect {
	t.ignoreRecord = true

	return t
}

// Scope keeps the records that the tree offers, and that a write may choose,
// to those that scope keeps of the related model's, within its resource's
// scope in the panel, as [Select.Scope] does. A record whose parent it
// leaves out leaves the tree with it.
func (t *TreeSelect) Scope[R any](scope func(query *model.Builder[R]) *model.Builder[R]) *TreeSelect {
	t.narrowed.Scope = bind.ScopeOf(scope)

	return t
}

// QueryFunc narrows the records as Scope does, for the request on ctx and
// its user, as [Select.QueryFunc] does.
func (t *TreeSelect) QueryFunc[R any, U any](narrow func(ctx context.Context, query *model.Builder[R], user *U) (*model.Builder[R], error)) *TreeSelect {
	t.narrowed.Query = bind.QueryOf(narrow)

	return t
}

// OptionsLimit loads at most the first limit records by title, rather than
// 1,000.
func (t *TreeSelect) OptionsLimit(limit int) *TreeSelect {
	if limit < 1 {
		t.problems = append(t.problems, fmt.Errorf("a tree select loads %d records: it loads one at least", limit))
	}
	t.optionsLimit = limit

	return t
}

// Expanded starts every branch expanded, rather than only those above the
// chosen record.
func (t *TreeSelect) Expanded() *TreeSelect {
	t.expanded = true

	return t
}

func (t *TreeSelect) bind(probe *bind.Probe) (schema.Component, []bind.Input, error) {
	column, err := probe.Resolve(t.ptr)
	if err != nil {
		return schema.Component{}, nil, err
	}
	var problems []error
	source, err := t.source(probe, column)
	if err != nil {
		problems = append(problems, err)
	}
	var tree *bind.Tree
	if t.ignoreRecord {
		if tree, err = t.tree(); err != nil {
			problems = append(problems, err)
		}
	}
	t.needsChoice = needsChoice(column.Type)
	resolved, err := t.resolve(probe)
	if err != nil {
		problems = append(problems, err)
	}
	if err := errors.Join(problems...); err != nil {
		return schema.Component{}, nil, err
	}
	builtin := &schema.TreeSelect{FieldBase: resolved.base, Relationship: *source.relationship}
	setFlags(map[**bool]bool{&builtin.Expanded: t.expanded, &builtin.Nullable: isNullable(column.Type)})
	input := resolved.input
	withoutEmptyChoice(&input, column.Type, nil)
	input.Related = source.related
	input.Exists = source.exists
	input.Options = source.options
	input.OptionLabels = source.labels
	input.Holds = source.holds
	input.Tree = tree
	input.NarrowsFor = t.narrowed.User()
	component, err := schema.ComponentOf(schema.BuiltinComponent{TreeSelect: builtin})

	return component, []bind.Input{input}, err
}

// An option under a record that is left out still names it as its parent, so that the renderer leaves it out too.
func treeOptions(choices bind.Choices, records bind.Records, parentColumn string, ignoreRecord bool) (func(ctx context.Context, query bind.OptionsQuery) ([]schema.SelectOption, error), error) {
	t := choices.Model.Type()
	key, err := model.KeyField(t)
	if err != nil {
		return nil, err
	}
	routed := key.Index
	routeKey := ""
	if named, ok := choices.Model.New().(interface{ RouteKeyName() string }); ok {
		routeKey = named.RouteKeyName()
	}
	var parent []int
	for _, field := range db.Fields(t) {
		if field.Column == parentColumn {
			parent = field.Index
		}
		if routeKey != "" && field.Column == routeKey {
			routed = field.Index
		}
	}
	if parent == nil {
		return nil, fmt.Errorf("%s has no %s column to nest its records under", t, parentColumn)
	}

	return func(ctx context.Context, query bind.OptionsQuery) ([]schema.SelectOption, error) {
		offered := query.Base
		if offered == nil {
			offered = choices.Model.Query()
		}
		if choices.Narrow != nil {
			offered = choices.Narrow(ctx, offered)
		}
		found, err := bind.OrderByTitle(ctx, offered, choices.Model.New(), choices.Title).Limit(choices.Limit).Get(ctx)
		if err != nil {
			return nil, err
		}
		options := make([]schema.SelectOption, 0, len(found))
		for i, option := range records.Of(ctx, found) {
			record := reflect.ValueOf(found[i]).Elem()
			if ignoreRecord && query.Record != "" && fmt.Sprint(record.FieldByIndex(routed).Interface()) == query.Record {
				continue
			}
			above := record.FieldByIndex(parent)
			if above.Kind() == reflect.Pointer {
				if above.IsNil() {
					options = append(options, option)
					continue
				}
				above = above.Elem()
			}
			if !above.IsZero() {
				option.Parent = new(fmt.Sprint(above.Interface()))
			}
			options = append(options, option)
		}
		return options, nil
	}, nil
}
