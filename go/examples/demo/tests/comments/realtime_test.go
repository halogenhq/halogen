package comments

import (
	"slices"
	"testing"

	"go.laravel.com/laraveltest"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen/halogentest"

	"demo/models"
	"demo/tests"
)

// The moderation queue in realtime: with Reverb, the queue, the Comments
// badge and the dashboard's count of pending comments and queue table reload
// as comments change, on the comments' channel, which the panel's
// moderation feeds, and on the title's channel of the website's comments,
// which the website feeds. Without Reverb, the dashboard's queue table and
// the queue poll.

// reverb is The Forge as it runs with Reverb.
var reverb = laraveltest.Env(map[string]string{
	"BROADCAST_CONNECTION": "reverb",
	"REVERB_APP_ID":        "forge",
	"REVERB_APP_KEY":       "forge-key",
	"REVERB_APP_SECRET":    "forge-secret",
	"REVERB_HOST":          "ws.theforge.test",
	"REVERB_PORT":          "443",
	"REVERB_SCHEME":        "https",
})

// assertFollows asserts that the prop prop of page reloads on the channel
// channel for the event event.
func assertFollows(t *testing.T, page *webtest.Response, prop, channel, event string) {
	t.Helper()
	live, ok := halogentest.LiveProps(t, page)[prop]
	if !ok {
		t.Fatalf("%s isn't live", prop)
	}
	if !slices.ContainsFunc(live.Listeners, func(listener halogentest.LiveListener) bool {
		return listener.Channel.Name == channel && slices.Equal(listener.Events, []string{event})
	}) {
		t.Errorf("%s doesn't follow %s on %s: %+v", prop, event, channel, live.Listeners)
	}
}

// assertFollowsComments asserts that the prop prop of page reloads as the
// panel moderates comments and as the website saves one.
func assertFollowsComments(t *testing.T, page *webtest.Response, prop string) {
	t.Helper()
	assertFollows(t, page, prop, "halogen.admin.forge.comments", "RecordsChanged")
	assertFollows(t, page, prop, "comments.forge", "CommentPosted")
}

func TestTheBadgeAndTheDashboardsPendingCommentsFollowTheQueue(t *testing.T) {
	client := tests.New(t, reverb)
	admin := halogentest.ActAsFirst[models.User](t, client.Context(), "role")(client.Client.NewBrowser(), "admin")

	page := admin.Get("/admin/forge").AssertOK()
	assertFollowsComments(t, page, "navigationBadges")
	assertFollowsComments(t, page, "widget:audience-overview")
	assertFollowsComments(t, page, "widget:pending-comments")
	// A live widget reloads on its channel rather than on a timer.
	page.AssertPropMissing("dashboard.widgets.4.pollingInterval")
}

func TestTheQueueCountsAReadersCommentAsTheWebsiteSavesIt(t *testing.T) {
	client := tests.New(t, reverb)
	moderator := halogentest.ActAsFirst[models.User](t, client.Context(), "role")(client.Client.NewBrowser(), "moderator")

	// The queue scrolls infinitely, so its tabs' counts are live, and the
	// event tells it to reload its rows.
	page := moderator.Get(queue).AssertOK()
	assertFollowsComments(t, page, "tabCounts")
	// A live list reloads on its channels rather than on a timer, as a live
	// widget does.
	page.AssertPropMissing("resource.table.pollingInterval").AssertPropMissing("resource.table.pollingToggle")
}

func TestTheWebsitesCommentsChannelAnswersTheTitlesStaffAlone(t *testing.T) {
	client := tests.New(t, reverb)
	viewer := halogentest.ActAsFirst[models.User](t, client.Context(), "role")(client.Client.NewBrowser(), "viewer").WithoutRedirects()
	subscribe := func(endpoint, channel string) *webtest.Response {
		return viewer.PostJSON(endpoint, map[string]any{"socket_id": "1234.5678", "channel_name": channel})
	}

	// Everyone on The Forge's staff reads its queue, at The Forge's endpoint
	// alone.
	subscribe("/admin/forge/broadcasting/auth", "private-comments.forge").AssertOK()
	subscribe("/admin/broadcasting/auth", "private-comments.forge").AssertForbidden()
	subscribe("/admin/forge/broadcasting/auth", "private-comments.anvil").AssertForbidden()
}

func TestWithoutReverbTheQueueAndTheDashboardsPoll(t *testing.T) {
	client := tests.New(t)
	as := halogentest.ActAsFirst[models.User](t, client.Context(), "role")

	page := as(client.Client.NewBrowser(), "admin").Get("/admin/forge").AssertOK().
		AssertProp("dashboard.widgets.4.name", "pending-comments").
		AssertProp("dashboard.widgets.4.pollingInterval", 30000).
		AssertProp("dashboard.widgets.4.placeholderHeight", 320)
	if live := halogentest.LiveProps(t, page); len(live) != 0 {
		t.Errorf("without Reverb, the dashboard has live props: %v", live)
	}
	moderator := as(client.Client.NewBrowser(), "moderator")
	moderator.Get("/admin/forge/audience").AssertOK().
		AssertProp("dashboard.widgets.1.name", "pending-comments").
		AssertProp("dashboard.widgets.1.pollingInterval", 30000)
	moderator.Get(queue).AssertOK().
		AssertProp("resource.table.pollingInterval", 30000).
		AssertProp("resource.table.pollingToggle", true)
}
