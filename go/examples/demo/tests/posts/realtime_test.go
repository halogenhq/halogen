package posts

import (
	"context"
	"encoding/json/v2"
	"reflect"
	"slices"
	"strconv"
	"strings"
	"testing"

	"go.laravel.com/broadcasttest"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"demo/models"
	"demo/tests"
)

var reverb = laraveltest.Env(map[string]string{
	"BROADCAST_CONNECTION": "reverb",
	"REVERB_APP_ID":        "forge",
	"REVERB_APP_KEY":       "forge-key",
	"REVERB_APP_SECRET":    "forge-secret",
	"REVERB_HOST":          "ws.theforge.test",
	"REVERB_PORT":          "443",
	"REVERB_SCHEME":        "https",
})

// channel has its private- or presence- prefix, and endpoint is such as /admin/forge/broadcasting/auth.
func subscribe(browser *webtest.Client, endpoint, channel string) *webtest.Response {
	return browser.WithoutRedirects().PostJSON(endpoint, map[string]any{"socket_id": "1234.5678", "channel_name": channel})
}

func TestASaveTellsTheOtherBrowsersByTheIDsOfThePostAndItsEditor(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	broadcasts := broadcasttest.New(client)
	editor := tests.As(t, client, models.RoleEditor)
	me := *tests.Staff(t, ctx, models.RoleEditor)
	post := unpublishedPostOfAnother(t, ctx, models.RoleEditor)
	edit := "/admin/forge/posts/" + strconv.FormatInt(post.ID, 10)
	version := editor.Get(edit + "/edit").AssertOK().Prop[any]("record.version")

	editor.From(edit+"/edit").
		PatchJSON(edit, map[string]any{"title": "Hello, world", "excerpt": "A greeting", "version": version}).
		AssertRedirect(edit + "/edit")

	halogentest.AssertRecordBroadcast(t, broadcasts, "posts", post.ID)
	if told := broadcasts.Named("halogen.navigation-badges"); len(told) != 0 {
		t.Errorf("the posts have no badge, and the navigation heard of them: %v", told)
	}
	sent := broadcasts.Named("RecordsChanged")
	want := map[string]any{"panel": "/admin", "tenant": "forge", "resource": "posts", "keys": []any{float64(post.ID)}, "actor": float64(me.ID), "deleted": false}
	// The broadcast carries the IDs of the post and its editor, never its title.
	if got := sent[0].Payload(); !reflect.DeepEqual(got, want) {
		t.Errorf("the broadcast is %v, not %v", got, want)
	}
	var channels []string
	for _, channel := range sent[0].Channels {
		channels = append(channels, channel.String())
	}
	if want := []string{"private-halogen.admin.forge.posts", "private-halogen.admin.forge.posts." + strconv.FormatInt(post.ID, 10)}; !reflect.DeepEqual(channels, want) {
		t.Errorf("it went out on %v, not %v", channels, want)
	}
}

func TestADeleteTellsTheOpenFormsThatThePostIsGone(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	broadcasts := broadcasttest.New(client)
	editor := tests.As(t, client, models.RoleEditor)
	post := models.Post{PublicationID: 1, UserID: tests.Staff(t, ctx, models.RoleEditor).ID, Title: "Hello", Slug: models.Slug("Hello"), Stage: models.StageDraft}
	if err := model.Create(ctx, &post); err != nil {
		t.Fatal(err)
	}

	halogentest.CallAction(editor, "/admin/forge/posts/"+strconv.FormatInt(post.ID, 10), "delete", nil).AssertOK()

	halogentest.AssertRecordBroadcast(t, broadcasts, "posts", post.ID)
	deleted := false
	var payloads []map[string]any
	for _, sent := range broadcasts.Named("RecordsChanged") {
		payloads = append(payloads, sent.Payload())
		deleted = deleted || sent.Payload()["deleted"] == true
	}
	if !deleted {
		t.Errorf("no broadcast says the post is gone: %v", payloads)
	}
}

func TestThePostFormReloadsThePostOnItsChannelAndNamesItsPresence(t *testing.T) {
	client := tests.New(t, reverb)
	ctx := client.Context()
	editor := tests.As(t, client, models.RoleEditor)
	post := unpublishedPostOfAnother(t, ctx, models.RoleEditor)

	page := editor.Get("/admin/forge/posts/" + strconv.FormatInt(post.ID, 10) + "/edit").AssertOK()
	channel := "halogen.admin.forge.posts." + strconv.FormatInt(post.ID, 10)
	page.AssertProp("presence", channel)
	record, ok := halogentest.LiveProps(t, page)["record"]
	if !ok {
		t.Fatalf("the post isn't live: %+v", halogentest.LiveProps(t, page))
	}
	if listener := record.Listeners[0]; listener.Channel.Name != channel || listener.Channel.Type != "private" || !reflect.DeepEqual(listener.Events, []string{"RecordsChanged"}) {
		t.Errorf("the post follows %+v", record.Listeners)
	}
}

func TestWithoutReverbThePostFormIsNeitherLiveNorPresent(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor := tests.As(t, client, models.RoleEditor)
	post := unpublishedPostOfAnother(t, ctx, models.RoleEditor)

	page := editor.Get("/admin/forge/posts/" + strconv.FormatInt(post.ID, 10) + "/edit").AssertOK().AssertPropMissing("presence")
	if _, ok := halogentest.LiveProps(t, page)["record"]; ok {
		t.Error("the post is live with no broadcast server")
	}
}

func TestThePostsPresenceShowsItsEditorsByNameAndFollowsItsPolicy(t *testing.T) {
	client := tests.New(t, reverb)
	ctx := client.Context()
	editor := tests.As(t, client, models.RoleEditor)
	post := unpublishedPostOfAnother(t, ctx, models.RoleContributor)
	presence := "presence-halogen.admin.forge.posts."

	grant := subscribe(editor, "/admin/forge/broadcasting/auth", presence+strconv.FormatInt(post.ID, 10)).AssertOK().JSON[map[string]string]()
	var member struct {
		UserID   string                `json:"user_id"`
		UserInfo schema.PresenceMember `json:"user_info"`
	}
	if err := json.Unmarshal([]byte(grant["channel_data"]), &member); err != nil {
		t.Fatalf("the grant's member %q doesn't read: %v", grant["channel_data"], err)
	}
	// The others see the editor as the panel names them, with their role,
	// never their email address.
	shown := editor.Get("/admin/forge").AssertOK().Prop[schema.PanelUser]("auth.user")
	me := *tests.Staff(t, ctx, models.RoleEditor)
	if member.UserID != strconv.FormatInt(me.ID, 10) || member.UserInfo.ID != shown.ID || member.UserInfo.Name != shown.Name || member.UserInfo.Name != me.Name+" (Biên tập viên)" || !reflect.DeepEqual(member.UserInfo.AvatarURL, shown.AvatarURL) {
		t.Errorf("the others see %+v, not %+v", member, shown)
	}
	if strings.Contains(grant["channel_data"], me.Email) {
		t.Errorf("the others see the editor's email address: %s", grant["channel_data"])
	}

	// A contributor reaches only their own posts, and so only their presence.
	contributor := tests.As(t, client, models.RoleContributor)
	subscribe(contributor, "/admin/forge/broadcasting/auth", presence+strconv.FormatInt(post.ID, 10)).AssertForbidden()
	own := postOf(t, ctx, models.RoleContributor, "forge")
	subscribe(contributor, "/admin/forge/broadcasting/auth", presence+strconv.FormatInt(own.ID, 10)).AssertOK()
}

func TestATitlesChannelsAnswerItsOwnStaffAlone(t *testing.T) {
	client := tests.New(t, reverb)
	ctx := client.Context()
	editor, author := tests.As(t, client, models.RoleEditor), tests.As(t, client, models.RoleAuthor)
	theirs := postOf(t, ctx, models.RoleEditor, "anvil")
	anvilPost := strconv.FormatInt(theirs.ID, 10)

	// The Forge's editor hears The Forge's posts, at The Forge's endpoint
	// alone.
	subscribe(editor, "/admin/forge/broadcasting/auth", "private-halogen.admin.forge.posts").AssertOK()
	subscribe(editor, "/admin/broadcasting/auth", "private-halogen.admin.forge.posts").AssertForbidden()
	// The Forge's endpoint refuses The Anvil's channels, and The Anvil's
	// post is no record of The Forge's.
	subscribe(editor, "/admin/forge/broadcasting/auth", "private-halogen.admin.anvil.posts").AssertForbidden()
	subscribe(editor, "/admin/forge/broadcasting/auth", "presence-halogen.admin.forge.posts."+anvilPost).AssertForbidden()
	// The Anvil's own endpoint answers its staff, and doesn't exist for The
	// Forge's author, who isn't one of them.
	subscribe(editor, "/admin/anvil/broadcasting/auth", "presence-halogen.admin.anvil.posts."+anvilPost).AssertOK()
	subscribe(author, "/admin/anvil/broadcasting/auth", "presence-halogen.admin.anvil.posts."+anvilPost).AssertNotFound()
}

func TestThePageReachesReverbAndItsPolicyLetsItConnect(t *testing.T) {
	client := tests.New(t, reverb)
	ctx := client.Context()
	editor := tests.As(t, client, models.RoleEditor)
	me := *tests.Staff(t, ctx, models.RoleEditor)

	posts := editor.Get("/admin/forge/posts").AssertOK()
	if policy := posts.Header.Get("Content-Security-Policy"); !strings.Contains(policy, "wss://ws.theforge.test:443") {
		t.Errorf("the policy doesn't let the page connect: %s", policy)
	}
	posts.AssertProp("panel.broadcasting", map[string]any{
		"key":          "forge-key",
		"wsHost":       "ws.theforge.test",
		"wsPort":       443,
		"forceTls":     true,
		"authEndpoint": "/admin/forge/broadcasting/auth",
	}).AssertProp("resource.table.live", map[string]any{})
	live := halogentest.LiveProps(t, posts)
	for _, prop := range []string{"records", "can", "recordActions", "bulkActions", "recordVersions", "groups"} {
		state, ok := live[prop]
		if !ok {
			t.Errorf("%s isn't live: %+v", prop, live)
			continue
		}
		if listener := state.Listeners[0]; listener.Channel.Name != "halogen.admin.forge.posts" || !reflect.DeepEqual(listener.Events, []string{"RecordsChanged"}) {
			t.Errorf("%s follows %+v", prop, state.Listeners)
		}
		if state.Throttle == nil || *state.Throttle != 2000 {
			t.Errorf("%s gathers the changes for %v ms", prop, state.Throttle)
		}
	}
	count, ok := live["unreadDatabaseNotificationsCount"]
	if !ok || count.Listeners[0].Channel.Name != "halogen-user."+strconv.FormatInt(me.ID, 10) {
		t.Errorf("the bell's count follows %+v", count)
	}
	// A run that ends is among the user's notifications too.
	for _, prop := range []string{"unreadDatabaseNotificationsCount", "queuedRuns"} {
		if state, ok := live[prop]; !ok || !slices.Contains(state.Listeners[0].Events, "halogen.queued-run") {
			t.Errorf("%s doesn't follow the user's runs: %+v", prop, state)
		}
	}
}

func TestWithoutReverbThePageConnectsToNothingAndListsPoll(t *testing.T) {
	client := tests.New(t)
	editor := tests.As(t, client, models.RoleEditor)

	posts := editor.Get("/admin/forge/posts").AssertOK().
		AssertPropMissing("panel.broadcasting").
		AssertProp("resource.table.live", map[string]any{})
	if live := halogentest.LiveProps(t, posts); len(live) != 0 {
		t.Errorf("the page follows %+v with no broadcast server", live)
	}
}

func TestAResourcesChannelFollowsItsPolicy(t *testing.T) {
	client := tests.New(t, reverb)
	editor, contributor := tests.As(t, client, models.RoleEditor), tests.As(t, client, models.RoleContributor)
	endpoint := "/admin/forge/broadcasting/auth"

	grant := subscribe(editor, endpoint, "private-halogen.admin.forge.posts").AssertOK().JSON[map[string]string]()
	if !strings.HasPrefix(grant["auth"], "forge-key:") {
		t.Errorf("the grant is %v", grant)
	}
	// The tags' policy lets editors list them, and contributors not.
	subscribe(editor, endpoint, "private-halogen.admin.forge.tags").AssertOK()
	subscribe(contributor, endpoint, "private-halogen.admin.forge.tags").AssertForbidden()
	subscribe(editor, endpoint, "private-halogen.admin.forge.unknown").AssertForbidden()
}

func TestAUsersChannelIsTheirOwn(t *testing.T) {
	client := tests.New(t, reverb)
	ctx := client.Context()
	author := tests.As(t, client, models.RoleAuthor)
	mine, theirs := *tests.Staff(t, ctx, models.RoleAuthor), *tests.Staff(t, ctx, models.RoleEditor)

	subscribe(author, "/admin/forge/broadcasting/auth", "private-halogen-user."+strconv.FormatInt(mine.ID, 10)).AssertOK()
	subscribe(author, "/admin/forge/broadcasting/auth", "private-halogen-user."+strconv.FormatInt(theirs.ID, 10)).AssertForbidden()
}

func TestTheNavigationChannelIsTheTitlesStaffs(t *testing.T) {
	client := tests.New(t, reverb)
	author := tests.As(t, client, models.RoleAuthor)

	subscribe(author, "/admin/forge/broadcasting/auth", "private-halogen-navigation.admin.forge").AssertOK()
	subscribe(author, "/admin/forge/broadcasting/auth", "private-halogen-navigation.admin.anvil").AssertForbidden()
	subscribe(author, "/admin/broadcasting/auth", "private-halogen-navigation.admin.forge").AssertForbidden()
}

func TestAGuestSubscribesToNothing(t *testing.T) {
	client := tests.New(t, reverb)
	response := subscribe(client.Client.NewBrowser(), "/admin/broadcasting/auth", "private-halogen.admin.forge.posts")
	if response.Status == 200 {
		t.Errorf("a guest subscribed: %s", response.Body)
	}
}

func postOf(t *testing.T, ctx context.Context, role models.Role, title string) models.Post {
	t.Helper()
	publication, err := model.Query[models.Publication]().WhereEq("slug", title).First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	post, err := model.Query[models.Post]().
		WhereEq("user_id", tests.Staff(t, ctx, role).ID).
		WhereEq("publication_id", publication.ID).
		OrderBy("id").
		First(ctx)
	if err != nil {
		t.Fatal(err)
	}

	return post
}
