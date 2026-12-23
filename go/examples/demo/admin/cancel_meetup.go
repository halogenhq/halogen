package admin

import (
	"context"
	"time"

	"go.laravel.com/db"
	"go.laravel.com/lang"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"demo/models"
	"demo/policies"
)

// CancelMeetupInput is why the meetup is called off.
type CancelMeetupInput struct {
	Reason string `json:"reason"`
}

// CancelMeetup calls off a meetup that hasn't started, from the list of a
// venue's meetups, when the venue falls through. The meetup keeps its page,
// which tells its registrants the reason.
type CancelMeetup struct{}

// Definition asks for the reason in a slide-over, which keeps the venue's
// page in view, on the meetups still to come.
func (CancelMeetup) Definition(d *action.Definition[models.Meetup, CancelMeetupInput]) *action.Definition[models.Meetup, CancelMeetupInput] {
	return d.Label("Cancel meetup").PastLabel("Cancelled the meetup").
		Color(schema.ColorDanger).
		SlideOver().
		ModalDescriptionFunc(func(ctx context.Context, meetup *models.Meetup) string {
			return lang.Get(ctx, "“:title” comes off the calendar.", "title", meetup.Title)
		}).
		Schema(func(in *CancelMeetupInput) []form.Component {
			return []form.Component{
				form.NewTextarea(&in.Reason).
					HelperText("The event page tells the registrants.").
					Required().
					MaxLength(500).
					Rows(4),
			}
		}).
		ModalSubmitActionLabel("Cancel meetup").
		VisibleFunc(func(meetup *models.Meetup) bool {
			return meetup.CancelledAt == nil && meetup.StartsAt.After(time.Now())
		})
}

// Authorize admits the staff who may edit the meetup.
func (CancelMeetup) Authorize(ctx context.Context, user *models.User, meetup *models.Meetup) error {
	return policies.UpdateMeetup(meetup)(ctx, user)
}

// Handle marks the meetup cancelled, with its reason.
func (CancelMeetup) Handle(ctx context.Context, meetup *models.Meetup, _ *models.User, input CancelMeetupInput) (*action.Result, error) {
	if err := model.Update(ctx, meetup, db.Values{"cancelled_at": time.Now(), "cancellation_reason": input.Reason}); err != nil {
		return nil, err
	}

	return action.Notify(halogen.NewNotification(lang.Get(ctx, "Meetup cancelled.")).Body(meetup.Title).Status(schema.StatusSuccess)), nil
}
