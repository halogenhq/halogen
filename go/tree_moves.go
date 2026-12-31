package halogen

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"fmt"
	"net/http"
	"reflect"
	"slices"

	"go.laravel.com/db"
	"go.laravel.com/validation/rule"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/internal/validate"
	"halogenhq.dev/halogen/schema"
)

// The tree that the list shows, or nil for a list of rows or for no resource.
func (r *resource) tree() *bind.Tree {
	if r == nil {
		return nil
	}

	return r.resolved.list.Tree
}

// recordParents is what each of records, which are the whole list, stands under.
func (r *resource) recordParents(tree *bind.Tree, records []any) (schema.RecordParents, error) {
	keys := make(map[string]string, len(records))
	for _, record := range records {
		key, err := r.routeKeyOf(record)
		if err != nil {
			return nil, err
		}
		keys[fmt.Sprint(tree.KeyOf(record))] = key
	}
	parents := schema.RecordParents{}
	for _, record := range records {
		above := tree.ParentOf(record)
		if above == nil {
			continue
		}
		var parent *string
		if key, ok := keys[fmt.Sprint(above)]; ok {
			parent = &key
		}
		parents[keys[fmt.Sprint(tree.KeyOf(record))]] = parent
	}

	return parents, nil
}

// movesInTree reports whether the user may drag the records of the list's tree.
func (r *resource) movesInTree(ctx context.Context) (bool, error) {
	seen, err := r.tableFor(ctx)
	if err != nil || seen.readOnly || seen.list.Tree == nil || seen.list.Reorder == nil {
		return false, err
	}
	unordered, err := r.isUnordered(ctx)

	return !unordered, err
}

type treeMove struct {
	Key    string  `json:"key"`
	Parent *string `json:"parent"`
	Before *string `json:"before"`
}

// move puts one record of the tree under another, or under none, before one of those there or after them all. It writes
// nothing when the list holds others than the browser saw, or when the tree has no such place.
func (r *resource) move(req *web.Request, trace trace, tree *bind.Tree) (bool, error) {
	var input treeMove
	if err := req.ValidateInto(&input, validate.Worded(rule.Field(&input.Key, rule.Required), rule.Field(&input.Parent, rule.Present), rule.Field(&input.Before, rule.Present))...); err != nil {
		return false, err
	}
	// The validator takes no JSON as it is, which a version, a text or a number, is read from.
	sent, err := validate.Values(req)
	if err != nil {
		return false, err
	}
	version, _, err := versionIn(sent)
	if err != nil {
		return false, err
	}
	changed := false
	err = db.TransactionWithAttempts(req, 3, func(ctx context.Context) error {
		changed = false
		record, err := r.lockedPlace(ctx, input.Key)
		if err != nil {
			return err
		}
		var parent, next any
		if input.Parent != nil {
			if parent, err = r.lockedPlace(ctx, *input.Parent); err != nil {
				return err
			}
		}
		if input.Before != nil {
			if next, err = r.lockedPlace(ctx, *input.Before); err != nil {
				return err
			}
		}
		beside, at, err := r.siblings(ctx, trace, tree, record, parent, next)
		if err != nil {
			return err
		}
		if at < 0 {
			changed = true
			return nil
		}
		moved, err := r.moveUnder(req.WithContext(ctx), trace, tree, record, parent, version)
		if err != nil {
			return err
		}
		if !moved {
			changed = true
			return nil
		}

		return r.arrange(ctx, trace, slices.Insert(beside, at, record), record)
	})

	return changed, err
}

// A key outside the list's scope reads as a key that no record has.
func (r *resource) lockedPlace(ctx context.Context, key string) (any, error) {
	return r.scoped(ctx).LockForUpdate().FromRouteBy(ctx, key, r.resolved.routeKey)
}

// siblings locks the records under parent besides record, in their order, and finds the place before next there, or after
// them all for a nil next: -1 when next isn't one of them, or when they are more than the list shows as a tree.
func (r *resource) siblings(ctx context.Context, trace trace, tree *bind.Tree, record, parent, next any) ([]any, int, error) {
	ctx, span := trace.span(ctx, "query")
	defer span.End()
	var above any
	if parent != nil {
		above = tree.KeyOf(parent)
	}
	query := r.beside(ctx, above)
	order := r.resolved.list.Reorder
	direction := db.Asc
	if order.Descending {
		direction = db.Desc
	}
	most := int(r.resolved.list.Schema.MaxSelectableRecords)
	found, err := query.Reorder().OrderByDirection(order.Column, direction).OrderByDirection(r.resolved.keyColumn, direction).Limit(most + 1).LockForUpdate().Get(ctx)
	if err != nil {
		return nil, 0, err
	}
	moved := tree.KeyOf(record)
	beside := slices.DeleteFunc(found, func(one any) bool { return tree.KeyOf(one) == moved })
	if len(beside) >= most {
		return nil, -1, nil
	}
	if next == nil {
		return beside, len(beside), nil
	}
	before := tree.KeyOf(next)

	return beside, slices.IndexFunc(beside, func(one any) bool { return tree.KeyOf(one) == before }), nil
}

// beside returns the records of the list or, in a tree, those under the parent of the key above, or of nil at its root.
func (r *resource) beside(ctx context.Context, above any) rows.Rows {
	query, tree := r.scoped(ctx), r.resolved.list.Tree
	switch {
	case tree == nil:
		return query
	case above == nil:
		return query.WhereNull(tree.Parent.Column)
	}

	return query.Where(tree.Parent.Column, "=", above)
}

// placeLast gives a record to create the last place of the list whose order the user sets, unless the host sets another.
func (r *resource) placeLast(ctx context.Context, record any, written written) error {
	order := r.resolved.list.Reorder
	if order == nil || written.writes(order.Column) {
		return nil
	}
	position := reflect.ValueOf(record).Elem().FieldByIndex(order.Index)
	if !position.IsZero() {
		return nil
	}
	var above any
	if tree := r.resolved.list.Tree; tree != nil {
		above = tree.ParentOf(record)
	}
	place, err := r.lastPlace(ctx, above)
	if err != nil {
		return err
	}
	position.Set(place)

	return nil
}

// lastPlace returns the position after every record beside. The last of a list that counts down has the lowest, and the
// others go up where that would be less than 1.
func (r *resource) lastPlace(ctx context.Context, above any) (reflect.Value, error) {
	order := r.resolved.list.Reorder
	direction, next := db.Desc, 1
	if order.Descending {
		direction, next = db.Asc, -1
	}
	place := 1
	found, err := r.beside(ctx, above).WhereNotNull(order.Column).Reorder().OrderByDirection(order.Column, direction).Limit(1).Get(ctx)
	if err != nil {
		return reflect.Value{}, err
	}
	if len(found) > 0 {
		last := reflect.Indirect(reflect.ValueOf(found[0]).Elem().FieldByIndex(order.Index))
		place = int(last.Convert(reflect.TypeFor[int64]()).Int()) + next
	}
	if place < 1 {
		up := db.Raw(fmt.Sprintf("%s + %d", db.From(ctx).Dialect().Quote(order.Column), 1-place))
		if _, err := r.beside(ctx, above).Reorder().Update(ctx, db.Values{order.Column: up}); err != nil {
			return reflect.Value{}, err
		}
		place = 1
	}
	position, fits := positionOf(reflect.TypeOf(r.model.New()).Elem().FieldByIndex(order.Index).Type, place)
	if !fits {
		return reflect.Value{}, web.Errorf(http.StatusConflict, "The position %d doesn't fit the `%s` column.", place, order.Column)
	}

	return position, nil
}

// moveUnder writes record's parent as a cell of the list writes, through the form's field and with the policy's Update, or
// reports false for a parent that the tree doesn't take.
func (r *resource) moveUnder(req *web.Request, trace trace, tree *bind.Tree, record, parent any, version string) (bool, error) {
	var above any
	if parent != nil {
		above = tree.KeyOf(parent)
	}
	if tree.ParentOf(record) == above {
		return true, nil
	}
	if above != nil {
		if takes, err := tree.Takes(req, tree.KeyOf(record), above); err != nil || !takes {
			return false, err
		}
	}
	if err := trace.authorize(req, func(req *web.Request) error { return r.authorize(req, schema.RecordAbilityUpdate, record) }); err != nil {
		return false, err
	}
	access, err := bind.ResolveAccess(req, r.formInputs())
	if err != nil {
		return false, err
	}
	if access.IsLocked(tree.Parent.Column) {
		return false, web.Errorf(http.StatusForbidden, "Forbidden")
	}
	value, err := json.Marshal(above)
	if err != nil {
		return false, err
	}

	return true, r.update(req, record, write{kind: writeCell, values: map[string]jsontext.Value{tree.Parent.Column: value}, version: version})
}
