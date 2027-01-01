package posts

import (
	"net/http"
	"slices"
	"strconv"
	"strings"
	"testing"
	"time"

	"go.laravel.com/date"
	"go.laravel.com/db"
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
	editor := tests.As(t, client, models.RoleEditor)
	events := eventtest.New(client)

	page := editor.Get("/admin/forge/posts/5/edit").AssertOK()
	state := halogentest.AssertRecordActionVisible(t, page, "publish")
	if state.Version == nil || *state.Version != page.Prop[schema.RecordVersion]("record.$version") {
		t.Fatalf("Publish carries the version %v, not the page's", state.Version)
	}

	// A save since the page opened moves the post's version: the run
	// publishes nothing.
	editor.WithoutRedirects().WithHeader("If-Match", "*").PatchJSON("/admin/forge/posts/5", map[string]any{"title": "TypeScript 6, in practice"}).AssertFound()
	halogentest.CallActionAsShown(editor.WithoutRedirects(), "/admin/forge/posts/5", "publish", *state.Version, nil).AssertFound()
	if post := client.Find[models.Post](5); post.Published {
		t.Fatal("a run from a version that a save overtook published the post")
	}

	state = halogentest.AssertRecordActionVisible(t, editor.Get("/admin/forge/posts/5/edit").AssertOK(), "publish")
	halogentest.CallActionAsShown(editor.WithoutRedirects(), "/admin/forge/posts/5", "publish", *state.Version, nil).AssertFound()
	if post := client.Find[models.Post](5); !post.Published || post.Stage != models.StageReady {
		t.Fatalf("the run left the post %+v", post)
	}
	halogentest.AssertActionEvent(t, events, func(e halogen.ActionRan) bool { return e.Action == "publish" && e.Key == "5" })
	halogentest.AssertRecordActionHidden(t, editor.Get("/admin/forge/posts/5/edit").AssertOK(), "publish")
}

func TestPublishsModalShowsNoDescriptionToThoseWhoMayPublish(t *testing.T) {
	client := tests.New(t)
	editor := tests.As(t, client, models.RoleEditor)

	page := editor.Get("/admin/forge/posts/5/edit").AssertOK()
	publish := headerAction(t, page, "publish")
	if publish["recordModal"] != true || publish["keyBindings"] != "alt+shift+p" {
		t.Errorf("Publish shows as %v", publish)
	}
	modal := halogentest.ActionModal(t, editor, "/admin/forge/posts", "publish", "5")
	if modal.Description != nil {
		t.Errorf("Publish's modal reads %q", *modal.Description)
	}

	// The modal shows a record that offers the action alone.
	contributor := tests.As(t, client, models.RoleContributor)
	contributor.Get("/admin/forge/posts/2/action-modal?action=publish").AssertForbidden()
}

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

	// Post 2 is the contributor's draft, which an editor publishes.
	contributor := tests.As(t, client, models.RoleContributor).Get("/admin/forge/posts?search=Laravel").AssertOK()
	halogentest.ReadList(t, contributor).
		AssertRecordActionHidden("2", "publish").
		AssertBulkActionNotAllowed("2", "publish-selected").
		AssertRecordActionEnabled("2", "edit")

	editor := tests.As(t, client, models.RoleEditor).Get("/admin/forge/posts?search=Laravel").AssertOK()
	halogentest.ReadList(t, editor).
		AssertRecordActionEnabled("2", "publish").
		AssertBulkActionAllowed("2", "publish-selected")
}

// The case actions/bulk-action checks what the toast says of each post.
func TestPublishSelectedDispatchesTheRunOfTheReadyPost(t *testing.T) {
	client := tests.New(t)
	editor := tests.As(t, client, models.RoleEditor)
	events := eventtest.New(client)

	halogentest.CallBulkAction(editor.WithoutRedirects(), "/admin/forge/posts", "publish-selected", []any{"1", "2", "4"}, nil).AssertFound()
	halogentest.AssertActionEvent(t, events, func(e halogen.BulkActionRan) bool { return e.Key == "4" })
}

func TestAnEditorSyncsThePartnerFeedFromTheListsHeader(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor := tests.As(t, client, models.RoleEditor)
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

	// The editor reads the panel in Vietnamese.
	list := editor.Get("/admin/forge/posts").AssertOK()
	halogentest.AssertHeaderActionVisible(t, list, "sync-partner-feed")
	halogentest.AssertActionHasLabel(t, list, "sync-partner-feed", "Đồng bộ nguồn tin đối tác")
	halogentest.CallResourceAction(editor.From("/admin/forge/posts"), "/admin/forge/posts", "sync-partner-feed", nil).
		AssertRedirect("/admin/forge/posts").
		AssertFlash("toasts.0.title", "Đã đồng bộ nguồn tin đối tác: 1 bài mới, 1 bài cập nhật")
	feed.AssertSentCount(1)

	retitled := client.Find[models.Post](syndicated.ID)
	if retitled.Title != "Retitled by the partner" || retitled.Excerpt == nil || *retitled.Excerpt != "The partner's teaser." || retitled.LockVersion != syndicated.LockVersion+1 {
		t.Errorf("the filed article is %+v", retitled)
	}
	fresh := stored(t, ctx, "Fresh from the partner")
	if fresh.PublicationID != syndicated.PublicationID || fresh.Published || fresh.CanonicalURL == nil || *fresh.CanonicalURL != "https://blog.example.org/fresh" {
		t.Errorf("the new article is %+v", fresh)
	}

	// A writer neither sees the sync nor runs it.
	author := tests.As(t, client, models.RoleAuthor)
	halogentest.AssertHeaderActionHidden(t, author.Get("/admin/forge/posts").AssertOK(), "sync-partner-feed")
	halogentest.CallResourceAction(author, "/admin/forge/posts", "sync-partner-feed", nil).AssertForbidden()
	feed.AssertSentCount(1)
}

func TestThePagesHeadersOfferThePostsActions(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor := tests.As(t, client, models.RoleEditor)
	offered := func(page *webtest.Response) []string {
		var names []string
		for _, action := range page.Prop[[]map[string]any]("headerActions") {
			names = append(names, action["name"].(string))
		}
		return names
	}

	// A draft that ran nowhere else has no original to open.
	edit := editor.Get("/admin/forge/posts/5/edit").AssertOK().AssertPropMissing("actionStates.open-original")
	if names := offered(edit); !slices.Equal(names, []string{"publish", "change-author", "preview", "delete"}) {
		t.Errorf("the edit page's header offers %v", names)
	}
	halogentest.AssertHeaderActionVisible(t, edit, "preview")

	syndicated := forgePost(t, ctx, func(query *model.Builder[models.Post]) *model.Builder[models.Post] {
		return query.WhereNotNull("canonical_url")
	})
	id := strconv.FormatInt(syndicated.ID, 10)
	view := editor.Get("/admin/forge/posts/"+id).AssertOK().
		AssertProp("actionStates.open-original.url", *syndicated.CanonicalURL).
		AssertProp("actionStates.add-comment.url", "http://example.com/admin/forge/comments/create?fill%5Bpost_id%5D="+id)
	if names := offered(view); !slices.Equal(names, []string{"change-author", "open-original", "preview", "add-comment"}) {
		t.Errorf("the View page's header offers %v", names)
	}

	// A writer moderates no comment.
	writer, own := writtenBy(t, ctx, models.RoleAuthor)
	page := tests.AsUser(client, &writer).Get("/admin/forge/posts/" + strconv.FormatInt(own.ID, 10)).AssertOK()
	halogentest.AssertHeaderActionHidden(t, page, "add-comment")
	halogentest.AssertHeaderActionVisible(t, page, "preview")
}

func TestASharedPreviewIsOnThePageThatTheRunLeadsToAndKeptNowhere(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor := tests.As(t, client, models.RoleEditor)
	page := "/admin/forge/posts/5"
	halogentest.AssertRecordActionVisible(t, editor.Get(page).AssertOK(), "share-preview")
	kept, err := db.Table("notifications").Count(ctx)
	if err != nil {
		t.Fatal(err)
	}

	halogentest.CallAction(editor.From(page), page, "share-preview", nil).AssertRedirect(page).
		AssertFlash("revealedValues.title", "Liên kết xem trước").
		AssertFlash("revealedValues.values.0.label", "Liên kết")

	changes, err := db.Table("activity_log").WhereEq("event", "share-preview").Pluck[string](ctx, "changes")
	if err != nil || len(changes) != 1 || strings.Contains(changes[0], "signature") {
		t.Errorf("the log holds the changes %v, %v", changes, err)
	}
	if after, err := db.Table("notifications").Count(ctx); err != nil || after != kept {
		t.Errorf("the run left %d notifications of %d, %v", after, kept, err)
	}
}

func TestAPartnerFeedThatDoesntAnswerFilesNothingAndSaysSo(t *testing.T) {
	client := tests.New(t)
	editor := tests.As(t, client, models.RoleEditor)
	before, err := model.Query[models.Post]().Count(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	httpclienttest.New(client).Respond("https://partners.theforge.example/feed.json", httpclienttest.Status(http.StatusServiceUnavailable))

	halogentest.CallResourceAction(editor.From("/admin/forge/posts"), "/admin/forge/posts", "sync-partner-feed", nil).
		AssertRedirect("/admin/forge/posts").
		AssertFlash("toasts.0.title", "Nguồn tin đối tác không phản hồi. Thử lại sau.").
		AssertFlash("toasts.0.status", "danger")
	if after, err := model.Query[models.Post]().Count(client.Context()); err != nil || after != before {
		t.Errorf("the title has %d posts, not %d: %v", after, before, err)
	}
}

func TestScheduleInsteadOpensOnPublishsTimeAndPlansThePost(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor := tests.As(t, client, models.RoleEditor)
	nextYear := date.Now(ctx).UTC().AddDate(1, 0, 0).Truncate(time.Minute)

	list := editor.Get("/admin/forge/posts").AssertOK()
	list.AssertProp("resource.table.recordActions.0.extraFooterActions.0.name", "schedule-post").
		AssertProp("resource.table.recordActions.0.extraFooterActions.0.label", "Lên lịch xuất bản")

	// Publish's modal offers "Schedule instead" to whom its policy lets
	// schedule the post.
	modal := halogentest.ActionModal(t, editor, "/admin/forge/posts", "publish", "5")
	if _, ok := modal.FooterActions["schedule-post"]; !ok || len(modal.FooterActions) != 1 {
		t.Errorf("Publish's modal offers %v", modal.FooterActions)
	}

	// "Schedule instead" starts from Publish's input once it is valid.
	halogentest.FooterActionModal(t, editor, "/admin/forge/posts", "publish", "schedule-post", "5", map[string]any{"published_at": nextYear}).
		AssertOK().
		AssertJSONPath("fill.publish_on", nextYear.Format(time.RFC3339))
	halogentest.FooterActionModal(t, editor, "/admin/forge/posts", "publish", "schedule-post", "5", map[string]any{"published_at": "someday"}).
		AssertStatus(http.StatusUnprocessableEntity).
		AssertJSONPath("errors.published_at", []string{"Trường xuất bản lúc phải là ngày hợp lệ."})

	halogentest.CallFooterAction(editor, "/admin/forge/posts/5", "publish", "schedule-post", map[string]any{"publish_on": date.Now(ctx).UTC()}).
		AssertStatus(http.StatusUnprocessableEntity).
		AssertJSONPath("errors.publish_on", []string{"Trường xuất bản vào phải là ngày sau bây giờ."})
	scheduled := halogentest.CallFooterAction(editor.WithHeader("Referer", "/admin/forge/posts"), "/admin/forge/posts/5", "publish", "schedule-post", map[string]any{"publish_on": nextYear})
	scheduled.AssertInertia("Halogen/Resources/Index")
	halogentest.AssertNotified(t, scheduled, schema.StatusSuccess, "Đã lên lịch")
	post := client.Find[models.Post](5)
	if post.Stage != models.StageReady || post.Published || post.PublishedAt == nil || !post.PublishedAt.Equal(nextYear) {
		t.Errorf("the run left the post %+v", post)
	}

	// A contributor may not schedule an editor's post.
	contributor := tests.As(t, client, models.RoleContributor)
	halogentest.CallFooterAction(contributor, "/admin/forge/posts/2", "publish", "schedule-post", map[string]any{"publish_on": nextYear}).AssertForbidden()
}
