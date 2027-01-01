package events

import (
	"strings"
	"testing"
	"time"

	"go.laravel.com/db"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	"go.laravel.com/webtest"

	signature "github.com/halogenhq/halogen-signature/go"

	"halogenhq.dev/halogen/halogentest"

	"demo/admin"
	"demo/models"
	"demo/tests"
)

// "Hand back the room" on a meetup's page, with the Signature plugin: the
// venue's caretaker signs on the organiser's tablet, once. The shared HTTP
// case covers what the page shows and who clears the signature, and the
// module's own tests the rest of it.

// held returns a meetup that began hours ago, at a venue, on the quarter hour
// that venues book by.
func held(t *testing.T, client *laraveltest.Client, hours int, changes ...func(*models.Meetup)) *models.Meetup {
	t.Helper()
	loft := room(t, client, "The loft", 40)
	meetup := night(t, client, "Rust night", map[string]string{})
	meetup.VenueID = &loft.ID
	meetup.StartsAt = time.Now().UTC().Add(-time.Duration(hours) * time.Hour).Truncate(15 * time.Minute)
	meetup.EndsAt = new(meetup.StartsAt.Add(2 * time.Hour))
	meetup.Languages = db.NewJSON([]string{"vi"})
	for _, change := range changes {
		change(meetup)
	}
	if err := model.Save(client.Context(), meetup); err != nil {
		t.Fatal(err)
	}

	return meetup
}

// handBack passes the tablet to the caretaker, who signs, and runs the action.
func handBack(organiser *webtest.Client, meetup *models.Meetup) *webtest.Response {
	picture := token(uploadFor(organiser, meetup, "hand-back-room", "room_return", webtest.FakeImage("file", "signature.png", 40, 20)))

	return halogentest.CallAction(organiser.WithoutRedirects(), "/admin/forge/meetups/"+itoa(meetup.ID), "hand-back-room",
		map[string]any{"room_return": map[string]any{"signer": "Quang Dinh", "method": "drawn", "upload": picture}})
}

func signedRoom(t *testing.T, client *laraveltest.Client, meetup *models.Meetup) *signature.Signed {
	t.Helper()
	signed, err := admin.RoomReturn().Find(client.Context(), meetup)
	if err != nil {
		t.Fatal(err)
	}

	return signed
}

func TestTheCaretakerSignsThatTheRoomIsBack(t *testing.T) {
	client := tests.New(t)
	meetup := held(t, client, 4)
	handBack(tests.As(t, client, models.RoleModerator), meetup).AssertFound()

	signed := signedRoom(t, client, meetup)
	if signed == nil || signed.Signer != "Quang Dinh" || signed.Statement == nil ||
		signed.CollectedBy == nil || *signed.CollectedBy != tests.Staff(t, client.Context(), models.RoleModerator).AuthIdentifier() {
		t.Fatalf("the room's return is %+v", signed)
	}
	if picture, err := signed.Picture(client.Context()); err != nil || !strings.HasPrefix(string(picture), "\x89PNG") {
		t.Errorf("the picture is %d bytes: %v", len(picture), err)
	}
}

func TestARoomGoesBackOnceAMeetupTookPlaceInIt(t *testing.T) {
	client := tests.New(t)
	organiser := tests.As(t, client, models.RoleModerator)
	show := func(meetup *models.Meetup) *webtest.Response {
		return organiser.Get("/admin/forge/meetups/" + itoa(meetup.ID)).AssertOK()
	}

	halogentest.AssertHeaderActionVisible(t, show(held(t, client, 4)), "hand-back-room")
	for _, meetup := range []*models.Meetup{
		held(t, client, -4),
		held(t, client, 4, func(m *models.Meetup) { m.CancelledAt = new(time.Now()) }),
		held(t, client, 4, func(m *models.Meetup) { m.VenueID, m.Online = nil, true }),
	} {
		halogentest.AssertHeaderActionHidden(t, show(meetup), "hand-back-room")
	}
}

// Next month's meetup takes another evening's signature, and a deleted one
// takes its own along.
func TestASignatureBelongsToOneEvening(t *testing.T) {
	client := tests.New(t)
	organiser := tests.As(t, client, models.RoleModerator)
	meetup := held(t, client, 4)
	handBack(organiser, meetup).AssertFound()
	signed := signedRoom(t, client, meetup)
	if signed == nil {
		t.Fatal("nobody signed")
	}
	record := "/admin/forge/meetups/" + itoa(meetup.ID)

	halogentest.CallAction(organiser.WithoutRedirects(), record, "replicate", nil).AssertFound()
	copied, err := model.Query[models.Meetup]().OrderByDesc("id").First(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	if copied.ID == meetup.ID || signedRoom(t, client, &copied) != nil {
		t.Errorf("the copy %d of %d is signed", copied.ID, meetup.ID)
	}

	halogentest.CallAction(organiser.WithoutRedirects(), record, "delete", nil).AssertFound()
	if signedRoom(t, client, meetup) != nil {
		t.Error("the deleted meetup left its signature")
	}
	client.Disk("local").AssertMissing(signed.Path)
}

// A persona's role only narrows what the policy allows, so the editors clear
// a signature until the editor-in-chief takes that from them.
func TestARoleWithoutTheAbilityClearsNoSignature(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	meetup := held(t, client, 4)
	handBack(tests.As(t, client, models.RoleModerator), meetup).AssertFound()
	editor := tests.As(t, client, models.RoleEditor)
	clearable := func() any {
		return editor.Get("/admin/forge/meetups/" + itoa(meetup.ID) + "/edit").AssertOK().Prop[map[string]any]("record.room_return")["clearable"]
	}

	if got := clearable(); got != true {
		t.Errorf("an editor may clear the signature: %v", got)
	}
	if err := admin.PersonasOf(ctx).Narrow(ctx, models.RoleEditor, "MeetupPolicy::clear_room_return"); err != nil {
		t.Fatal(err)
	}
	if got := clearable(); got != false {
		t.Errorf("an editor whose role lacks the ability may clear the signature: %v", got)
	}
}
