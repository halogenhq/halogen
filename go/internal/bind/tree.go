package bind

import (
	"context"
	"errors"
	"fmt"
	"reflect"
	"slices"

	"go.laravel.com/db"
	"go.laravel.com/model"
)

// TreeNode returns how a tree of R's records reads one of them by its key:
// the key of the record that it sits under, which its parentColumn holds,
// nil at the root, and false when no record has the key. It reads every
// record of R, whatever a resource's scope, since a record outside the
// user's reach still sits in the tree, and it locks the row until the
// transaction that reads it ends, so that no other save moves the record
// while a save checks the tree.
func TreeNode[R any](parentColumn string) (func(ctx context.Context, key any) (any, bool, error), error) {
	t := reflect.TypeFor[R]()
	key, err := model.KeyField(t)
	if err != nil {
		return nil, err
	}
	var keyColumn string
	var parent []int
	for _, field := range db.Fields(t) {
		if slices.Equal(field.Index, key.Index) {
			keyColumn = field.Column
		}
		if field.Column == parentColumn {
			parent = field.Index
		}
	}
	if keyColumn == "" || parent == nil {
		return nil, fmt.Errorf("%s has no %s column to read the record each of its records sits under from", t.Name(), parentColumn)
	}

	return func(ctx context.Context, key any) (any, bool, error) {
		record, err := model.Query[R]().Where(keyColumn, "=", key).LockForUpdate().First(ctx)
		if _, missing := errors.AsType[*db.NotFoundError](err); missing {
			return nil, false, nil
		}
		if err != nil {
			return nil, false, err
		}
		above := reflect.ValueOf(&record).Elem().FieldByIndex(parent)
		if above.Kind() == reflect.Pointer {
			if above.IsNil() {
				return nil, true, nil
			}
			above = above.Elem()
		}

		return above.Interface(), true, nil
	}, nil
}
