package events

import (
	"testing"

	"go.laravel.com/laraveltest"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/halogentest"

	"demo/models"
	"demo/tests"
)

// reverb is The Forge as it runs with Reverb, whose browsers hear the
// panel's writes.
var reverb = laraveltest.Env(map[string]string{
	"BROADCAST_CONNECTION": "reverb",
	"REVERB_APP_ID":        "forge",
	"REVERB_APP_KEY":       "forge-key",
	"REVERB_APP_SECRET":    "forge-secret",
	"REVERB_HOST":          "ws.theforge.test",
	"REVERB_PORT":          "443",
	"REVERB_SCHEME":        "https",
})

func TestAMeetupsAgendaBadgeReloadsOnTheWritesOfItsSlots(t *testing.T) {
	client := tests.New(t, reverb)
	editor := halogentest.ActAsFirst[models.User](t, client.Context(), "role")(client.Client.NewBrowser(), "editor")
	meetup, err := model.Query[models.Meetup]().WhereEq("title", "WebAssembly beyond the browser").First(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	base := "/admin/forge/meetups/" + itoa(meetup.ID)

	badges, ok := halogentest.LiveProps(t, editor.Get(base).AssertOK())["subNavigationBadges"]
	if !ok || len(badges.Listeners) != 1 {
		t.Fatalf("the meetup's badges are live on %+v", badges)
	}
	if want := "halogen.admin.forge.meetups;" + itoa(meetup.ID) + ";agenda-items"; badges.Listeners[0].Channel.Name != want {
		t.Errorf("the agenda's badge reloads on %s, not %s", badges.Listeners[0].Channel.Name, want)
	}
}
