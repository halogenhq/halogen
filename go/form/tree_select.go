package form

import (
	"context"
	"errors"
	"fmt"
	"reflect"
	"slices"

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
	source       func(probe *bind.Probe, column bind.Field, ignoreRecord bool) (selectSource, error)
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
	t.source = func(probe *bind.Probe, column bind.Field, ignoreRecord bool) (selectSource, error) {
		found, err := probe.Relation(relation)
		if err != nil {
			return selectSource{}, err
		}
		if found.Kind != "belongs_to" || found.ForeignKey != column.Column {
			return selectSource{}, fmt.Errorf("the %s tree select writes a belongs_to relationship's foreign key, which %s's %s isn't", column.Column, probe.Model(), found.Name)
		}
		records, err := bind.NewRecords[R](titleColumn)
		if err != nil {
			return selectSource{}, err
		}
		options, err := treeOptions[R](titleColumn, parentColumn, ignoreRecord)
		if err != nil {
			return selectSource{}, err
		}
		relationship := &schema.Relationship{TitleAttribute: titleColumn, Preload: new(true)}
		if ignoreRecord {
			relationship.IgnoreRecord = new(true)
		}

		return selectSource{
			relationship: relationship,
			related:      reflect.TypeFor[R](),
			exists:       model.Exists[R](),
			options:      options,
			labels:       records.Labels,
		}, nil
	}
	t.node = func() (func(ctx context.Context, key any) (any, bool, error), error) {
		return bind.TreeNode[R](parentColumn)
	}

	return t
}

// IgnoreRecord leaves the record being edited out of the options, and
// refuses a save that puts it under itself or under a record below it, as
// a section can't sit inside itself.
func (t *TreeSelect) IgnoreRecord() *TreeSelect {
	t.ignoreRecord = true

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
	source, err := t.source(probe, column, t.ignoreRecord)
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
	input.TreeNode = node
	component, err := schema.ComponentOf(schema.BuiltinComponent{TreeSelect: tree})

	return component, []bind.Input{input}, err
}

// treeOptions returns how the options of a tree of R's records are found:
// each record shown by its titleColumn, under the record whose key its
// parentColumn holds, in the title's order, without the record being
// edited when ignoreRecord.
func treeOptions[R any](titleColumn, parentColumn string, ignoreRecord bool) (func(ctx context.Context, query bind.OptionsQuery) ([]schema.SelectOption, error), error) {
	t := reflect.TypeFor[R]()
	key, err := model.KeyField(t)
	if err != nil {
		return nil, err
	}
	var title, parent []int
	for _, field := range db.Fields(t) {
		switch field.Column {
		case titleColumn:
			title = field.Index
		case parentColumn:
			parent = field.Index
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
		found, err := bind.OrderBy(ctx, b, titleColumn, false).Limit(treeOptionsLimit).Get(ctx)
		if err != nil {
			return nil, err
		}
		if ignoreRecord && query.Record != "" {
			found = slices.DeleteFunc(found, func(record R) bool {
				key, err := model.RouteKey(&record, "")
				return err == nil && fmt.Sprint(key) == query.Record
			})
		}
		options := make([]schema.SelectOption, len(found))
		keys := make([]string, len(found))
		for i := range found {
			record := reflect.ValueOf(&found[i]).Elem()
			keys[i] = fmt.Sprint(record.FieldByIndex(key.Index).Interface())
			options[i] = schema.SelectOption{Value: keys[i], Label: fmt.Sprint(record.FieldByIndex(title).Interface())}
		}
		for i := range found {
			above := reflect.ValueOf(&found[i]).Elem().FieldByIndex(parent)
			if above.Kind() == reflect.Pointer {
				if above.IsNil() {
					continue
				}
				above = above.Elem()
			}
			// A parent out of the options, or the record itself, leaves it at the root.
			if text := fmt.Sprint(above.Interface()); text != keys[i] && slices.Contains(keys, text) {
				options[i].Parent = new(text)
			}
		}
		return options, nil
	}, nil
}
