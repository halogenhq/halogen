package action

import (
	"halogenhq.dev/halogen/internal/bind"
)

// builtin is a built-in action, whose authorization and run the panel gives
// it from the resource's policy and pages.
type builtin[T any] struct {
	trigger[T]
	modal[T]

	kind    bind.Builtin
	inModal bool
}

// InModal opens the record in a modal over the list, rather than going to
// its page.
func (b *builtin[T]) InModal() T {
	b.inModal = true

	return b.trigger.self
}

// bind returns the built-in as Halogen declares it, with what its
// definition sets. Its label is its catalog key's in the request's locale,
// unless the definition sets one.
func (b *builtin[T]) bind(kind bind.ActionKind) *bind.Action {
	action := bind.NewBuiltinAction(b.kind, kind)
	if b.label != "" {
		action.LabelKey = ""
	}
	b.trigger.apply(&action.Schema, "")
	b.trigger.bindLabel(action)
	b.modal.apply(&action.Schema)
	flag(&action.Schema.InModal, b.inModal)

	return action
}

// EditAction is the built-in action that goes to a record's edit page,
// which the policy's Update allows.
type EditAction struct {
	builtin[*EditAction]
}

// NewEditAction returns the built-in Edit.
func NewEditAction() *EditAction {
	a := &EditAction{builtin[*EditAction]{kind: bind.BuiltinEdit}}
	a.trigger.self, a.modal.self = a, a

	return a
}

// BindAction binds the action over its resource.
func (a *EditAction) BindAction(bind.ActionTarget) (bind.ActionItem, error) {
	return bind.ActionItem{Action: a.bind(bind.ActionRecord)}, nil
}

// ViewAction is the built-in action that goes to a record's View page,
// which the policy's View allows.
type ViewAction struct {
	builtin[*ViewAction]
}

// NewViewAction returns the built-in View.
func NewViewAction() *ViewAction {
	a := &ViewAction{builtin[*ViewAction]{kind: bind.BuiltinView}}
	a.trigger.self, a.modal.self = a, a

	return a
}

// BindAction binds the action over its resource.
func (a *ViewAction) BindAction(bind.ActionTarget) (bind.ActionItem, error) {
	return bind.ActionItem{Action: a.bind(bind.ActionRecord)}, nil
}

// DeleteAction is the built-in action that deletes a record, once the user
// confirms, which the policy's Delete allows, and goes to the list.
type DeleteAction struct {
	builtin[*DeleteAction]
}

// NewDeleteAction returns the built-in Delete.
func NewDeleteAction() *DeleteAction {
	a := &DeleteAction{builtin[*DeleteAction]{kind: bind.BuiltinDelete}}
	a.trigger.self, a.modal.self = a, a

	return a
}

// BindAction binds the action over its resource.
func (a *DeleteAction) BindAction(bind.ActionTarget) (bind.ActionItem, error) {
	return bind.ActionItem{Action: a.bind(bind.ActionRecord)}, nil
}

// DeleteBulkAction is the built-in bulk action that deletes the selected
// records that the policy's Delete allows, once the user confirms.
type DeleteBulkAction struct {
	builtin[*DeleteBulkAction]
}

// NewDeleteBulkAction returns the built-in bulk Delete.
func NewDeleteBulkAction() *DeleteBulkAction {
	a := &DeleteBulkAction{builtin[*DeleteBulkAction]{kind: bind.BuiltinDelete}}
	a.trigger.self, a.modal.self = a, a

	return a
}

// BindAction binds the action over its resource.
func (a *DeleteBulkAction) BindAction(bind.ActionTarget) (bind.ActionItem, error) {
	return bind.ActionItem{Action: a.bind(bind.ActionBulk)}, nil
}

// RestoreAction takes records out of the trash.
type RestoreAction struct{ builtin[*RestoreAction] }

// NewRestoreAction returns the built-in record action.
func NewRestoreAction() *RestoreAction {
	a := &RestoreAction{builtin[*RestoreAction]{kind: bind.BuiltinRestore}}
	a.trigger.self, a.modal.self = a, a
	return a
}

// BindAction binds the action over its resource.
func (a *RestoreAction) BindAction(bind.ActionTarget) (bind.ActionItem, error) {
	return bind.ActionItem{Action: a.bind(bind.ActionRecord)}, nil
}

// RestoreBulkAction takes records out of the trash.
type RestoreBulkAction struct{ builtin[*RestoreBulkAction] }

// NewRestoreBulkAction returns the built-in bulk action.
func NewRestoreBulkAction() *RestoreBulkAction {
	a := &RestoreBulkAction{builtin[*RestoreBulkAction]{kind: bind.BuiltinRestore}}
	a.trigger.self, a.modal.self = a, a
	return a
}

// BindAction binds the action over its resource.
func (a *RestoreBulkAction) BindAction(bind.ActionTarget) (bind.ActionItem, error) {
	return bind.ActionItem{Action: a.bind(bind.ActionBulk)}, nil
}

// ForceDeleteAction permanently deletes records in the trash.
type ForceDeleteAction struct{ builtin[*ForceDeleteAction] }

// NewForceDeleteAction returns the built-in record action.
func NewForceDeleteAction() *ForceDeleteAction {
	a := &ForceDeleteAction{builtin[*ForceDeleteAction]{kind: bind.BuiltinForceDelete}}
	a.trigger.self, a.modal.self = a, a
	return a
}

// BindAction binds the action over its resource.
func (a *ForceDeleteAction) BindAction(bind.ActionTarget) (bind.ActionItem, error) {
	return bind.ActionItem{Action: a.bind(bind.ActionRecord)}, nil
}

// ForceDeleteBulkAction permanently deletes records in the trash.
type ForceDeleteBulkAction struct {
	builtin[*ForceDeleteBulkAction]
}

// NewForceDeleteBulkAction returns the built-in bulk action.
func NewForceDeleteBulkAction() *ForceDeleteBulkAction {
	a := &ForceDeleteBulkAction{builtin[*ForceDeleteBulkAction]{kind: bind.BuiltinForceDelete}}
	a.trigger.self, a.modal.self = a, a
	return a
}

// BindAction binds the action over its resource.
func (a *ForceDeleteBulkAction) BindAction(bind.ActionTarget) (bind.ActionItem, error) {
	return bind.ActionItem{Action: a.bind(bind.ActionBulk)}, nil
}
