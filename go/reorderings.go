package halogen

import (
	"context"
	"encoding/json/v2"
	"errors"
	"fmt"
	"net/http"
	"reflect"

	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/str"
	"go.laravel.com/validation/rule"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/validate"
	"halogenhq.dev/halogen/schema"
)

// The event of the entries that a reorder leaves, which share its batch.
const reorderEvent = "reorder"

type reorderHooks struct {
	before func(ctx context.Context, records []any) error
	after  func(ctx context.Context, records []any) error
}

// BeforeReorder sets the hook that runs before a reorder writes any
// position, with every record of the scope in its new order, or in a
// [table.Table.Tree] those under the one parent, inside the reorder's
// transaction. An error halts the reorder, and nothing is written.
func (r *Resource[M, U]) BeforeReorder(hook func(ctx context.Context, records []*M) error) *Resource[M, U] {
	r.engine.lifecycle.reorderHooks.before = listHookOver(hook)

	return r
}

// AfterReorder sets the hook that runs once a reorder wrote every position
// and dispatched each change, with the records in their new order and
// their saved positions, inside the reorder's transaction. An error rolls
// the reorder back.
func (r *Resource[M, U]) AfterReorder(hook func(ctx context.Context, records []*M) error) *Resource[M, U] {
	r.engine.lifecycle.reorderHooks.after = listHookOver(hook)

	return r
}

// It writes nothing when the scope holds other records than the browser saw, as when one was added since the list loaded.
func (r *resource) reorder(req *web.Request) (bool, error) {
	trace := newTrace(r, "reorder")
	if err := trace.authorize(req, func(req *web.Request) error { return r.asks(req, "reorder", r.policy.reorder, nil) }); err != nil {
		return false, err
	}
	seen, err := r.tableFor(req)
	if err != nil {
		return false, err
	}
	if seen.readOnly {
		return false, web.Errorf(http.StatusForbidden, "Forbidden")
	}
	if seen.list.Reorder == nil {
		return false, auth.DenyAsNotFound()
	}
	if tree := seen.list.Tree; tree != nil {
		return r.move(req, trace, tree)
	}
	var input struct {
		Keys []string `json:"keys"`
	}
	limit := r.resolved.list.Schema.MaxSelectableRecords
	if err := req.ValidateInto(&input, validate.Worded(rule.Field(&input.Keys, rule.Required, rule.Max(limit), rule.Each(rule.Distinct)))...); err != nil {
		return false, err
	}
	keys := input.Keys
	changed := false
	err = db.Transaction(req, func(ctx context.Context) error {
		found, count, err := r.reordered(ctx, trace, keys)
		if err != nil {
			return err
		}
		// A key outside the scope reads as a key that no record has.
		if len(found) != len(keys) {
			return auth.DenyAsNotFound()
		}
		// Every record of the scope takes a place, so that no two share one.
		if count != len(keys) {
			changed = true
			return nil
		}
		byKey := make(map[string]any, len(found))
		for _, record := range found {
			key, err := r.routeKeyOf(record)
			if err != nil {
				return err
			}
			byKey[key] = record
		}
		ordered := make([]any, len(keys))
		for index, key := range keys {
			record, ok := byKey[key]
			if !ok {
				return auth.DenyAsNotFound()
			}
			ordered[index] = record
		}

		return r.arrange(ctx, trace, ordered)
	})

	return changed, err
}

// arrange writes the positions of records, the locked rows in their new order, between the reorder's hooks.
func (r *resource) arrange(ctx context.Context, trace trace, records []any) error {
	if before := r.lifecycle.reorderHooks.before; before != nil {
		if err := before(ctx, records); err != nil {
			return err
		}
	}
	placing := loggedAs(ctx, reorderEvent, str.ULID())
	for index, record := range records {
		if err := r.place(placing, trace, record, r.resolved.list.Reorder.Position(index, len(records))); err != nil {
			return err
		}
	}
	if after := r.lifecycle.reorderHooks.after; after != nil {
		return after(ctx, records)
	}

	return nil
}

// reordered locks the records of keys and counts those of the scope.
func (r *resource) reordered(ctx context.Context, trace trace, keys []string) ([]any, int, error) {
	ctx, span := trace.span(ctx, "query")
	defer span.End()
	found, err := r.scoped(ctx).WhereIn(r.resolved.routeKey, keys).LockForUpdate().Get(ctx)
	if err != nil {
		return nil, 0, err
	}
	count, err := r.scoped(ctx).Count(ctx)

	return found, count, err
}

// No model hooks run, as the order is the list's and not an edit of the record.
func (r *resource) place(ctx context.Context, trace trace, record any, position int64) error {
	order := r.resolved.list.Reorder
	current := reflect.ValueOf(record).Elem().FieldByIndex(order.Index)
	held := current
	if held.Kind() == reflect.Pointer && !held.IsNil() {
		held = held.Elem()
	}
	if held.CanInt() && held.Int() == position || held.CanUint() && held.Uint() == uint64(position) {
		return nil
	}
	key, err := r.recordKeyOf(record)
	if err != nil {
		return err
	}
	writing, span := trace.span(ctx, "write")
	_, err = r.model.Query().Where(r.resolved.keyColumn, "=", key).Update(writing, db.Values{order.Column: position})
	span.End()
	if err != nil {
		return err
	}
	old, err := json.Marshal(current.Interface())
	if err != nil {
		return err
	}
	if err := setField(current, position); err != nil {
		return err
	}
	placed, err := json.Marshal(position)
	if err != nil {
		return err
	}
	title, err := r.reportedTitle(ctx, record)
	if err != nil {
		return err
	}

	return dispatchWrite(r.logged(ctx), RecordUpdated{
		Panel: panelOf(ctx), Resource: r.labels.Slug, Key: key, Title: title, Actor: auth.ID(ctx),
		Changes: []FieldChange{{Field: order.Column, Old: old, New: placed}},
	})
}

func (pg *resourcePages) reorderings(r *web.Request) *web.Response {
	ctx, tell := gather(r)
	defer tell()
	changed, err := pg.resource.reorder(r.WithContext(ctx))
	told := pg.panel.trans(r, "table.reorder.changed", nil)
	if _, conflict := errors.AsType[*conflictError](err); conflict {
		changed, told = true, pg.panel.trans(r, "actions.changed_since_opened", map[string]string{"label": pg.resource.Labels().In(r).ModelLabel})
	} else if err != nil {
		return web.Fail(err)
	}
	if changed {
		if err := NewNotification(told).Status(schema.StatusDanger).Send(r); err != nil {
			return web.Fail(fmt.Errorf("halogen: the reorder's toast: %w", err))
		}
	}

	return web.Back()
}
