package admin

import (
	"context"
	"fmt"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"demo/admin/newsroom"
	"demo/models"
	"demo/policies"
)

// As a meetup's form allows.
const lineupSize = 8

// AddSpeakersInput is the guest speakers that a modal adds at the end of a
// lineup, each with a name, a topic and a length, but no email: a keynote
// speaker leaves theirs on the meetup's own form.
type AddSpeakersInput struct {
	Speakers db.JSON[[]models.Speaker] `json:"speakers"`
}

func lineup(in *AddSpeakersInput) []form.Component {
	return []form.Component{
		form.NewRepeater(&in.Speakers).
			Schema(func(s *models.Speaker) []form.Component {
				return []form.Component{
					form.NewTextInput(&s.Name).Label(newsroom.Words.Label("meetups.speaker_name")).Required().MaxLength(100).LiveOnBlur().AfterStateUpdated(fillTalk(s)),
					form.NewTextInput(&s.Topic).Label(newsroom.Words.Label("meetups.speaker_topic")).Required(),
					form.NewTextInput(&s.Minutes).Label(newsroom.Words.Label("meetups.minutes")).Required().MinValue(5).MaxValue(120),
				}
			}).
			Columns(2).
			ItemLabel(func(s *models.Speaker) *string { return &s.Name }).
			AddActionLabel(newsroom.Words.Label("meetups.add_speaker")).
			MinItems(1).
			MaxItems(lineupSize).
			// The speakers are appended, so their order in the modal
			// doesn't matter.
			WithoutReordering(),
	}
}

func addSpeakers(ctx context.Context, meetup *models.Meetup, speakers []models.Speaker) error {
	all := append(append([]models.Speaker{}, meetup.Speakers.V...), speakers...)

	return model.Update(ctx, meetup, db.Values{"speakers": db.JSON[[]models.Speaker]{V: all}})
}

// AddSpeakers adds speakers at the end of a meetup's lineup.
type AddSpeakers struct{}

// Definition asks for the speakers in a slide-over, which a click beside it
// leaves open: a long list of speakers is costly to type again.
func (AddSpeakers) Definition(d *action.Definition[models.Meetup, AddSpeakersInput]) *action.Definition[models.Meetup, AddSpeakersInput] {
	return d.Label(newsroom.Words.Label("meetups.add_speakers")).SlideOver().WithoutClosingByClickingAway().Schema(lineup)
}

// Authorize admits the staff who may edit the meetup.
func (AddSpeakers) Authorize(ctx context.Context, user *models.User, meetup *models.Meetup) error {
	return policies.UpdateMeetup(meetup)(ctx, user)
}

// Handle appends the speakers to the meetup's lineup.
func (AddSpeakers) Handle(ctx context.Context, meetup *models.Meetup, _ *models.User, input AddSpeakersInput) (*action.Result, error) {
	if err := addSpeakers(ctx, meetup, input.Speakers.V); err != nil {
		return nil, err
	}

	return action.Success("Speakers added."), nil
}

// AddSpeakersToSelected adds the same speakers to each selected meetup, such
// as a touring speaker's dates. A tour is announced whole, so the speakers go
// on every selected meetup or on none: a meetup whose lineup they would take
// past eight speakers fails the run, and the others keep theirs. A speaker
// who is on tour already brings their talk.
type AddSpeakersToSelected struct{}

// Definition asks for up to eight speakers in a slide-over, and runs the
// whole selection or none of it.
func (AddSpeakersToSelected) Definition(d *action.Definition[models.Meetup, AddSpeakersInput]) *action.Definition[models.Meetup, AddSpeakersInput] {
	return d.Label(newsroom.Words.Label("meetups.add_speakers")).
		Icon(schema.IconUserPlus).
		SlideOver().
		Schema(lineup).
		Atomic().
		FailureNotificationTitle("Not every meetup got the speakers")
}

// fillTalk gives a speaker who is in a lineup already the talk of their last
// meetup, unless the organiser wrote one.
func fillTalk(s *models.Speaker) func(ctx context.Context, state *form.State) error {
	return func(ctx context.Context, state *form.State) error {
		name, _ := state.Get(&s.Name)
		if topic, _ := state.Get(&s.Topic); name == "" || topic != "" {
			return nil
		}
		meetups, err := model.Query[models.Meetup]().OrderByDesc("starts_at").Limit(50).Get(ctx)
		if err != nil {
			return err
		}
		for _, meetup := range meetups {
			for _, speaker := range meetup.Speakers.V {
				if speaker.Name == name {
					state.Set(&s.Topic, speaker.Topic)
					state.Set(&s.Minutes, speaker.Minutes)
					return nil
				}
			}
		}

		return nil
	}
}

// Authorize admits the staff who may edit the meetup.
func (AddSpeakersToSelected) Authorize(ctx context.Context, user *models.User, meetup *models.Meetup) error {
	return policies.UpdateMeetup(meetup)(ctx, user)
}

// Handle appends the speakers to the meetup's lineup, or fails the run when
// they don't fit.
func (AddSpeakersToSelected) Handle(ctx context.Context, meetup *models.Meetup, _ *models.User, input AddSpeakersInput) error {
	if len(meetup.Speakers.V)+len(input.Speakers.V) > lineupSize {
		return action.Fail(fmt.Sprintf("%s's lineup is full", meetup.Title))
	}

	return addSpeakers(ctx, meetup, input.Speakers.V)
}
