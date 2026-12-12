package posts

import (
	"context"
	"strconv"
	"testing"

	"go.laravel.com/model"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen/halogentest"

	"demo/models"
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

	admin := actAs(client.Client.NewBrowser(), "admin").Get("/admin/forge/posts/2").AssertOK().AssertProp("record.fee", 2000000)
	if fee := entry(t, admin, "fee"); fee == nil || !is(t, fee["numeric"], `{"currency": "VND"}`) {
		t.Errorf("the admin's fee is %v", fee)
	}

	editor := actAs(client.Client.NewBrowser(), "editor").Get("/admin/forge/posts/2").AssertOK().AssertPropMissing("record.fee")
	if fee := entry(t, editor, "fee"); fee != nil {
		t.Errorf("the editor's infolist shows the fee %v", fee)
	}
}

func TestPublishAndTheOriginalFollowTheirEntriesAsThePostOffersThem(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor := halogentest.ActAsFirst[models.User](t, ctx, "role")(client.Client.NewBrowser(), "editor")

	draft := editor.Get("/admin/forge/posts/5").AssertOK()
	if published := entry(t, draft, "published_at"); !is(t, published["suffixAction"].(map[string]any)["action"].(map[string]any)["name"], `"publish"`) {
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
	if publish, _ := entry(t, page, "published_at")["suffixAction"].(map[string]any); publish == nil || publish["state"] != nil {
		t.Errorf("a published post offers Publish beside its date: %v", publish)
	}
}
