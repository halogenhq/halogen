package admin

import (
	"context"
	"time"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"demo/admin/newsroom"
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
	return d.Label(newsroom.Words.Label("meetups.cancel")).
		Color(schema.ColorDanger).
		SlideOver().
		ModalDescriptionFunc(func(ctx context.Context, meetup *models.Meetup) string {
			return newsroom.Words.MessageWith(ctx, "meetups.cancel_description", map[string]string{"title": meetup.Title})
		}).
		Schema(func(in *CancelMeetupInput) []form.Component {
			return []form.Component{
				form.NewTextarea(&in.Reason).
					HelperText(newsroom.Words.Label("meetups.cancel_reason_help")).
					Required().
					MaxLength(500).
					Rows(4),
			}
		}).
		ModalSubmitActionLabel(newsroom.Words.Label("meetups.cancel")).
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

	return action.Notify(halogen.NewNotification(newsroom.Words.Message(ctx, "meetups.cancelled")).Body(meetup.Title).Status(schema.StatusSuccess)), nil
}
