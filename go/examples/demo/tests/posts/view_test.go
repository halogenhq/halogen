package posts

import (
	"context"
	"slices"
	"strconv"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/db"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	infolist "halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/table"

	"demo/admin"
	"demo/models"
	"demo/policies"
	"demo/tests"
)

// entries returns the entries and layouts of a View page's infolist, in its
// order, with each layout's own entries after it.
func entries(t *testing.T, page *webtest.Response) []map[string]any {
	t.Helper()
	var found []map[string]any
	var walk func(children []any)
	walk = func(children []any) {
		for _, child := range children {
			component := child.(map[string]any)
			found = append(found, component)
			if nested, ok := component["children"].([]any); ok {
				walk(nested)
			}
		}
	}
	walk(page.Prop[[]any]("resource.infolist.components"))

	return found
}

// entry returns the entry of a View page's infolist named name, or nil.
func entry(t *testing.T, page *webtest.Response, name string) map[string]any {
	t.Helper()
	for _, component := range entries(t, page) {
		if component["name"] == name {
			return component
		}
	}

	return nil
}

// section returns the section of a View page's infolist headed heading, or
// nil.
func section(t *testing.T, page *webtest.Response, heading string) map[string]any {
	t.Helper()
	for _, component := range entries(t, page) {
		if component["component"] == "Section" && component["heading"] == heading {
			return component
		}
	}

	return nil
}

// forgePost returns the first of The Forge's posts that narrow keeps.
func forgePost(t *testing.T, ctx context.Context, narrow func(*model.Builder[models.Post]) *model.Builder[models.Post]) models.Post {
	t.Helper()
	forge, err := model.Query[models.Publication]().WhereEq("slug", "forge").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	post, err := narrow(model.Query[models.Post]().WhereEq("publication_id", forge.ID)).OrderBy("id").First(ctx)
	if err != nil {
		t.Fatal(err)
	}

	return post
}

func TestTheViewPageShowsTheInfolistRatherThanTheForm(t *testing.T) {
	client := tests.New(t)
	editor := halogentest.ActAsFirst[models.User](t, client.Context(), "role")(client.Client.NewBrowser(), "editor")

	view := editor.Get("/admin/forge/posts/5").
		AssertInertia("Halogen/Resources/View").
		AssertProp("resource.infolist.components.0.name", "title").
		AssertProp("record.id", 5).
		// The record holds the infolist's entries alone: no form field,
		// version or option label.
		AssertPropMissing("record.user_id").
		AssertPropMissing("record.version").
		AssertPropMissing("optionLabels").
		// A lazy section's entries wait until it shows.
		AssertPropMissing("lazyEntries.dates-words-and-comments").
		AssertPropMissing("record.word_count")
	if title := view.Prop[string]("record.title"); title == "" {
		t.Error("the record shows no title")
	}
	if author := view.Prop[string]("record.user__name"); author == "" {
		t.Error("the record names no author")
	}
	var lazy map[string]any
	for _, component := range entries(t, view) {
		if component["heading"] == "Dates, words and comments" {
			lazy = component
		}
	}
	if lazy == nil || lazy["lazy"] != "dates-words-and-comments" || lazy["collapsible"] != true {
		t.Fatalf("the dates, words and comments are %v", lazy)
	}
	// The visibility's icon names itself, on hover and to a screen reader.
	visibility := entry(t, view, "visibility")
	if visibility["iconOnly"] != true || !is(t, visibility["labels"], `[{"value": "public", "label": "Public"}, {"value": "members", "label": "Members"}, {"value": "private", "label": "Private"}]`) {
		t.Errorf("the visibility is %v", visibility)
	}

	activity := view.ReloadOnly("lazyEntries.dates-words-and-comments").
		AssertProp("lazyEntries.dates-words-and-comments.urls", map[string]any{})
	values := activity.Prop[map[string]any]("lazyEntries.dates-words-and-comments.values")
	for _, name := range []string{"created_at", "updated_at", "word_count", "comments"} {
		if _, ok := values[name]; !ok {
			t.Errorf("the lazy section's entries leave out %s: %v", name, values)
		}
	}

	// The edit page still shows the form, with its version, and the form's
	// entries.
	edit := editor.Get("/admin/forge/posts/5/edit").AssertOK().AssertProp("entryUrls", map[string]any{})
	record := edit.Prop[map[string]any]("record")
	for _, name := range []string{"version", "created_at", "word_count"} {
		if _, ok := record[name]; !ok {
			t.Errorf("the edit page's record leaves out %s", name)
		}
	}
}

func TestOnlyAnAdminReceivesAPostsFee(t *testing.T) {
	client := tests.New(t)
	actAs := halogentest.ActAsFirst[models.User](t, client.Context(), "role")

	admin := halogentest.ReadInfolist(t, actAs(client.Client.NewBrowser(), "admin").Get("/admin/forge/posts/2").AssertOK()).
		AssertInfolistEntryState("fee", 2000000)
	if fee := admin.Entry("fee"); !is(t, fee["numeric"], `{"currency": "VND", "locale": "vi-VN"}`) {
		t.Errorf("the admin's fee is %v", fee)
	}

	halogentest.ReadInfolist(t, actAs(client.Client.NewBrowser(), "editor").Get("/admin/forge/posts/2").AssertOK()).
		AssertInfolistEntryHidden("fee")
}

func TestPublishAndTheOriginalFollowTheirEntriesAsThePostOffersThem(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor := halogentest.ActAsFirst[models.User](t, ctx, "role")(client.Client.NewBrowser(), "editor")

	// The editor publishes a draft from the heading of when it runs, and
	// its date offers nothing of its own.
	draft := editor.Get("/admin/forge/posts/5").AssertOK()
	publishing := section(t, draft, "Publishing")
	if actions, _ := publishing["headerActions"].([]any); len(actions) != 1 || actions[0].(map[string]any)["action"].(map[string]any)["name"] != "publish" || actions[0].(map[string]any)["state"] == nil {
		t.Errorf("the draft's Publishing heading offers %v", publishing["headerActions"])
	}
	if published := entry(t, draft, "published_at"); published["suffixAction"] != nil {
		t.Errorf("the draft's publishing date offers %v", published["suffixAction"])
	}
	if original := entry(t, draft, "canonical_url"); original["suffixAction"] != nil {
		t.Errorf("a post that ran nowhere else offers its original %v", original["suffixAction"])
	}

	syndicated := forgePost(t, ctx, func(query *model.Builder[models.Post]) *model.Builder[models.Post] {
		return query.WhereNotNull("canonical_url").Where("published", "=", true)
	})
	page := editor.Get("/admin/forge/posts/" + strconv.FormatInt(syndicated.ID, 10)).AssertOK()
	original := entry(t, page, "canonical_url")["suffixAction"].(map[string]any)
	if state := original["state"].(map[string]any); state["url"] != *syndicated.CanonicalURL {
		t.Errorf("the original leads to %v", state["url"])
	}
	// A published post's Publish shows nowhere: its action has no state.
	if actions, _ := section(t, page, "Publishing")["headerActions"].([]any); len(actions) != 1 || actions[0].(map[string]any)["state"] != nil {
		t.Errorf("a published post offers Publish in its Publishing heading: %v", actions)
	}
}

// writtenBy returns the first staff member whose role is role, and the
// first of The Forge's posts that they wrote that has tags and comments.
func writtenBy(t *testing.T, ctx context.Context, role models.Role) (models.User, models.Post) {
	t.Helper()
	writer, err := model.Query[models.User]().WhereEq("role", role).OrderBy("id").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	post := forgePost(t, ctx, func(query *model.Builder[models.Post]) *model.Builder[models.Post] {
		return query.Where("user_id", "=", writer.ID).
			WhereIn("id", model.Query[models.Comment]().Select("post_id")).
			WhereIn("id", db.Table("post_tag").Select("post_id"))
	})

	return writer, post
}

func TestAModeratorSeesAPostsTagsAndCommentsButNotItsAuthor(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	_, post := writtenBy(t, ctx, models.RoleAuthor)
	moderator := halogentest.ActAsFirst[models.User](t, ctx, "role")(client.Client.NewBrowser(), "moderator")

	view := moderator.Get("/admin/forge/posts/"+strconv.FormatInt(post.ID, 10)).
		AssertOK().
		// Moderators have no staff list, so the author's entry shows its
		// placeholder.
		AssertProp("record.user__name", nil)
	if tags := view.Prop[[]string]("record.tags__handle"); len(tags) == 0 {
		t.Error("the post shows no tags")
	}
	comments := view.ReloadOnly("lazyEntries.dates-words-and-comments").
		Prop[[]map[string]any]("lazyEntries.dates-words-and-comments.values.comments")
	if len(comments) == 0 {
		t.Error("the post shows no comments")
	}
}

func TestAPostShowsTheTagsOfItsOwnTitleAlone(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	_, post := writtenBy(t, ctx, models.RoleAuthor)
	anvil, err := model.Query[models.Publication]().WhereEq("slug", "anvil").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	embedded, err := model.Query[models.Tag]().WhereEq("publication_id", anvil.ID).WhereEq("handle", "embedded").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	// A forged link to another title's tag.
	if err := model.Attach(ctx, &post, "tags", embedded.ID); err != nil {
		t.Fatal(err)
	}
	editor := halogentest.ActAsFirst[models.User](t, ctx, "role")(client.Client.NewBrowser(), "editor")

	tags := editor.Get("/admin/forge/posts/" + strconv.FormatInt(post.ID, 10)).AssertOK().Prop[[]string]("record.tags__handle")
	if len(tags) == 0 || slices.Contains(tags, "embedded") {
		t.Errorf("the post shows the tags %v", tags)
	}
}

func TestAnAuthorSeesTheirOwnNameOnTheirPost(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	writer, post := writtenBy(t, ctx, models.RoleAuthor)
	author := halogentest.ActAsFirst[models.User](t, ctx, "role")(client.Client.NewBrowser(), "author")

	author.Get("/admin/forge/posts/"+strconv.FormatInt(post.ID, 10)).
		AssertOK().
		AssertProp("record.user__name", writer.Name)
}

// eager is a hostile configuration: a panel whose posts' query loads each
// post's author itself, which the author's entries must still keep from a
// user whom the staff list's policy turns away.
func eager() *halogen.Panel[models.User] {
	posts := halogen.NewResource[models.Post, models.User]().
		Slug("eager-posts").
		TenantOwnershipRelationship(func(p *models.Post) *int64 { return &p.PublicationID }).
		QueryFunc(func(query *model.Builder[models.Post], _ *models.User) *model.Builder[models.Post] {
			return query.With("user")
		}).
		Policy(halogen.Policy[models.Post, models.User]{
			ViewAny: policies.ViewAnyPosts,
			Create:  policies.CreatePost,
			View:    policies.ViewPost,
			Update:  policies.UpdatePost,
			Delete:  policies.DeletePost,
		}).
		Form(func(p *models.Post) *form.Form {
			return form.New(form.NewTextInput(&p.Title).Required())
		}).
		Infolist(func(p *models.Post) *infolist.Infolist {
			return infolist.New(
				infolist.NewRelationshipTextEntry(&p.User, "name"),
				form.NewSection("Contact").Lazy().Schema(infolist.NewRelationshipTextEntry(&p.User, "email")),
			)
		}).
		Table(func(p *models.Post) *table.Table {
			return table.New(table.NewTextColumn(&p.Title))
		})

	return halogen.NewPanel("eager", policies.ViewPanel()).Impersonation().
		Renderer(react.New()).
		Tenant[models.Publication]().
		Resources(posts, admin.Staff(posts), admin.Categories(), admin.Tags())
}

func TestAnAuthorThatTheQueryLoadsStaysHiddenFromAModerator(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = append(options.Packages, eager())
	}))
	ctx := client.Context()
	writer, post := writtenBy(t, ctx, models.RoleAuthor)
	actAs := halogentest.ActAsFirst[models.User](t, ctx, "role")

	for role, want := range map[string][]any{"moderator": {nil, nil}, "editor": {writer.Name, writer.Email}} {
		view := actAs(client.Client.NewBrowser(), role).Get("/eager/forge/eager-posts/"+strconv.FormatInt(post.ID, 10)).
			AssertOK().
			AssertProp("record.user__name", want[0])
		view.ReloadOnly("lazyEntries.contact").AssertProp("lazyEntries.contact.values.user__email", want[1])
	}
}

func TestARecordPageReadsWhatItsReloadsDontAskFor(t *testing.T) {
	client := tests.New(t)
	editor := halogentest.ActAsFirst[models.User](t, client.Context(), "role")(client.Client.NewBrowser(), "editor")

	// The edit page's record reloads without its selects' labels, its
	// files' URLs or what its actions are, which it reads only when asked.
	edit := editor.Get("/admin/forge/posts/5/edit").AssertOK()
	edit.ReloadOnly("record").AssertPropMissing("optionLabels").AssertPropMissing("fileUrls").
		AssertPropMissing("actionStates").AssertPropMissing("formActions").AssertPropMissing("canView")
	if labels := edit.ReloadOnly("optionLabels").Prop[map[string]any]("optionLabels"); labels["category_id"] == nil {
		t.Errorf("the edit page's labels are %v", labels)
	}
	edit.ReloadOnly("canView").AssertProp("canView", true)

	view := editor.Get("/admin/forge/posts/5").AssertOK()
	view.ReloadOnly("record").AssertPropMissing("actionStates").AssertPropMissing("headerActions")
	if actions := view.ReloadOnly("headerActions").Prop[[]any]("headerActions"); len(actions) == 0 {
		t.Error("the View page has no header actions")
	}
}
