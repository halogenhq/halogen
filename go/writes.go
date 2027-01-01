package halogen

import (
	"cmp"
	"context"
	"crypto/hmac"
	"crypto/sha256"
	"encoding/hex"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"fmt"
	"maps"
	"net/http"
	"reflect"
	"slices"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/crypt"
	"go.laravel.com/db"
	"go.laravel.com/inertia"
	"go.laravel.com/model"
	"go.laravel.com/rate"
	"go.laravel.com/validation"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/accountsession"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/dialect"
	"halogenhq.dev/halogen/internal/messages"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/internal/upload"
	"halogenhq.dev/halogen/internal/validate"
	"halogenhq.dev/halogen/internal/wire"
	"halogenhq.dev/halogen/schema"
)

// conflictError is a save that another save overtook: the record changed
// since the version that the save carries, so the save wrote nothing. The
// edit page receives Conflict as its conflict flash, and its form merges the
// other save's values.
type conflictError struct {
	Conflict schema.Conflict
	// The version that Conflict's is the tag over.
	version schema.StoredVersion
}

// flash sends the conflict to the page that the save goes back to.
func (e *conflictError) flash(r *web.Request) {
	inertia.Flash(r, "conflict", e.Conflict)
}

// Error says that the record changed.
func (e *conflictError) Error() string {
	return "halogen: the record changed since the version that the save carries"
}

// A create that links records, writes related ones or stores files runs in a transaction, with its hooks and its event,
// so that a write that fails creates nothing and the files end as the record does. One in its caller's transaction runs
// in a transaction of its own there, so that a write that the database refuses leaves the caller's usable.
func (r *resource) store(ctx context.Context, w write) (any, error) {
	record, err := r.records.createRecord(ctx, r, w)

	return record, r.rejected(ctx, schema.OperationCreate, nil, w, err)
}

func (tableRecords) createRecord(ctx context.Context, r *resource, w write) (any, error) {
	if w.check != nil || !db.InTransaction(ctx) && !r.hasRelatedValues() && !r.takesFiles(w) && !r.undoesReplaced(ctx, r.lifecycle.createRecord != nil) {
		return r.insert(ctx, w)
	}

	var record any
	err := db.Transaction(ctx, func(ctx context.Context) error {
		var err error
		record, err = r.insert(ctx, w)
		return err
	})

	return record, err
}

func (r *resource) insert(ctx context.Context, w write) (_ any, err error) {
	record := r.model.New()
	written, err := r.validate(ctx, schema.OperationCreate, nil, w)
	if err != nil {
		return nil, err
	}
	stored, err := r.storeFiles(ctx, w, &written, nil)
	if err != nil {
		return nil, err
	}
	defer func() { stored.Settle(ctx, err) }()
	if err := r.fillOnCreate(ctx, &written); err != nil {
		return nil, err
	}
	ctx = written.hooked(ctx)
	if r.lifecycle.mutateBeforeCreate != nil {
		values := r.formValues(&written, schema.OperationCreate)
		if err := r.lifecycle.mutateBeforeCreate(ctx, written.scratch.Interface(), values, nil); err != nil {
			return nil, err
		}
		if values.Err != nil {
			return nil, fmt.Errorf("halogen: the %s resource's MutateBeforeCreate: %w", r.labels.Slug, values.Err)
		}
		written.inputs = values.Written
	}
	if r.lifecycle.beforeCreate != nil {
		if err := r.lifecycle.beforeCreate(ctx); err != nil {
			return nil, err
		}
	}
	r.apply(record, written)
	if err := r.fillOwners(ctx, record); err != nil {
		return nil, err
	}
	if err := r.placeLast(ctx, record, written); err != nil {
		return nil, err
	}
	// A replaced create may write before it fails.
	stored.Hold(ctx)
	keys, err := r.writePreceding(ctx, record, written)
	if err != nil {
		return nil, err
	}
	r.takeKeys(record, keys)
	if err := r.translate(ctx, record, nil, &written); err != nil {
		return nil, err
	}
	if record, err = r.create(ctx, record, w); err != nil {
		return nil, err
	}
	if err := r.attachTenant(ctx, record); err != nil {
		return nil, err
	}
	if r.lifecycle.createRecord != nil {
		if err := r.keepsTenant(ctx, record); err != nil {
			return nil, err
		}
	}
	if r.relation != nil && r.relation.created != nil {
		key, err := model.RouteKey(record, r.resolved.keyColumn)
		if err != nil {
			return nil, err
		}
		// A replaced create may return a record that the owner has already.
		related := false
		if r.lifecycle.createRecord != nil {
			if related, err = r.relation.related().Where(r.resolved.keyColumn, "=", key).Exists(ctx); err != nil {
				return nil, err
			}
		}
		if !related {
			if err := r.relation.created(ctx, key); err != nil {
				return nil, err
			}
		}
	}
	relatedChanges, _, err := r.writeRelated(ctx, record, written, nil, w.session)
	if err != nil {
		return nil, err
	}
	if w.source != nil {
		if err := r.replicateRelated(ctx, w.source, record, w.excludedRelatedValues); err != nil {
			return nil, err
		}
	}
	if r.lifecycle.afterCreate != nil {
		if err := r.lifecycle.afterCreate(ctx, record); err != nil {
			return nil, err
		}
	}
	changes, err := r.changes(nil, record, written)
	if err != nil {
		return nil, err
	}
	key, err := model.RouteKey(record, r.resolved.keyColumn)
	if err != nil {
		return nil, err
	}
	title, err := r.reportedTitle(ctx, record)
	if err != nil {
		return nil, err
	}

	return record, dispatchWrite(withWritten(r.logged(ctx), record), RecordCreated{
		Panel:    panelOf(ctx),
		Resource: r.labels.Slug,
		Key:      key,
		Title:    title,
		Actor:    auth.ID(ctx),
		Changes:  append(changes, relatedChanges...),
	})
}

func (r *resource) create(ctx context.Context, record any, w write) (any, error) {
	ctx, span := newTrace(r, w.kind.traced("store")).span(ctx, "write")
	defer span.End()
	if r.lifecycle.createRecord == nil {
		return record, r.model.Create(ctx, record)
	}
	created, err := r.lifecycle.createRecord(ctx, record)
	if err != nil {
		return nil, err
	}
	if created == nil {
		return nil, fmt.Errorf("halogen: the %s resource's create returned no record", r.labels.Slug)
	}

	return created, nil
}

// fillOwners gives a record to create the tenant and the relation manager's owner that it belongs to.
func (r *resource) fillOwners(ctx context.Context, record any) error {
	if tenant, ok := tenantOf(ctx); ok && r.resolved.ownerField != nil {
		if err := setField(reflect.ValueOf(record).Elem().FieldByIndex(r.resolved.ownerField.Index), tenant.Key); err != nil {
			return fmt.Errorf("halogen: the %s resource's tenant's column: %w", r.labels.Slug, err)
		}
	}
	if r.relation != nil && r.relation.fill != nil {
		if err := r.relation.fill(record); err != nil {
			return fmt.Errorf("halogen: the %s relation manager's foreign key: %w", r.labels.Slug, err)
		}
	}

	return nil
}

// takeKeys sets the foreign keys that record takes from the related values that precede it.
func (r *resource) takeKeys(record any, keys db.Values) {
	for column, key := range keys {
		field, _ := bind.ColumnField(r.model.Type(), column)
		reflect.ValueOf(record).Elem().FieldByIndex(field.Index).Set(reflect.ValueOf(key))
	}
}

// A version, a form that may lock, a related value, a file or a tree's check needs the transaction. A save in
// one, its own or its caller's, reads the record again with its row locked, unless an import has just found it.
func (r *resource) update(ctx context.Context, record any, w write) error {
	return r.rejected(ctx, schema.OperationEdit, record, w, r.records.updateRecord(ctx, r, record, w))
}

// rejected answers for a write that the database refused, once it has rolled back, and returns err as it is otherwise. The
// form's rules run again, since they name the field of a value that another record took after they ran.
func (r *resource) rejected(ctx context.Context, operation schema.Operation, record any, w write, err error) error {
	answer := rejection(ctx, err)
	// MariaDB's 1020 may be of a value that another save took, or of the record itself. It ends the caller's transaction too,
	// where no rule can run and an import tries the row again.
	if answer == nil && (!lostRace(err) || db.InTransaction(ctx)) {
		return err
	}
	if _, invalid := r.validate(ctx, operation, record, w); invalid != nil {
		return invalid
	}

	return cmp.Or(answer, err)
}

// rejection is a 409 that says what the database refused of a write, or nil for another error.
func rejection(ctx context.Context, err error) error {
	message := "resources.taken"
	if failed, ok := errors.AsType[*db.QueryError](err); db.IsUniqueViolation(err) {
		if _, inTenant := tenantOf(ctx); inTenant {
			// The values may be of another tenant's record, which the user knows nothing of.
			message = "resources.refused"
		}
	} else if ok && slices.Contains([]string{"22001", "22003", "1406", "1264"}, failed.Code) {
		// SQLSTATE's codes and MySQL's errors of a text past its column's length and a number past its range.
		message = "resources.too_long"
	} else {
		return nil
	}

	return &web.Error{Status: http.StatusConflict, Message: messages.Message(ctx, message), Err: err}
}

func (tableRecords) updateRecord(ctx context.Context, r *resource, record any, w write) error {
	if err := r.checkFormLock(ctx, record); err != nil {
		return err
	}
	// Validating isn't saving, so a save since the page opened is no
	// conflict yet.
	checked := w.version != "" && !r.withoutVersionCheck && w.check == nil
	opens := checked || r.formLocked != nil || r.hasRelatedValues() || r.hasTree() || r.takesFiles(w) || r.undoesReplaced(ctx, r.lifecycle.replacedSave != nil || w.replaced != nil)
	if w.check != nil || !opens && !db.InTransaction(ctx) {
		return r.saveForm(ctx, record, w)
	}

	return db.Transaction(ctx, func(ctx context.Context) error {
		if w.kind == writeImport && r.formLocked == nil {
			return r.saveForm(ctx, record, w)
		}
		key, err := model.RouteKey(record, r.resolved.keyColumn)
		if err != nil {
			return err
		}
		current, err := r.includingTrash(ctx).Where(r.resolved.keyColumn, "=", key).LockForUpdate().First(ctx)
		if err != nil {
			return err
		}
		// No other save changes or deletes the related records that the
		// version holds before this one writes its items.
		if err := r.loadRelatedValues(ctx, relatedLoad{records: []any{current}, lock: checked}); err != nil {
			return err
		}
		// A save that came first may have taken the record out of the user's
		// reach, or locked its form.
		if err := r.authorize(ctx, schema.RecordAbilityUpdate, current); err != nil {
			return err
		}
		if err := r.checkFormLock(ctx, current); err != nil {
			return err
		}
		if checked {
			version, same, err := r.sameVersion(ctx, current, w)
			if err != nil {
				return err
			}
			if !same {
				return r.conflict(ctx, current, version)
			}
		}
		r.model.Set(record, current)

		return r.saveForm(ctx, record, w)
	})
}

func (r *resource) checkFormLock(ctx context.Context, record any) error {
	reason, err := r.formLockReason(ctx, record)
	if err != nil {
		return err
	}
	if reason != "" {
		return web.Errorf(http.StatusConflict, "%s", reason)
	}

	return nil
}

func (r *resource) saveForm(ctx context.Context, record any, w write) (err error) {
	written, err := r.validate(ctx, schema.OperationEdit, record, w)
	if err != nil {
		return err
	}
	if err := r.checkOvertaken(ctx, record, written); err != nil {
		return err
	}
	stored, err := r.storeFiles(ctx, w, &written, record)
	if err != nil {
		return err
	}
	defer func() { stored.Settle(ctx, err) }()
	ctx = written.hooked(ctx)
	if r.lifecycle.mutateBeforeSave != nil {
		values := r.formValues(&written, schema.OperationEdit)
		if err := r.lifecycle.mutateBeforeSave(ctx, written.scratch.Interface(), values, record); err != nil {
			return err
		}
		if values.Err != nil {
			return fmt.Errorf("halogen: the %s resource's MutateBeforeSave: %w", r.labels.Slug, values.Err)
		}
		written.inputs = values.Written
	}
	if r.lifecycle.beforeSave != nil {
		if err := r.lifecycle.beforeSave(ctx, record); err != nil {
			return err
		}
	}
	before := r.model.Copy(record)
	if hasTranslatable(&written) {
		if err := r.translate(ctx, r.model.Copy(record), record, &written); err != nil {
			return err
		}
	}
	values := db.Values{}
	for _, input := range written.inputs {
		value := childValue{field: input.Field, value: written.scratch.Elem().FieldByIndex(input.Field.Index), canonical: input.Canonical}
		if input.Canonical != nil {
			stored := reflect.ValueOf(record).Elem().FieldByIndex(input.Field.Index)
			same, err := value.holds(stored)
			if err != nil {
				return err
			}
			if same {
				value.value = stored
			}
		}
		values[input.Field.Column] = value.value.Interface()
	}
	// The tree's own move says where the record goes.
	if tree, order := r.resolved.list.Tree, r.resolved.list.Reorder; tree != nil && order != nil && w.kind != writeCell && !written.places(order) &&
		written.writes(tree.Parent.Column) && tree.ParentOf(written.scratch.Interface()) != tree.ParentOf(record) {
		place, err := r.lastPlace(ctx, tree.ParentOf(written.scratch.Interface()))
		if err != nil {
			return err
		}
		values[order.Column] = place.Interface()
	}
	if written.input != nil {
		values = r.inputValues(record, written.input)
	}
	if r.resolved.versionField != nil {
		current := reflect.ValueOf(record).Elem().FieldByIndex(r.resolved.versionField.Index)
		next := reflect.New(current.Type()).Elem()
		next.SetInt(current.Int() + 1)
		values[r.resolved.versionField.Column] = next.Interface()
		if w.replaced == nil && r.lifecycle.replacedSave == nil {
			values[r.resolved.versionField.Column] = r.nextVersion(ctx)
		}
	}
	stored.Hold(ctx)
	keys, err := r.writePreceding(ctx, record, written)
	if err != nil {
		return err
	}
	maps.Copy(values, keys)
	if err := r.save(ctx, record, before, values, w); err != nil {
		return err
	}
	relatedChanges, moved, err := r.writeRelated(ctx, record, written, before, w.session)
	if err != nil {
		return err
	}
	if moved {
		if err := r.touch(ctx, record, before); err != nil {
			return err
		}
	}
	if r.lifecycle.afterSave != nil {
		if err := r.lifecycle.afterSave(ctx, record); err != nil {
			return err
		}
	}
	changes, err := r.changes(before, record, written)
	if err != nil {
		return err
	}
	changes = slices.Concat(changes, relatedChanges)
	if len(changes) == 0 {
		return nil
	}
	key, err := model.RouteKey(record, r.resolved.keyColumn)
	if err != nil {
		return err
	}
	title, err := r.reportedTitle(ctx, record)
	if err != nil {
		return err
	}

	return dispatchWrite(withWritten(r.logged(ctx), record), RecordUpdated{Panel: panelOf(ctx), Resource: r.labels.Slug, Key: key, Title: title, Actor: auth.ID(ctx), Changes: changes})
}

// The save of the action that writes, if it has its own, comes before the resource's.
func (r *resource) save(ctx context.Context, record, before any, values db.Values, w write) error {
	ctx, span := newTrace(r, w.kind.traced("update")).span(ctx, "write")
	defer span.End()
	replaced := r.lifecycle.replacedSave
	if w.replaced != nil {
		replaced = w.replaced
	}
	if replaced == nil {
		return r.model.Update(ctx, record, r.changedValues(record, values))
	}
	if err := replaced(ctx, record, values); err != nil {
		return err
	}
	if err := r.advanceVersion(ctx, record, before); err != nil {
		return err
	}

	return r.keepsTenant(ctx, record)
}

// changedValues leaves out the values that record holds. Update writes each value it's given and moves updated_at, and
// that would make a save that changes nothing a conflict for everyone who has the record open.
func (r *resource) changedValues(record any, values db.Values) db.Values {
	changed, held := maps.Clone(values), reflect.ValueOf(record).Elem()
	for _, field := range db.Fields(r.model.Type()) {
		if value, ok := values[field.Column]; ok && equalValues(held.FieldByIndex(field.Index).Interface(), value) {
			delete(changed, field.Column)
		}
	}

	return changed
}

// The database gives a time in another location than a form does.
func equalValues(held, value any) bool {
	switch held := held.(type) {
	case time.Time:
		value, ok := value.(time.Time)
		return ok && held.Equal(value)
	case *time.Time:
		value, ok := value.(*time.Time)
		return ok && (held == nil) == (value == nil) && (held == nil || held.Equal(*value))
	default:
		return reflect.DeepEqual(held, value)
	}
}

// A save that changes a related value alone writes no column, and must still move the version that updated_at gives, or
// another save from the same version would overwrite the value.
func (r *resource) touch(ctx context.Context, record, before any) error {
	stamp := r.resolved.updatedAt
	if r.resolved.versionField != nil || stamp == nil {
		return nil
	}
	current := reflect.ValueOf(record).Elem().FieldByIndex(stamp.Index)
	if !reflect.DeepEqual(current.Interface(), reflect.ValueOf(before).Elem().FieldByIndex(stamp.Index).Interface()) {
		return nil
	}

	return r.model.Update(ctx, record, db.Values{stamp.Column: dialect.Now(ctx)})
}

// A replaced save that leaves the version where it was would let a save from that version overwrite it.
func (r *resource) advanceVersion(ctx context.Context, record, before any) error {
	if r.resolved.versionField == nil {
		return nil
	}
	current := reflect.ValueOf(record).Elem().FieldByIndex(r.resolved.versionField.Index)
	if !current.Equal(reflect.ValueOf(before).Elem().FieldByIndex(r.resolved.versionField.Index)) {
		return nil
	}

	return r.model.Update(ctx, record, db.Values{r.resolved.versionField.Column: r.nextVersion(ctx)})
}

// nextVersion counts from the version that the row holds, which another save may have moved since this one read it.
func (r *resource) nextVersion(ctx context.Context) db.Expr {
	return db.Raw(db.From(ctx).Dialect().Quote(r.resolved.versionField.Column) + " + 1")
}

// A replaced write that keepsTenant refuses has run already, so a transaction undoes it.
func (r *resource) undoesReplaced(ctx context.Context, replaced bool) bool {
	_, ok := tenantOf(ctx)

	return replaced && ok && r.resolved.ownedBy != nil
}

// A replaced write decides the record's owner, so its record is looked up among the tenant's.
func (r *resource) keepsTenant(ctx context.Context, record any) error {
	current, ok := tenantOf(ctx)
	if !ok || r.resolved.ownedBy == nil {
		return nil
	}
	key, err := model.RouteKey(record, r.resolved.keyColumn)
	if err != nil {
		return err
	}
	owned, err := r.tenantScope(r.model.Query(), current.Key).Where(r.resolved.keyColumn, "=", key).Exists(ctx)
	if err != nil {
		return err
	}
	if !owned {
		return auth.Allow(false)
	}

	return nil
}

// replaced is the delete of the action that runs, if it has its own.
func (r *resource) destroy(ctx context.Context, record any, replaced func(context.Context, any) error) error {
	files, err := r.recordFiles(ctx, record)
	if err != nil {
		return err
	}
	if r.lifecycle.beforeDelete != nil {
		if err := r.lifecycle.beforeDelete(ctx, record); err != nil {
			return err
		}
	}
	if replaced == nil {
		replaced = r.deleteRecord
	}
	if err := inUse(ctx, replaced(ctx, record)); err != nil {
		return err
	}
	// The event tells of the record as it was, whatever the hook does with it.
	deleted, err := r.deletedEvent(ctx, record)
	if err != nil {
		return err
	}
	if r.lifecycle.afterDelete != nil {
		if err := r.lifecycle.afterDelete(ctx, record); err != nil {
			return err
		}
	}
	if err := files.deleteAfterCommit(r.logged(ctx), deleted); err != nil {
		return err
	}

	return dispatchWrite(r.logged(ctx), deleted)
}

// inUse is a 409 that says so for the error of a delete that a foreign key refused, and err as it is otherwise.
func inUse(ctx context.Context, err error) error {
	if !isReferenced(err) {
		return err
	}

	return &web.Error{Status: http.StatusConflict, Message: messages.Message(ctx, "resources.in_use"), Err: err}
}

// MySQL has a code of its own for a user who may not read the other table, which the framework doesn't classify.
func isReferenced(err error) bool {
	failed, ok := errors.AsType[*db.QueryError](err)

	return ok && (failed.Failure == db.ForeignKeyViolation || failed.Code == "1217")
}

// A hook sets any of the form's columns but a relationship's, whose links and related records are the request's.
func (r *resource) formValues(written *written, operation schema.Operation) *bind.FormValues {
	return &bind.FormValues{Written: written.inputs, Extra: written.extra, Filled: written.filled, Field: func(column string) (bind.Input, bool) {
		input, ok := r.input(column, operation)
		if order := r.resolved.list.Reorder; !ok && order != nil && order.Column == column {
			// A hook may place the record, whose form seldom has a field for that.
			return bind.Input{Field: bind.Field{Column: column, Index: order.Index}}, true
		}

		return input, ok && relatedValueOf(input) == nil && !input.Field.Extra
	}}
}

type written struct {
	scratch reflect.Value
	inputs  []bind.Input
	// The pointer to the form's extra input, or nil, and its fields that the request sent.
	extra  any
	filled []string
	// related holds what the request sent for each related value, in the form's order.
	related []taken
	// The pointer to the whole input of a resource without pages, which fills its record, or nil.
	input any
}

func (w *written) writes(column string) bool {
	return slices.ContainsFunc(w.inputs, func(input bind.Input) bool { return input.Field.Column == column })
}

// takes reports whether the form let each of values through.
func (w *written) takes(values map[string]jsontext.Value) bool {
	for column := range values {
		if !w.writes(column) && !slices.Contains(w.filled, column) &&
			!slices.ContainsFunc(w.related, func(sent taken) bool { return sent.input.Field.Column == column }) {
			return false
		}
	}

	return true
}

// places reports whether the form or a hook gives the record a position. A blank one is none.
func (w *written) places(order *bind.Reorder) bool {
	position := w.scratch.Elem().FieldByIndex(order.Index)

	return w.writes(order.Column) && (position.Kind() != reflect.Pointer || !position.IsNil())
}

func (w *written) of(field bind.Field) reflect.Value {
	if field.Extra {
		return reflect.ValueOf(w.extra).Elem().FieldByIndex(field.Index)
	}

	return w.scratch.Elem().FieldByIndex(field.Index)
}

// A taken is what the request sent for a field's related value: a *childList for a repeater's or a layout's records.
type taken struct {
	input bind.Input
	value any
}

// lists returns the items that the save writes as related records, each list's own.
func (w *written) lists() []*childList {
	var lists []*childList
	for _, sent := range w.related {
		if list, ok := sent.value.(*childList); ok {
			lists = append(lists, list)
		}
	}

	return lists
}

// hasRelatedValues reports whether a save writes rows beside the record's own: a related value of its form, or the
// link to the owner of a record that a relation manager creates.
func (r *resource) hasRelatedValues() bool {
	if r.relation != nil && r.relation.created != nil {
		return true
	}

	return slices.ContainsFunc(r.resolved.inputs, func(input bind.Input) bool { return relatedValueOf(input) != nil })
}

// An import's file holds no uploads.
func (r *resource) takesFiles(w write) bool {
	return w.kind != writeImport && slices.ContainsFunc(r.resolved.inputs, upload.TakesUploads)
}

// The check reads the tree with its rows locked.
func (r *resource) hasTree() bool {
	return slices.ContainsFunc(r.resolved.inputs, func(input bind.Input) bool { return input.Tree != nil })
}

// A field that the user may not write, or that an expression hides or disables, submits nothing, whatever the request holds.
func (r *resource) validate(ctx context.Context, operation schema.Operation, record any, w write) (written, error) {
	action := "update"
	if operation == schema.OperationCreate {
		action = "store"
	}
	ctx, span := newTrace(r, w.kind.traced(action)).span(ctx, "validate")
	defer span.End()
	if !r.hasPages() {
		return r.checkInput(ctx, record, w)
	}
	form, err := r.validationForm(ctx, operation, record, w)
	if err != nil {
		return written{}, err
	}
	checked, err := validate.Check(r.withUnique(r.withHeldItems(ctx, record), record), form)
	if err != nil {
		return written{}, err
	}
	if err := r.checkRelated(ctx, record, form, checked, w.session, w.check); err != nil {
		return written{}, err
	}
	if w.check != nil {
		return written{}, stepValidation(ctx, r.resolved.inputs, r.resolved.stepHooks, operation, *w.check, checked.Sent)
	}
	if err := checkCurrentPasswords(ctx, form.Fields(checked.Validated), w.values); err != nil {
		return written{}, err
	}
	result, err := r.take(form, checked)
	if err != nil {
		return written{}, err
	}
	// A list shows no form, so a cell or a move tells when an expression hides or disables a field that it writes.
	if w.kind == writeCell && !result.takes(w.values) {
		return written{}, web.Errorf(http.StatusForbidden, "Forbidden")
	}

	return result, nil
}

// validationForm returns the form that checks w on operation, over record on an edit.
func (r *resource) validationForm(ctx context.Context, operation schema.Operation, record any, w write) (validate.Form, error) {
	var stored schema.ResourceRecord
	if record != nil {
		var err error
		if stored, err = wire.Record(record); err != nil {
			return validate.Form{}, err
		}
	}
	isPart := operation == schema.OperationEdit && w.kind.isPart()
	values, err := fillTranslations(r.resolved.inputs, w.values, stored)
	if err != nil {
		return validate.Form{}, err
	}
	values, lost, err := r.keepItemPasswords(ctx, values, record)
	if err != nil {
		return validate.Form{}, err
	}
	form := validate.Form{
		Inputs:    w.inputs(r.resolved.inputs),
		Operation: operation,
		Values:    values,
		Stored:    stored,
		Rules:     func(field bind.Input) ([]validation.Rule, error) { return r.recordRules(ctx, field, record) },
		Lost:      lost,
		Whole:     true,
		Formless:  w.kind.isFormless(),
		// A cell can invalidate an unchanged choice that depends on it.
		EveryChoice: isPart,
		Asked:       w.check,
		Button:      w.button,
	}
	form.Access = func(access bind.Access, sent map[string]any) (bind.Access, error) {
		access, err := r.onRecord(ctx, access, record)
		if err != nil || operation != schema.OperationEdit {
			return access, err
		}
		locked, err := r.isDisabledFor(ctx, stored)
		if err != nil {
			return bind.Access{}, err
		}
		if locked {
			access = access.LockAll(form.Inputs)
		}
		if isPart {
			access = access.LeaveOut(slices.DeleteFunc(slices.Clone(form.Inputs), func(field bind.Input) bool {
				_, isSent := sent[field.Field.Column]
				return isSent
			}))
		}
		return access, nil
	}

	return form, nil
}

// writableNow returns the columns of record's edit form that a save by the user on ctx would write, as the record
// stands: neither its form's lock, a field's ability, the record's disabled state nor an expression over its values
// keeps them out.
func (r *resource) writableNow(ctx context.Context, record any) (map[string]bool, error) {
	reason, err := r.formLockReason(ctx, record)
	if err != nil || reason != "" {
		return nil, err
	}
	form, err := r.validationForm(ctx, schema.OperationEdit, record, write{kind: writeForm})
	if err != nil {
		return nil, err
	}

	return validate.Writable(ctx, form)
}

// The rules that a field has over the record beside its own.
func (r *resource) recordRules(ctx context.Context, field bind.Input, record any) ([]validation.Rule, error) {
	var rules []validation.Rule
	if field.Unique {
		rules = append(rules, r.unique(ctx, field, record))
	}
	chosen, err := r.chosen(ctx, field, record)
	if err != nil {
		return nil, err
	}
	if chosen != nil {
		rules = append(rules, chosen)
	}
	for _, extra := range r.resolved.columnRules[field.Field.Column] {
		more, err := extra(ctx, record)
		if err != nil {
			return nil, err
		}
		rules = append(rules, more...)
	}

	return rules, nil
}

// take puts each value that the write takes where it is written: the record's column or a related value.
func (r *resource) take(form validate.Form, checked validate.Checked) (written, error) {
	result := written{scratch: reflect.ValueOf(r.model.New())}
	if r.newExtra != nil {
		result.extra = r.newExtra()
	}
	for _, i := range checked.Written {
		field, value := form.Inputs[i], checked.Wire.Elem().Field(i)
		column := result.of(field.Field)
		switch {
		case field.CurrentPassword:
			continue
		case field.Children == nil && relatedValueOf(field) != nil:
			result.related = append(result.related, taken{input: field, value: value.Interface()})
			continue
		case field.Dehydrate != nil:
			if err := field.Dehydrate(value, column); err != nil {
				return written{}, fmt.Errorf("halogen: the %s resource's %s field: %w", r.labels.Slug, field.Field.Column, err)
			}
		default:
			column.Set(value)
		}
		if field.Field.Extra {
			result.filled = append(result.filled, field.Field.Column)
			continue
		}
		if field.Children != nil {
			items, _ := value.Interface().([]any)
			if field.Items.One {
				items = []any{value.Interface()}
			}
			result.related = append(result.related, taken{input: field, value: &childList{input: field, items: items}})
			continue
		}
		result.inputs = append(result.inputs, field)
	}

	return result, nil
}

// Five tries a minute, under the user's counter in the panel.
func checkCurrentPasswords(ctx context.Context, fields []bind.Input, values map[string]jsontext.Value) error {
	var invalid validation.Errors
	scope := cmp.Or(accountsession.From(ctx), &accountsession.Scope{})
	for _, field := range fields {
		if !field.CurrentPassword {
			continue
		}
		var password string
		if sent := values[field.Field.Column]; sent.Kind() == '"' {
			if err := json.Unmarshal(sent, &password); err != nil {
				return err
			}
		}
		if password == "" {
			var blank validation.Errors
			blank.Add(field.Field.Column, messages.Attribute(messages.Message(ctx, "validation.required"), field.AttributeIn(ctx)))
			scope.Blank = &web.InputError{Fields: blank}
			continue
		}
		if _, err := rate.Attempt(ctx, currentPasswordKey(ctx), currentPasswordLimit); err != nil {
			return err
		}
		if auth.CurrentPassword.Validate(ctx, validation.Field{Value: password}) != nil {
			invalid.Add(field.Field.Column, messages.Message(ctx, "validation.current_password"))
			continue
		}
		scope.Given = true
	}
	if len(invalid) == 0 {
		return nil
	}

	return &web.InputError{Fields: invalid}
}

func (r *resource) input(column string, operation schema.Operation) (bind.Input, bool) {
	found, ok := bind.Input{}, false
	for _, field := range r.resolved.inputs {
		if field.Field.Column != column {
			continue
		}
		if field.Writes(operation) {
			return field, true
		}
		if !ok {
			found, ok = field, true
		}
	}

	return found, ok
}

// Two titles may each have a tag of one name, so the rule keeps to the tenant's records.
func (r *resource) unique(ctx context.Context, field bind.Input, record any) validation.Rule {
	unique := r.model.Unique(field.Field.Column, record)
	if tenant, ok := tenantOf(ctx); ok {
		switch {
		case r.resolved.ownerField != nil:
			unique = unique.Where(r.resolved.ownerField.Column, tenant.Key)
		case r.resolved.ownedBy != nil && r.resolved.ownedBy.by == ownedByPivot:
			unique = unique.WhereGroup(func(q rows.Rows) rows.Rows { return r.tenantScope(q, tenant.Key) })
		}
	}
	if field.UniqueWhere != nil {
		unique = unique.WhereGroup(field.UniqueWhere)
	}

	return unique
}

// A value that the record holds already passes, though the user may no longer reach it.
func (r *resource) chosen(ctx context.Context, field bind.Input, record any) (validation.Rule, error) {
	if field.Related == nil || field.Exists == nil {
		return nil, nil
	}
	rule, err := chosenIn(ctx, field)
	if err != nil {
		return nil, err
	}
	if chosen, ok := rule.(chosenRule); ok && field.Tree != nil {
		chosen.tree = field.Tree.Within(chosen.related.tree())
		if record != nil {
			chosen.treeKey = field.Tree.KeyOf(record)
		}
		rule = chosen
	}
	if record == nil {
		return rule, nil
	}
	ignored := ""
	if field.Tree != nil || field.IgnoresRecord {
		key, err := model.RouteKey(record, r.resolved.keyColumn)
		if err != nil {
			return nil, err
		}
		ignored = keyText(reflect.ValueOf(key))
	}
	switch rule := rule.(type) {
	case chosenKeysRule:
		if attributes, err := r.formAttributes(record); err == nil {
			_ = json.Unmarshal(attributes[field.Field.Column], &rule.linked)
		}
		rule.ignored = ignored
		return rule, nil
	case chosenRule:
		rule.stored = keyText(reflect.ValueOf(record).Elem().FieldByIndex(field.Field.Index))
		rule.ignored = ignored
		return rule, nil
	}

	return rule, nil
}

type chosenRule struct {
	related *resource
	holds   func(ctx context.Context, base rows.Rows, keys []any) (bool, error)
	stored  string
	held    func() ([]string, error)
	// The tree that the record of treeKey, nil for one to create, sits in.
	tree    *bind.Tree
	treeKey any
	// The key of the record being edited, which the field leaves out.
	ignored string
}

// Validate fails with the exists rule's message on a record that the user
// may not choose.
func (c chosenRule) Validate(ctx context.Context, field validation.Field) error {
	key, ok := field.Bound()
	if !ok || c.stored != "" && fmt.Sprint(key) == c.stored {
		return nil
	}
	if c.held != nil {
		held, err := c.held()
		if err != nil || slices.Contains(held, fmt.Sprint(key)) {
			return err
		}
	}
	if c.ignored != "" && fmt.Sprint(key) == c.ignored {
		return &validation.Failure{Rule: "exists"}
	}
	allowed, err := reaches(ctx, c.related, c.holds, []any{key})
	if err != nil {
		return err
	}
	if allowed && c.tree != nil {
		if allowed, err = c.tree.Takes(ctx, c.treeKey, key); err != nil {
			return err
		}
	}
	if !allowed {
		return &validation.Failure{Rule: "exists"}
	}

	return nil
}

// Implicit runs the rule on a key of spaces, which Laravel skips as blank.
func (chosenRule) Implicit() bool {
	return true
}

func reaches(ctx context.Context, related *resource, holds func(ctx context.Context, base rows.Rows, keys []any) (bool, error), keys []any) (bool, error) {
	var base rows.Rows
	if related != nil {
		allowed, err := isAllowed(related.authorizeViewAny(ctx))
		if err != nil || !allowed {
			return false, err
		}
		base = related.scoped(ctx)
	}
	if holds != nil {
		return holds(ctx, base, keys)
	}

	return related.holdsAll(ctx, keys)
}

type chosenKeysRule struct {
	related *resource
	holds   func(ctx context.Context, base rows.Rows, keys []any) (bool, error)
	link    *bind.Link
	linked  []string
	ignored string
}

// Validate fails with the exists rule's message when a key that the record
// doesn't link yet is out of the user's reach.
func (c chosenKeysRule) Validate(ctx context.Context, field validation.Field) error {
	bound, _ := field.Bound()
	keys, _ := bound.([]string)
	var added []string
	for _, key := range keys {
		if !slices.Contains(c.linked, key) && !slices.Contains(added, key) {
			added = append(added, key)
		}
	}
	if len(added) == 0 {
		return nil
	}
	if c.ignored != "" && slices.Contains(added, c.ignored) {
		return &validation.Failure{Rule: "exists"}
	}
	typed, err := c.link.Keys(added)
	if err != nil {
		return &validation.Failure{Rule: "exists"}
	}
	allowed, err := reaches(ctx, c.related, c.holds, typed)
	if err != nil {
		return err
	}
	if !allowed {
		return &validation.Failure{Rule: "exists"}
	}

	return nil
}

func keyText(value reflect.Value) string {
	if value.Kind() == reflect.Pointer {
		if value.IsNil() {
			return ""
		}
		value = value.Elem()
	}

	return fmt.Sprint(value.Interface())
}

// What the request sends for them is ignored.
func (r *resource) fillOnCreate(ctx context.Context, written *written) error {
	for _, field := range r.resolved.inputs {
		if field.FillOnCreate == nil {
			continue
		}
		value, err := field.FillOnCreate(ctx)
		if err != nil {
			return err
		}
		target := written.of(field.Field)
		filled := reflect.ValueOf(value)
		if !filled.IsValid() {
			target.SetZero()
		} else {
			target.Set(filled)
		}
		if field.Field.Extra {
			written.filled = append(written.filled, field.Field.Column)
			continue
		}
		written.inputs = append(written.inputs, field)
	}

	return nil
}

func (r *resource) apply(record any, written written) {
	if written.input != nil {
		r.withoutPages.input.fill(written.input, record)
		return
	}
	target := reflect.ValueOf(record).Elem()
	for _, input := range written.inputs {
		target.FieldByIndex(input.Field.Index).Set(written.scratch.Elem().FieldByIndex(input.Field.Index))
	}
}

// A column that the record's JSON leaves out, such as a password's hash, is
// compared by its value and masked unless it is null, as is a password.
func (r *resource) changes(before, after any, written written) ([]FieldChange, error) {
	if !r.hasPages() {
		return r.representedChanges(before, after)
	}
	old := schema.ResourceRecord{}
	if before != nil {
		var err error
		if old, err = wire.Record(before); err != nil {
			return nil, err
		}
	}
	current, err := wire.Record(after)
	if err != nil {
		return nil, err
	}
	var changes []FieldChange
	for _, input := range written.inputs {
		column := input.Field.Column
		change := FieldChange{Field: column, Old: jsontext.Value("null")}
		if value, ok := current[column]; ok {
			change.New = value
			if before != nil {
				if previous, ok := old[column]; ok {
					change.Old = previous
				}
				if bind.SameJSON(change.Old, change.New) {
					continue
				}
			}
		} else {
			next := maskedOf(after, input.Field)
			change.New = next.shown()
			if before != nil {
				previous := maskedOf(before, input.Field)
				if reflect.DeepEqual(previous.value, next.value) {
					continue
				}
				change.Old = previous.shown()
			}
		}
		changes = append(changes, change)
	}

	return recordedChanges(r.resolved.inputs, changes), nil
}

type maskedValue struct {
	value any
}

func maskedOf(record any, field bind.Field) maskedValue {
	value := reflect.ValueOf(record)
	if value.Kind() != reflect.Pointer || value.IsNil() {
		return maskedValue{}
	}
	column, err := value.Elem().FieldByIndexErr(field.Index)
	if err != nil || !column.CanInterface() || column.Kind() == reflect.Pointer && column.IsNil() {
		return maskedValue{}
	}

	return maskedValue{value: column.Interface()}
}

func (s maskedValue) shown() jsontext.Value {
	if s.value == nil {
		return jsontext.Value("null")
	}

	return masked
}

// The rows of a related value that the edit page's version hashes change without the record, so the version is a hash
// of the record's own and of its attributes, which hold them.
func (r *resource) formVersion(ctx context.Context, record any) (schema.StoredVersion, error) {
	version, err := r.recordVersion(ctx, record)
	if err != nil || !r.hashesRelated() {
		return version, err
	}
	attributes, err := r.versionedAttributes(ctx, record, true)
	if err != nil {
		return schema.StoredVersion{}, err
	}

	return hashVersion(ctx, []any{version, attributes})
}

// A cell of the list and an undo carry the record's own version, since they write no value that the page's version
// hashes beside it.
func (r *resource) sameVersion(ctx context.Context, record any, w write) (schema.StoredVersion, bool, error) {
	version, err := r.formVersion(ctx, record)
	if err != nil || version.String() == w.version || !r.hashesRelated() {
		return version, version.String() == w.version, err
	}
	if r.writesHashed(w.values) {
		return version, false, nil
	}
	own, err := r.recordVersion(ctx, record)

	return version, own.String() == w.version, err
}

// The version column, or else updated_at, or else a hash of the record's attributes as they version it. A record is
// encoded only when neither its store, its version's column nor its updated_at versions it.
func (r *resource) recordVersion(ctx context.Context, record any) (schema.StoredVersion, error) {
	if version, ok := r.records.versionOf(record); ok {
		return version, nil
	}
	fields := reflect.ValueOf(record).Elem()
	if r.resolved.versionField != nil {
		return schema.IntVersion(fields.FieldByIndex(r.resolved.versionField.Index).Int()), nil
	}
	if r.resolved.updatedAt != nil {
		encoded, err := json.Marshal(fields.FieldByIndex(r.resolved.updatedAt.Index).Interface())
		if err != nil {
			return schema.StoredVersion{}, err
		}
		var stamp string
		if json.Unmarshal(encoded, &stamp) == nil && stamp != "" {
			return schema.StringVersion(stamp), nil
		}
	}
	attributes, err := r.versionedAttributes(ctx, record, false)
	if err != nil {
		return schema.StoredVersion{}, err
	}

	return hashVersion(ctx, attributes)
}

// A client that could compute the hash would check its guesses at a value that it doesn't see, so the application's key
// keys it: the oldest of its keys, so that a form which was open as they rotated still saves.
func hashVersion(ctx context.Context, of any) (schema.StoredVersion, error) {
	// A raw value, such as a join row's, holds its members in the order its map gave them.
	encoded, err := json.Marshal(of, json.Deterministic(true), jsontext.ReorderRawObjects(true))
	if err != nil {
		return schema.StoredVersion{}, err
	}
	encrypter, err := crypt.From(ctx)
	if err != nil {
		return schema.StoredVersion{}, err
	}
	keys := encrypter.Keys()
	hash := hmac.New(sha256.New, keys[len(keys)-1])
	hash.Write(encoded)

	return schema.StringVersion(hex.EncodeToString(hash.Sum(nil)[:8])), nil
}

func setField(field reflect.Value, value any) error {
	v := reflect.ValueOf(value)
	target := field.Type()
	if target.Kind() == reflect.Pointer {
		target = target.Elem()
	}
	if !v.Type().ConvertibleTo(target) {
		return fmt.Errorf("a field of type %s doesn't hold the tenant's key, of type %s", field.Type(), v.Type())
	}
	converted := v.Convert(target)
	if field.Kind() == reflect.Pointer {
		pointer := reflect.New(target)
		pointer.Elem().Set(converted)
		converted = pointer
	}
	field.Set(converted)

	return nil
}

func panelOf(ctx context.Context) string {
	if panel, ok := ctx.Value(panelKey{}).(*panel); ok {
		return panel.path
	}

	return ""
}
