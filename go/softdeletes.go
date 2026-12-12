package halogen

import (
	"context"
	"errors"
	"net/http"
	"reflect"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/event"
	"go.laravel.com/model"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// SoftDeletes is the recovery capability of a resource with a trash.
type SoftDeletes interface {
	HasSoftDeletes() bool
	IsTrashed(record any) bool
	AuthorizeRestore(ctx context.Context, record any) error
	AuthorizeForceDelete(ctx context.Context, record any) error
	Restore(ctx context.Context, record any) error
	ForceDelete(ctx context.Context, record any) error
}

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
	if r.HasSoftDeletes() {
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
			if !r.HasSoftDeletes() {
				problems = append(problems, errors.New("TrashedFilter needs SoftDeletes on its resource"))
			}
			r.trash.filter = filter.Name
		}
	}
	for place := range places {
		for _, a := range bind.Actions(r.actions.bound[place]) {
			switch a.Builtin {
			case bind.BuiltinDelete:
				if r.HasSoftDeletes() {
					a.Schema.RequiresConfirmation = false
					a.Schema.ModalWidth = ""
				}
			case bind.BuiltinRestore, bind.BuiltinForceDelete:
				if !r.HasSoftDeletes() {
					problems = append(problems, errors.New(a.Schema.Name+" needs SoftDeletes on its resource"))
				}
			}
		}
	}
	return problems
}

// HasSoftDeletes reports whether a delete moves a record to the trash.
func (r *Resource[M, U]) HasSoftDeletes() bool { return r.trash.field != nil }

// IsTrashed reports whether the record has a deletion timestamp.
func (r *Resource[M, U]) IsTrashed(record any) bool {
	return r.HasSoftDeletes() && !reflect.ValueOf(record.(*M)).Elem().FieldByIndex(r.trash.index).IsNil()
}

func (r *Resource[M, U]) untrashed(q *model.Builder[M]) *model.Builder[M] {
	if r.HasSoftDeletes() {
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
	if !r.HasSoftDeletes() {
		return model.Delete(ctx, record)
	}
	if r.IsTrashed(record) {
		return auth.Allow(false)
	}
	return model.Update(ctx, record, db.Values{r.trash.column: date.Now(ctx).UTC().Truncate(db.From(ctx).TimePrecision())})
}

// AuthorizeRestore checks the record's trash state and its recovery policy.
func (r *Resource[M, U]) AuthorizeRestore(ctx context.Context, record any) error {
	if !r.IsTrashed(record) {
		return auth.Allow(false)
	}
	return auth.Authorize(ctx, r.policy.Restore(record.(*M)))
}

// AuthorizeForceDelete checks the record's trash state and its erasure policy.
func (r *Resource[M, U]) AuthorizeForceDelete(ctx context.Context, record any) error {
	if !r.IsTrashed(record) {
		return auth.Allow(false)
	}
	return auth.Authorize(ctx, r.policy.ForceDelete(record.(*M)))
}

// Restore clears the deletion timestamp and reports the update.
func (r *Resource[M, U]) Restore(ctx context.Context, record any) error {
	if err := r.AuthorizeRestore(ctx, record); err != nil {
		return err
	}
	key, err := r.RecordKey(record)
	if err != nil {
		return err
	}
	if err = model.Update(ctx, record.(*M), db.Values{r.trash.column: nil}); err != nil {
		return err
	}
	return event.Dispatch(ctx, RecordUpdated{Panel: panelOf(ctx), Resource: r.labels.Slug, Key: key, Actor: auth.ID(ctx)})
}

// ForceDelete permanently deletes a trashed record.
func (r *Resource[M, U]) ForceDelete(ctx context.Context, record any) error {
	if err := r.AuthorizeForceDelete(ctx, record); err != nil {
		return err
	}
	key, err := r.RecordKey(record)
	if err != nil {
		return err
	}
	if err = model.Delete(ctx, record.(*M)); err != nil {
		return err
	}
	return r.dispatchDeleted(ctx, record.(*M), key)
}

func (pg *resourcePages[U]) recoverRecord(r *web.Request, a *bind.Action, record any) *web.Response {
	err := inWriteTransaction(r, func(ctx context.Context) error {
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
		NewNotification(pg.panel.trans(r, "resources.force_deleted", nil)).Status(StatusSuccess).send(r)
		return pg.redirect(r, "index", "")
	}
	NewNotification(pg.panel.trans(r, "resources.restored", nil)).Status(StatusSuccess).send(r)
	return web.Back()
}

func (pg *resourcePages[U]) runRecovery(ctx context.Context, a *bind.Action, record any, batch string) error {
	trash, ok := pg.resource.(SoftDeletes)
	if !ok {
		return web.Errorf(http.StatusNotFound, "Not Found")
	}
	before := snapshotOf(pg.resource, record)
	var err error
	if a.Builtin == bind.BuiltinRestore {
		err = trash.Restore(ctx, record)
	} else {
		err = trash.ForceDelete(ctx, record)
	}
	if err != nil {
		return err
	}
	return before.dispatch(ctx, record, pg.resource.Labels().Slug, "", a.Schema.Name, batch)
}

func (r *Resource[M, U]) withCount(ctx context.Context, q *model.Builder[M], name string) *model.Builder[M] {
	for _, entry := range r.relationManagers() {
		if entry.manager.name() != name {
			continue
		}
		if manager, ok := entry.manager.(interface {
			countRelated(context.Context, *model.Builder[M]) *model.Builder[M]
		}); ok {
			return manager.countRelated(ctx, q)
		}
	}
	return q.WithCount(name)
}

// A manager knows both model types required by WithCountQuery.
func (m *RelationManager[O, R, U]) countRelated(ctx context.Context, q *model.Builder[O]) *model.Builder[O] {
	if panel := CurrentPanel[U](ctx); panel != nil {
		related, _ := panel.resourceOf(m.relatedModel())
		if r, ok := related.(*Resource[R, U]); ok && r.HasSoftDeletes() {
			return q.WithCountQuery(m.name(), r.untrashed)
		}
	}
	return q.WithCount(m.name())
}

func (pg *resourcePages[U]) lockForRun(a *bind.Action) bool {
	soft, ok := pg.resource.(SoftDeletes)
	return a.Undoable || requiresVersion(a) || ok && soft.HasSoftDeletes() && (a.Builtin == bind.BuiltinDelete || a.Builtin == bind.BuiltinRestore || a.Builtin == bind.BuiltinForceDelete)
}

func (pg *resourcePages[U]) deleteLocked(r *web.Request, writes ResourceWrites, record any) error {
	soft, ok := pg.resource.(SoftDeletes)
	if !ok || !soft.HasSoftDeletes() {
		return pg.transaction(r, func(r *web.Request) error { return pg.deleteWithEvent(r, writes, record, "delete", "") })
	}
	return inWriteTransaction(r, func(ctx context.Context) error {
		current, err := pg.resource.(recordLocks).lockRecord(ctx, record)
		if err != nil {
			return err
		}
		if err := pg.resource.Authorize(ctx, schema.RecordAbilityDelete, current); err != nil {
			return err
		}
		return pg.deleteWithEvent(ctx, writes, current, "delete", "")
	})
}
