package tenancy

import (
	"context"
	"net/http"
	"strconv"
	"testing"

	"go.laravel.com/model"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"demo/models"
	"demo/tests"
)

// Who works under which title: a writer of The Forge alone finds no trace
// of The Anvil, whose every page and write answers them as a title that
// doesn't exist would, while the section editor who serves both titles
// switches between them, and the admins run every title without being
// listed.

// otherTitles returns the names in the tenant menu's list of the user's
// other titles, which the menu loads as it opens.
func otherTitles(t *testing.T, page *webtest.Response) []string {
	t.Helper()
	var names []string
	for _, title := range page.ReloadOnly("tenants").AssertOK().Prop[[]schema.TenantItem]("tenants") {
		names = append(names, title.Name)
	}

	return names
}

func TestAWriterOfTheForgeAloneFindsNoTraceOfTheAnvil(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	anvil, writer := title(t, ctx, "anvil"), staff(t, client, models.RoleAuthor)
	theirs := create(t, ctx, &models.Post{PublicationID: anvil.ID, UserID: writer.ID, Title: "Rust on the RP2350", Slug: "rust-on-the-rp2350"})
	browser := halogentest.ActAsFirst[models.User](t, ctx, "role")(client.Client.NewBrowser(), "author").WithHeader("Accept", "application/json")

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
			response = browser.PatchJSON(request.path, map[string]any{"title": "Ours now"})
		default:
			response = browser.PostJSON(request.path, map[string]any{})
		}
		if response.Status != http.StatusNotFound {
			t.Errorf("%s %s answered %d to a writer of The Forge alone", request.method, request.path, response.Status)
		}
	}
	stored, err := model.Find[models.Post](ctx, theirs.ID)
	if err != nil || stored.Title != "Rust on the RP2350" {
		t.Errorf("The Anvil's post is %q, %v", stored.Title, err)
	}

	// The tenant menu names The Forge under its label, and lists no other title.
	page := halogentest.ActAsFirst[models.User](t, ctx, "role")(client.Client.NewBrowser(), "author").Get("/admin/forge/posts").AssertOK()
	page.AssertProp("panel.tenant.name", "The Forge")
	page.AssertProp("panel.tenant.label", "Current publication")
	if others := otherTitles(t, page); len(others) != 0 {
		t.Errorf("the tenant menu lists %v", others)
	}
}

func TestTheSectionEditorSwitchesBetweenTheTitlesSheServes(t *testing.T) {
	client := tests.New(t)
	editor := halogentest.ActAsFirst[models.User](t, client.Context(), "role")(client.Client.NewBrowser(), "editor")

	// The panel's own path leads to the publisher's first title that she
	// serves.
	editor.WithoutRedirects().Get("/admin").AssertRedirect("/admin/forge")
	page := editor.Get("/admin/forge/posts/1/edit").AssertOK()
	titles := page.ReloadOnly("tenants").AssertOK().Prop[[]schema.TenantItem]("tenants")
	if len(titles) != 1 || titles[0].Name != "The Anvil" || titles[0].URL != "http://example.com/admin/anvil/posts" {
		t.Errorf("the tenant menu lists %+v, which leads to The Anvil's posts", titles)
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

func TestANewTitleTakesNoOtherTitlesSlugNorAPathOfThePanel(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	admin := halogentest.ActAsFirst[models.User](t, ctx, "role")(client.Client.NewBrowser(), "admin")
	count := func() int {
		n, err := model.Query[models.Publication]().Count(ctx)
		if err != nil {
			t.Fatal(err)
		}
		return int(n)
	}
	before := count()
	register := func(slug string) *webtest.Response {
		return admin.From("/admin/new").WithoutRedirects().WithHeader("Accept", "application/json").
			PatchJSON("/admin/new", map[string]any{"name": "The Forge Weekly", "slug": slug})
	}

	for _, slug := range []string{"forge", "logout", "New"} {
		register(slug).AssertUnprocessable().AssertInvalid("slug")
	}
	if now := count(); now != before {
		t.Fatalf("a refused title saved: %d titles, then %d", before, now)
	}

	// The new title has its admin as its first member, and its home is
	// where the page leads.
	register("forge-weekly").AssertRedirect("/admin/forge-weekly")
	if now := count(); now != before+1 {
		t.Fatalf("the new title isn't saved: %d titles", now)
	}
}

func TestANewTitleIsRegisteredUnderAButtonThatSaysSo(t *testing.T) {
	client := tests.New(t)
	admin := halogentest.ActAsFirst[models.User](t, client.Context(), "role")(client.Client.NewBrowser(), "admin")
	page := admin.Get("/admin/new").AssertOK()
	page.AssertProp("page.submitLabel", "Register publication")

	// The publication menu links the page, outside the title.
	forge := admin.Get("/admin/forge").AssertOK()
	forge.AssertProp("panel.tenant.menu.registration.url", "http://example.com/admin/new")
	forge.AssertProp("panel.tenant.menu.profile.url", "http://example.com/admin/forge/publication")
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
