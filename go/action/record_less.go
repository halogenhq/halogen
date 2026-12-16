package action

import (
	"context"
	"fmt"
	"reflect"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/internal/bind"
)

// Resource is an action of a resource that runs on no record, for the user
// U, with the input I that its modal collects, struct{} for none, such as
// pulling a partner's feed into the posts. A resource shows it in its pages'
// headers or its table's toolbar, and runs it at {resource}/actions/{name}.
// No record is locked for it, so Handle opens a transaction of its own when
// its writes need one.
type Resource[U, I any] interface {
	// Definition sets how the action shows and what its modal collects.
	// Its VisibleFunc and DisabledFunc receive a struct{}.
	Definition(d *Definition[struct{}, I]) *Definition[struct{}, I]
	// Authorize says whether user may run the action: nil to allow, or the
	// policy's denial, whose message a run that the page hides gets.
	Authorize(ctx context.Context, user *U) error
	// Handle runs the action with the modal's validated input.
	Handle(ctx context.Context, user *U, input I) (*Result, error)
}

// ResourceAction is a resource's action that runs on no record.
type ResourceAction[U, I any] struct {
	trigger[*ResourceAction[U, I]]
	modal[*ResourceAction[U, I]]

	action Resource[U, I]
}

// NewResourceAction returns the resource action that action declares:
//
//	resource.IndexHeaderActions(action.NewResourceAction(SyncPartnerFeed{}))
func NewResourceAction[U, I any](action Resource[U, I]) *ResourceAction[U, I] {
	a := &ResourceAction[U, I]{action: action}
	a.trigger.self, a.modal.self = a, a

	return a
}

// BindAction binds the action over its resource.
func (a *ResourceAction[U, I]) BindAction(target bind.ActionTarget) (bind.ActionItem, error) {
	bound, _, err := bindRecordLess[U, I](target, a.action, a.action.Definition)
	if err != nil {
		return bind.ActionItem{}, err
	}
	a.trigger.apply(&bound.Schema, "")
	a.bindLabel(bound)
	a.modal.apply(bound)
	bound.Schema.ResourceAction = new(true)

	return bind.ActionItem{Action: bound}, nil
}

// Page is an action in a custom page's header, for the user U, with the
// input I that its modal collects, struct{} for none. It runs on no record,
// at the page's own endpoint.
type Page[U, I any] interface {
	// Definition sets how the action shows and what its modal collects.
	// Its VisibleFunc and DisabledFunc receive a struct{}.
	Definition(d *Definition[struct{}, I]) *Definition[struct{}, I]
	// Authorize says whether user may run the action.
	Authorize(ctx context.Context, user *U) error
	// Handle runs the action with the modal's validated input.
	Handle(ctx context.Context, user *U, input I) (*Result, error)
}

// PageAction is a custom page's header action.
type PageAction[U, I any] struct {
	trigger[*PageAction[U, I]]
	modal[*PageAction[U, I]]

	action Page[U, I]
}

// NewPageAction returns the page action that action declares.
func NewPageAction[U, I any](action Page[U, I]) *PageAction[U, I] {
	a := &PageAction[U, I]{action: action}
	a.trigger.self, a.modal.self = a, a

	return a
}

// BindAction binds the action over its page, whose target names its user
// alone. A page has no form that finds a select's options, so its modal may
// show none of a relationship, of OptionsFunc or of SearchResultsFunc.
func (a *PageAction[U, I]) BindAction(target bind.ActionTarget) (bind.ActionItem, error) {
	bound, inputs, err := bindRecordLess[U, I](target, a.action, a.action.Definition)
	if err != nil {
		return bind.ActionItem{}, err
	}
	if err := unansweredSelect(bound.Schema.Name, "a page", inputs); err != nil {
		return bind.ActionItem{}, err
	}
	a.trigger.apply(&bound.Schema, "")
	a.bindLabel(bound)
	a.modal.apply(bound)

	return bind.ActionItem{Action: bound}, nil
}

// The browser asks the form of the action's resource for a select's options, and owner has none.
func unansweredSelect(name, owner string, inputs []bind.Input) error {
	for path, input := range bind.FieldsOf(inputs, "") {
		switch {
		case input.Related != nil:
			return fmt.Errorf("the %s action can't show the relationship select %s: %s has no resource of its records", name, path, owner)
		case input.Options != nil:
			return fmt.Errorf("the %s action can't show the select %s, whose options the server finds: %s has no form that answers for it: list the choices with Options", name, path, owner)
		}
	}

	return nil
}

type recordLess[U, I any] interface {
	Authorize(ctx context.Context, user *U) error
	Handle(ctx context.Context, user *U, input I) (*Result, error)
}

// The record that the panel passes is nil, and VisibleFunc and DisabledFunc read a struct{}.
func bindRecordLess[U, I any](target bind.ActionTarget, action recordLess[U, I], define func(*Definition[struct{}, I]) *Definition[struct{}, I]) (*bind.Action, []bind.Input, error) {
	name := nameOf(action)
	if err := checkTarget[struct{}, U](bind.ActionTarget{User: target.User}, name); err != nil {
		return nil, nil, err
	}
	definition := define(newDefinition[struct{}, I]())
	if definition.optimistic != nil || definition.optimisticFunc != nil {
		if definition.name != "" {
			name = definition.name
		}
		return nil, nil, fmt.Errorf("the %s action runs on no record, so it has no row to show its outcome in at once", name)
	}
	bound, err := definition.bind(name)
	if err != nil {
		return nil, nil, err
	}
	bound.Type = TypeOf(action)
	if definition.undoable {
		return nil, nil, fmt.Errorf("the %s action runs on no record, so it has no changes to undo", name)
	}
	if definition.requiresVersion {
		return nil, nil, fmt.Errorf("the %s action runs on no record, so it has no record's version to require", bound.Schema.Name)
	}
	if definition.downloads {
		return nil, nil, fmt.Errorf("the %s action runs on no record: only a record action downloads", bound.Schema.Name)
	}
	if definition.queued {
		return nil, nil, fmt.Errorf("the %s action runs on no record: only a record or bulk action runs on the queue", bound.Schema.Name)
	}
	if bound.Modal != nil {
		return nil, nil, fmt.Errorf("the %s action runs on no record, so its modal has no record to start from: set ModalHeading, ModalDescription and the fields' defaults instead", bound.Schema.Name)
	}
	if bound.Content != nil {
		return nil, nil, fmt.Errorf("the %s action runs on no record, so its modal shows no record's content: remove its Content", bound.Schema.Name)
	}
	if err := definition.recordStyleProblem(bound.Schema.Name, "no record"); err != nil {
		return nil, nil, err
	}
	if err := definition.bindCountBadge(bound, reflect.TypeFor[U](), true); err != nil {
		return nil, nil, err
	}
	bound.Kind = bind.ActionPage
	for _, check := range []*func(context.Context, any) bool{&bound.Visible, &bound.Disabled} {
		if holds := *check; holds != nil {
			*check = func(ctx context.Context, _ any) bool { return holds(ctx, &struct{}{}) }
		}
	}
	bound.Authorize = func(ctx context.Context, _ any) error {
		return action.Authorize(ctx, auth.User[U](ctx))
	}
	bound.Handle = func(ctx context.Context, _ any, input any) (*bind.Result, error) {
		result, err := action.Handle(ctx, auth.User[U](ctx), input.(I))
		return result.bound(), err
	}

	return bound, definition.inputs, nil
}
