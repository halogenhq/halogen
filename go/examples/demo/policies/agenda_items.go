package policies

import (
	"context"

	"go.laravel.com/auth"

	"demo/models"
)

// The programme is the editors': moderators run a meetup's logistics but
// not its agenda. A confirmed slot can't be removed, only rescheduled.

// AgendaItemPolicy says who keeps a meetup's agenda.
type AgendaItemPolicy struct{}

// AgendaItems is the agenda items' policy.
var AgendaItems AgendaItemPolicy

// ViewAny lets every staff member read a meetup's programme.
func (AgendaItemPolicy) ViewAny() auth.Ability[models.User] {
	return allow
}

// Create lets the editors add a slot.
func (AgendaItemPolicy) Create() auth.Ability[models.User] {
	return programmes
}

// Update lets the editors change a slot.
func (AgendaItemPolicy) Update(*models.AgendaItem) auth.Ability[models.User] {
	return programmes
}

// Delete lets the editors remove a slot that its speaker hasn't
// confirmed.
func (AgendaItemPolicy) Delete(item *models.AgendaItem) auth.Ability[models.User] {
	return func(ctx context.Context, user *models.User) error {
		if item.Confirmed {
			return auth.Deny(models.Records.Message(ctx, "refusals.confirmed_slot"))
		}

		return programmes(ctx, user)
	}
}

func programmes(ctx context.Context, user *models.User) error {
	if user.Role.CanEdit() {
		return nil
	}

	return auth.Deny(models.Records.Message(ctx, "refusals.editors_set_programme"))
}
