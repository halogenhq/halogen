package halogen

import (
	"cmp"
	"context"
	"errors"
	"fmt"
	"net/http"
	"reflect"
	"slices"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/dialect"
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

// BeforeRestore sets the hook that runs before the resource takes record out
// of the trash. An error leaves it there, and the user reads the message of
// a web.Errorf. It needs SoftDeletes.
func (r *Resource[M, U]) BeforeRestore(hook func(ctx context.Context, record *M) error) *Resource[M, U] {
	r.engine.lifecycle.beforeRestore = hookOver(hook)

	return r
}

// AfterRestore sets the hook that runs once the resource took record out of
// the trash. An error puts it back. It needs SoftDeletes.
func (r *Resource[M, U]) AfterRestore(hook func(ctx context.Context, record *M) error) *Resource[M, U] {
	r.engine.lifecycle.afterRestore = hookOver(hook)

	return r
}

// BeforeForceDelete sets the hook that runs before the resource deletes
// record, which is in the trash, for good. An error leaves it there. It needs
// SoftDeletes, and BeforeDelete ran as the record went to the trash.
func (r *Resource[M, U]) BeforeForceDelete(hook func(ctx context.Context, record *M) error) *Resource[M, U] {
	r.engine.lifecycle.beforeForceDelete = hookOver(hook)

	return r
}

// AfterForceDelete sets the hook that runs once the resource deleted record
// for good, with the record as it was. An error keeps it in the trash. It
// needs SoftDeletes.
func (r *Resource[M, U]) AfterForceDelete(hook func(ctx context.Context, record *M) error) *Resource[M, U] {
	r.engine.lifecycle.afterForceDelete = hookOver(hook)

	return r
}

func (l *resourceLifecycle) hasTrashHook() bool {
	return l.beforeRestore != nil || l.afterRestore != nil || l.beforeForceDelete != nil || l.afterForceDelete != nil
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
		var missing []string
		if r.policy.restore == nil {
			missing = append(missing, "Restore")
		}
		if r.policy.forceDelete == nil {
			missing = append(missing, "ForceDelete")
		}
		if len(missing) > 0 {
			problems = append(problems, fmt.Errorf("SoftDeletes needs Restore and ForceDelete on its policy, which lacks %s: add what is missing", andList(missing)))
		}
	}
	if !r.hasSoftDeletes() && r.lifecycle.hasTrashHook() {
		problems = append(problems, errors.New("it has a hook of its trash, but keeps none: add SoftDeletes, or drop BeforeRestore, AfterRestore, BeforeForceDelete and AfterForceDelete"))
	}
	for _, filter := range r.resolved.list.Schema.Filters {
		if filter.Component == "TrashedFilter" {
			if !r.hasSoftDeletes() {
				problems = append(problems, errors.New("TrashedFilter needs SoftDeletes on its resource: add SoftDeletes, or remove the filter"))
			}
			r.trash.filter = filter.Name
		}
	}
	for place := range places {
		for _, a := range bind.Actions(r.resolved.actions.bound[place]) {
			switch a.Builtin {
			case bind.BuiltinDelete:
				if r.hasSoftDeletes() {
					a.Schema.RequiresConfirmation = false
					a.Schema.ModalWidth = ""
				}
			case bind.BuiltinRestore, bind.BuiltinForceDelete:
				if !r.hasSoftDeletes() {
					problems = append(problems, errors.New(a.Schema.Name+" needs SoftDeletes on its resource: add SoftDeletes, or remove the action"))
				}
			}
		}
	}
	return problems
}

// A relation manager lists none of the trash, which stays on the nested resource's own list.
func (r *resource) withoutTrashedFilter() {
	name := r.trash.filter
	r.trash.filter = ""
	r.resolved.list.Filters = slices.DeleteFunc(slices.Clone(r.resolved.list.Filters), func(filter bind.Filter) bool { return filter.Name == name })
}

func withoutTrashedFilters(filters []schema.Filter) []schema.Filter {
	return slices.DeleteFunc(slices.Clone(filters), func(filter schema.Filter) bool { return filter.Component == "TrashedFilter" })
}

func (r *resource) hasSoftDeletes() bool { return r.trash.field != nil }

func (r *resource) isTrashed(record any) bool {
	return r.hasSoftDeletes() && !reflect.ValueOf(record).Elem().FieldByIndex(r.trash.index).IsNil()
}

// outsideTrash refuses what lives under record, a nested resource and its record pages, while record is in the trash.
func (r *resource) outsideTrash(record any) error {
	if r.isTrashed(record) {
		return web.Errorf(http.StatusNotFound, "Not Found")
	}
	return nil
}

func (r *resource) untrashed(q rows.Rows) rows.Rows {
	if r.hasSoftDeletes() {
		return q.WhereNull(r.trash.column)
	}
	return q
}

// keepShown leaves in records, for each of relations, the related records that the list shows, as shownRows returns
// them. The framework constrains a load by the related model's type alone, which a list, whose columns name their
// relationships, doesn't have.
func (r *resource) keepShown(ctx context.Context, records []any, relations []string) error {
	panel, _ := ctx.Value(panelKey{}).(*panel)
	if panel == nil || len(records) == 0 {
		return nil
	}
	for _, name := range relations {
		relation, err := bind.RelationNamed(r.model.Type(), name)
		if err != nil {
			return err
		}
		related, ok := panel.resourceOf(bind.RecordOf(relation.Related))
		if !ok {
			continue
		}
		fields := make([]reflect.Value, len(records))
		for i, record := range records {
			fields[i] = reflect.ValueOf(record).Elem().FieldByIndex(relation.Index)
		}
		if relation.Kind != "belongs_to" && related.hasSoftDeletes() {
			if err := keepRelated(fields, func(items []any) ([]bool, error) { return outOfTrash(related, relation.Related, items), nil }); err != nil {
				return err
			}
		}
		if countsTenants(related, r.spansTenants()) {
			own := ofCurrentTenant(ctx, related, related.model.Query())
			if err := keepRelated(fields, func(items []any) ([]bool, error) { return related.among(ctx, own, items) }); err != nil {
				return err
			}
		}
	}

	return nil
}

func outOfTrash(related *resource, element reflect.Type, items []any) []bool {
	fields := db.Fields(element)
	deletedAt := fields[slices.IndexFunc(fields, func(field db.Field) bool { return field.Column == related.trash.column })]
	kept := make([]bool, len(items))
	for i, item := range items {
		kept[i] = deletedAt.Value(reflect.Indirect(reflect.ValueOf(item))).IsNil()
	}

	return kept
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
	if r.lens == nil {
		return scoped
	}

	return r.lens.narrowed.Apply(ctx, scoped)
}

func (r *resource) deleteRecord(ctx context.Context, record any) error {
	return r.records.deleteRecord(ctx, r, record)
}

func (tableRecords) deleteRecord(ctx context.Context, r *resource, record any) error {
	if r.isTrashed(record) {
		return auth.Allow(false)
	}
	if r.lifecycle.replacedDelete != nil {
		return r.lifecycle.replacedDelete(ctx, record)
	}

	return r.deleteModel(ctx, record)
}

func (r *resource) deleteModel(ctx context.Context, record any) error {
	if !r.hasSoftDeletes() {
		return r.model.Delete(ctx, record)
	}
	return r.model.Update(ctx, record, db.Values{r.trash.column: dialect.Now(ctx)})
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
	if r.lifecycle.beforeRestore != nil {
		if err := r.lifecycle.beforeRestore(ctx, record); err != nil {
			return err
		}
	}
	if err = r.model.Update(ctx, record, db.Values{r.trash.column: nil}); err != nil {
		return cmp.Or(rejection(ctx, err), err)
	}
	if r.lifecycle.afterRestore != nil {
		if err := r.lifecycle.afterRestore(ctx, record); err != nil {
			return err
		}
	}
	title, err := r.reportedTitle(ctx, record)
	if err != nil {
		return err
	}
	return dispatchWrite(loggedAs(r.logged(ctx), string(bind.BuiltinRestore), ""), RecordUpdated{Panel: panelOf(ctx), Resource: r.labels.Slug, Key: key, Title: title, Actor: auth.ID(ctx)})
}

func (r *resource) forceDelete(ctx context.Context, record any) error {
	if err := r.authorizeForceDelete(ctx, record); err != nil {
		return err
	}
	files, err := r.recordFiles(ctx, record)
	if err != nil {
		return err
	}
	if r.lifecycle.beforeForceDelete != nil {
		if err := r.lifecycle.beforeForceDelete(ctx, record); err != nil {
			return err
		}
	}
	deleted, err := r.deletedEvent(ctx, record)
	if err != nil {
		return err
	}
	if err = inUse(ctx, r.model.Delete(ctx, record)); err != nil {
		return err
	}
	if r.lifecycle.afterForceDelete != nil {
		if err := r.lifecycle.afterForceDelete(ctx, record); err != nil {
			return err
		}
	}
	if err = files.deleteAfterCommit(r.logged(ctx), deleted); err != nil {
		return err
	}
	return dispatchWrite(loggedAs(r.logged(ctx), string(bind.BuiltinForceDelete), ""), deleted)
}

func (pg *resourcePages) recoverRecord(r *web.Request, a *bind.Action, record any) *web.Response {
	version, err := pg.namedVersion(r, a, record)
	if err != nil {
		return web.Fail(err)
	}
	err = db.Transaction(r, func(ctx context.Context) error {
		current, err := pg.resource.lockRecord(ctx, record)
		if err != nil {
			return err
		}
		if version != "" {
			if err := pg.sameRun(ctx, a, current, version); err != nil {
				return err
			}
		}
		return pg.runRecovery(ctx, a, current, "")
	})
	if err != nil {
		return pg.actionFailed(r, err)
	}
	message := "resources.notifications.restored"
	if a.Builtin == bind.BuiltinForceDelete {
		message = "resources.notifications.force_deleted"
	}
	toast, err := pg.recordToast(r, message, record)
	if err != nil {
		return web.Fail(err)
	}
	toast.send(r)
	if a.Builtin == bind.BuiltinForceDelete {
		return pg.leaveRecord(r)
	}
	return web.Back()
}

func (pg *resourcePages) runRecovery(ctx context.Context, a *bind.Action, record any, batch string) error {
	before := snapshotOf(pg.resource, record)
	running := ctx
	if batch != "" {
		running = loggedAs(ctx, "", batch)
	}
	var err error
	if a.Builtin == bind.BuiltinRestore {
		err = pg.resource.restore(running, record)
	} else {
		err = pg.resource.forceDelete(running, record)
	}
	if err != nil {
		return err
	}
	return before.dispatch(ctx, record, pg.resource.Labels().Slug, "", a.Schema.Name, batch)
}

func (pg *resourcePages) lockForRun(a *bind.Action) bool {
	return a.Undoable || requiresVersion(a) || pg.resource != nil && pg.resource.hasSoftDeletes() && (a.Builtin == bind.BuiltinDelete || a.Builtin == bind.BuiltinRestore || a.Builtin == bind.BuiltinForceDelete)
}

func (pg *resourcePages) deleteLocked(r *web.Request, writes *resource, action *bind.Action, record any, version string) error {
	return pg.runTransaction(r, action, version != "" || pg.lockForRun(action), func(r *web.Request) error {
		current, err := pg.current(r, action, record, version)
		if err != nil {
			return err
		}
		return pg.deleteWithEvent(r, writes, action, current, "delete", "")
	})
}
