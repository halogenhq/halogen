package posts

import (
	"context"
	"encoding/json/v2"
	"net/http"
	"slices"
	"strconv"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/eventtest"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	"go.laravel.com/web"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/table"

	"demo/admin"
	"demo/models"
	"demo/policies"
	"demo/tests"
)

func TestASaveThatAHookRefusesRollsTheTagSyncBack(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor := halogentest.ActAsFirst[models.User](t, ctx, "role")(client.Client.NewBrowser(), "editor")
	events := eventtest.New(client)
	key := tagKeys(t, ctx)
	refused := `Another post already has the address "taken". Choose another title.`
	editor.WithoutRedirects().PostJSON("/admin/forge/posts", map[string]any{"title": "Taken"}).AssertFound()
	editor.WithoutRedirects().PostJSON("/admin/forge/posts", map[string]any{"title": "Kept", "tags": []string{key["Rust"]}}).AssertFound()
	kept := stored(t, ctx, "Kept")
	laravelPosts := linkedPosts(t, ctx, key["Laravel"])
	created := len(events.Dispatched[halogen.RecordCreated]())

	// The post's hooks run once the tags are linked, and refuse a title
	// whose address another post has: the tags roll back with the post.
	editor.From("/admin/forge/posts/create").
		PostJSON("/admin/forge/posts", map[string]any{"title": "Taken", "tags": []string{key["Laravel"]}}).
		AssertFlash("toasts.0.title", refused)
	if taken, err := model.Query[models.Post]().WhereEq("title", "Taken").Count(ctx); err != nil || taken != 1 {
		t.Errorf("%d posts are titled Taken (%v), not the first alone", taken, err)
	}
	if got := len(events.Dispatched[halogen.RecordCreated]()); got != created {
		t.Errorf("the create that rolled back dispatched %d events", got-created)
	}

	edit := "/admin/forge/posts/" + strconv.FormatInt(kept.ID, 10)
	editor.From(edit+"/edit").
		PatchJSON(edit, map[string]any{"title": "Taken", "tags": []string{key["Laravel"]}}).
		AssertFlash("toasts.0.title", refused)
	if post := stored(t, ctx, "Kept"); post.Slug != "kept" {
		t.Errorf("the refused save moved the post to the address %s", post.Slug)
	}
	assertTags(t, ctx, &kept, "Rust")
	if got := linkedPosts(t, ctx, key["Laravel"]); got != laravelPosts {
		t.Errorf("Laravel tags %d posts after the refused saves, not %d", got, laravelPosts)
	}
}

func TestWithoutThePanelsTransactionsASaveThatAHookRefusesLinksNothing(t *testing.T) {
	client := onDesk(t)
	ctx := client.Context()
	editor := halogentest.ActAsFirst[models.User](t, ctx, "role")(client.Client.NewBrowser(), "editor")
	key := tagKeys(t, ctx)
	editor.WithoutRedirects().PostJSON("/desk/forge/posts", map[string]any{"title": "Kept", "tags": []string{key["Rust"]}}).AssertFound()
	kept := stored(t, ctx, "Kept")
	laravelPosts := linkedPosts(t, ctx, key["Laravel"])

	// The desk runs no transaction of its own, so the one that a save which
	// links records runs is what rolls the links back with the record.
	editor.From("/desk/forge/posts/create").
		PostJSON("/desk/forge/posts", map[string]any{"title": "Refused", "tags": []string{key["Laravel"]}}).
		AssertFlash("toasts.0.title", "Refused.")
	if refused, err := model.Query[models.Post]().WhereEq("title", "Refused").Exists(ctx); err != nil || refused {
		t.Errorf("the refused create left its post (%v)", err)
	}

	edit := "/desk/forge/posts/" + strconv.FormatInt(kept.ID, 10)
	editor.From(edit+"/edit").
		PatchJSON(edit, map[string]any{"title": "Refused", "tags": []string{key["Laravel"]}}).
		AssertFlash("toasts.0.title", "Refused.")
	stored(t, ctx, "Kept")
	assertTags(t, ctx, &kept, "Rust")
	if got := linkedPosts(t, ctx, key["Laravel"]); got != laravelPosts {
		t.Errorf("Laravel tags %d posts after the refused saves, not %d", got, laravelPosts)
	}
}

func TestTheWriteEventsCarryTheTagsThatASaveLinks(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor := halogentest.ActAsFirst[models.User](t, ctx, "role")(client.Client.NewBrowser(), "editor")
	events := eventtest.New(client)
	key := tagKeys(t, ctx)

	editor.WithoutRedirects().
		PostJSON("/admin/forge/posts", map[string]any{"title": "Tagged", "tags": []string{key["React"], key["Rust"]}}).
		AssertFound()
	halogentest.AssertWriteEvent(t, events, func(e halogen.RecordCreated) bool {
		change, ok := e.Change("tags")
		return ok && string(change.Old) == "null" && sameKeys(t, change.New, key["Rust"], key["React"])
	})

	post := stored(t, ctx, "Tagged")
	edit := "/admin/forge/posts/" + strconv.FormatInt(post.ID, 10)
	editor.WithoutRedirects().PatchJSON(edit, map[string]any{"title": "Tagged", "tags": []string{key["Laravel"]}}).AssertFound()
	halogentest.AssertWriteEvent(t, events, func(e halogen.RecordUpdated) bool {
		change, ok := e.Change("tags")
		return ok && len(e.Changes) == 1 && sameKeys(t, change.Old, key["Rust"], key["React"]) && sameKeys(t, change.New, key["Laravel"])
	})

	// A save that keeps the post's values and its tags changes nothing.
	updated := len(events.Dispatched[halogen.RecordUpdated]())
	editor.WithoutRedirects().PatchJSON(edit, map[string]any{"title": "Tagged", "tags": []string{key["Laravel"]}}).AssertFound()
	if got := len(events.Dispatched[halogen.RecordUpdated]()); got != updated {
		t.Errorf("a save that changed nothing dispatched %d events", got-updated)
	}
}

func TestASaveOfTheTagsAloneMovesTheVersionThatUpdatedAtGives(t *testing.T) {
	client := onDesk(t)
	ctx := client.Context()
	actAs := halogentest.ActAsFirst[models.User](t, ctx, "role")
	editor, admin := actAs(client.Client.NewBrowser(), "editor"), actAs(client.Client.NewBrowser(), "admin")
	key := tagKeys(t, ctx)
	editor.WithoutRedirects().PostJSON("/desk/forge/posts", map[string]any{"title": "Raced"}).AssertFound()
	post := stored(t, ctx, "Raced")
	edit := "/desk/forge/posts/" + strconv.FormatInt(post.ID, 10)
	version := editor.Get(edit + "/edit").AssertOK().Prop[any]("record.version")

	editor.WithoutRedirects().
		PatchJSON(edit, map[string]any{"title": post.Title, "tags": []string{key["React"]}, "version": version}).
		AssertRedirect(edit + "/edit")
	if moved := editor.Get(edit + "/edit").AssertOK().Prop[any]("record.version"); moved == version {
		t.Errorf("the save of the tags alone left the version at %v", version)
	}

	// The admin's save started from the same version, and finds the
	// editor's tags to merge rather than overwriting them.
	admin.From(edit+"/edit").
		PatchJSON(edit, map[string]any{"title": post.Title, "tags": []string{key["Laravel"]}, "version": version}).
		AssertFlash("conflict.theirs.tags", []any{key["React"]})
	assertTags(t, ctx, &post, "React")
}

// onDesk returns the test client of The Forge with the desk beside its
// admin panel.
func TestASaveOfALivePostSaysThatReadersSeeItAndStaysOnTheEditPage(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	// The admin reads the panel in English.
	admin := halogentest.ActAsFirst[models.User](t, ctx, "role")(client.Client.NewBrowser(), "admin")
	forge, err := model.Query[models.Publication]().WhereEq("slug", "forge").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	saved := func(published bool) (models.Post, *webtest.Response) {
		// Without a cover, whose license the partial save would have to send.
		post, err := model.Query[models.Post]().WhereEq("publication_id", forge.ID).WhereEq("published", published).WhereNull("cover").OrderBy("id").First(ctx)
		if err != nil {
			t.Fatal(err)
		}
		edit := "/admin/forge/posts/" + strconv.FormatInt(post.ID, 10)
		page := admin.From(edit+"/edit").
			PatchJSON(edit, map[string]any{"title": post.Title, "excerpt": "The teaser that a ready post needs."}).
			AssertRedirect(edit+"/edit").
			AssertFlash("toasts.0.title", "Post saved").
			AssertFlash("toasts.0.status", "success").
			AssertFlash("toasts.0.actions.0.label", "View").
			// The request's host, which httptest's requests name example.com.
			AssertFlash("toasts.0.actions.0.url", "http://example.com"+edit)

		return post, page
	}

	live, page := saved(true)
	page.AssertFlash("toasts.0.body", live.Title+" is live: readers see this version now.")
	draft, page := saved(false)
	page.AssertFlash("toasts.0.body", draft.Title)
}

func onDesk(t *testing.T) *laraveltest.Client {
	return tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = append(options.Packages, desk())
	}))
}

// desk is a panel of saves that race and fail: it runs no transaction of its
// own, and its posts check a save's version by the post's updated_at, as a
// resource without a version column does, write their headline and tags
// alone, and refuse the headline Refused once they wrote it.
func desk() *halogen.Panel[models.User] {
	refuse := func(_ context.Context, post *models.Post) error {
		if post.Title == "Refused" {
			return web.Errorf(http.StatusConflict, "Refused.")
		}
		return nil
	}

	return halogen.NewPanel("desk", policies.ViewPanel()).
		Renderer(react.New()).
		Tenant[models.Publication]().
		Resources(halogen.NewResource[models.Post, models.User]().
			TenantOwnershipRelationship(func(p *models.Post) *int64 { return &p.PublicationID }).
			Policy(halogen.Policy[models.Post, models.User]{
				ViewAny: policies.ViewAnyPosts,
				Create:  policies.CreatePost,
				View:    policies.ViewPost,
				Update:  policies.UpdatePost,
				Delete:  policies.DeletePost,
			}).
			AfterCreate(refuse).
			AfterSave(refuse).
			Form(func(p *models.Post) *form.Form {
				return form.New(
					form.NewHidden(&p.UserID).FillOnCreateFunc(func(ctx context.Context) (int64, error) {
						return auth.User[models.User](ctx).ID, nil
					}),
					form.NewTextInput(&p.Title).Required(),
					form.NewBelongsToManySelect(&p.Tags, "name"),
				)
			}).
			Table(func(p *models.Post) *table.Table {
				return table.New(table.NewTextColumn(&p.Title))
			}),
			admin.Tags())
}

// linkedPosts returns how many posts the tag of key tags.
func linkedPosts(t *testing.T, ctx context.Context, key string) int {
	t.Helper()
	id, err := strconv.ParseInt(key, 10, 64)
	if err != nil {
		t.Fatal(err)
	}
	count, err := model.Related[models.Post](&models.Tag{ID: id}, "posts").Count(ctx)
	if err != nil {
		t.Fatal(err)
	}

	return count
}

// sameKeys reports whether value, a change's JSON, is the list of keys, in
// their order.
func sameKeys(t *testing.T, value []byte, keys ...string) bool {
	t.Helper()
	var got []string
	if err := json.Unmarshal(value, &got); err != nil {
		t.Errorf("the change %s isn't a list of keys: %v", value, err)
		return false
	}

	return slices.Equal(got, keys)
}

func TestAWritersEditSavesItselfQuietlyAndConflictsAsASaveWould(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	actAs := halogentest.ActAsFirst[models.User](t, ctx, "role")
	author, editor := actAs(client.Client.NewBrowser(), "author"), actAs(client.Client.NewBrowser(), "editor")
	writer, err := model.Query[models.User]().WhereEq("email", "author@example.com").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	// Without a cover, whose license the partial save would have to send.
	post, err := model.Query[models.Post]().WhereEq("user_id", writer.ID).WhereEq("published", false).WhereNull("cover").OrderBy("id").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	edit := "/admin/forge/posts/" + strconv.FormatInt(post.ID, 10)
	page := author.Get(edit+"/edit").AssertOK().AssertProp("resource.autosave", 5000)
	posts := halogentest.ResourceAt("/admin/forge/posts").SubmittedFrom(t, page)

	// The autosave stays on the edit page without a toast, since the form's
	// bar says it saved.
	saved := posts.Autosave(t, author, post.ID, map[string]any{"title": post.Title, "excerpt": "Half", "version": page.Prop[any]("record.version")}).
		AssertRedirect(edit + "/edit")
	halogentest.AssertNotNotified(t, saved)
	mine := author.Get(edit + "/edit").AssertOK().Prop[any]("record.version")

	// Once the editor saves, the writer's next autosave conflicts, as a save
	// would, and writes nothing.
	editor.From(edit+"/edit").
		PatchJSON(edit, map[string]any{"title": "Theirs", "excerpt": "Half", "version": mine}).
		AssertRedirect(edit + "/edit")
	conflict := posts.Autosave(t, author, post.ID, map[string]any{"title": post.Title, "excerpt": "Whole", "version": mine}).
		AssertFlash("conflict.theirs.title", "Theirs")
	halogentest.AssertNotNotified(t, conflict)
	stored, err := model.Query[models.Post]().WhereEq("id", post.ID).First(ctx)
	if err != nil || stored.Excerpt == nil || *stored.Excerpt != "Half" || stored.Title != "Theirs" {
		t.Errorf("the post holds %q, %v: %v", stored.Title, stored.Excerpt, err)
	}
}
