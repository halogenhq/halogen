package halogen

import (
	"context"
	"errors"
	"reflect"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/schema"
)

type trash struct {
	field  func(probe *bind.Probe) (bind.Field, error)
	column string
	index  []int
	filter string
}

// SoftDeletes names the nullable deletion timestamp and keeps deleted records for recovery.
func (r *Resource[M, U]) SoftDeletes(field func(*M) **time.Time) *Resource[M, U] {
	r.engine.trash.field = resolvedOver(func(probe *bind.Probe, p *M) (bind.Field, error) { return probe.Resolve(field(p)) })
	return r
}

func (r *resource) bootTrash(probe *bind.Probe) []error {
	var problems []error
	if r.hasSoftDeletes() {
		field, err := r.trash.field(probe)
		if err != nil {
			problems = append(problems, err)
		} else {
			r.trash.column, r.trash.index = field.Column, field.Index
		}
		if r.policy.restore == nil || r.policy.forceDelete == nil {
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

func (r *resource) hasSoftDeletes() bool { return r.trash.field != nil }

func (r *resource) isTrashed(record any) bool {
	return r.hasSoftDeletes() && !reflect.ValueOf(record).Elem().FieldByIndex(r.trash.index).IsNil()
}

func (r *resource) untrashed(q rows.Rows) rows.Rows {
	if r.hasSoftDeletes() {
		return q.WhereNull(r.trash.column)
	}
	return q
}

func (r *resource) trashScope(ctx context.Context, query schema.TableQuery) rows.Rows {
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

// The records that the list starts from. A lens narrows them once more, while a record's own pages and runs keep the
// resource's scope.
func (r *resource) listScope(ctx context.Context, query schema.TableQuery) rows.Rows {
	scoped := r.trashScope(ctx, query)
	if r.lens == nil || r.lens.query == nil {
		return scoped
	}

	return r.lens.query(ctx, scoped)
}

func (r *resource) deleteRecord(ctx context.Context, record any) error {
	if r.records != nil {
		return r.deleteStored(ctx, record)
	}
	if r.isTrashed(record) {
		return auth.Allow(false)
	}
	if r.replacedDelete != nil {
		return r.replacedDelete(ctx, record)
	}

	return r.deleteModel(ctx, record)
}

func (r *resource) deleteModel(ctx context.Context, record any) error {
	if !r.hasSoftDeletes() {
		return r.model.Delete(ctx, record)
	}
	return r.model.Update(ctx, record, db.Values{r.trash.column: date.Now(ctx).UTC().Truncate(db.From(ctx).TimePrecision())})
}

func (r *resource) authorizeRestore(ctx context.Context, record any) error {
	if !r.isTrashed(record) {
		return auth.Allow(false)
	}
	return r.asks(ctx, "restore", r.policy.restore, record)
}

func (r *resource) authorizeForceDelete(ctx context.Context, record any) error {
	if !r.isTrashed(record) {
		return auth.Allow(false)
	}
	return r.asks(ctx, "force_delete", r.policy.forceDelete, record)
}

func (r *resource) restore(ctx context.Context, record any) error {
	if err := r.authorizeRestore(ctx, record); err != nil {
		return err
	}
	key, err := r.recordKeyOf(record)
	if err != nil {
		return err
	}
	if err = r.model.Update(ctx, record, db.Values{r.trash.column: nil}); err != nil {
		return err
	}
	return dispatchWrite(ctx, RecordUpdated{Panel: panelOf(ctx), Resource: r.labels.Slug, Key: key, Actor: auth.ID(ctx)})
}

func (r *resource) forceDelete(ctx context.Context, record any) error {
	if err := r.authorizeForceDelete(ctx, record); err != nil {
		return err
	}
	key, err := r.recordKeyOf(record)
	if err != nil {
		return err
	}
	if err = r.model.Delete(ctx, record); err != nil {
		return err
	}
	return r.dispatchDeleted(ctx, record, key)
}

func (pg *resourcePages) recoverRecord(r *web.Request, a *bind.Action, record any) *web.Response {
	err := db.Transaction(r, func(ctx context.Context) error {
		current, err := pg.resource.lockRecord(ctx, record)
		if err != nil {
			return err
		}
		return pg.runRecovery(ctx, a, current, "")
	})
	if err != nil {
		return pg.actionFailed(r, err)
	}
	if a.Builtin == bind.BuiltinForceDelete {
		NewNotification(pg.panel.trans(r, "resources.force_deleted", nil)).Status(schema.StatusSuccess).send(r)
		return pg.leaveRecord(r)
	}
	NewNotification(pg.panel.trans(r, "resources.restored", nil)).Status(schema.StatusSuccess).send(r)
	return web.Back()
}

func (pg *resourcePages) runRecovery(ctx context.Context, a *bind.Action, record any, batch string) error {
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

func (pg *resourcePages) lockForRun(a *bind.Action) bool {
	return a.Undoable || requiresVersion(a) || pg.resource != nil && pg.resource.hasSoftDeletes() && (a.Builtin == bind.BuiltinDelete || a.Builtin == bind.BuiltinRestore || a.Builtin == bind.BuiltinForceDelete)
}

func (pg *resourcePages) deleteLocked(r *web.Request, writes *resource, record any) error {
	if !pg.resource.hasSoftDeletes() {
		return pg.transaction(r, func(r *web.Request) error { return pg.deleteWithEvent(r, writes, record, "delete", "") })
	}
	return db.Transaction(r, func(ctx context.Context) error {
		current, err := pg.resource.lockRecord(ctx, record)
		if err != nil {
			return err
		}
		if err := pg.resource.authorize(ctx, schema.RecordAbilityDelete, current); err != nil {
			return err
		}
		return pg.deleteWithEvent(ctx, writes, current, "delete", "")
	})
}
