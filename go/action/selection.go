package action

import (
	"context"
	"fmt"
	"reflect"
	"slices"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/rows"
)

type bulkDefinition[M, U, I any] interface {
	Definition(*Definition[M, I]) *Definition[M, I]
	Authorize(context.Context, *U, *M) error
}

// BulkCollection is an action on the selected records of the model M
// together, for the user U, with the input I that its modal collects.
type BulkCollection[M, U, I any] interface {
	// Definition sets how the action shows and what its modal collects. Its
	// VisibleFunc and DisabledFunc leave out the records they hide or
	// disable.
	Definition(d *Definition[M, I]) *Definition[M, I]
	// Authorize says whether user may run the action on record; a record
	// that it denies is left out, with the denial's message as the reason.
	Authorize(ctx context.Context, user *U, record *M) error
	// Handle runs the action once, on every record that Authorize allows.
	Handle(ctx context.Context, records []*M, user *U, input I) (*Result, error)
}

// NewBulkCollectionAction returns a toolbar action that receives the allowed selection together.
func NewBulkCollectionAction[M, U, I any](action BulkCollection[M, U, I]) *BulkAction[M, U, I] {
	a := &BulkAction[M, U, I]{action: action}
	a.trigger.self, a.modal.self, a.actionBinding = a, a, bind.PlacedAction(a.bindAction)
	return a
}

func (a *BulkAction[M, U, I]) bindBulkHandler(bound *bind.Action) error {
	if bound.Selection != nil {
		return fmt.Errorf("the %s bulk action already receives the selection: remove AccessSelectedRecords", bound.Schema.Name)
	}
	if collection, ok := a.action.(BulkCollection[M, U, I]); ok {
		if bound.Atomic {
			return fmt.Errorf("the %s collection action runs on its records together: remove Atomic", bound.Schema.Name)
		}
		bound.HandleCollection = func(ctx context.Context, records []any, input any) (*bind.Result, error) {
			selected := make([]*M, len(records))
			for i, record := range records {
				selected[i] = rows.As[M](record)
			}
			result, err := collection.Handle(ctx, selected, auth.User[U](ctx), input.(I))
			return result.bound(ctx), err
		}
		return nil
	}
	each := a.action.(Bulk[M, U, I])
	bound.Handle = func(ctx context.Context, record, input any) (*bind.Result, error) {
		return nil, each.Handle(ctx, rows.As[M](record), auth.User[U](ctx), input.(I))
	}
	return nil
}

// AccessSelectedRecords fills a record action's input field with the selected route keys within its resource's scope.
func (d *Definition[M, I]) AccessSelectedRecords[K any](field func(*I) *[]K) *Definition[M, I] {
	d.selected = func(input *I) any { return field(input) }
	return d
}

func (d *Definition[M, I]) bindSelection(action *bind.Action) error {
	if d.selected == nil {
		return nil
	}
	probe, in := bind.NewProbe[I]()
	field, err := probe.Resolve(d.selected(in))
	if err != nil {
		return err
	}
	if slices.ContainsFunc(action.Inputs, func(input bind.Input) bool { return input.Field.Column == field.Column }) {
		return fmt.Errorf("the %s action's %s field receives the selection: remove it from the modal", action.Schema.Name, field.Column)
	}
	model := reflect.TypeFor[M]()
	key, err := bind.KeyColumn(model)
	if err != nil {
		return err
	}
	if named, ok := any(new(M)).(interface{ RouteKeyName() string }); ok {
		key = named.RouteKeyName()
	}
	route, err := bind.ColumnOf(model, key)
	if err != nil {
		return err
	}
	if field.Type.Elem() != route.Type {
		return fmt.Errorf("the %s action's %s field needs a slice of %s route keys", action.Schema.Name, field.Column, route.Type)
	}
	action.Schema.SelectedRecordsField = &field.Column
	action.Selection = &field
	return nil
}
