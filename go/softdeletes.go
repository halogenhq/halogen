package halogen

import (
	"context"
	"errors"
	"reflect"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/event"
	"go.laravel.com/model"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/upload"
	"halogenhq.dev/halogen/schema"
)

type trash[M any] struct {
	field  func(*M) **time.Time
	column string
	index  []int
	filter string
}

// SoftDeletes names the nullable deletion timestamp and keeps deleted records for recovery.
func (r *Resource[M, U]) SoftDeletes(field func(*M) **time.Time) *Resource[M, U] {
	r.trash.field = field
	return r
}

func (r *Resource[M, U]) bootTrash(probe *bind.Probe, p *M) []error {
	var problems []error
	if r.hasSoftDeletes() {
		field, err := probe.Resolve(r.trash.field(p))
		if err != nil {
			problems = append(problems, err)
		} else {
			r.trash.column, r.trash.index = field.Column, field.Index
		}
		if r.policy.Restore == nil || r.policy.ForceDelete == nil {
			problems = append(problems, errors.New("SoftDeletes needs both Restore and ForceDelete on its policy"))
		}
		if r.nested != nil {
			problems = append(problems, errors.New("a nested resource cannot use SoftDeletes"))
		}
	}
	for _, filter := range r.list.Schema.Filters {
		if filter.Component == "TrashedFilter" {
			if !r.hasSoftDeletes() {
				problems = append(problems, errors.New("TrashedFilter needs SoftDeletes on its resource"))
			}
			r.trash.filter = filter.Name
		}
	}
	for place := range places {
		for _, a := range bind.Actions(r.actions.bound[place]) {
			switch a.Builtin {
			case bind.BuiltinDelete:
				if r.hasSoftDeletes() {
					a.Schema.RequiresConfirmation = false
					a.Schema.ModalWidth = ""
				}
			case bind.BuiltinRestore, bind.BuiltinForceDelete:
				if !r.hasSoftDeletes() {
					problems = append(problems, errors.New(a.Schema.Name+" needs SoftDeletes on its resource"))
				}
			}
		}
	}
	return problems
}

// hasSoftDeletes reports whether a delete moves a record to the trash.
func (r *Resource[M, U]) hasSoftDeletes() bool { return r.trash.field != nil }

// isTrashed reports whether the record has a deletion timestamp.
func (r *Resource[M, U]) isTrashed(record any) bool {
	return r.hasSoftDeletes() && !reflect.ValueOf(record.(*M)).Elem().FieldByIndex(r.trash.index).IsNil()
}

func (r *Resource[M, U]) untrashed(q *model.Builder[M]) *model.Builder[M] {
	if r.hasSoftDeletes() {
		return q.WhereNull(r.trash.column)
	}
	return q
}

func (r *Resource[M, U]) trashScope(ctx context.Context, query schema.TableQuery) *model.Builder[M] {
	q := r.includingTrash(ctx)
	if r.trash.filter != "" {
		switch query.Filters[r.trash.filter].Value {
		case "1", "true":
			return q
		case "0", "false":
			return q.WhereNotNull(r.trash.column)
		}
	}
	return r.untrashed(q)
}

func (r *Resource[M, U]) deleteRecord(ctx context.Context, record *M) error {
	if r.records != nil {
		return r.deleteStored(ctx, record)
	}
	if !r.hasSoftDeletes() {
		return model.Delete(ctx, record)
	}
	if r.isTrashed(record) {
		return auth.Allow(false)
	}
	return model.Update(ctx, record, db.Values{r.trash.column: date.Now(ctx).UTC().Truncate(db.From(ctx).TimePrecision())})
}

// authorizeRestore checks the record's trash state and its recovery policy.
func (r *Resource[M, U]) authorizeRestore(ctx context.Context, record any) error {
	if !r.isTrashed(record) {
		return auth.Allow(false)
	}
	return auth.Authorize(ctx, granted(ctx, r.ability("restore", true), r.policy.Restore(record.(*M))))
}

// authorizeForceDelete checks the record's trash state and its erasure policy.
func (r *Resource[M, U]) authorizeForceDelete(ctx context.Context, record any) error {
	if !r.isTrashed(record) {
		return auth.Allow(false)
	}
	return auth.Authorize(ctx, granted(ctx, r.ability("force_delete", true), r.policy.ForceDelete(record.(*M))))
}

// restore clears the deletion timestamp and reports the update.
func (r *Resource[M, U]) restore(ctx context.Context, record any) error {
	if err := r.authorizeRestore(ctx, record); err != nil {
		return err
	}
	key, err := r.recordKeyOf(record)
	if err != nil {
		return err
	}
	if err = model.Update(ctx, record.(*M), db.Values{r.trash.column: nil}); err != nil {
		return err
	}
	return event.Dispatch(ctx, RecordUpdated{Panel: panelOf(ctx), Resource: r.labels.Slug, Key: key, Actor: auth.ID(ctx)})
}

// forceDelete permanently deletes a trashed record.
func (r *Resource[M, U]) forceDelete(ctx context.Context, record any) error {
	if err := r.authorizeForceDelete(ctx, record); err != nil {
		return err
	}
	key, err := r.recordKeyOf(record)
	if err != nil {
		return err
	}
	if err = model.Delete(ctx, record.(*M)); err != nil {
		return err
	}
	return r.dispatchDeleted(ctx, record.(*M), key)
}

func (pg *resourcePages[U]) recoverRecord(r *web.Request, a *bind.Action, record any) *web.Response {
	err := upload.InWriteTransaction(r, func(ctx context.Context) error {
		current, err := pg.resource.(recordLocks).lockRecord(ctx, record)
		if err != nil {
			return err
		}
		return pg.runRecovery(ctx, a, current, "")
	})
	if err != nil {
		return web.Fail(err)
	}
	if a.Builtin == bind.BuiltinForceDelete {
		NewNotification(pg.panel.trans(r, "resources.force_deleted", nil)).Status(schema.StatusSuccess).send(r)
		return pg.redirect(r, "index", "")
	}
	NewNotification(pg.panel.trans(r, "resources.restored", nil)).Status(schema.StatusSuccess).send(r)
	return web.Back()
}

func (pg *resourcePages[U]) runRecovery(ctx context.Context, a *bind.Action, record any, batch string) error {
	before := snapshotOf(pg.resource, record)
	var err error
	if a.Builtin == bind.BuiltinRestore {
		err = pg.resource.restore(ctx, record)
	} else {
		err = pg.resource.forceDelete(ctx, record)
	}
	if err != nil {
		return err
	}
	return before.dispatch(ctx, record, pg.resource.Labels().Slug, "", a.Schema.Name, batch)
}

func (pg *resourcePages[U]) lockForRun(a *bind.Action) bool {
	return a.Undoable || requiresVersion(a) || pg.resource != nil && pg.resource.hasSoftDeletes() && (a.Builtin == bind.BuiltinDelete || a.Builtin == bind.BuiltinRestore || a.Builtin == bind.BuiltinForceDelete)
}

func (pg *resourcePages[U]) deleteLocked(r *web.Request, writes anyResource, record any) error {
	if !pg.resource.hasSoftDeletes() {
		return pg.transaction(r, func(r *web.Request) error { return pg.deleteWithEvent(r, writes, record, "delete", "") })
	}
	return upload.InWriteTransaction(r, func(ctx context.Context) error {
		current, err := pg.resource.(recordLocks).lockRecord(ctx, record)
		if err != nil {
			return err
		}
		if err := pg.resource.authorize(ctx, schema.RecordAbilityDelete, current); err != nil {
			return err
		}
		return pg.deleteWithEvent(ctx, writes, current, "delete", "")
	})
}
