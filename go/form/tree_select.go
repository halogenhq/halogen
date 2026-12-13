package form

import (
	"context"
	"errors"
	"fmt"
	"reflect"

	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// treeOptionsLimit is how many records a tree select offers at most, all
// loaded at once with the parent each sits under.
const treeOptionsLimit = 1000

// TreeSelect is a field that chooses a record of a related model whose
// records nest, such as a category under its parent, shown as a tree.
type TreeSelect struct {
	field[*TreeSelect]

	expanded     bool
	ignoreRecord bool
	narrow       *narrowing
	source       func(probe *bind.Probe, column bind.Field) (selectSource, error)
	node         func() (func(ctx context.Context, key any) (any, bool, error), error)
}

// NewTreeSelect returns a choice of a record of the model that relation, a
// pointer to the probe's field of a belongs-to relationship, points to,
// whose key the column of field, the relationship's foreign key, holds. The
// records show by their titleColumn, each under the record whose key their
// parentColumn holds:
//
//	form.NewTreeSelect(&c.ParentID, &c.Parent, "name", "parent_id")
//
// The options come from the field-options endpoint, every one of them with
// its parent, within the scope of the related model's resource in the
// panel, and a write chooses one of them, or keeps the record's value.
func NewTreeSelect[V, R any](field *V, relation **R, titleColumn, parentColumn string) *TreeSelect {
	t := &TreeSelect{}
	t.field = newField(t, field)
	t.source = func(probe *bind.Probe, column bind.Field) (selectSource, error) {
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
		choices := bind.Choices[R]{Title: titleColumn}
		if narrow := t.narrow; narrow != nil {
			if narrow.related != reflect.TypeFor[R]() {
				return selectSource{}, fmt.Errorf("the %s tree select's QueryFunc narrows a query of %s, but the relationship's records are %s", column.Column, narrow.related, reflect.TypeFor[R]())
			}
			choices.Narrow = func(ctx context.Context, query *model.Builder[R]) *model.Builder[R] {
				return narrow.narrow(ctx, query).(*model.Builder[R])
			}
		}
		records, err := bind.NewRecords(choices)
		if err != nil {
			return selectSource{}, err
		}
		options, err := treeOptions[R](titleColumn, parentColumn, t.ignoreRecord, choices.Narrow)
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
	t.node = func() (func(ctx context.Context, key any) (any, bool, error), error) {
		return bind.TreeNode[R](parentColumn)
	}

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

// QueryFunc narrows the records that the tree offers, and that a write may
// choose, to those of the query that narrow returns from the related
// model's query, within its resource's scope in the panel, for the user, as
// [Select.QueryFunc] does. A record whose parent the query leaves out leaves
// the tree with it.
func (t *TreeSelect) QueryFunc[R any, U any](narrow func(query *model.Builder[R], user *U) *model.Builder[R]) *TreeSelect {
	t.narrow = &narrowing{related: reflect.TypeFor[R](), user: reflect.TypeFor[U](), narrow: func(ctx context.Context, query any) any {
		user := auth.User[U](ctx)
		return query.(*model.Builder[R]).Scope(func(b *model.Builder[R]) *model.Builder[R] { return narrow(b, user) })
	}}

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
	var node func(ctx context.Context, key any) (any, bool, error)
	if t.ignoreRecord {
		if node, err = t.node(); err != nil {
			problems = append(problems, err)
		}
	}
	resolved, err := t.resolve(probe)
	if err != nil {
		problems = append(problems, err)
	}
	if err := errors.Join(problems...); err != nil {
		return schema.Component{}, nil, err
	}
	tree := &schema.TreeSelect{FieldBase: resolved.base, Relationship: *source.relationship}
	setFlags(map[**bool]bool{&tree.Expanded: t.expanded, &tree.Nullable: isNullable(column.Type)})
	input := resolved.input
	input.Related = source.related
	input.Exists = source.exists
	input.Options = source.options
	input.OptionLabels = source.labels
	input.Holds = source.holds
	input.TreeNode = node
	if t.narrow != nil {
		input.NarrowsFor = t.narrow.user
	}
	component, err := schema.ComponentOf(schema.BuiltinComponent{TreeSelect: tree})

	return component, []bind.Input{input}, err
}

// treeOptions returns how the options of a tree of R's records are found:
// each record shown by its titleColumn, under the record whose key its
// parentColumn holds, in the title's order, without the record that the
// query edits when ignoreRecord. An option under a record that the options
// leave out names it as its parent all the same, so that the renderer leaves
// it out too.
func treeOptions[R any](titleColumn, parentColumn string, ignoreRecord bool, narrow func(ctx context.Context, query *model.Builder[R]) *model.Builder[R]) (func(ctx context.Context, query bind.OptionsQuery) ([]schema.SelectOption, error), error) {
	t := reflect.TypeFor[R]()
	key, err := model.KeyField(t)
	if err != nil {
		return nil, err
	}
	routed := key.Index
	routeKey := ""
	if named, ok := any(new(R)).(interface{ RouteKeyName() string }); ok {
		routeKey = named.RouteKeyName()
	}
	var title, parent []int
	for _, field := range db.Fields(t) {
		switch field.Column {
		case titleColumn:
			title = field.Index
		case parentColumn:
			parent = field.Index
		}
		if routeKey != "" && field.Column == routeKey {
			routed = field.Index
		}
	}
	if title == nil || parent == nil {
		return nil, fmt.Errorf("%s has no %s and %s columns to show its records by and nest them under", t, titleColumn, parentColumn)
	}

	return func(ctx context.Context, query bind.OptionsQuery) ([]schema.SelectOption, error) {
		b := model.Query[R]()
		if base, ok := query.Base.(*model.Builder[R]); ok {
			b = base
		}
		if narrow != nil {
			b = narrow(ctx, b)
		}
		found, err := bind.OrderBy(ctx, b, titleColumn, false).Limit(treeOptionsLimit).Get(ctx)
		if err != nil {
			return nil, err
		}
		options := make([]schema.SelectOption, 0, len(found))
		for i := range found {
			record := reflect.ValueOf(&found[i]).Elem()
			if ignoreRecord && query.Record != "" && fmt.Sprint(record.FieldByIndex(routed).Interface()) == query.Record {
				continue
			}
			option := schema.SelectOption{
				Value: fmt.Sprint(record.FieldByIndex(key.Index).Interface()),
				Label: fmt.Sprint(record.FieldByIndex(title).Interface()),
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
