package policies

import (
	"context"

	"go.laravel.com/auth"

	"demo/models"
)

// The programme is the editors': moderators run a meetup's logistics but
// not its agenda. A confirmed slot can't be removed, only rescheduled.

// ViewAnyAgendaItems lets every staff member read a meetup's programme.
func ViewAnyAgendaItems() auth.Ability[models.User] {
	return allow
}

// CreateAgendaItem lets the editors add a slot.
func CreateAgendaItem() auth.Ability[models.User] {
	return programmes
}

// UpdateAgendaItem lets the editors change a slot.
func UpdateAgendaItem(*models.AgendaItem) auth.Ability[models.User] {
	return programmes
}

// DeleteAgendaItem lets the editors remove a slot that its speaker hasn't
// confirmed.
func DeleteAgendaItem(item *models.AgendaItem) auth.Ability[models.User] {
	return func(ctx context.Context, user *models.User) error {
		if item.Confirmed {
			return auth.Deny("A confirmed slot can't be removed, only rescheduled.")
		}

		return programmes(ctx, user)
	}
}

// programmes allows the editors, and denies the rest.
func programmes(_ context.Context, user *models.User) error {
	if user.Role.CanEdit() {
		return nil
	}

	return auth.Deny("The editors set the programme.")
}
