package halogen

import (
	"context"
	"encoding/json/v2"
	"fmt"
	"net/http"
	"reflect"

	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/event"
	"go.laravel.com/model"
	"go.laravel.com/validation/rule"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/upload"
	"halogenhq.dev/halogen/schema"
)

// reorderHooks are the hooks that run around a reorder, over the records
// in their new order.
type reorderHooks[M any] struct {
	before func(ctx context.Context, records []*M) error
	after  func(ctx context.Context, records []*M) error
}

// BeforeReorder sets the hook that runs before a reorder writes any
// position, with every record of the scope in its new order, once the keys
// name them all, inside the reorder's transaction. An error halts the
// reorder, and nothing is written.
func (r *Resource[M, U]) BeforeReorder(hook func(ctx context.Context, records []*M) error) *Resource[M, U] {
	r.reorderHooks.before = hook

	return r
}

// AfterReorder sets the hook that runs once a reorder wrote every position
// and dispatched each change, with the records in their new order, inside
// the reorder's transaction. An error rolls the reorder back.
func (r *Resource[M, U]) AfterReorder(hook func(ctx context.Context, records []*M) error) *Resource[M, U] {
	r.reorderHooks.after = hook

	return r
}

// reorderer is a resource whose list the user puts in order.
type reorderer interface {
	reorder(r *web.Request) (changed bool, err error)
}

// reorder puts the records of the scope in the order of the request's
// keys, the route keys of every one of them, writing each record's position
// in the table's order column within one transaction, between its
// BeforeReorder and AfterReorder. It reports whether the scope holds other
// records than the keys, as when one was added since the list loaded, and
// writes nothing then. A key that names no record of the scope is a 404,
// and a user whose table is read-only gets a 403.
func (r *Resource[M, U]) reorder(req *web.Request) (bool, error) {
	if err := authorizeWith(req, grantedWith(req, r.ability("reorder", false), r.policy.Reorder)); err != nil {
		return false, err
	}
	readOnly, err := r.isTableReadOnly(req)
	if err != nil {
		return false, err
	}
	if readOnly {
		return false, web.Errorf(http.StatusForbidden, "Forbidden")
	}
	order := r.list.Reorder
	if order == nil {
		return false, auth.DenyAsNotFound()
	}
	var input struct {
		Keys []string `json:"keys"`
	}
	limit := r.list.Schema.MaxSelectableRecords
	if err := req.ValidateInto(&input, rule.Field(&input.Keys, rule.Required, rule.Max(limit), rule.Each(rule.Distinct))); err != nil {
		return false, err
	}
	keys := input.Keys
	changed := false
	err = upload.InWriteTransaction(req, func(ctx context.Context) error {
		found, err := r.scoped(ctx).WhereIn(r.routeKey, keys).LockForUpdate().Get(ctx)
		if err != nil {
			return err
		}
		// A key outside the scope reads as a key that no record has.
		if len(found) != len(keys) {
			return auth.DenyAsNotFound()
		}
		// Every record of the scope takes a place, so that no two share one.
		count, err := r.scoped(ctx).Count(ctx)
		if err != nil {
			return err
		}
		if count != len(keys) {
			changed = true
			return nil
		}
		byKey := make(map[string]*M, len(found))
		for i := range found {
			key, err := r.routeKeyOf(&found[i])
			if err != nil {
				return err
			}
			byKey[key] = &found[i]
		}
		ordered := make([]*M, len(keys))
		for index, key := range keys {
			record, ok := byKey[key]
			if !ok {
				return auth.DenyAsNotFound()
			}
			ordered[index] = record
		}
		if before := r.reorderHooks.before; before != nil {
			if err := before(ctx, ordered); err != nil {
				return err
			}
		}
		for index, record := range ordered {
			if err := r.place(ctx, record, order.Position(index, len(keys))); err != nil {
				return err
			}
		}
		if after := r.reorderHooks.after; after != nil {
			return after(ctx, ordered)
		}
		return nil
	})

	return changed, err
}

// place writes position to record's order column when it holds another,
// with no model hooks, as the order is the list's and not an edit of the
// record, and dispatches the change as a RecordUpdated.
func (r *Resource[M, U]) place(ctx context.Context, record *M, position int64) error {
	order := r.list.Reorder
	current := reflect.ValueOf(record).Elem().FieldByIndex(order.Index)
	if current.CanInt() && current.Int() == position || current.CanUint() && current.Uint() == uint64(position) {
		return nil
	}
	key, err := r.recordKeyOf(record)
	if err != nil {
		return err
	}
	if _, err := model.Query[M]().Where(r.keyColumn, "=", key).Update(ctx, db.Values{order.Column: position}); err != nil {
		return err
	}
	old, err := json.Marshal(current.Interface())
	if err != nil {
		return err
	}
	placed, err := json.Marshal(position)
	if err != nil {
		return err
	}

	return event.Dispatch(ctx, RecordUpdated{
		Panel: panelOf(ctx), Resource: r.labels.Slug, Key: key, Actor: auth.ID(ctx),
		Changes: []FieldChange{{Field: order.Column, Old: old, New: placed}},
	})
}

// reorderings puts the records of a reorderable list in order:
// POST {resource}/reorderings with {"keys"}, the route keys of every record
// that the user's scope holds, in the order that the list shows them.
//
// It goes back without a toast, as the list already shows the order. When
// the keys aren't every record of the scope, it writes nothing and goes back
// with a toast that tells the list changed, over the list's fresh rows. The
// policy's Reorder is a 403, a key that names no record of the scope a 404,
// and keys that are none, repeat one or outnumber a selection a 422.
func (pg *resourcePages[U]) reorderings(r *web.Request) *web.Response {
	resource, ok := pg.resource.(reorderer)
	if !ok {
		return web.Abort(http.StatusNotFound)
	}
	changed, err := resource.reorder(r)
	if err != nil {
		return web.Fail(err)
	}
	if changed {
		if err := NewNotification(pg.panel.trans(r, "table.reorder.changed", nil)).Status(schema.StatusDanger).Send(r); err != nil {
			return web.Fail(fmt.Errorf("halogen: the reorder's toast: %w", err))
		}
	}

	return web.Back()
}
