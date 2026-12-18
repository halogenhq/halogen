package policies

import (
	"context"

	"go.laravel.com/auth"
	"go.laravel.com/model"

	"demo/models"
)

// MeetupPolicy says who organises the meetups.
type MeetupPolicy struct{}

// Meetups is the meetups' policy.
var Meetups MeetupPolicy

// ViewAny lets every staff member read the meetups: the newsroom
// writes them up and invites readers to them.
func (MeetupPolicy) ViewAny() auth.Ability[models.User] {
	return allow
}

// Create lets the community team organise a meetup.
func (MeetupPolicy) Create() auth.Ability[models.User] {
	return organises
}

// Update lets the community team run a meetup's logistics.
func (MeetupPolicy) Update(*models.Meetup) auth.Ability[models.User] {
	return organises
}

// Delete lets the community team delete a meetup, with its agenda,
// which asks what removing each slot asks: the editors set the programme,
// and a confirmed slot is never removed.
func (MeetupPolicy) Delete(meetup *models.Meetup) auth.Ability[models.User] {
	return func(ctx context.Context, user *models.User) error {
		if err := organises(ctx, user); err != nil {
			return err
		}
		agenda := func() *model.Builder[models.AgendaItem] {
			return model.Query[models.AgendaItem]().WhereEq("meetup_id", meetup.ID)
		}
		confirmed, err := agenda().WhereEq("confirmed", true).Exists(ctx)
		if err != nil {
			return err
		}
		if confirmed {
			return auth.Deny(models.Records.Message(ctx, "refusals.agenda_has_confirmed_slot"))
		}
		if user.Role.CanEdit() {
			return nil
		}
		planned, err := agenda().Exists(ctx)
		if err != nil {
			return err
		}
		if planned {
			return auth.Deny(models.Records.Message(ctx, "refusals.editors_clear_agenda"))
		}

		return nil
	}
}

func organises(ctx context.Context, user *models.User) error {
	if user.Role.CanModerate() {
		return nil
	}

	return auth.Deny(models.Records.Message(ctx, "refusals.community_organises_meetups"))
}
