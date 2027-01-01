package tenancy

import (
	"context"
	"net/http"
	"strconv"
	"testing"

	"go.laravel.com/webtest"

	"halogenhq.dev/halogen/halogentest"

	"demo/models"
	"demo/tests"
)

// Who works under which title: a writer of The Forge alone finds no trace
// of The Anvil, whose every page and write answers them as a title that
// doesn't exist would, and the admins run every title without being listed.
// The cases of tenancy/ have the menu of titles and the registration of
// another.

func TestAWriterOfTheForgeAloneFindsNoTraceOfTheAnvil(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	anvil, writer := title(t, ctx, "anvil"), tests.Staff(t, ctx, models.RoleAuthor)
	theirs := create(t, ctx, &models.Post{PublicationID: anvil.ID, UserID: writer.ID, Title: "Rust on the RP2350", Slug: "rust-on-the-rp2350"})
	browser := tests.As(t, client, models.RoleAuthor).WithHeader("Accept", "application/json")

	// The routes under a title, with The Anvil's slug, and The Anvil's own
	// post wherever the route names a record: the panel answers each as it
	// answers a title that doesn't exist.
	post := "/admin/anvil/posts/" + strconv.FormatInt(theirs.ID, 10)
	for _, request := range []struct{ method, path string }{
		{http.MethodGet, "/admin/anvil"},
		{http.MethodGet, "/admin/anvil/posts"},
		{http.MethodGet, "/admin/anvil/posts/create"},
		{http.MethodPost, "/admin/anvil/posts"},
		{http.MethodGet, post},
		{http.MethodGet, post + "/edit"},
		{http.MethodPatch, post},
		{http.MethodPost, post + "/actions/delete"},
		{http.MethodPost, "/admin/anvil/posts/bulk-actions/delete"},
		{http.MethodGet, "/admin/anvil/posts/fields/category_id/options"},
		{http.MethodGet, "/admin/anvil/categories"},
		{http.MethodGet, "/admin/anvil/tags"},
		{http.MethodGet, "/admin/anvil/comments"},
		{http.MethodPost, "/admin/anvil/uploads"},
		{http.MethodGet, "/admin/anvil/global-search?search=rust"},
		{http.MethodPost, "/admin/anvil/user-menu/actions/clear-my-drafts"},
		{http.MethodPost, "/admin/anvil/tenant-menu/actions/clear-my-drafts"},
		{http.MethodGet, "/admin/anvil/profile"},
	} {
		var response *webtest.Response
		switch request.method {
		case http.MethodGet:
			response = browser.Get(request.path)
		case http.MethodPatch:
			response = browser.WithHeader("If-Match", "*").PatchJSON(request.path, map[string]any{"title": "Ours now"})
		default:
			response = browser.PostJSON(request.path, map[string]any{})
		}
		if response.Status != http.StatusNotFound {
			t.Errorf("%s %s answered %d to a writer of The Forge alone", request.method, request.path, response.Status)
		}
	}
	stored := client.Find[models.Post](theirs.ID)
	if stored.Title != "Rust on the RP2350" {
		t.Errorf("The Anvil's post is %q", stored.Title)
	}
}

func TestAnAdminRunsEveryTitleWithoutBeingListed(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	// An admin whom no title lists.
	admin := create(t, ctx, &models.User{
		Name: "Lan Pham", Email: "lan@example.com", Role: models.RoleAdmin,
		EmailVerifiedAt: new(client.Now()), HasEmailAuthentication: true,
	})
	browser := client.Client.NewBrowser().WithContext(func(ctx context.Context) context.Context {
		return halogentest.WithMultiFactorChallengePassed(ctx, admin)
	})

	for _, slug := range []string{"forge", "anvil"} {
		browser.Get("/admin/" + slug + "/posts").AssertOK().AssertInertia("Halogen/Resources/Index")
	}
	browser.Get("/admin/press").AssertNotFound()
}

func TestAStaffMemberOfNoTitleWaitsForOne(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	newcomer := create(t, ctx, &models.User{Name: "Tuan Le", Email: "tuan@example.com", Role: models.RoleAuthor, EmailVerifiedAt: new(client.Now())})
	browser := client.Client.NewBrowser().WithContext(func(ctx context.Context) context.Context {
		return halogentest.WithMultiFactorChallengePassed(ctx, newcomer)
	})

	// A writer may not register a title, so they wait to be added to one.
	browser.Get("/admin").AssertForbidden()
}
