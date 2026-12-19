package admin

import (
	"context"
	"time"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"

	"demo/admin/newsroom"
	"demo/models"
	"demo/policies"
)

// ScheduleMeetupInput is the night that an organiser plans at a venue.
type ScheduleMeetupInput struct {
	Title    string            `json:"title"`
	Kind     models.MeetupKind `json:"kind"`
	StartsAt time.Time         `json:"starts_at"`
	EndsAt   *time.Time        `json:"ends_at"`
}

// ScheduleMeetup plans a meetup at the venue that an organiser is reading
// about. The meetup takes the venue's capacity and opens on its edit page,
// where the organiser fills in the rest.
type ScheduleMeetup struct {
	meetups *Resource[models.Meetup]
}

// Definition asks in two steps: what the night is, then when it runs.
func (ScheduleMeetup) Definition(d *action.Definition[models.Venue, ScheduleMeetupInput]) *action.Definition[models.Venue, ScheduleMeetupInput] {
	return d.Label(newsroom.Words.Label("meetups.schedule")).
		Schema(func(in *ScheduleMeetupInput) []form.Component {
			return []form.Component{form.NewWizard().
				Step(form.NewStep(newsroom.Words.Label("meetups.schedule_event")).Schema(
					form.NewTextInput(&in.Title).Required().MaxLength(255),
					form.NewToggleButtons(&in.Kind).
						EnumOptions(models.MeetupKinds...).
						Colors(byValue(models.MeetupKinds, models.MeetupKind.Color)).
						Icons(byValue(models.MeetupKinds, models.MeetupKind.Icon)).
						Default(models.MeetupKindTalk).
						Required().
						Grouped(),
				)).
				Step(form.NewStep(newsroom.Words.Label("meetups.schedule_time")).Schema(
					form.NewDateTimePicker(&in.StartsAt).Required().Timezone(meetupZone),
					form.NewDateTimePicker(&in.EndsAt).Timezone(meetupZone).After(&in.StartsAt),
				)),
			}
		}).
		ModalSubmitActionLabel(newsroom.Words.Label("meetups.schedule_submit"))
}

// Authorize admits the staff who organise meetups.
func (ScheduleMeetup) Authorize(ctx context.Context, user *models.User, _ *models.Venue) error {
	return policies.CreateMeetup()(ctx, user)
}

// Handle books the meetup at the venue and opens its edit page.
func (s ScheduleMeetup) Handle(ctx context.Context, venue *models.Venue, _ *models.User, input ScheduleMeetupInput) (*action.Result, error) {
	meetup := models.Meetup{
		VenueID:  &venue.ID,
		Title:    input.Title,
		Kind:     input.Kind,
		StartsAt: input.StartsAt,
		EndsAt:   input.EndsAt,
		Capacity: &venue.Capacity,
	}
	if err := model.Create(ctx, &meetup); err != nil {
		return nil, err
	}
	edit, err := s.meetups.EditURL(ctx, &meetup)
	if err != nil {
		return nil, err
	}

	return action.Success(newsroom.Words.Message(ctx, "meetups.scheduled")).Redirect(edit), nil
}
