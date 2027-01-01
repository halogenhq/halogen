package policies

import (
	"context"

	"go.laravel.com/auth"
	"go.laravel.com/lang"
	"go.laravel.com/model"

	"demo/models"

	"halogenhq.dev/halogen/ability"
)

// ViewAnyMeetups lets every staff member read the meetups: the newsroom
// writes them up and invites readers to them.
var ViewAnyMeetups = ability.New("MeetupPolicy", "view_any", allow)

// CreateMeetup lets the community team organise a meetup.
var CreateMeetup = ability.New("MeetupPolicy", "create", organises)

// CreateTopics lets the editors name a new topic, as they keep the posts'
// taxonomy, and the community team chooses among those that exist.
var CreateTopics = ability.New("MeetupPolicy", "create_topics", func(_ context.Context, user *models.User) error {
	if user.Role.CanEdit() {
		return nil
	}
	return auth.Deny("The editors name the topics.")
})

// UpdateMeetup lets the community team run a meetup's logistics.
var UpdateMeetup = ability.NewRecord("MeetupPolicy", "update", func(ctx context.Context, user *models.User, _ *models.Meetup) error {
	return organises(ctx, user)
})

// ReplicateMeetup keeps a meetup that was called off from having a copy: next
// month's follows one that went ahead.
var ReplicateMeetup = ability.NewRecord("MeetupPolicy", "replicate", func(_ context.Context, _ *models.User, meetup *models.Meetup) error {
	return auth.Allow(meetup.CancelledAt == nil)
})

// DeleteMeetup lets the community team delete a meetup, with its agenda,
// which asks what removing each slot asks: the editors set the programme,
// and a confirmed slot is never removed.
var DeleteMeetup = ability.NewRecord("MeetupPolicy", "delete", func(ctx context.Context, user *models.User, meetup *models.Meetup) error {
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
		return auth.Deny(lang.Get(ctx, "Its agenda has a confirmed slot, which can't be removed, only rescheduled"))
	}
	if user.Role.CanEdit() {
		return nil
	}
	planned, err := agenda().Exists(ctx)
	if err != nil {
		return err
	}
	if planned {
		return auth.Deny(lang.Get(ctx, "The editors set the programme: they clear its agenda first"))
	}

	return nil
})

// ClearRoomReturn lets the editors clear the signature of a venue's caretaker
// that was given for the wrong evening. Any other stands.
var ClearRoomReturn = ability.NewRecord("MeetupPolicy", "clear_room_return", func(_ context.Context, user *models.User, _ *models.Meetup) error {
	return auth.Allow(user.Role.CanEdit())
})

func organises(ctx context.Context, user *models.User) error {
	if user.Role.CanModerate() {
		return nil
	}

	return auth.Deny(lang.Get(ctx, "The community team organises meetups"))
}
