package admin

import (
	signature "github.com/halogenhq/halogen-signature/go"

	"demo/models"
	"demo/policies"
)

// RoomReturn is the signature of the venue's caretaker, who says on the
// organiser's tablet that the room was returned in good order, as a meetup's
// action, its page and its form read it.
func RoomReturn() *signature.Signature[models.Meetup] {
	return signature.New[models.Meetup]("room_return").
		Label("Room accepted by").
		Statement("The room was returned in good order.").
		ClearableFor(policies.ClearRoomReturn)
}
