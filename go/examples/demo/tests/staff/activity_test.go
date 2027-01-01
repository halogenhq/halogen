package staff

import (
	"context"
	"fmt"
	"net/url"
	"slices"
	"strings"
	"sync/atomic"
	"testing"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/cache"
	"go.laravel.com/db"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	"go.laravel.com/queuetest"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"demo/admin"
	"demo/models"
	"demo/tests"
)

func TestTheTimelineLoadsOnDemandAndWithholdsTheFee(t *testing.T) {
	c := tests.New(t)
	ctx := c.Context()
	chief := tests.As(t, c, models.RoleAdmin)
	queue := queuetest.New(c)
	const path = "/admin/forge/posts/2"
	chief.WithoutRedirects().WithHeader("If-Match", "*").PatchJSON(path, map[string]any{"title": "The compiler handbook", "fee": 1500000}).AssertFound()
	updated := func(e halogen.StoredActivity[models.User]) bool { return e.Event == "updated" }
	entry := halogentest.AssertActivityLogged(t, ctx, admin.Activity, "/admin", "posts", 2, updated)
	if entry.Actor != "1" || entry.User == nil || entry.Tenant != "1" {
		t.Fatalf("wrong actor or tenant: %+v", entry)
	}
	view := chief.Get(path).AssertOK().AssertProp("hasActivity", true).AssertPropMissing("activity").
		AssertProp("activityUrl", "http://example.com/admin/forge/activity?filter[resource][]=posts&filter[record_key]=2")
	timeline := view.ReloadOnly("activity").AssertOK()
	timeline.AssertProp("activity.data.0.label", "Updated").AssertProp("activity.data.0.actor.id", 1)
	changes := timeline.Prop[[]schema.ActivityChange]("activity.data.0.changes")
	if !slices.ContainsFunc(changes, func(c schema.ActivityChange) bool {
		return c.Field == "fee" && string(c.New) == "1500000" && c.Component != nil
	}) {
		t.Fatalf("fee missing from %+v", changes)
	}
	viewer := tests.As(t, c, models.RoleViewer)
	hidden := viewer.Get(path).AssertOK().ReloadOnly("activity").AssertOK()
	if strings.Contains(hidden.Body, "1500000") || strings.Contains(hidden.Body, `"fee"`) {
		t.Fatal("the board saw the fee")
	}
	hidden.AssertProp("activity.data.0.changes.0.label", "Title").AssertProp("activity.data.0.changes.0.new", "The compiler handbook")
	halogentest.AssertActivityQueued(t, queue, func(j admin.ReindexPost) bool { return j.PostID == 2 && j.Actor == "1" })
	tests.As(t, c, models.RoleEditor).Get("/admin/forge/activity").AssertForbidden()
}

func TestAPageShowsItsSavesToWhoMayOpenIt(t *testing.T) {
	c := tests.New(t)
	editor := tests.As(t, c, models.RoleEditor).WithoutRedirects()
	editor.WithHeader("If-Match", "*").PatchJSON("/admin/forge/website/settings", map[string]any{
		"site_name": "The Forge Weekly", "tagline": nil, "contact_email": "newsroom@example.com",
		"comments_enabled_by_default": true, "structured_data": nil,
	}).AssertFound()
	chief := tests.As(t, c, models.RoleAdmin)
	for _, writer := range []*webtest.Client{editor, chief.WithoutRedirects()} {
		profile := writer.Get("/admin/forge/profile").AssertOK().Prop[map[string]any]("record")
		profile["bio"] = "Edits the magazine."
		writer.PatchJSON("/admin/forge/profile", profile).AssertFound()
	}

	changed := func(page, actor string) []string {
		row := chief.Get("/admin/forge/activity?filter[resource][]=" + url.QueryEscape(page) + "&filter[event][]=page_saved&filter[user_id][]=" + actor).AssertOK()
		row.AssertProp("records.data.0.resource", page).AssertProp("records.data.0.label", "Saved")
		var fields []string
		for _, change := range row.Prop[schema.ActivityEntry]("records.data.0.entry").Changes {
			fields = append(fields, change.Field)
		}
		return fields
	}
	if fields := changed("website/settings", "2"); !slices.Contains(fields, "site_name") {
		t.Errorf("the editor-in-chief sees the settings change %q", fields)
	}
	// A colleague's profile tells that it changed, and only to its owner what.
	if fields := changed("profile", "2"); len(fields) != 0 {
		t.Errorf("the editor-in-chief sees the editor's profile change %q", fields)
	}
	if fields := changed("profile", "1"); !slices.Contains(fields, "bio") {
		t.Errorf("the admin sees their own profile change %q", fields)
	}
	if rows := chief.Get("/admin/anvil/activity?filter[event][]=page_saved").AssertOK().Prop[[]map[string]any]("records.data"); len(rows) != 0 {
		t.Errorf("another title shows %d of its saves", len(rows))
	}
	// The editor-in-chief took the Activity page from the viewers' role.
	tests.As(t, c, models.RoleViewer).Get("/admin/forge/activity").AssertForbidden()
}

func TestAnActivityFilterAndPruneKeepOnlyTheMatchingEntries(t *testing.T) {
	c := tests.New(t)
	ctx := c.Context()
	chief := tests.As(t, c, models.RoleAdmin)
	chief.WithoutRedirects().WithHeader("If-Match", "*").PatchJSON("/admin/forge/tags/1", map[string]any{"name": "Rust language", "handle": "rust"}).AssertFound()
	c.Travel(366 * 24 * time.Hour)
	chief.WithoutRedirects().WithHeader("If-Match", "*").PatchJSON("/admin/forge/tags/2", map[string]any{"name": "Laravel framework", "handle": "laravel"}).AssertFound()
	page := chief.Get("/admin/forge/activity?filter[resource][]=tags&filter[event][]=updated&filter[user_id][]=1&search=2").AssertOK()
	page.AssertProp("records.data.0.entry.changes.0.old", "Laravel").AssertProp("records.data.0.entry.changes.0.new", "Laravel framework")
	if rows := page.Prop[[]map[string]any]("records.data"); len(rows) != 1 {
		t.Errorf("the record filter returned %d records", len(rows))
	}
	before := time.Now().UTC().Add(48 * time.Hour).Format("2006-01-02")
	chief.Get("/admin/forge/activity?filter[created_at]=.."+before).AssertOK().AssertProp("records.data.0.record_key", "1")
	c.Command("halogen:prune").AssertSuccessful()
	halogentest.AssertActivityNotLogged(t, ctx, admin.Activity, "/admin", "tags", 1)
	halogentest.AssertActivityLogged(t, ctx, admin.Activity, "/admin", "tags", 2, func(e halogen.StoredActivity[models.User]) bool { return e.Event == "updated" })
}

func TestAPruneLeavesTheEntriesToARunThatIsStillGoing(t *testing.T) {
	c := tests.New(t)
	ctx := c.Context()
	chief := tests.As(t, c, models.RoleAdmin)
	chief.WithoutRedirects().WithHeader("If-Match", "*").PatchJSON("/admin/forge/tags/1", map[string]any{"name": "Rust language", "handle": "rust"}).AssertFound()
	c.Travel(366 * 24 * time.Hour)
	// Another server's run, which holds the command's lock.
	running := cache.Lock("framework/command:13:halogen:prune", time.Hour)
	if held, err := running.Acquire(ctx); err != nil || !held {
		t.Fatalf("the prune's lock: held %v, %v", held, err)
	}
	c.Command("halogen:prune").AssertSuccessful().AssertOutputContains("The [halogen:prune] command is already running.")
	halogentest.AssertActivityLogged(t, ctx, admin.Activity, "/admin", "tags", 1, func(e halogen.StoredActivity[models.User]) bool { return e.Event == "updated" })
	if _, err := running.Release(ctx); err != nil {
		t.Fatal(err)
	}
	c.Command("halogen:prune").AssertSuccessful()
	halogentest.AssertActivityNotLogged(t, ctx, admin.Activity, "/admin", "tags", 1)
}

func TestTheActivityPageReadsPastItsFirstHundredEntries(t *testing.T) {
	c := tests.New(t)
	for range 130 {
		if err := admin.Activity.Record(c.Context(), halogen.Activity{Panel: "/admin", Event: "indexed", Tenant: "1"}); err != nil {
			t.Fatal(err)
		}
	}
	chief := tests.As(t, c, models.RoleAdmin)

	var ids []string
	// Below the 130 is the seed's week, 19 entries of it in The Forge.
	for number, size := range map[string]int{"1": 100, "2": 49} {
		page := chief.Get("/admin/forge/activity?per_page=100&page=" + number).AssertOK()
		rows := page.Prop[[]map[string]any]("records.data")
		if len(rows) != size {
			t.Fatalf("page %s has %d entries, not %d", number, len(rows), size)
		}
		for _, row := range rows {
			ids = append(ids, row["id"].(string))
		}
	}
	slices.Sort(ids)
	if distinct := len(slices.Compact(ids)); distinct != 149 {
		t.Errorf("the pages list %d of the 149 entries", distinct)
	}
}

func TestATitlesActivityPageReadsItsOwnEntriesOnly(t *testing.T) {
	var reads atomic.Int32
	c := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.QueryListener = func(_ context.Context, query db.ExecutedQuery) {
			if strings.Contains(query.SQL, "activity_log") && strings.Contains(query.SQL, "order by") {
				reads.Add(1)
			}
		}
	}))
	record := func(tenant, resource string) {
		if err := admin.Activity.Record(c.Context(), halogen.Activity{Panel: "/admin", Resource: resource, RecordKey: "1", RecordTitle: "Counted", Event: "indexed", Tenant: tenant}); err != nil {
			t.Fatal(err)
		}
	}
	// A venue is every title's, and a tag one's.
	record("1", "venues")
	for range 250 {
		record("1", "tags")
	}
	chief := tests.As(t, c, models.RoleAdmin)

	page := chief.Get("/admin/anvil/activity?search=counted").AssertOK()
	if rows := page.Prop[[]map[string]any]("records.data"); len(rows) != 1 || rows[0]["resource"] != "venues" {
		t.Errorf("The Anvil shows %+v", rows)
	}
	if count := reads.Load(); count != 1 {
		t.Errorf("The Anvil reads the log %d times", count)
	}
}

func TestATitlesActivityPageShowsTheLoginsOfItsOwnStaff(t *testing.T) {
	var asked atomic.Int32
	c := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.QueryListener = func(_ context.Context, query db.ExecutedQuery) {
			if strings.Contains(query.SQL, "publication_user") {
				asked.Add(1)
			}
		}
	}))
	ctx := c.Context()
	// The editor serves both titles, and the author The Forge alone.
	editor, author := tests.Staff(t, ctx, models.RoleEditor), tests.Staff(t, ctx, models.RoleAuthor)
	// The two who serve both titles too, one of whose logins and one of whose logouts the seed holds.
	linh, chi := tests.Staff(t, ctx, models.RoleAdmin).AuthIdentifier(), tests.Staff(t, ctx, models.RoleModerator).AuthIdentifier()
	login := func(actor string, times int) {
		// The entries' IDs hold the time to the millisecond, so a later login has a greater one.
		time.Sleep(2 * time.Millisecond)
		for range times {
			if err := admin.Activity.Record(ctx, halogen.Activity{Actor: actor, Panel: "/admin", Event: "logged_in"}); err != nil {
				t.Fatal(err)
			}
		}
	}
	login(editor.AuthIdentifier(), 26)
	login(author.AuthIdentifier(), 30)
	// The entry of an account that is gone.
	login("", 1)
	chief := tests.As(t, c, models.RoleAdmin)

	// A page asks for the titles of the people whose logins it reads.
	for title, want := range map[string]struct {
		sizes  []int
		checks []int32
		actors []string
	}{
		"forge": {[]int{25, 25, 8}, []int32{1, 2, 3}, []string{linh, chi, editor.AuthIdentifier(), author.AuthIdentifier()}},
		"anvil": {[]int{25, 3, 0}, []int32{2, 3, 3}, []string{linh, chi, editor.AuthIdentifier()}},
	} {
		slices.Sort(want.actors)
		var actors []string
		for i, size := range want.sizes {
			asked.Store(0)
			page := chief.Get(fmt.Sprintf("/admin/%s/activity?filter[logins]=1&page=%d", title, i+1)).AssertOK()
			if count := asked.Load(); count != want.checks[i] {
				t.Errorf("page %d of %s asks for the titles of %d users, not %d", i+1, title, count, want.checks[i])
			}
			rows := page.Prop[[]map[string]any]("records.data")
			if len(rows) != size {
				t.Errorf("page %d of %s has %d entries, not %d", i+1, title, len(rows), size)
			}
			if next := page.Prop[*string]("records.next_page_url"); (next != nil) != (i+1 < len(want.sizes) && want.sizes[i+1] > 0) {
				t.Errorf("page %d of %s leads to %v", i+1, title, next)
			}
			for _, row := range rows {
				actors = append(actors, row["user_id"].(string))
			}
		}
		slices.Sort(actors)
		if actors = slices.Compact(actors); !slices.Equal(actors, want.actors) {
			t.Errorf("%s shows the logins of %q, not %q", title, actors, want.actors)
		}

		chosen := slices.DeleteFunc([]string{editor.AuthIdentifier(), author.AuthIdentifier()}, func(actor string) bool { return !slices.Contains(want.actors, actor) })
		path := "/admin/" + title + "/activity"
		for query, offers := range map[string][]string{
			"": want.actors, "search=nobody-has-this-name": nil,
			"values[]=" + author.AuthIdentifier() + "&values[]=" + editor.AuthIdentifier(): chosen,
		} {
			var offered []string
			for _, option := range chief.GetJSON(path + "/filters/user_id/options?" + query).AssertOK().JSON[[]schema.SelectOption]() {
				offered = append(offered, option.Value)
			}
			if slices.Sort(offered); !slices.Equal(offered, offers) {
				t.Errorf("%s offers the users %q for %q, not %q", title, offered, query, offers)
			}
		}
		byAuthor := 0
		if slices.Contains(want.actors, author.AuthIdentifier()) {
			byAuthor = 25
		}
		for query, size := range map[string]int{
			"filter[user_id][]=" + author.AuthIdentifier():                          byAuthor,
			"filter[user_id][]=999999":                                              0,
			"filter[user_id][]=999999&filter[user_id][]=" + editor.AuthIdentifier(): 25,
		} {
			if rows := chief.Get(path + "?" + query).AssertOK().Prop[[]map[string]any]("records.data"); len(rows) != size {
				t.Errorf("%s has %d entries for %q, not %d", title, len(rows), query, size)
			}
		}
	}
}

// Two hundred checks without anyone to offer don't end the search.
func TestTheActivityPagesPeopleAreFoundPastThoseOfOtherTitles(t *testing.T) {
	c := tests.New(t)
	ctx := c.Context()
	hire := func(name string) *models.User {
		user := models.User{Name: name, Email: name + "@forge.example", Password: "unused", Role: models.RoleAuthor, Locale: "en"}
		if err := model.Create(ctx, &user); err != nil {
			t.Fatal(err)
		}
		if err := admin.Activity.Record(ctx, halogen.Activity{Actor: user.AuthIdentifier(), Panel: "/admin", Event: "logged_in"}); err != nil {
			t.Fatal(err)
		}

		return &user
	}
	for number := range 205 {
		hire(fmt.Sprintf("reporter-%03d", number))
	}
	last := hire("reporter-last")
	anvil, err := model.Query[models.Publication]().WhereEq("slug", "anvil").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	if err := model.Attach(ctx, &anvil, *last); err != nil {
		t.Fatal(err)
	}

	offered := tests.As(t, c, models.RoleAdmin).GetJSON("/admin/anvil/activity/filters/user_id/options?search=reporter").AssertOK().JSON[[]schema.SelectOption]()
	if len(offered) != 1 || offered[0].Value != last.AuthIdentifier() {
		t.Errorf("the filter offers %+v", offered)
	}
}

func TestPublishingRecordsOnlyTheSuccessfulMembersOfTheBatch(t *testing.T) {
	c := tests.New(t)
	ctx := c.Context()
	editor := tests.As(t, c, models.RoleEditor)
	halogentest.CallBulkAction(editor.WithoutRedirects(), "/admin/forge/posts", "publish-selected", []any{"1", "2", "4", "12"}, nil).AssertFound()
	halogentest.AssertActivityNotLogged(t, ctx, admin.Activity, "/admin", "posts", 2)
	entry := halogentest.AssertActivityLogged(t, ctx, admin.Activity, "/admin", "posts", 4, func(e halogen.StoredActivity[models.User]) bool {
		return e.Event == "publish-selected" && e.Batch != ""
	})
	halogentest.AssertActivityLogged(t, ctx, admin.Activity, "/admin", "posts", 12, func(e halogen.StoredActivity[models.User]) bool { return e.Batch == entry.Batch })
	editor.Get("/admin/forge/posts/4").AssertOK().AssertPropMissing("activityUrl").ReloadOnly("activity").AssertOK().
		AssertProp("activity.data.0.kind", "bulkAction").AssertProp("activity.data.0.batchSize", 2)
}

func TestActivityFollowsLiveSharedRecordsAcrossTitles(t *testing.T) {
	c := tests.New(t)
	chief := tests.As(t, c, models.RoleAdmin)
	chief.Get("/admin/forge/activity?filter[resource][]=meetups/agenda-items").AssertOK().AssertProp("records.data", []any{})
	chief.WithoutRedirects().WithHeader("If-Match", "*").PatchJSON("/admin/forge/meetups/1/agenda-items/3", map[string]any{
		"title": "Production observability", "starts_at": "20:30:00", "minutes": 20,
	}).AssertFound()
	chief.Get("/admin/anvil/activity?filter[resource][]=meetups/agenda-items&search=3").AssertOK().
		AssertProp("records.data.0.entry.changes.0.new", "Production observability").
		AssertPropMissing("records.data.0.entry.recordUrl")
}

// The viewers' role holds no Activity page, which the editor-in-chief took
// from it.
func TestTheStaffHeaderOpensTheActorsHistory(t *testing.T) {
	c := tests.New(t)
	page := tests.As(t, c, models.RoleAdmin).Get("/admin/forge/staff/2").AssertOK()
	halogentest.AssertRecordActionHasURL(t, page, "activity", "http://example.com/admin/forge/activity?filter[user_id][]=2")
	for _, role := range []models.Role{models.RoleEditor, models.RoleViewer} {
		halogentest.AssertHeaderActionHidden(t, tests.As(t, c, role).Get("/admin/forge/staff/2").AssertOK(), "activity")
	}
}

func TestARefusedSaveLeavesNoHistoryOrIndexingJob(t *testing.T) {
	c := tests.New(t)
	ctx := c.Context()
	editor := tests.As(t, c, models.RoleEditor)
	queue := queuetest.New(c)
	editor.WithoutRedirects().PostJSON("/admin/forge/posts", map[string]any{"title": "Taken"}).AssertFound()
	editor.From("/admin/forge/posts/2/edit").WithHeader("If-Match", "*").PatchJSON("/admin/forge/posts/2", map[string]any{"title": "Taken"}).
		AssertFlash("toasts.0.title", `Một bài khác đã dùng địa chỉ "taken". Chọn tiêu đề khác.`)
	halogentest.AssertActivityNotLogged(t, ctx, admin.Activity, "/admin", "posts", 2)
	queue.AssertNotPushed[admin.ReindexPost]()
}

func TestADeletedPostLeavesItsHistoryOnlyWithItsOwnTitle(t *testing.T) {
	c := tests.New(t)
	ctx := c.Context()
	chief := tests.As(t, c, models.RoleAdmin)
	chief.WithoutRedirects().PostJSON("/admin/forge/posts/5/actions/delete", map[string]any{}).AssertFound()
	halogentest.AssertActivityLogged(t, ctx, admin.Activity, "/admin", "posts", 5, func(e halogen.StoredActivity[models.User]) bool {
		return e.Event == "deleted" && slices.ContainsFunc(e.Changes, func(change halogen.FieldChange) bool {
			return change.Field == "title" && string(change.Old) != "null" && string(change.New) == "null"
		})
	})
	const path = "/activity?filter[resource][]=posts&filter[event][]=deleted&search=5"
	chief.Get("/admin/forge"+path).AssertOK().AssertProp("records.data.0.entry.kind", "deleted").AssertPropMissing("records.data.0.entry.recordUrl")
	chief.Get("/admin/anvil"+path).AssertOK().AssertProp("records.data", []any{})
	// The title outlives the record, and the search finds it.
	title := halogentest.AssertActivityLogged(t, ctx, admin.Activity, "/admin", "posts", 5, func(e halogen.StoredActivity[models.User]) bool { return e.Event == "deleted" }).RecordTitle
	named := "/activity?search=" + url.QueryEscape(strings.ToUpper(title))
	chief.Get("/admin/forge"+named).AssertOK().AssertProp("records.data.0.record", title).AssertProp("records.data.0.record_kind", "Post")
	chief.Get("/admin/anvil"+named).AssertOK().AssertProp("records.data", []any{})
}

// assertActedThrough checks how the admin reads actor's update of post: from
// origin on its timeline, as shown on the Activity page, and never with the
// token.
func assertActedThrough(t *testing.T, c *laraveltest.Client, post string, origin halogen.Origin, shown string) {
	t.Helper()
	chief := tests.As(t, c, models.RoleAdmin)
	timeline := chief.Get("/admin/forge/posts/" + post).AssertOK().ReloadOnly("activity").AssertOK()
	entries := timeline.Prop[[]schema.ActivityEntry]("activity.data")
	if !slices.ContainsFunc(entries, func(e schema.ActivityEntry) bool {
		return e.Event == "updated" && e.Origin != nil && e.Origin.Kind == origin.Kind && e.Origin.Client != nil && *e.Origin.Client == origin.Client
	}) {
		t.Errorf("no update comes from %s: %+v", origin.Client, entries)
	}
	page := chief.Get("/admin/forge/activity?filter[resource][]=posts&filter[event][]=updated&search="+post).AssertOK().
		AssertProp("records.data.0.actor", shown)
	for _, response := range []*webtest.Response{timeline, page} {
		if origin.Token == "" || strings.Contains(response.Body, origin.Token) {
			t.Errorf("the page holds the token %q: %s", origin.Token, response.Body)
		}
	}
}

func TestAScriptsEditAndTheJobThatItQueuesReadViaTheAPI(t *testing.T) {
	c := tests.New(t, laraveltest.Queue("database"))
	ctx := c.Context()
	editor := tests.Staff(t, ctx, models.RoleEditor)
	script := halogentest.NewAPI(t, c, "admin", "/admin/forge/api", editor).Scopes(ai.ScopeRead, ai.ScopeWrite)
	version := script.Get("posts", 2).AssertOK().Header.Get("ETag")
	script.WithHeader("If-Match", version).Patch("posts", 2, map[string]any{"seo_title": "A handbook of the compiler"}).AssertOK()
	c.Command("queue:work --stop-when-empty").AssertSuccessful()

	of := func(event string) halogen.Origin {
		t.Helper()
		return halogentest.AssertActivityLogged(t, ctx, admin.Activity, "/admin", "posts", 2, func(e halogen.StoredActivity[models.User]) bool {
			return e.Event == event && e.Origin != (halogen.Origin{})
		}).Origin
	}
	origin := of("updated")
	if origin.Kind != schema.ActivityOriginKindAPI || origin.Client != "API client" {
		t.Errorf("the script's edit comes from %+v", origin)
	}
	if queued := of("reindexed"); queued != origin {
		t.Errorf("the job that the edit queued comes from %+v", queued)
	}
	assertActedThrough(t, c, "2", origin, editor.Name+" (Editor) via the API")

	browser := tests.As(t, c, models.RoleEditor)
	byHand := halogentest.ReadFormPage(t, browser.Get("/admin/forge/posts/2/edit").AssertOK()).Submitted()
	byHand["seo_title"] = "By hand"
	browser.WithoutRedirects().WithHeader("If-Match", "*").PatchJSON("/admin/forge/posts/2", byHand).AssertFound()
	halogentest.AssertActivityLogged(t, ctx, admin.Activity, "/admin", "posts", 2, func(e halogen.StoredActivity[models.User]) bool {
		return e.Event == "updated" && e.Origin == (halogen.Origin{})
	})
}

func TestAnEditThroughClaudeReadsViaClaude(t *testing.T) {
	c := tests.New(t)
	ctx := c.Context()
	editor := tests.Staff(t, ctx, models.RoleEditor)
	claude := halogen.Origin{Kind: schema.ActivityOriginKindMCP, Client: "Claude", Token: "01kcj2q3nb4s1v3w9x7y5z6a8m"}
	if err := admin.Activity.Record(ctx, halogen.Activity{
		Actor: editor.AuthIdentifier(), Panel: "/admin", Resource: "posts", RecordKey: "2", Event: "updated", Tenant: "1", Origin: claude,
	}); err != nil {
		t.Fatal(err)
	}

	assertActedThrough(t, c, "2", claude, editor.Name+" (Editor) via Claude")
}

// titlesOf returns the titles that the newest update of the first post shows of the records that field names.
func titlesOf(t *testing.T, reader *webtest.Client, field string) []string {
	t.Helper()
	entries := reader.Get("/admin/forge/posts/1").AssertOK().ReloadOnly("activity").AssertOK().Prop[[]schema.ActivityEntry]("activity.data")
	at := slices.IndexFunc(entries, func(e schema.ActivityEntry) bool { return e.Event == "updated" })
	if at < 0 {
		t.Fatalf("no update shows among %+v", entries)
	}
	var titles []string
	for _, change := range entries[at].Changes {
		for _, option := range change.OptionLabels[field].Options {
			titles = append(titles, option.Label)
		}
	}

	return titles
}

func TestADeletedTagIsNamedInTheHistoryOfItsOwnTitleAlone(t *testing.T) {
	c := tests.New(t)
	ctx := c.Context()
	chief := tests.As(t, c, models.RoleAdmin)
	record := func(tenant string) {
		t.Helper()
		if err := admin.Activity.Record(ctx, halogen.Activity{
			Actor: "1", Panel: "/admin", Resource: "posts", RecordKey: "1", Event: "updated", Tenant: tenant,
			Changes: []halogen.FieldChange{{
				Field: "tags", Old: []byte(`["1"]`), New: []byte(`["1","987654"]`),
				Labels: map[string][]schema.SelectOption{"tags": {{Value: "987654", Label: "Gone"}}},
			}},
		}); err != nil {
			t.Fatal(err)
		}
	}
	record("1")
	if titles := titlesOf(t, chief, "tags"); !slices.Equal(titles, []string{"Gone"}) {
		t.Errorf("the title's own history names the tag %q", titles)
	}
	record("2")
	if titles := titlesOf(t, chief, "tags"); len(titles) > 0 {
		t.Errorf("the history of another title names the tag %q", titles)
	}
}

func TestADeletedColleagueIsNamedToNobodySinceTheStaffListKeepsThemFromSome(t *testing.T) {
	c := tests.New(t)
	ctx := c.Context()
	chief := tests.As(t, c, models.RoleAdmin)
	reviewer := tests.Hire(t, ctx, models.RoleEditor, "grace@example.com")
	chief.WithoutRedirects().WithHeader("If-Match", "*").PatchJSON("/admin/forge/posts/1", map[string]any{
		"title": "Rust 1.92 in practice", "excerpt": "What changes when Rust 1.92 meets a real codebase.", "cover_licensed": true, "reviewer_id": reviewer.ID,
	}).AssertFound()
	named := func() bool {
		return slices.ContainsFunc(titlesOf(t, chief, "reviewer_id"), func(title string) bool { return strings.HasPrefix(title, reviewer.Name) })
	}
	if !named() {
		t.Error("the history doesn't name the reviewer")
	}
	if err := model.Delete(ctx, reviewer); err != nil {
		t.Fatal(err)
	}
	if named() {
		t.Error("the history names a colleague who is gone")
	}
}

func TestAnEntryOfAFieldThatHeldTextStillReads(t *testing.T) {
	c := tests.New(t)
	chief := tests.As(t, c, models.RoleAdmin)
	if err := admin.Activity.Record(c.Context(), halogen.Activity{
		Actor: "1", Panel: "/admin", Resource: "posts", RecordKey: "1", Event: "updated", Tenant: "1",
		Changes: []halogen.FieldChange{
			{Field: "reviewer_id", Old: []byte(`"draft"`), New: []byte(`"published"`)},
			{Field: "tags", Old: []byte(`["rust","1"]`), New: []byte(`["2.5"]`)},
		},
	}); err != nil {
		t.Fatal(err)
	}
	if titles := titlesOf(t, chief, "reviewer_id"); len(titles) > 0 {
		t.Errorf("the entry names %q", titles)
	}
	if titles := titlesOf(t, chief, "tags"); !slices.Equal(titles, []string{"Rust"}) {
		t.Errorf("the entry names the tags %q", titles)
	}
}
