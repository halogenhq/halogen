package action

import (
	"context"
	"errors"
	"fmt"
	"slices"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// Footer is a record action that another action's modal offers beside its
// submit button, which starts from that modal's validated input P:
// Publish's "Schedule instead" schedules the post for the time that
// Publish's modal holds.
type Footer[M, U, I, P any] interface {
	Record[M, U, I]
	// Fill returns the input that the action's modal opens with on record,
	// from parent, the input of the modal that offers it.
	Fill(record *M, user *U, parent P) I
}

// ExtraFooterAction offers footer beside the modal's submit button, such as
// "Schedule instead" in Publish's modal:
//
//	action.NewRecordAction(Publish{}).ExtraFooterAction(SchedulePost{})
//
// It validates this modal's input first, as a run would, then opens
// footer's modal over this one, filled by footer's Fill. When footer runs,
// both modals close, since it ran instead; when its modal closes, this one
// is as the user left it. footer runs at this action's endpoint, as
// {action}.{footer}, under its own Authorize, and may offer footer actions
// of its own.
func (a *RecordAction[M, U, I]) ExtraFooterAction[F any](footer Footer[M, U, F, I]) *RecordAction[M, U, I] {
	a.footers = append(a.footers, func(target bind.ActionTarget) (*bind.Action, error) {
		return bindFooter(footer, target)
	})

	return a
}

// bindFooter binds footer, a footer action of a modal whose input is P.
func bindFooter[M, U, I, P any](footer Footer[M, U, I, P], target bind.ActionTarget) (*bind.Action, error) {
	item, err := NewRecordAction(footer).BindAction(target)
	if err != nil {
		return nil, err
	}
	bound := item.Action
	// The modal loads what its record offers, filled from its parent's input.
	bound.Schema.HasRecordModal = new(true)
	own, inputs := bound.Modal, bound.Inputs
	bound.FooterModal = func(ctx context.Context, record any, parent any) (schema.ActionModal, error) {
		var modal schema.ActionModal
		if own != nil {
			var err error
			if modal, err = own(ctx, record); err != nil {
				return modal, err
			}
		}
		fill, err := shownFill(ctx, inputs, footer.Fill(record.(*M), auth.User[U](ctx), parent.(P)))
		modal.Fill = fill

		return modal, err
	}

	return bound, nil
}

// bindFooters binds the action's footer actions under bound, the action
// whose modal offers them.
func (a *RecordAction[M, U, I]) bindFooters(bound *bind.Action, target bind.ActionTarget) error {
	var problems []error
	for _, bindFooter := range a.footers {
		footer, err := bindFooter(target)
		if err != nil {
			problems = append(problems, fmt.Errorf("the %s action's footer action: %w", bound.Schema.Name, err))
			continue
		}
		if slices.ContainsFunc(bound.Footers, func(added *bind.Action) bool { return added.Schema.Name == footer.Schema.Name }) {
			problems = append(problems, fmt.Errorf("the %s action offers the footer action %s twice: add it once", bound.Schema.Name, footer.Schema.Name))
			continue
		}
		footer.Parent = bound
		bound.Footers = append(bound.Footers, footer)
		bound.Schema.ExtraFooterActions = append(bound.Schema.ExtraFooterActions, footer.Schema)
	}
	if len(bound.Footers) > 0 {
		// The modal loads its footer actions' states on its record.
		bound.Schema.HasRecordModal = new(true)
	}

	return errors.Join(problems...)
}
