package halogen_test

import (
	"context"
	"slices"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/broadcast"
	"go.laravel.com/broadcasttest"
	"go.laravel.com/laraveltest"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
)

func letIn[U auth.Authenticatable]() auth.Ability[U] {
	return func(context.Context, *U) error { return nil }
}

func join(browser *webtest.Client, panel, channel string) *webtest.Response {
	return browser.PostJSON(panel+"/broadcasting/auth", map[string]string{"socket_id": "1.1", "channel_name": "private-" + channel})
}

func TestUsersOfTwoTypesWithOneKeyShareNoChannel(t *testing.T) {
	renderer := halogentest.NewFixtureRenderer()
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{
		halogen.NewPanel("admin", letIn[member]).Renderer(renderer).Broadcasting(),
		halogen.NewPanel("portal", letIn[colleague]).Renderer(renderer).Broadcasting(),
	}}, laraveltest.Env(map[string]string{
		"BROADCAST_CONNECTION": "reverb", "REVERB_APP_ID": "forge", "REVERB_APP_KEY": "forge-key", "REVERB_APP_SECRET": "forge-secret",
		"REVERB_HOST": "reverb.test",
	}))
	admin, colleague := &member{ID: 1}, newColleague(1, "ada")
	fake := broadcasttest.New(client)
	if err := halogen.NewNotification("Payroll is ready").Broadcast(client.Context(), admin); err != nil {
		t.Fatal(err)
	}
	halogentest.AssertNotificationBroadcast(t, fake, admin, "Payroll is ready")
	sent := fake.Named("halogen.notification")
	if len(sent) != 1 || !slices.ContainsFunc(sent[0].Channels, func(c broadcast.Channel) bool { return c.String() == "private-halogen-user.member.1" }) {
		t.Fatalf("the notification went to %+v", sent)
	}

	join(client.ActingAs(admin).Client, "/admin", "halogen-user.member.1").AssertOK()
	portal := client.ActingAs(colleague).Client
	join(portal, "/portal", "halogen-user.colleague.1").AssertOK()
	join(portal, "/portal", "halogen-user.member.1").AssertForbidden()
	join(portal, "/portal", "halogen-user.1").AssertForbidden()
}
