package comments

import (
	"reflect"
	"slices"
	"strings"
	"testing"

	"go.laravel.com/broadcasttest"
	"go.laravel.com/laraveltest"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen/halogentest"

	"demo/models"
	"demo/tests"
)

// The moderation queue in realtime: with Reverb, the queue and the
// dashboard's count of pending comments and queue table reload as comments
// change, on the comments' channel, which the panel's moderation feeds, and
// on the title's channel of the website's comments, which the website feeds.
// The Comments badge reloads with the sidebar's others on the title's
// navigation channel, and on the website's. Without Reverb, the dashboard's
// queue table and the queue poll.

var reverb = laraveltest.Env(map[string]string{
	"BROADCAST_CONNECTION": "reverb",
	"REVERB_APP_ID":        "forge",
	"REVERB_APP_KEY":       "forge-key",
	"REVERB_APP_SECRET":    "forge-secret",
	"REVERB_HOST":          "ws.theforge.test",
	"REVERB_PORT":          "443",
	"REVERB_SCHEME":        "https",
})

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

func assertFollowsComments(t *testing.T, page *webtest.Response, prop string) {
	t.Helper()
	assertFollows(t, page, prop, "halogen.admin.forge.comments", "RecordsChanged")
	assertFollows(t, page, prop, "comments.forge", "CommentPosted")
}

func TestTheBadgeAndTheDashboardsPendingCommentsFollowTheQueue(t *testing.T) {
	client := tests.New(t, reverb)
	admin := tests.As(t, client, models.RoleAdmin)

	page := admin.Get("/admin/forge").AssertOK()
	assertFollows(t, page, "navigationBadges", "halogen-navigation.admin.forge", "halogen.navigation-badges")
	assertFollows(t, page, "navigationBadges", "comments.forge", "CommentPosted")
	badges := halogentest.LiveProps(t, page)["navigationBadges"]
	if slices.ContainsFunc(badges.Listeners, func(listener halogentest.LiveListener) bool {
		return strings.HasPrefix(listener.Channel.Name, "halogen.")
	}) {
		t.Errorf("a badge opens its resource's channel: %+v", badges.Listeners)
	}
	assertFollowsComments(t, page, "widget:audience-overview")
	assertFollowsComments(t, page, "widget:pending-comments")
	// A live widget reloads on its channel rather than on a timer.
	page.AssertPropMissing("dashboard.widgets.4.pollingInterval")
}

func TestAModerationTellsTheTitlesNavigationAndNamesNothing(t *testing.T) {
	client := tests.New(t)
	broadcasts := broadcasttest.New(client)
	moderator := tests.As(t, client, models.RoleModerator)

	halogentest.CallAction(moderator.From(queue).WithoutRedirects(), queue+"/1", "approve", nil).AssertFound()

	told := broadcasts.Named("halogen.navigation-badges")
	if len(told) == 0 {
		t.Fatal("the Comments badge counts the queue, and nothing told the navigation")
	}
	for _, sent := range told {
		// Every badge counts again under its viewer's checks.
		if payload := sent.Payload(); len(payload) != 0 {
			t.Errorf("the broadcast names %v", payload)
		}
		var channels []string
		for _, channel := range sent.Channels {
			channels = append(channels, channel.String())
		}
		if want := []string{"private-halogen-navigation.admin.forge"}; !reflect.DeepEqual(channels, want) {
			t.Errorf("it went out on %v, not %v", channels, want)
		}
	}
}

func TestTheQueueCountsAReadersCommentAsTheWebsiteSavesIt(t *testing.T) {
	client := tests.New(t, reverb)
	moderator := tests.As(t, client, models.RoleModerator)

	// The queue scrolls infinitely, so its tabs' and Pending's counts are
	// live, and the event tells it to reload its rows.
	page := moderator.Get(queue).AssertOK()
	assertFollowsComments(t, page, "tabCounts")
	assertFollowsComments(t, page, "actionBadges")
	// A live list reloads on its channels rather than on a timer, as a live
	// widget does.
	page.AssertPropMissing("resource.table.pollingInterval").AssertPropMissing("resource.table.pollingToggle")
}

func TestTheWebsitesCommentsChannelAnswersTheTitlesStaffAlone(t *testing.T) {
	client := tests.New(t, reverb)
	viewer := tests.As(t, client, models.RoleViewer).WithoutRedirects()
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

	page := tests.As(t, client, models.RoleAdmin).Get("/admin/forge").AssertOK().
		AssertProp("dashboard.widgets.4.name", "pending-comments").
		AssertProp("dashboard.widgets.4.pollingInterval", 30000).
		AssertProp("dashboard.widgets.4.placeholderHeight", 320)
	if live := halogentest.LiveProps(t, page); len(live) != 0 {
		t.Errorf("without Reverb, the dashboard has live props: %v", live)
	}
	moderator := tests.As(t, client, models.RoleModerator)
	moderator.Get("/admin/forge/audience").AssertOK().
		AssertProp("dashboard.widgets.1.name", "pending-comments").
		AssertProp("dashboard.widgets.1.pollingInterval", 30000)
	moderator.Get(queue).AssertOK().
		AssertProp("resource.table.pollingInterval", 30000).
		AssertProp("resource.table.pollingToggle", true)
}
