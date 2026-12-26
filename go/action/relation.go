package action

import (
	"context"
	"fmt"
	"reflect"

	"go.laravel.com/auth"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/rows"
)

// CreateAction is a relation manager's header action that creates a related
// record in a modal of the manager's form, with the owner's key filled in,
// for the users whom the related resource's policy lets create one. A
// record created through a relation with a join table is attached to the
// owner.
type CreateAction struct {
	builtin[*CreateAction]

	create func(ctx context.Context, record any) (any, error)
	// The type of CreateFunc's write, which the manager's model must take.
	writes reflect.Type
}

// NewCreateAction returns a relation manager's built-in Create, labelled
// "New".
func NewCreateAction() *CreateAction {
	a := &CreateAction{builtin: builtin[*CreateAction]{kind: bind.BuiltinCreate}}
	a.trigger.self, a.modal.self, a.actionBinding = a, a, bind.PlacedAction(a.bindAction)

	return a
}

// CreateFunc creates the related record through write in place of the
// model's insert, for this manager alone, such as a tag that the owner's
// title has already, which write returns rather than a second one. The
// related resource's own create keeps its insert. write receives the
// record that the modal's valid values fill, as MutateBeforeCreate changes
// them, with the tenant's key and a has_one or has_many relation's foreign
// key set, or a morph_many relation's type and key, between the manager's
// create hooks and in its transaction. The record that it returns is the one
// that the manager relates to the owner, attaching it through a relation
// with a join table.
func (a *CreateAction) CreateFunc[M any](write func(ctx context.Context, record *M) (*M, error)) *CreateAction {
	a.writes = reflect.TypeOf(write)
	a.create = func(ctx context.Context, record any) (any, error) {
		created, err := write(ctx, rows.As[M](record))

		return rows.Held(created), err
	}

	return a
}

func (a *CreateAction) bindAction(target bind.ActionTarget) (bind.ActionItem, error) {
	action := a.bind(bind.ActionPage)
	if a.create != nil {
		if want := reflect.FuncOf([]reflect.Type{reflect.TypeFor[context.Context](), reflect.PointerTo(target.Model)}, []reflect.Type{reflect.PointerTo(target.Model), reflect.TypeFor[error]()}, false); a.writes != want {
			return bind.ActionItem{}, fmt.Errorf("its CreateFunc's write is of type %s: the manager's records are %s, so give it a %s", a.writes, target.Model.Name(), want)
		}
		action.Create = a.create
	}

	return bind.ActionItem{Action: action}, nil
}

type picker[Self any] struct {
	self   Self
	picked bind.Picker
}

// Preload loads the picker's first options when its modal opens, rather
// than as the user types.
func (p *picker[Self]) Preload() Self {
	p.picked.Preload = true

	return p.self
}

// PickFromTable lets the user pick the records from the related resource's
// table too, in a modal over this one: its columns, search, sort, filters
// and tabs, over the records that the action offers, without its actions.
func (p *picker[Self]) PickFromTable() Self {
	p.picked.TableSelect = true

	return p.self
}

// SearchColumns searches the related model's columns that columns returns
// pointers to as the user types, in place of the manager's record title
// attribute:
//
//	action.NewAttachAction().SearchColumns(func(t *models.Tag) []any { return []any{&t.Handle, &t.Name} })
func (p *picker[Self]) SearchColumns[R any](columns func(record *R) []any) Self {
	p.picked.Search = bind.RelatedAllBy(columns)

	return p.self
}

// Scope keeps the records that the picker offers, and that a run may link,
// to those that scope keeps of the related resource's, such as the drafts
// alone:
//
//	action.NewAssociateAction().Scope(models.Drafts)
//
// The manager checks R against its related model when the panel registers.
func (p *picker[Self]) Scope[R any](scope func(query *model.Builder[R]) *model.Builder[R]) Self {
	p.picked.Narrowed.Scope = bind.ScopeOf(scope)

	return p.self
}

// QueryFunc narrows the records as Scope does, for the request on ctx and
// its user:
//
//	action.NewAssociateAction().QueryFunc(func(ctx context.Context, query *model.Builder[models.Post], user *models.User) (*model.Builder[models.Post], error) {
//		return query.WhereEq("author_id", user.ID), nil
//	})
//
// The manager checks R against its related model and U against the panel's
// user when the panel registers.
func (p *picker[Self]) QueryFunc[R any, U auth.Authenticatable](narrow func(ctx context.Context, query *model.Builder[R], user *U) (*model.Builder[R], error)) Self {
	p.picked.Narrowed.Query = bind.QueryOf(narrow)

	return p.self
}

// AttachAction is a relation manager's header action that attaches existing
// records to the owner through its belongs_to_many, morph_to_many or
// morphed_by_many relation's join table, for the users whom the related
// resource's policy lets update each of them. Its modal picks them among the
// related resource's records that the owner has none of yet.
type AttachAction struct {
	builtin[*AttachAction]
	picker[*AttachAction]
}

// NewAttachAction returns a relation manager's built-in Attach.
func NewAttachAction() *AttachAction {
	a := &AttachAction{builtin: builtin[*AttachAction]{kind: bind.BuiltinAttach}}
	a.trigger.self, a.modal.self, a.self, a.actionBinding = a, a, a, bind.PlacedAction(a.bindAction)

	return a
}

// AllowDuplicates offers the records that the owner has already too, which
// a run links again, for a join table that holds a pair more than once.
func (a *AttachAction) AllowDuplicates() *AttachAction {
	a.picked.AllowDuplicates = true

	return a
}

func (a *AttachAction) bindAction(bind.ActionTarget) (bind.ActionItem, error) {
	action := a.bind(bind.ActionPage)
	action.Picker = &a.picked

	return bind.ActionItem{Action: action}, nil
}

// AssociateAction is a relation manager's header action that associates
// existing records with the owner by setting their foreign key, the
// has_many relation's, or a morph_many relation's type and key, for the
// users whom the related resource's policy lets update each of them. Its
// modal picks them among the related resource's records that the owner has
// none of yet.
type AssociateAction struct {
	builtin[*AssociateAction]
	picker[*AssociateAction]
}

// NewAssociateAction returns a relation manager's built-in Associate.
func NewAssociateAction() *AssociateAction {
	a := &AssociateAction{builtin: builtin[*AssociateAction]{kind: bind.BuiltinAssociate}}
	a.trigger.self, a.modal.self, a.self, a.actionBinding = a, a, a, bind.PlacedAction(a.bindAction)

	return a
}

func (a *AssociateAction) bindAction(bind.ActionTarget) (bind.ActionItem, error) {
	action := a.bind(bind.ActionPage)
	action.Picker = &a.picked

	return bind.ActionItem{Action: action}, nil
}

// DetachAction is a relation manager's row action that detaches a record
// from the owner, once the user confirms, by deleting its row of the
// belongs_to_many relation's join table, for the users whom the related
// resource's policy lets update it. The record itself stays.
type DetachAction struct {
	builtin[*DetachAction]
	visibility[*DetachAction]
}

// NewDetachAction returns a relation manager's built-in Detach.
func NewDetachAction() *DetachAction {
	a := &DetachAction{builtin: builtin[*DetachAction]{kind: bind.BuiltinDetach}}
	a.trigger.self, a.modal.self, a.self, a.actionBinding = a, a, a, bind.PlacedAction(a.bindAction)

	return a
}

func (a *DetachAction) bindAction(target bind.ActionTarget) (bind.ActionItem, error) {
	return a.shown(a.bind(bind.ActionRecord), target)
}

// DetachBulkAction is a relation manager's toolbar action that detaches the
// selected records that the related resource's policy lets the user update,
// once they confirm.
type DetachBulkAction struct {
	builtin[*DetachBulkAction]
	visibility[*DetachBulkAction]
}

// NewDetachBulkAction returns a relation manager's built-in bulk Detach.
func NewDetachBulkAction() *DetachBulkAction {
	a := &DetachBulkAction{builtin: builtin[*DetachBulkAction]{kind: bind.BuiltinDetach}}
	a.trigger.self, a.modal.self, a.self, a.actionBinding = a, a, a, bind.PlacedAction(a.bindAction)

	return a
}

func (a *DetachBulkAction) bindAction(target bind.ActionTarget) (bind.ActionItem, error) {
	return a.shown(a.bind(bind.ActionBulk), target)
}

// DissociateAction is a relation manager's row action that dissociates a
// record from the owner, once the user confirms, by clearing its foreign
// key, or a morph_many relation's type and key, which must hold NULL, for
// the users whom the related resource's policy lets update it. The record
// itself stays.
type DissociateAction struct {
	builtin[*DissociateAction]
	visibility[*DissociateAction]
}

// NewDissociateAction returns a relation manager's built-in Dissociate.
func NewDissociateAction() *DissociateAction {
	a := &DissociateAction{builtin: builtin[*DissociateAction]{kind: bind.BuiltinDissociate}}
	a.trigger.self, a.modal.self, a.self, a.actionBinding = a, a, a, bind.PlacedAction(a.bindAction)

	return a
}

func (a *DissociateAction) bindAction(target bind.ActionTarget) (bind.ActionItem, error) {
	return a.shown(a.bind(bind.ActionRecord), target)
}

// DissociateBulkAction is a relation manager's toolbar action that
// dissociates the selected records that the related resource's policy lets
// the user update, once they confirm.
type DissociateBulkAction struct {
	builtin[*DissociateBulkAction]
	visibility[*DissociateBulkAction]
}

// NewDissociateBulkAction returns a relation manager's built-in bulk
// Dissociate.
func NewDissociateBulkAction() *DissociateBulkAction {
	a := &DissociateBulkAction{builtin: builtin[*DissociateBulkAction]{kind: bind.BuiltinDissociate}}
	a.trigger.self, a.modal.self, a.self, a.actionBinding = a, a, a, bind.PlacedAction(a.bindAction)

	return a
}

func (a *DissociateBulkAction) bindAction(target bind.ActionTarget) (bind.ActionItem, error) {
	return a.shown(a.bind(bind.ActionBulk), target)
}
