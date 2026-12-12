package posts

import (
	"context"
	"net/http"
	"testing"
	"time"

	"go.laravel.com/date"
	"go.laravel.com/eventtest"
	"go.laravel.com/httpclienttest"
	"go.laravel.com/model"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"demo/models"
	"demo/tests"
)

func TestAnEditorPublishesTheDraftAsTheirPageShowedIt(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor := halogentest.ActAsFirst[models.User](t, ctx, "role")(client.Client.NewBrowser(), "editor")
	events := eventtest.New(client)

	page := editor.Get("/admin/forge/posts/5/edit").AssertOK()
	state := halogentest.AssertRecordActionVisible(t, page, "", "publish")
	if state.Version == nil || state.Version.String() != "0" {
		t.Fatalf("Publish carries the version %v, not the page's", state.Version)
	}
	halogentest.AssertRecordActionURL(t, page, "", "view", "/admin/forge/posts/5")

	// A save since the page opened moves the post's version: the run
	// publishes nothing.
	editor.WithoutRedirects().PatchJSON("/admin/forge/posts/5", map[string]any{"title": "TypeScript 6, in practice"}).AssertFound()
	halogentest.CallActionAsShown(editor.WithoutRedirects(), "/admin/forge/posts/5", "publish", *state.Version, nil).AssertFound()
	if post := postWithID(t, ctx, 5); post.Published {
		t.Fatal("a run from a version that a save overtook published the post")
	}

	state = halogentest.AssertRecordActionVisible(t, editor.Get("/admin/forge/posts/5/edit").AssertOK(), "", "publish")
	halogentest.CallActionAsShown(editor.WithoutRedirects(), "/admin/forge/posts/5", "publish", *state.Version, nil).AssertFound()
	if post := postWithID(t, ctx, 5); !post.Published || post.Stage != models.StageReady {
		t.Fatalf("the run left the post %+v", post)
	}
	halogentest.AssertActionEvent(t, events, func(e halogen.ActionRan) bool { return e.Action == "publish" && e.Key == "5" })
	halogentest.AssertRecordActionHidden(t, editor.Get("/admin/forge/posts/5/edit").AssertOK(), "", "publish")
}

func TestPublishsModalNamesTheHeadlineThatReadersWillSee(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	actAs := halogentest.ActAsFirst[models.User](t, ctx, "role")
	editor := actAs(client.Client.NewBrowser(), "editor")
	post := postWithID(t, ctx, 5)

	page := editor.Get("/admin/forge/posts/5/edit").AssertOK()
	publish := headerAction(t, page, "publish")
	if publish["hasRecordModal"] != true || publish["keyBindings"] != "alt+shift+p" {
		t.Errorf("Publish shows as %v", publish)
	}
	for _, at := range []string{"/admin/forge/posts", "/admin/forge/posts/5/edit"} {
		modal := halogentest.ActionModal(t, editor, at, "publish", "5")
		if modal.Description == nil || *modal.Description != "Readers see “"+post.Title+"” on the website." {
			t.Errorf("Publish's modal on %s reads %v", at, modal.Description)
		}
	}

	// The modal shows a record that offers the action alone.
	contributor := actAs(client.Client.NewBrowser(), "contributor")
	contributor.Get("/admin/forge/posts/2/edit?action=publish&record=2").AssertOK().ReloadOnly("actionModal").AssertForbidden()
}

// headerAction returns the action named name of the header of a record's
// page.
func headerAction(t *testing.T, page *webtest.Response, name string) map[string]any {
	t.Helper()
	for _, action := range page.Prop[[]map[string]any]("headerActions") {
		if action["name"] == name {
			return action
		}
	}
	t.Fatalf("the page's header has no %s action", name)

	return nil
}

func TestTheRowsOfferPublishToThoseWhoMayPublish(t *testing.T) {
	client := tests.New(t)
	actAs := halogentest.ActAsFirst[models.User](t, client.Context(), "role")

	// Post 2 is the contributor's draft, which an editor publishes.
	contributor := actAs(client.Client.NewBrowser(), "contributor").Get("/admin/forge/posts?search=Laravel").AssertOK()
	halogentest.AssertRecordActionHidden(t, contributor, "2", "publish")
	halogentest.AssertBulkActionNotAllowed(t, contributor, "2", "publish-selected")
	halogentest.AssertRecordActionEnabled(t, contributor, "2", "edit")

	editor := actAs(client.Client.NewBrowser(), "editor").Get("/admin/forge/posts?search=Laravel").AssertOK()
	halogentest.AssertRecordActionEnabled(t, editor, "2", "publish")
	halogentest.AssertBulkActionAllowed(t, editor, "2", "publish-selected")
}

func TestPublishSelectedRunsOnTheReadyPostsAlone(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor := halogentest.ActAsFirst[models.User](t, ctx, "role")(client.Client.NewBrowser(), "editor")
	events := eventtest.New(client)

	halogentest.CallBulkAction(editor.WithoutRedirects(), "/admin/forge/posts", "publish-selected", []string{"1", "2", "4"}, nil).AssertFound()
	page := editor.Get("/admin/forge/posts").AssertOK()
	halogentest.AssertOutcome(t, page, "1", schema.OutcomeRejected)
	if skipped := halogentest.AssertOutcome(t, page, "2", schema.OutcomeRejected); skipped.Reason == nil || *skipped.Reason != "not ready" {
		t.Errorf("the draft was skipped for %v", skipped.Reason)
	}
	halogentest.AssertOutcome(t, page, "4", schema.OutcomeSucceeded)
	halogentest.AssertActionEvent(t, events, func(e halogen.BulkActionRan) bool { return e.Key == "4" })
	if post := postWithID(t, ctx, 2); post.Published {
		t.Error("the run published a draft")
	}
}

func TestPublishAtLeavesOutTheSecondsAsThePanelsPickersDo(t *testing.T) {
	client := tests.New(t)
	editor := halogentest.ActAsFirst[models.User](t, client.Context(), "role")(client.Client.NewBrowser(), "editor")

	for _, item := range editor.Get("/admin/forge/posts/5/edit").AssertOK().Prop[[]map[string]any]("headerActions") {
		if item["name"] != "publish" {
			continue
		}
		picker := item["schema"].([]any)[0].(map[string]any)
		if picker["component"] != "DateTimePicker" || picker["withoutSeconds"] != true {
			t.Errorf("Publish's modal picks %v", picker)
		}
		return
	}
	t.Fatal("the edit page offers no Publish")
}

func TestAnEditorSyncsThePartnerFeedFromTheListsHeader(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	actAs := halogentest.ActAsFirst[models.User](t, ctx, "role")
	editor := actAs(client.Client.NewBrowser(), "editor")
	forge, err := model.Query[models.Publication]().WhereEq("slug", "forge").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	syndicated, err := model.Query[models.Post]().WhereEq("publication_id", forge.ID).WhereNotNull("canonical_url").OrderBy("id").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	feed := httpclienttest.New(client).Respond("https://partners.theforge.example/feed.json", httpclienttest.JSON([]map[string]any{
		{"title": "Retitled by the partner", "url": *syndicated.CanonicalURL, "excerpt": "The partner's teaser."},
		{"title": "Fresh from the partner", "url": "https://blog.example.org/fresh"},
	}))

	list := editor.Get("/admin/forge/posts").AssertOK()
	halogentest.AssertHeaderActionVisible(t, list, "sync-partner-feed")
	halogentest.AssertActionHasLabel(t, list, "sync-partner-feed", "Sync partner feed")
	halogentest.CallResourceAction(editor.From("/admin/forge/posts"), "/admin/forge/posts", "sync-partner-feed", nil).
		AssertRedirect("/admin/forge/posts").
		AssertFlash("toasts.0.title", "Synced the partner feed: 1 new, 1 updated.")
	feed.AssertSentCount(1)

	retitled := postWithID(t, ctx, syndicated.ID)
	if retitled.Title != "Retitled by the partner" || retitled.Excerpt == nil || *retitled.Excerpt != "The partner's teaser." || retitled.LockVersion != syndicated.LockVersion+1 {
		t.Errorf("the filed article is %+v", retitled)
	}
	fresh := stored(t, ctx, "Fresh from the partner")
	if fresh.PublicationID != syndicated.PublicationID || fresh.Published || fresh.CanonicalURL == nil || *fresh.CanonicalURL != "https://blog.example.org/fresh" {
		t.Errorf("the new article is %+v", fresh)
	}

	// A writer neither sees the sync nor runs it.
	author := actAs(client.Client.NewBrowser(), "author")
	halogentest.AssertHeaderActionHidden(t, author.Get("/admin/forge/posts").AssertOK(), "sync-partner-feed")
	halogentest.CallResourceAction(author, "/admin/forge/posts", "sync-partner-feed", nil).AssertForbidden()
	feed.AssertSentCount(1)
}

func postWithID(t *testing.T, ctx context.Context, id int64) models.Post {
	t.Helper()
	post, err := model.Query[models.Post]().WhereEq("id", id).First(ctx)
	if err != nil {
		t.Fatal(err)
	}

	return post
}

func TestScheduleInsteadOpensOnPublishsTimeAndPlansThePost(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	actAs := halogentest.ActAsFirst[models.User](t, ctx, "role")
	editor := actAs(client.Client.NewBrowser(), "editor")
	nextYear := date.Now(ctx).UTC().AddDate(1, 0, 0).Truncate(time.Minute)

	list := editor.Get("/admin/forge/posts").AssertOK()
	list.AssertProp("resource.table.recordActions.0.extraFooterActions.0.name", "schedule-post").
		AssertProp("resource.table.recordActions.0.extraFooterActions.0.label", "Schedule instead")

	// Publish's modal offers "Schedule instead" to whom its policy lets
	// schedule the post.
	modal := halogentest.ActionModal(t, editor, "/admin/forge/posts", "publish", "5")
	if _, ok := modal.FooterActions["schedule-post"]; !ok || len(modal.FooterActions) != 1 {
		t.Errorf("Publish's modal offers %v", modal.FooterActions)
	}

	// "Schedule instead" starts from Publish's input once it is valid.
	halogentest.FooterActionModal(t, editor, "/admin/forge/posts", "publish", "schedule-post", "5", map[string]any{"published_at": nextYear}).
		AssertOK().
		AssertProp("actionModal.fill.publish_on", nextYear.Format(time.RFC3339))
	halogentest.FooterActionModal(t, editor, "/admin/forge/posts", "publish", "schedule-post", "5", map[string]any{"published_at": "someday"}).
		AssertStatus(http.StatusUnprocessableEntity).
		AssertJSONPath("errors.published_at", []string{"The publish at field must be a valid date."})

	halogentest.CallFooterAction(editor, "/admin/forge/posts/5", "publish", "schedule-post", map[string]any{"publish_on": date.Now(ctx).UTC()}).
		AssertStatus(http.StatusUnprocessableEntity).
		AssertJSONPath("errors.publish_on", []string{"The publish on field must be a date after now."})
	scheduled := halogentest.CallFooterAction(editor.WithHeader("Referer", "/admin/forge/posts"), "/admin/forge/posts/5", "publish", "schedule-post", map[string]any{"publish_on": nextYear})
	scheduled.AssertInertia("Halogen/Resources/Index")
	halogentest.AssertNotified(t, scheduled, schema.StatusSuccess, "Scheduled.")
	post := postWithID(t, ctx, 5)
	if post.Stage != models.StageReady || post.Published || post.PublishedAt == nil || !post.PublishedAt.Equal(nextYear) {
		t.Errorf("the run left the post %+v", post)
	}

	// A contributor may not schedule an editor's post.
	contributor := actAs(client.Client.NewBrowser(), "contributor")
	halogentest.CallFooterAction(contributor, "/admin/forge/posts/2", "publish", "schedule-post", map[string]any{"publish_on": nextYear}).AssertForbidden()
}
