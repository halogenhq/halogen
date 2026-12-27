package action

import (
	"context"
	"fmt"
	"reflect"
	"unsafe"

	"go.laravel.com/db"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/rows"
)

type builtin[Self any] struct {
	actionBinding
	trigger[Self]
	modal[Self]

	kind    bind.Builtin
	inModal bool
}

// InModal opens the record in a modal over the list, rather than going to
// its page.
func (b *builtin[Self]) InModal() Self {
	b.inModal = true

	return b.trigger.self
}

func (b *builtin[Self]) bind(kind bind.ActionKind) *bind.Action {
	action := bind.NewBuiltinAction(b.kind, kind)
	if b.label != "" {
		action.LabelKey = ""
	}
	b.trigger.apply(&action.Schema, "")
	b.bindLabel(action)
	b.modal.apply(action)
	flag(&action.Schema.InModal, b.inModal)

	return action
}

type visibility[Self any] struct {
	self  Self
	check bind.RecordCheck
}

// VisibleFunc shows the action on the records for which visible holds, and
// hides it on the others. A run on a hidden record is refused, and a bulk
// run skips it:
//
//	action.NewDeleteAction().VisibleFunc(func(p *models.Product) bool {
//		return p.Status == models.ProductStatusDraft
//	})
//
// A resource's edit and View pages open for the users whom its policy
// allows, whether or not Edit and View show on the record.
func (v *visibility[Self]) VisibleFunc[M any](visible func(record *M) bool) Self {
	v.check = bind.NewRecordCheck(visible)

	return v.self
}

func (v *visibility[Self]) shown(action *bind.Action, target bind.ActionTarget) (bind.ActionItem, error) {
	if err := v.check.ShowOn(action, target); err != nil {
		return bind.ActionItem{}, err
	}

	return bind.ActionItem{Action: action}, nil
}

// EditAction is the built-in action that goes to a record's edit page,
// which the policy's Update allows.
type EditAction struct {
	builtin[*EditAction]
	visibility[*EditAction]

	save func(ctx context.Context, record any, values db.Values) error
	// The type of SaveFunc's write, which the resource's model must take.
	writes reflect.Type
}

// NewEditAction returns the built-in Edit.
func NewEditAction() *EditAction {
	a := &EditAction{builtin: builtin[*EditAction]{kind: bind.BuiltinEdit}}
	a.trigger.self, a.modal.self, a.self, a.actionBinding = a, a, a, bind.PlacedAction(a.bindAction)

	return a
}

// SaveFunc saves the record through write in place of the model's update,
// where the action edits in a modal: a simple resource's list and a
// relation manager's rows. A resource whose Edit opens its edit page fails
// to boot with it. The save still authorizes, checks the version,
// validates, runs MutateBeforeSave and BeforeSave and opens the
// transaction, then calls write with the record as it is stored and the
// columns that the form writes, by name, as model.Update takes them, which
// write saves and reads back into record, then runs AfterSave, the write
// events and the activity log:
//
//	action.NewEditAction().SaveFunc(func(ctx context.Context, tag *models.Tag, values db.Values) error {
//		return model.Update(ctx, tag, values)
//	})
func (a *EditAction) SaveFunc[M any](write func(ctx context.Context, record *M, values db.Values) error) *EditAction {
	a.writes = reflect.TypeOf(write)
	a.save = func(ctx context.Context, record any, values db.Values) error {
		return write(ctx, rows.As[M](record), values)
	}

	return a
}

func (a *EditAction) bindAction(target bind.ActionTarget) (bind.ActionItem, error) {
	action := a.bind(bind.ActionRecord)
	if a.save != nil {
		if err := checkWrite(a.writes, target.Model, "SaveFunc", reflect.TypeFor[db.Values]()); err != nil {
			return bind.ActionItem{}, err
		}
		action.Save = a.save
	}

	return a.shown(action, target)
}

func checkWrite(write, model reflect.Type, setter string, args ...reflect.Type) error {
	if model == nil {
		return nil
	}
	in := append([]reflect.Type{reflect.TypeFor[context.Context](), reflect.PointerTo(model)}, args...)
	if want := reflect.FuncOf(in, []reflect.Type{reflect.TypeFor[error]()}, false); write != want {
		return fmt.Errorf("its %s's write is of type %s: the records are %s, so give it a %s", setter, write, model.Name(), want)
	}

	return nil
}

// ViewAction is the built-in action that goes to a record's View page,
// which the policy's View allows.
type ViewAction struct {
	builtin[*ViewAction]
	visibility[*ViewAction]
}

// NewViewAction returns the built-in View.
func NewViewAction() *ViewAction {
	a := &ViewAction{builtin: builtin[*ViewAction]{kind: bind.BuiltinView}}
	a.trigger.self, a.modal.self, a.self, a.actionBinding = a, a, a, bind.PlacedAction(a.bindAction)

	return a
}

func (a *ViewAction) bindAction(target bind.ActionTarget) (bind.ActionItem, error) {
	return a.shown(a.bind(bind.ActionRecord), target)
}

// DeleteAction is the built-in action that deletes a record, once the user
// confirms, which the policy's Delete allows, and goes to the list.
type DeleteAction struct {
	builtin[*DeleteAction]
	visibility[*DeleteAction]

	delete func(ctx context.Context, record any) error
	// The type of DeleteFunc's write, which the resource's model must take.
	writes reflect.Type
	write  unsafe.Pointer
}

// NewDeleteAction returns the built-in Delete.
func NewDeleteAction() *DeleteAction {
	a := &DeleteAction{builtin: builtin[*DeleteAction]{kind: bind.BuiltinDelete}}
	a.trigger.self, a.modal.self, a.self, a.actionBinding = a, a, a, bind.PlacedAction(a.bindAction)

	return a
}

// DeleteFunc deletes the record through write in place of the model's
// delete, for this action and not the bulk one, such as a record that its
// domain retires rather than deletes. The delete still authorizes, opens the
// transaction and runs BeforeDelete, then calls write with the record, and
// runs the delete's event and AfterDelete.
//
// The Delete actions of a resource's rows and its record pages' headers
// share one URL, so the resource boots only when each has the same write: a
// function, or one variable that holds a closure or a method value. The edit
// page has a Delete unless the resource sets EditHeaderActions.
func (a *DeleteAction) DeleteFunc[M any](write func(ctx context.Context, record *M) error) *DeleteAction {
	a.writes = reflect.TypeOf(write)
	a.delete = func(ctx context.Context, record any) error { return write(ctx, rows.As[M](record)) }
	// A func value points at its closure, and reflect's Pointer at the code alone, which closures over two values share.
	a.write = *(*unsafe.Pointer)(unsafe.Pointer(&write))

	return a
}

func (a *DeleteAction) bindAction(target bind.ActionTarget) (bind.ActionItem, error) {
	action := a.bind(bind.ActionRecord)
	if a.delete != nil {
		if err := checkWrite(a.writes, target.Model, "DeleteFunc"); err != nil {
			return bind.ActionItem{}, err
		}
		action.Delete, action.DeleteWrite = a.delete, a.write
	}

	return a.shown(action, target)
}

// DeleteBulkAction is the built-in bulk action that deletes the selected
// records that the policy's Delete allows, once the user confirms.
type DeleteBulkAction struct {
	builtin[*DeleteBulkAction]
	visibility[*DeleteBulkAction]
}

// NewDeleteBulkAction returns the built-in bulk Delete.
func NewDeleteBulkAction() *DeleteBulkAction {
	a := &DeleteBulkAction{builtin: builtin[*DeleteBulkAction]{kind: bind.BuiltinDelete}}
	a.trigger.self, a.modal.self, a.self, a.actionBinding = a, a, a, bind.PlacedAction(a.bindAction)

	return a
}

func (a *DeleteBulkAction) bindAction(target bind.ActionTarget) (bind.ActionItem, error) {
	return a.shown(a.bind(bind.ActionBulk), target)
}

// RestoreAction takes records out of the trash.
type RestoreAction struct {
	builtin[*RestoreAction]
	visibility[*RestoreAction]
}

// NewRestoreAction returns the built-in record action.
func NewRestoreAction() *RestoreAction {
	a := &RestoreAction{builtin: builtin[*RestoreAction]{kind: bind.BuiltinRestore}}
	a.trigger.self, a.modal.self, a.self, a.actionBinding = a, a, a, bind.PlacedAction(a.bindAction)
	return a
}

func (a *RestoreAction) bindAction(target bind.ActionTarget) (bind.ActionItem, error) {
	return a.shown(a.bind(bind.ActionRecord), target)
}

// RestoreBulkAction takes records out of the trash.
type RestoreBulkAction struct {
	builtin[*RestoreBulkAction]
	visibility[*RestoreBulkAction]
}

// NewRestoreBulkAction returns the built-in bulk action.
func NewRestoreBulkAction() *RestoreBulkAction {
	a := &RestoreBulkAction{builtin: builtin[*RestoreBulkAction]{kind: bind.BuiltinRestore}}
	a.trigger.self, a.modal.self, a.self, a.actionBinding = a, a, a, bind.PlacedAction(a.bindAction)
	return a
}

func (a *RestoreBulkAction) bindAction(target bind.ActionTarget) (bind.ActionItem, error) {
	return a.shown(a.bind(bind.ActionBulk), target)
}

// ForceDeleteAction permanently deletes records in the trash.
type ForceDeleteAction struct {
	builtin[*ForceDeleteAction]
	visibility[*ForceDeleteAction]
}

// NewForceDeleteAction returns the built-in record action.
func NewForceDeleteAction() *ForceDeleteAction {
	a := &ForceDeleteAction{builtin: builtin[*ForceDeleteAction]{kind: bind.BuiltinForceDelete}}
	a.trigger.self, a.modal.self, a.self, a.actionBinding = a, a, a, bind.PlacedAction(a.bindAction)
	return a
}

func (a *ForceDeleteAction) bindAction(target bind.ActionTarget) (bind.ActionItem, error) {
	return a.shown(a.bind(bind.ActionRecord), target)
}

// ForceDeleteBulkAction permanently deletes records in the trash.
type ForceDeleteBulkAction struct {
	builtin[*ForceDeleteBulkAction]
	visibility[*ForceDeleteBulkAction]
}

// NewForceDeleteBulkAction returns the built-in bulk action.
func NewForceDeleteBulkAction() *ForceDeleteBulkAction {
	a := &ForceDeleteBulkAction{builtin: builtin[*ForceDeleteBulkAction]{kind: bind.BuiltinForceDelete}}
	a.trigger.self, a.modal.self, a.self, a.actionBinding = a, a, a, bind.PlacedAction(a.bindAction)
	return a
}

func (a *ForceDeleteBulkAction) bindAction(target bind.ActionTarget) (bind.ActionItem, error) {
	return a.shown(a.bind(bind.ActionBulk), target)
}

// ReplicateAction is the built-in action that copies a record through the
// resource's create, once the user confirms, for the users whom the
// policy's View and Create allow and whom its Replicate, if set, doesn't
// refuse, then goes to the copy's edit page. The copy
// starts from the record's values of the create's fields, without
// passwords and files, which stay the record's own, leaves out
// ExcludedAttributes and takes what MutateRecordDataFunc changes. The create's validation, hooks and
// RecordCreated follow, as for the create page's save, so an invalid copy,
// such as one whose unique slug the record holds, is a 422 that writes
// nothing. The items of a repeater over a relationship stay the record's
// own unless CopiedItems names it, and a related value that copies itself,
// such as a media collection's files, goes to the copy unless
// ExcludedAttributes names it or the user may not see or change its field:
//
//	action.NewReplicateAction().Label("Duplicate as next month's meetup").
//		CopiedItems(func(m *models.Meetup) []any { return []any{&m.AgendaItems} }).
//		ExcludedAttributes(func(m *models.Meetup) []any { return []any{&m.Photos} }).
//		MutateRecordDataFunc(func(data *form.FormData[models.Meetup], meetup *models.Meetup) {
//			data.Set(&data.Record().StartsAt, meetup.StartsAt.AddDate(0, 1, 0))
//		})
type ReplicateAction struct {
	builtin[*ReplicateAction]
	visibility[*ReplicateAction]

	excluded any
	items    any
	mutate   func(copied any, values *bind.FormValues, record any)
	// The type of MutateRecordDataFunc's function, which the resource's model must take.
	mutates reflect.Type
}

// NewReplicateAction returns the built-in Replicate.
func NewReplicateAction() *ReplicateAction {
	a := &ReplicateAction{builtin: builtin[*ReplicateAction]{kind: bind.BuiltinReplicate}}
	a.trigger.self, a.modal.self, a.self, a.actionBinding = a, a, a, bind.PlacedAction(a.bindAction)

	return a
}

// ExcludedAttributes leaves the fields that fields returns of p, a probe of
// the model, out of the copy: a column's value, which the create form's
// defaults, or MutateRecordDataFunc, fill, the choices of a belongs-to-many
// field, by its relationship, and a related value that copies itself, such as
// a media collection's files, which the copy goes without.
func (a *ReplicateAction) ExcludedAttributes[M any](fields func(p *M) []any) *ReplicateAction {
	a.excluded = fields

	return a
}

// CopiedItems gives the copy the items of the create form's repeaters over the
// relationships that fields returns of p, a probe of the model: those of a
// has-many repeater as new records, with the items of the repeaters in them,
// and the links of a belongs-to-many repeater with their join rows' values.
// The items keep their order and go through the rules, the hooks and the
// related resource's policy as those of a new record do. One of the policy's
// Create denials leaves the repeater's items behind, and the toast names them.
func (a *ReplicateAction) CopiedItems[M any](fields func(p *M) []any) *ReplicateAction {
	a.items = fields

	return a
}

// MutateRecordDataFunc changes the values that the copy takes from record
// before the create runs on them, as next month's meetup moves the dates
// of this one.
func (a *ReplicateAction) MutateRecordDataFunc[M any](mutate func(data *form.FormData[M], record *M)) *ReplicateAction {
	a.mutates = reflect.TypeOf(mutate)
	a.mutate = func(copied any, values *bind.FormValues, record any) {
		data := &form.FormData[M]{}
		data.Hold(rows.As[M](copied), values)
		mutate(data, rows.As[M](record))
	}

	return a
}

// fieldsOf returns the pointers that fields, the function that setter took, returns of the target's probe.
func fieldsOf(target bind.ActionTarget, setter string, fields any) ([]any, error) {
	if fields == nil {
		return nil, nil
	}
	pick := reflect.ValueOf(fields)
	if target.Probe == nil || pick.Type() != reflect.FuncOf([]reflect.Type{reflect.PointerTo(target.Model)}, []reflect.Type{reflect.TypeFor[[]any]()}, false) {
		return nil, fmt.Errorf("its %s takes the fields of a %T: the records are %s", setter, fields, target.Model.Name())
	}

	return pick.Call([]reflect.Value{reflect.ValueOf(target.Probe.Value())})[0].Interface().([]any), nil
}

func (a *ReplicateAction) bindAction(target bind.ActionTarget) (bind.ActionItem, error) {
	action := a.bind(bind.ActionRecord)
	excluded, err := fieldsOf(target, "ExcludedAttributes", a.excluded)
	if err != nil {
		return bind.ActionItem{}, err
	}
	for _, field := range excluded {
		resolved, err := target.Probe.Resolve(field)
		if err == nil {
			action.Excluded = append(action.Excluded, resolved.Column)
			continue
		}
		if relation, err := target.Probe.Relation(field); err == nil {
			action.Excluded = append(action.Excluded, relation.Name)
			continue
		}
		related, relatedErr := target.Probe.ResolveRelated(field)
		if relatedErr != nil {
			return bind.ActionItem{}, fmt.Errorf("its ExcludedAttributes: %w", err)
		}
		action.ExcludedRelatedValues = append(action.ExcludedRelatedValues, related.Column)
	}
	items, err := fieldsOf(target, "CopiedItems", a.items)
	if err != nil {
		return bind.ActionItem{}, err
	}
	for _, field := range items {
		relation, err := target.Probe.Relation(field)
		if err != nil {
			return bind.ActionItem{}, fmt.Errorf("its CopiedItems: %w", err)
		}
		action.CopiedItems = append(action.CopiedItems, relation.Name)
	}
	if a.mutate != nil {
		if a.mutates.In(1) != reflect.PointerTo(target.Model) {
			return bind.ActionItem{}, fmt.Errorf("its MutateRecordDataFunc is of type %s: the records are %s", a.mutates, target.Model.Name())
		}
		action.Mutate = a.mutate
	}

	return a.shown(action, target)
}
