package admin

import (
	"context"

	signature "github.com/halogenhq/halogen-signature/go"
	"go.laravel.com/auth"
	"go.laravel.com/lang"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"demo/models"
	"demo/policies"
)

// HandBackRoomInput is the caretaker's signature.
type HandBackRoomInput struct {
	RoomReturn *signature.Value `json:"room_return"`
}

// HandBackRoom hands the room back once the evening is over: the organiser
// passes the tablet to the venue's caretaker, who signs that it was returned
// in good order.
type HandBackRoom struct{}

// Definition shows the action on a meetup that took place in a room.
func (HandBackRoom) Definition(d *action.Definition[models.Meetup, HandBackRoomInput]) *action.Definition[models.Meetup, HandBackRoomInput] {
	return d.Label("Hand back the room").PastLabel("Handed back the room").
		Icon(schema.IconSignature).
		Schema(func(in *HandBackRoomInput) []form.Component {
			return []form.Component{RoomReturn().Input(&in.RoomReturn).Required()}
		}).
		VisibleFunc((*models.Meetup).HasUsedItsRoom)
}

// Authorize lets whoever runs the meetup's logistics hand the room back once.
func (HandBackRoom) Authorize(ctx context.Context, user *models.User, meetup *models.Meetup) error {
	if err := policies.UpdateMeetup(meetup)(ctx, user); err != nil {
		return err
	}
	signed, err := RoomReturn().IsSigned(ctx, meetup)
	if err != nil {
		return err
	}
	if signed {
		return auth.Deny(lang.Get(ctx, "The venue has its room back"))
	}

	return nil
}

// Handle keeps the signature.
func (HandBackRoom) Handle(ctx context.Context, meetup *models.Meetup, _ *models.User, input HandBackRoomInput) (*action.Result, error) {
	if _, err := RoomReturn().Sign(ctx, meetup, input.RoomReturn); err != nil {
		return nil, err
	}

	return action.Success(lang.Get(ctx, "Room handed back")), nil
}
