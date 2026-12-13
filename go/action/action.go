// Package action declares the actions of a Halogen resource's pages: typed
// operations with their authorization, input, handler and result. An action
// is a Go type whose methods declare it, which a resource lists with the
// constructor of its kind:
//
//	type Publish struct{}
//
//	func (Publish) Definition(d *action.Definition[models.Post, struct{}]) *action.Definition[models.Post, struct{}] {
//		return d.Icon("send").RequiresConfirmation()
//	}
//
//	func (Publish) Authorize(ctx context.Context, user *models.User, post *models.Post) error {
//		return policies.PublishPost(post)(ctx, user)
//	}
//
//	func (Publish) Handle(ctx context.Context, post *models.Post, user *models.User, _ struct{}) (*action.Result, error) {
//		return action.Success("Published."), model.Update(ctx, post, db.Values{"published": true})
//	}
//
//	resource.RecordActions(action.NewRecordAction(Publish{}), action.NewEditAction(), action.NewDeleteAction())
//
// An action's ID comes from its type's name by the contract's naming rule,
// Publish's "publish", unless its definition names one.
package action

import (
	"context"
	"encoding/json/jsontext"
	"fmt"
	"reflect"

	"go.laravel.com/auth"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/validate"
	"halogenhq.dev/halogen/schema"
)

// Record is an action on one record of the model M, for the user U, with
// the input I that its modal collects, struct{} for none.
type Record[M, U, I any] interface {
	// Definition sets how the action shows and what its modal collects.
	Definition(d *Definition[M, I]) *Definition[M, I]
	// Authorize says whether user may run the action on record: nil to
	// allow, or the policy's denial, whose message the page shows.
	Authorize(ctx context.Context, user *U, record *M) error
	// Handle runs the action on record, with the modal's validated input.
	Handle(ctx context.Context, record *M, user *U, input I) (*Result, error)
}

// RecordAction is a record action that a resource lists among its row's or
// its record page's actions.
type RecordAction[M, U, I any] struct {
	trigger[*RecordAction[M, U, I]]
	modal[*RecordAction[M, U, I]]

	action  Record[M, U, I]
	footers []func(target bind.ActionTarget) (*bind.Action, error)
}

// NewRecordAction returns the record action that action declares.
//
// Its trigger and modal setters change how the action shows in this place
// over what its definition sets:
//
//	action.NewRecordAction(Feature{}).Badge().Color(halogen.ColorInfo)
func NewRecordAction[M, U, I any](action Record[M, U, I]) *RecordAction[M, U, I] {
	a := &RecordAction[M, U, I]{action: action}
	a.trigger.self, a.modal.self = a, a

	return a
}

// BindAction binds the action over its resource.
func (a *RecordAction[M, U, I]) BindAction(target bind.ActionTarget) (bind.ActionItem, error) {
	name := nameOf(a.action)
	if err := checkTarget[M, U](target, name); err != nil {
		return bind.ActionItem{}, err
	}
	definition := a.action.Definition(newDefinition[M, I]())
	bound, err := definition.bind(name)
	if err != nil {
		return bind.ActionItem{}, err
	}
	if definition.atomic {
		return bind.ActionItem{}, fmt.Errorf("the record action %s runs on one record: only a bulk action runs atomically", bound.Schema.Name)
	}
	if err := definition.bindCountBadge(bound, target.User, false); err != nil {
		return bind.ActionItem{}, err
	}
	a.trigger.apply(&bound.Schema, "")
	a.bindLabel(bound)
	a.modal.apply(&bound.Schema)
	bound.Kind = bind.ActionRecord
	bound.Type = TypeOf(a.action)
	bound.Authorize = func(ctx context.Context, record any) error {
		return a.action.Authorize(ctx, auth.User[U](ctx), record.(*M))
	}
	bound.Handle = func(ctx context.Context, record any, input any) (*bind.Result, error) {
		result, err := a.action.Handle(ctx, record.(*M), auth.User[U](ctx), input.(I))
		return result.bound(), err
	}
	if err := a.bindFooters(bound, target); err != nil {
		return bind.ActionItem{}, err
	}

	return bind.ActionItem{Action: bound}, nil
}

// Bulk is an action on each selected record of the model M, for the user
// U, with the input I that its modal collects once for every record.
type Bulk[M, U, I any] interface {
	// Definition sets how the action shows and what its modal collects. Its
	// VisibleFunc and DisabledFunc skip the records they hide or disable.
	Definition(d *Definition[M, I]) *Definition[M, I]
	// Authorize says whether user may run the action on record; a record
	// that it denies is skipped, with the denial's message as the reason.
	Authorize(ctx context.Context, user *U, record *M) error
	// Handle runs the action on record, one of the selected records. It
	// returns Skip or Fail to tell why it didn't run on the record.
	Handle(ctx context.Context, record *M, user *U, input I) error
}

// BulkAction is a bulk action that a resource lists in its table's toolbar.
type BulkAction[M, U, I any] struct {
	trigger[*BulkAction[M, U, I]]
	modal[*BulkAction[M, U, I]]

	action bulkDefinition[M, U, I]
}

// NewBulkAction returns the bulk action that action declares.
func NewBulkAction[M, U, I any](action Bulk[M, U, I]) *BulkAction[M, U, I] {
	a := &BulkAction[M, U, I]{action: action}
	a.trigger.self, a.modal.self = a, a

	return a
}

// BindAction binds the action over its resource.
func (a *BulkAction[M, U, I]) BindAction(target bind.ActionTarget) (bind.ActionItem, error) {
	name := nameOf(a.action)
	if err := checkTarget[M, U](target, name); err != nil {
		return bind.ActionItem{}, err
	}
	definition := a.action.Definition(newDefinition[M, I]())
	bound, err := definition.bind(name)
	if err != nil {
		return bind.ActionItem{}, err
	}
	if definition.downloads {
		return bind.ActionItem{}, fmt.Errorf("the bulk action %s runs on the selected records: only a record action downloads", bound.Schema.Name)
	}
	if definition.optimisticFunc != nil {
		return bind.ActionItem{}, fmt.Errorf("the bulk action %s runs on the selected records, which have no one row to read a patch from: give it the same patch for every record with Optimistic", bound.Schema.Name)
	}
	if bound.Content != nil {
		return bind.ActionItem{}, fmt.Errorf("the bulk action %s runs on the selected records, so its modal shows no one record's content: remove its Content", bound.Schema.Name)
	}
	if err := definition.recordStyleProblem(bound.Schema.Name, "the selected records"); err != nil {
		return bind.ActionItem{}, err
	}
	if err := definition.bindCountBadge(bound, target.User, false); err != nil {
		return bind.ActionItem{}, err
	}
	a.trigger.apply(&bound.Schema, "")
	a.bindLabel(bound)
	a.modal.apply(&bound.Schema)
	bound.Kind = bind.ActionBulk
	// A bulk run's body holds the modal's input beside the selection.
	bound.Prepare = func(r *web.Request) (any, error) {
		if len(definition.inputs) == 0 {
			return *new(I), nil
		}

		return validate.Input[I](r, "input", definition.inputs)
	}
	bound.Authorize = func(ctx context.Context, record any) error {
		return a.action.Authorize(ctx, auth.User[U](ctx), record.(*M))
	}
	if err := a.bindBulkHandler(bound); err != nil {
		return bind.ActionItem{}, err
	}

	return bind.ActionItem{Action: bound}, nil
}

// Form is an action of a resource's form on the model M, for the user U,
// beside a field, in a section or among the form's components, which runs
// on the form's state as the browser holds it and writes nothing of the
// form itself.
type Form[M, U any] interface {
	// Definition sets how the action shows.
	Definition(d *Definition[M, struct{}]) *Definition[M, struct{}]
	// Authorize says whether user may run the action on the form of record,
	// nil on the create page.
	Authorize(ctx context.Context, user *U, record *M) error
	// Handle runs the action on the form's state, which it may change: p
	// is the model whose fields' pointers name the form's fields, as in
	// state.Set(&p.Published, true).
	Handle(ctx context.Context, state *form.State, p *M, user *U) (*Result, error)
}

// FormAction is a form action that a form shows.
type FormAction[M, U any] struct {
	action Form[M, U]
}

// NewFormAction returns the form action that action declares.
func NewFormAction[M, U any](action Form[M, U]) *FormAction[M, U] {
	return &FormAction[M, U]{action: action}
}

// BindFormAction binds the action over the form's model.
func (a *FormAction[M, U]) BindFormAction(probe *bind.Probe) (bind.FormAction, error) {
	name := nameOf(a.action)
	definition := a.action.Definition(newDefinition[M, struct{}]())
	bound, err := definition.bind(name)
	if err != nil {
		return bind.FormAction{}, err
	}
	if model := reflect.TypeFor[M]().Name(); probe.Model() != model {
		return bind.FormAction{}, fmt.Errorf("the %s form action runs on the form of the model %s, not %s", name, model, probe.Model())
	}
	if definition.queued {
		return bind.FormAction{}, fmt.Errorf("the %s form action runs beside a field, as the form changes: only a record or bulk action runs on the queue", name)
	}
	if problem := definition.formActionProblem(); problem != "" {
		return bind.FormAction{}, fmt.Errorf("the %s form action %s", name, problem)
	}
	action := bound.Schema

	return bind.FormAction{
		Schema:    schema.FormAction{Action: action},
		Model:     reflect.TypeFor[M](),
		User:      reflect.TypeFor[U](),
		RateLimit: bound.RateLimit,
		Denied:    bound.Denied,
		Authorize: func(ctx context.Context, record any) error {
			typed, _ := record.(*M)
			return a.action.Authorize(ctx, auth.User[U](ctx), typed)
		},
		Handle: func(ctx context.Context, operation schema.Operation, values map[string]jsontext.Value) (schema.FormStatePatch, *bind.Result, error) {
			var result *Result
			patch, err := form.RunState(ctx, probe, operation, values, func(state *form.State) error {
				var err error
				result, err = a.action.Handle(ctx, state, probe.Value().(*M), auth.User[U](ctx))
				return err
			})

			return patch, result.bound(), err
		},
	}, nil
}
