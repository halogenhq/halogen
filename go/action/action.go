// Package action declares the actions of a Halogen resource's pages: typed
// operations with their authorization, input, handler and result. An action
// is a Go type whose methods declare it, which a resource lists with the
// constructor of its kind, such as [NewRecordAction] beside [NewEditAction].
//
// An action's ID comes from its type's name by the contract's naming rule,
// Publish's "publish", unless its definition names one.
//
// The actions, by where they run:
//
//   - On one record: [NewRecordAction], beside [NewViewAction], [NewEditAction], [NewReplicateAction],
//     [NewDeleteAction], [NewRestoreAction] and [NewForceDeleteAction].
//   - On the selected records: [NewBulkAction] and [NewBulkCollectionAction], beside [NewDeleteBulkAction],
//     [NewRestoreBulkAction], [NewForceDeleteBulkAction] and [NewExportBulkAction].
//   - On a resource: [NewResourceAction], beside [NewCreateAction], [NewExportAction] and [NewImportAction].
//   - On a page: [NewPageAction].
//   - On the panel, as in its user menu: [NewPanelAction].
//   - On a relation: [NewAttachAction], [NewDetachAction], [NewAssociateAction], [NewDissociateAction],
//     [NewDetachBulkAction] and [NewDissociateBulkAction].
//   - In a form: [NewFormAction] and [NewSaveSectionAction].
//   - In the browser alone: [NewURLAction], [NewResourceURLAction], [NewSetClientAction] and [NewCopyClientAction].
//   - In a menu: [NewActionGroup].
package action

import (
	"context"
	"errors"
	"fmt"
	"reflect"
	"slices"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/rows"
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
	actionBinding
	trigger[*RecordAction[M, U, I]]
	modal[*RecordAction[M, U, I]]

	action  Record[M, U, I]
	visible func(record *M) bool
	footers []func(target bind.ActionTarget) (*bind.Action, error)
}

// NewRecordAction returns the record action that action declares.
//
// Its trigger and modal setters change how the action shows in this place
// over what its definition sets:
//
//	action.NewRecordAction(Feature{}).Badge().Color(schema.ColorInfo)
func NewRecordAction[M, U, I any](action Record[M, U, I]) *RecordAction[M, U, I] {
	a := &RecordAction[M, U, I]{action: action}
	a.trigger.self, a.modal.self, a.actionBinding = a, a, bind.PlacedAction(a.bindAction)

	return a
}

// VisibleFunc shows the action on the records for which visible holds, in
// place of its definition's VisibleFunc.
func (a *RecordAction[M, U, I]) VisibleFunc(visible func(record *M) bool) *RecordAction[M, U, I] {
	a.visible = visible

	return a
}

// Schema returns how the action shows, in the language of ctx: its name, its
// label, its confirmation's words and whether it runs on the queue. A plugin
// that takes an action from the application reads what to list it by.
func (a *RecordAction[M, U, I]) Schema(ctx context.Context) (schema.Action, error) {
	item, err := a.bindAction(bind.ActionTarget{})
	if err != nil {
		return schema.Action{}, err
	}
	shown := item.Action.Schema
	if word := item.Action.Wording(); word != nil {
		word(ctx, &shown)
	}

	return shown, nil
}

func (a *RecordAction[M, U, I]) bindAction(target bind.ActionTarget) (bind.ActionItem, error) {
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
	a.modal.apply(bound)
	if a.visible != nil {
		bound.Visible = func(_ context.Context, record any) bool { return a.visible(rows.As[M](record)) }
	}
	bound.Kind = bind.ActionRecord
	bound.Type = bind.TypeOf(a.action)
	bound.Authorizes(true, func(ctx context.Context, user *U, record any) error {
		return a.action.Authorize(ctx, user, rows.As[M](record))
	})
	bound.Handle = func(ctx context.Context, record any, input any) (*bind.Result, error) {
		result, err := a.action.Handle(ctx, rows.As[M](record), auth.User[U](ctx), input.(I))
		return result.bound(ctx), err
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
	actionBinding
	trigger[*BulkAction[M, U, I]]
	modal[*BulkAction[M, U, I]]

	action bulkDefinition[M, U, I]
}

// NewBulkAction returns the bulk action that action declares.
func NewBulkAction[M, U, I any](action Bulk[M, U, I]) *BulkAction[M, U, I] {
	a := &BulkAction[M, U, I]{action: action}
	a.trigger.self, a.modal.self, a.actionBinding = a, a, bind.PlacedAction(a.bindAction)

	return a
}

func (a *BulkAction[M, U, I]) bindAction(target bind.ActionTarget) (bind.ActionItem, error) {
	name := nameOf(a.action)
	if err := checkTarget[M, U](target, name); err != nil {
		return bind.ActionItem{}, err
	}
	definition := a.action.Definition(newDefinition[M, I]())
	bound, err := definition.bind(name)
	if err != nil {
		return bind.ActionItem{}, err
	}
	if _, each := a.action.(Bulk[M, U, I]); each && definition.downloads {
		return bind.ActionItem{}, fmt.Errorf("the bulk action %s runs on each record by itself, so it downloads no file: place it with NewBulkCollectionAction, which makes one file of the selection", bound.Schema.Name)
	}
	if _, each := a.action.(Bulk[M, U, I]); each && definition.reveals {
		return bind.ActionItem{}, fmt.Errorf("the bulk action %s runs on each record by itself, so it reveals no value: place it with NewBulkCollectionAction, which answers once for the selection", bound.Schema.Name)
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
	a.modal.apply(bound)
	bound.Kind = bind.ActionBulk
	bound.Type = bind.TypeOf(a.action)
	bound.NewInput = func() any { return new(I) }
	bound.Authorizes(true, func(ctx context.Context, user *U, record any) error {
		return a.action.Authorize(ctx, user, rows.As[M](record))
	})
	if err := a.bindBulkHandler(bound); err != nil {
		return bind.ActionItem{}, err
	}

	return bind.ActionItem{Action: bound}, nil
}

// Form is an action of a resource's form on the model M, for the user U,
// beside a field, in a section or among the form's components, which runs
// on the form's state as the browser holds it and writes nothing of the
// form itself. I is the input that its modal collects, struct{} without one.
type Form[M, U, I any] interface {
	// Definition sets how the action shows and what its modal collects, with
	// fields that work in the browser alone.
	Definition(d *Definition[M, I]) *Definition[M, I]
	// Authorize says whether user may run the action on the form of record,
	// nil on the create page.
	Authorize(ctx context.Context, user *U, record *M) error
	// Handle runs the action on the form's state, which it may change: p
	// is the model whose fields' pointers name the form's fields, as in
	// state.Set(&p.Published, true).
	Handle(ctx context.Context, state *form.State, p *M, user *U, input I) (*Result, error)
}

// FormAction is a form action that a form shows.
type FormAction[M, U, I any] struct {
	formActionBinding

	action Form[M, U, I]
}

// NewFormAction returns the form action that action declares.
func NewFormAction[M, U, I any](action Form[M, U, I]) *FormAction[M, U, I] {
	a := &FormAction[M, U, I]{action: action}
	a.formActionBinding = bind.PlacedWith(a.bindFormAction)

	return a
}

func (a *FormAction[M, U, I]) bindFormAction(probe *bind.Probe, run bind.StateRun[*form.State]) (bind.FormAction, error) {
	name := nameOf(a.action)
	definition := a.action.Definition(newDefinition[M, I]())
	bound, err := definition.bind(name)
	if err != nil {
		return bind.FormAction{}, err
	}
	if model := reflect.TypeFor[M]().Name(); probe.Model() != model {
		return bind.FormAction{}, fmt.Errorf("the %s form action runs on the form of the model %s, not %s", name, model, probe.Model())
	}
	if definition.queued {
		return bind.FormAction{}, fmt.Errorf("the %s form action runs beside a field, as the form changes: only an action of a resource's rows, toolbar or header, or of a page's header, runs on the queue", name)
	}
	if problem := definition.formActionProblem(); problem != "" {
		return bind.FormAction{}, fmt.Errorf("the %s form action %s", name, problem)
	}
	if len(bound.StepHooks) > 0 {
		return bind.FormAction{}, fmt.Errorf("the %s form action validates its modal as it runs: remove the AfterValidation of its steps", name)
	}
	if problems := bind.BrowserProblems(bound.Inputs, fmt.Sprintf("the %s form action's modal", name)); len(problems) > 0 {
		return bind.FormAction{}, errors.Join(problems...)
	}
	if slices.ContainsFunc(bound.Adjustments, func(adjustment bind.Adjustment) bool { return adjustment.VisibleFor != nil }) {
		return bind.FormAction{}, fmt.Errorf("the %s form action's modal can't show a component by a policy, since it works in the browser alone: remove its VisibleFor", name)
	}
	bound.Type = bind.TypeOf(a.action)
	bound.Authorizes(true, func(ctx context.Context, user *U, record any) error {
		return a.action.Authorize(ctx, user, rows.As[M](record))
	})

	return bind.FormAction{
		Schema:    schema.FormAction{Action: bound.Schema},
		Model:     reflect.TypeFor[M](),
		User:      reflect.TypeFor[U](),
		RateLimit: bound.RateLimit,
		Denied:    bound.Denied,
		DeniedMessage: func(ctx context.Context) string {
			return bound.Text(ctx, "deniedMessage", bound.DeniedMessage)
		},
		Words:     bound.Wording(),
		Modal:     bound,
		Authorize: bound.Authorize,
		Check:     bound.Check,
		Handle: func(ctx context.Context, held bind.FormState, input any) (schema.FormStatePatch, *bind.Result, error) {
			var result *Result
			patch, err := run(ctx, probe, held, func(ctx context.Context, state *form.State) error {
				var err error
				result, err = a.action.Handle(ctx, state, rows.As[M](probe.Value()), auth.User[U](ctx), input.(I))
				return err
			})

			return patch, result.bound(ctx), err
		},
	}, nil
}
