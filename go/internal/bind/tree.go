package bind

import (
	"context"
	"errors"
	"fmt"
	"reflect"
	"slices"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/internal/rows"
)

// As many records as a tree select offers.
const treeLimit = 1000

// Tree is how the records of a model stand under one another. It reads every
// record of the model, whatever a resource's scope, since a record outside
// the user's reach still sits in the tree, and it locks each row until the
// transaction that reads it ends, so that two saves that move records at once
// can't close a loop between them.
type Tree struct {
	// Key is the column that names a parent.
	Key Field
	// Parent is the column that holds the key of the record above.
	Parent Field
	// MaxDepth is the most levels, counted from 1 for the records without a
	// parent, or 0 for any number.
	MaxDepth int
	records  rows.Model
}

// NewTree returns the tree of m's records by their parentColumn, which holds
// the key of the record that each sits under.
func NewTree(m rows.Model, parentColumn string) (*Tree, error) {
	t := m.Type()
	key, err := model.KeyField(t)
	if err != nil {
		return nil, err
	}
	tree := &Tree{records: m}
	for _, field := range db.Fields(t) {
		if slices.Equal(field.Index, key.Index) {
			tree.Key = Field{Column: field.Column, Index: field.Index}
		}
		if field.Column == parentColumn {
			tree.Parent = Field{Column: field.Column, Index: field.Index}
		}
	}
	if tree.Key.Column == "" || tree.Parent.Column == "" {
		return nil, fmt.Errorf("%s has no %s column to read the record each of its records sits under from", t.Name(), parentColumn)
	}

	return tree, nil
}

// Within returns t with as many levels as listed, the tree that a table shows
// of the same records, or nil for none, lets its records have.
func (t *Tree) Within(listed *Tree) *Tree {
	tree := *t
	if listed != nil && listed.Parent.Column == t.Parent.Column {
		tree.MaxDepth = listed.MaxDepth
	}

	return &tree
}

// KeyOf returns the key that names record as a parent.
func (t *Tree) KeyOf(record any) any {
	return keyAt(record, t.Key.Index)
}

// ParentOf returns the key of the record that record sits under, or nil at
// the root.
func (t *Tree) ParentOf(record any) any {
	return keyAt(record, t.Parent.Index)
}

func keyAt(record any, index []int) any {
	value := reflect.ValueOf(record).Elem().FieldByIndex(index)
	if value.Kind() == reflect.Pointer {
		value = value.Elem()
	}
	if !value.IsValid() || value.IsZero() {
		return nil
	}

	return value.Interface()
}

// Takes reports whether the record of key, or one that isn't created yet for
// a nil key, may sit under parent: not under itself nor a record of its own,
// and with no level past MaxDepth.
func (t *Tree) Takes(ctx context.Context, key, parent any) (bool, error) {
	if key == nil && t.MaxDepth == 0 {
		return true, nil
	}
	above, err := t.above(ctx, parent)
	if err != nil || key != nil && slices.Contains(above, fmt.Sprint(key)) {
		return false, err
	}
	if t.MaxDepth == 0 {
		return true, nil
	}
	height, err := t.height(ctx, key)

	return err == nil && len(above)+height <= t.MaxDepth, err
}

// The keys of the record and of those that it sits under.
func (t *Tree) above(ctx context.Context, key any) ([]string, error) {
	var above []string
	for key != nil && len(above) < treeLimit && !slices.Contains(above, fmt.Sprint(key)) {
		above = append(above, fmt.Sprint(key))
		record, err := t.records.Query().Where(t.Key.Column, "=", key).LockForUpdate().First(ctx)
		if _, missing := errors.AsType[*db.NotFoundError](err); missing {
			break
		}
		if err != nil {
			return nil, err
		}
		key = t.ParentOf(record)
	}

	return above, nil
}

// How many levels start at the record, read no further than one past the most.
func (t *Tree) height(ctx context.Context, key any) (int, error) {
	height, level := 1, []any{key}
	for key != nil && height <= t.MaxDepth {
		under, err := t.records.Query().WhereIn(t.Parent.Column, level).LockForUpdate().Get(ctx)
		if err != nil {
			return 0, err
		}
		if len(under) == 0 {
			break
		}
		height++
		level = level[:0]
		for _, record := range under {
			level = append(level, t.KeyOf(record))
		}
	}

	return height, nil
}
