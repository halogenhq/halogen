package admin

import (
	"context"
	"fmt"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"demo/models"
	"demo/policies"
)

// As a meetup's form allows.
const lineup = 8

// AddSpeakersInput is the guest speakers that a modal adds at the end of a
// lineup, each with a name, a topic and a length, but no email: a keynote
// speaker leaves theirs on the meetup's own form.
type AddSpeakersInput struct {
	Speakers db.JSON[[]models.Speaker] `json:"speakers"`
}

// AddSpeakersToSelected adds the same speakers to each selected meetup, such
// as a touring speaker's dates. A tour is announced whole, so the speakers go
// on every selected meetup or on none: a meetup whose lineup they would take
// past eight speakers fails the run, and the others keep theirs.
type AddSpeakersToSelected struct{}

// Definition asks for up to eight speakers in a slide-over, and runs the
// whole selection or none of it.
func (AddSpeakersToSelected) Definition(d *action.Definition[models.Meetup, AddSpeakersInput]) *action.Definition[models.Meetup, AddSpeakersInput] {
	return d.Label("Add speakers").
		Icon(schema.IconUserPlus).
		SlideOver().
		Schema(func(in *AddSpeakersInput) []form.Component {
			return []form.Component{
				form.NewRepeater(&in.Speakers).
					Schema(func(s *models.Speaker) []form.Component {
						return []form.Component{
							form.NewTextInput(&s.Name).Required().MaxLength(100),
							form.NewTextInput(&s.Topic).Required(),
							form.NewTextInput(&s.Minutes).Required().MinValue(5).MaxValue(120),
						}
					}).
					Columns(2).
					ItemLabel(func(s *models.Speaker) *string { return &s.Name }).
					AddActionLabel("Add speaker").
					MinItems(1).
					MaxItems(lineup).
					// The speakers are appended, so their order in the modal
					// doesn't matter.
					WithoutReordering(),
			}
		}).
		Atomic().
		FailureNotificationTitle("Not every meetup got the speakers")
}

// Authorize admits the staff who may edit the meetup.
func (AddSpeakersToSelected) Authorize(ctx context.Context, user *models.User, meetup *models.Meetup) error {
	return policies.UpdateMeetup(meetup)(ctx, user)
}

// Handle appends the speakers to the meetup's lineup, or fails the run when
// they don't fit.
func (AddSpeakersToSelected) Handle(ctx context.Context, meetup *models.Meetup, _ *models.User, input AddSpeakersInput) error {
	if len(meetup.Speakers.V)+len(input.Speakers.V) > lineup {
		return action.Fail(fmt.Sprintf("%s's lineup is full", meetup.Title))
	}
	speakers := append(append([]models.Speaker{}, meetup.Speakers.V...), input.Speakers.V...)

	return model.Update(ctx, meetup, db.Values{"speakers": db.JSON[[]models.Speaker]{V: speakers}})
}
