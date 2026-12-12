package action

import (
	"context"
	"fmt"

	"halogenhq.dev/halogen/internal/bind"
)

// UserMenu is an action of the user menu, for the user U, with the input I
// that its modal collects, struct{} for none, such as clearing the user's
// drafts. It runs for the logged-in user on no record, at
// {panel}/user-menu/actions/{name}; one without a modal or a confirmation
// runs as soon as the user picks it.
//
//	panel.UserMenuItems(navigation.NewActionMenuItem[models.User](action.NewUserMenuAction(ClearMyDrafts{})))
type UserMenu[U, I any] interface {
	// Definition sets how the action shows and what its modal collects.
	// Its VisibleFunc and DisabledFunc receive a struct{}.
	Definition(d *Definition[struct{}, I]) *Definition[struct{}, I]
	// Authorize says whether user may run the action: a user whom it
	// denies doesn't see it, and a run of theirs is refused with its
	// denial.
	Authorize(ctx context.Context, user *U) error
	// Handle runs the action for user with the modal's validated input.
	Handle(ctx context.Context, user *U, input I) (*Result, error)
}

// UserMenuAction is an action of the user menu.
type UserMenuAction[U, I any] struct {
	trigger[*UserMenuAction[U, I]]
	modal[*UserMenuAction[U, I]]

	action UserMenu[U, I]
}

// NewUserMenuAction returns the user menu's action that action declares,
// which navigation.NewActionMenuItem places in the menu.
func NewUserMenuAction[U, I any](action UserMenu[U, I]) *UserMenuAction[U, I] {
	a := &UserMenuAction[U, I]{action: action}
	a.trigger.self, a.modal.self = a, a

	return a
}

// BindMenuAction binds the action for the user menu, whose target names
// its user alone. The menu has no resource of the records that a
// relationship select would choose, and no endpoint for uploads, so its
// modal may show neither.
func (a *UserMenuAction[U, I]) BindMenuAction(target bind.ActionTarget) (*bind.Action, error) {
	bound, inputs, err := bindRecordLess[U, I](target, a.action, a.action.Definition)
	if err != nil {
		return nil, err
	}
	for _, input := range inputs {
		switch {
		case input.Related != nil:
			return nil, fmt.Errorf("the %s action can't show the relationship select %s: the user menu has no resource of its records", bound.Schema.Name, input.Field.Column)
		case input.Upload != nil || input.Items != nil && hasUploads(input.Items):
			return nil, fmt.Errorf("the %s action can't show the upload %s: the user menu's actions take no uploads", bound.Schema.Name, input.Field.Column)
		}
	}
	a.trigger.apply(&bound.Schema, "")
	a.trigger.bindLabel(bound)
	a.modal.apply(&bound.Schema)

	return bound, nil
}

// hasUploads reports whether a kind of items takes an upload.
func hasUploads(items *bind.Items) bool {
	for _, kind := range items.Kinds {
		for _, input := range kind.Inputs {
			if input.Upload != nil || input.Items != nil && hasUploads(input.Items) {
				return true
			}
		}
	}

	return false
}
