package policies

import (
	"context"

	"go.laravel.com/auth"
	"go.laravel.com/lang"

	"demo/models"

	"halogenhq.dev/halogen/ability"
)

// The programme is the editors': moderators run a meetup's logistics but
// not its agenda. A confirmed slot can't be removed, only rescheduled.

// ViewAnyAgendaItems lets every staff member read a meetup's programme.
var ViewAnyAgendaItems = ability.New("AgendaItemPolicy", "view_any", allow)

// CreateAgendaItem lets the editors add a slot.
var CreateAgendaItem = ability.New("AgendaItemPolicy", "create", programmes)

// UpdateAgendaItem lets the editors change a slot.
var UpdateAgendaItem = ability.NewRecord("AgendaItemPolicy", "update", func(ctx context.Context, user *models.User, _ *models.AgendaItem) error {
	return programmes(ctx, user)
})

// DeleteAgendaItem lets the editors remove a slot that its speaker hasn't
// confirmed.
var DeleteAgendaItem = ability.NewRecord("AgendaItemPolicy", "delete", func(ctx context.Context, user *models.User, item *models.AgendaItem) error {
	if item.Confirmed {
		return auth.Deny(lang.Get(ctx, "A confirmed slot can't be removed, only rescheduled."))
	}

	return programmes(ctx, user)
})

func programmes(ctx context.Context, user *models.User) error {
	if user.Role.CanEdit() {
		return nil
	}

	return auth.Deny(lang.Get(ctx, "The editors set the programme."))
}
