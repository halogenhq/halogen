package panel

import (
	"strings"
	"testing"
	"time"

	"go.laravel.com/laraveltest"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"demo/models"
	"demo/tests"
)

// writer returns a new writer of role at The Forge.
func writer(t *testing.T, client *laraveltest.Client, role models.Role, email string) *models.User {
	t.Helper()
	ctx := client.Context()
	user := models.User{Name: "Minh Le", Email: email, Password: "unused", Role: role, Locale: "en", EmailVerifiedAt: new(time.Now())}
	if err := model.Create(ctx, &user); err != nil {
		t.Fatal(err)
	}
	forge, err := model.Query[models.Publication]().WhereEq("slug", "forge").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	if err := model.Attach(ctx, &forge, "users", user.ID); err != nil {
		t.Fatal(err)
	}

	return &user
}

// post files a post of the writer at The Forge.
func post(t *testing.T, client *laraveltest.Client, writer *models.User, title string, published bool) models.Post {
	t.Helper()
	ctx := client.Context()
	forge, err := model.Query[models.Publication]().WhereEq("slug", "forge").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	post := models.Post{PublicationID: forge.ID, UserID: writer.ID, Title: title, Published: published}
	if err := model.Create(ctx, &post); err != nil {
		t.Fatal(err)
	}

	return post
}

func TestAWriterClearsTheirDraftsFromTheUserMenu(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	author := writer(t, client, models.RoleAuthor, "minh@example.com")
	colleague := writer(t, client, models.RoleContributor, "lan@example.com")
	mine := []models.Post{post(t, client, author, "Pitch one", false), post(t, client, author, "Pitch two", false)}
	out := post(t, client, author, "Out", true)
	theirs := post(t, client, colleague, "Their pitch", false)

	menu := client.ActingAs(author).Get("/admin/forge").AssertOK().Prop[schema.UserMenu]("panel.userMenu")
	clear := menu.Groups[len(menu.Groups)-1][0]
	if clear.Label != "Clear my drafts" || clear.Action == nil || clear.Action.Name != "clear-my-drafts" || clear.Color != schema.ColorDanger {
		t.Errorf("the user menu ends with %+v", clear)
	}

	client.ActingAs(author).WithoutRedirects().From("/admin/forge").
		PostJSON("/admin/forge/user-menu/actions/clear-my-drafts", map[string]any{}).
		AssertRedirect("/admin/forge")
	halogentest.AssertNotified(t, client.ActingAs(author).Get("/admin/forge").AssertOK(), schema.StatusSuccess, "Deleted 2 drafts.")
	for _, draft := range mine {
		if exists, err := model.Query[models.Post]().WhereEq("id", draft.ID).Exists(ctx); err != nil || exists {
			t.Errorf("the draft %s stays: %v", draft.Title, err)
		}
	}
	for _, kept := range []models.Post{out, theirs} {
		if exists, err := model.Query[models.Post]().WhereEq("id", kept.ID).Exists(ctx); err != nil || !exists {
			t.Errorf("%s is gone: %v", kept.Title, err)
		}
	}
}

func TestAnEditorKeepsNoDraftsToClear(t *testing.T) {
	client := tests.New(t)
	editor := halogentest.ActAsFirst[models.User](t, client.Context(), "role")(client.Client.NewBrowser(), "editor")

	menu := editor.Get("/admin/forge").AssertOK().Prop[schema.UserMenu]("panel.userMenu")
	for _, group := range menu.Groups {
		for _, item := range group {
			if item.Action != nil {
				t.Errorf("an editor's user menu offers %s", item.Action.Name)
			}
		}
	}
	editor.PostJSON("/admin/forge/user-menu/actions/clear-my-drafts", map[string]any{}).AssertForbidden()
	editor.PostJSON("/admin/forge/user-menu/actions/nope", map[string]any{}).AssertNotFound()
}

func TestTheUserMenuLinksWritersToTheContributorPortal(t *testing.T) {
	client := tests.New(t)
	as := halogentest.ActAsFirst[models.User](t, client.Context(), "role")

	for role, linked := range map[string]bool{"author": true, "contributor": true, "editor": false, "moderator": false, "viewer": false} {
		menu := as(client.Client.NewBrowser(), role).Get("/admin/forge").AssertOK().Prop[schema.UserMenu]("panel.userMenu")
		url, shown := "", false
		for _, group := range menu.Groups {
			for _, item := range group {
				if item.Label == "Contributor portal" && item.URL != nil {
					url, shown = *item.URL, true
				}
			}
		}
		if shown != linked || shown && !strings.HasSuffix(url, "/write") {
			t.Errorf("the %s's user menu links the portal at %q: %t", role, url, shown)
		}
	}
}
