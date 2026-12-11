package panel

import (
	"testing"

	"go.laravel.com/model"

	"demo/models"
	"demo/tests"
)

func TestAPageSharesTheNewsroomsZoneOrTheStaffMembersOwn(t *testing.T) {
	client := tests.New(t)
	// Dung Hoang, the board member, reads the panel from Berlin.
	viewer, err := model.Query[models.User]().WhereEq("role", models.RoleViewer).OrderBy("id").First(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	for zone, shared := range map[string]string{
		"":              "Asia/Ho_Chi_Minh",
		"Europe/Berlin": "Europe/Berlin",
		// A zone that the database doesn't know, such as one written by
		// hand, keeps the newsroom's.
		"Mars/Olympus": "Asia/Ho_Chi_Minh",
	} {
		member := viewer
		member.Timezone = &zone
		if zone == "" {
			member.Timezone = nil
		}
		client.ActingAs(&member).Get("/admin/forge/posts").AssertOK().AssertProp("panel.timezone", shared)
	}
}

func TestAGuestGetsTheNewsroomsZone(t *testing.T) {
	tests.New(t).Get("/admin/login").AssertOK().AssertProp("panel.timezone", "Asia/Ho_Chi_Minh")
}
