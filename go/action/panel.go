package action

import (
	"context"
	"fmt"

	"halogenhq.dev/halogen/internal/bind"
)

// Panel is an action of the panel, for the user U, with the input I that its
// modal collects, struct{} for none, such as clearing the user's drafts. It
// runs for the user on no record and no page. An item of the user menu or of
// the tenant menu runs it, as a provider of a second factor does:
//
//	panel.UserMenuItems(navigation.NewActionMenuItem(action.NewPanelAction(ClearMyDrafts{})))
//
// The panel's Actions hands it to the HTTP API and the MCP server alone.
type Panel[U, I any] interface {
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

// PanelAction is an action of the panel, as a menu's item, a provider of a
// second factor or the panel's Actions takes it.
type PanelAction[U, I any] struct {
	trigger[*PanelAction[U, I]]
	modal[*PanelAction[U, I]]

	action Panel[U, I]
}

// NewPanelAction returns the panel's action that action declares.
func NewPanelAction[U, I any](action Panel[U, I]) *PanelAction[U, I] {
	a := &PanelAction[U, I]{action: action}
	a.trigger.self, a.modal.self = a, a

	return a
}

// BindPanelAction binds the action for target, which names its user alone.
// The panel has no form that finds a select's options, and no endpoint for
// uploads, so its modal may show neither a file field nor a select of a
// relationship, of OptionsFunc or of SearchResultsFunc.
func (a *PanelAction[U, I]) BindPanelAction(target bind.ActionTarget) (*bind.Action, error) {
	bound, inputs, err := bindRecordLess[U, I](target, a.action, a.action.Definition)
	if err != nil {
		return nil, err
	}
	if err := unansweredSelect(bound.Schema.Name, "the panel", inputs); err != nil {
		return nil, err
	}
	for _, input := range inputs {
		if input.Upload != nil || input.Items != nil && hasUploads(input.Items) {
			return nil, fmt.Errorf("the %s action can't show the upload %s: the panel's actions take no uploads", bound.Schema.Name, input.Field.Column)
		}
	}
	a.trigger.apply(&bound.Schema, "")
	a.bindLabel(bound)
	a.modal.apply(bound)

	return bound, nil
}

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
