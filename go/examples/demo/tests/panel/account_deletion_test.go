package panel

import (
	"context"
	"fmt"
	"net/http"
	"testing"

	"go.laravel.com/db"
	"go.laravel.com/eventtest"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/halogentest"

	"demo/models"
	"demo/tests"
)

// That the panel asks the writer to confirm it's them first, and that the
// newsroom refuses staff with its reason, is the HTTP case
// authentication/account-deletion.json.
func TestAFreelanceWriterDeletesTheirAccountAndTheirPostsPassToTheTitlesEditor(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	writer, editor := tests.Staff(t, ctx, models.RoleContributor), tests.Staff(t, ctx, models.RoleEditor)
	posts, err := model.Query[models.Post]().WhereEq("user_id", writer.ID).Pluck[int64](ctx, "id")
	if err != nil || len(posts) == 0 {
		t.Fatal(posts, err)
	}
	client.ActingAs(writer).Get("/write/forge/profile").AssertOK().
		AssertProp("accountDeletion", map[string]any{"url": "http://example.com/write/forge/profile"})
	events := eventtest.New(client)

	halogentest.WithPasswordConfirmed(client.ActingAs(writer), writer).WithoutRedirects().
		Delete("/write/forge/profile").AssertRedirect("/write")

	if exists, err := model.Query[models.User]().WhereEq("id", writer.ID).Exists(ctx); err != nil || exists {
		t.Fatal("the account stays", err)
	}
	heirs, err := model.Query[models.Post]().WhereIn("id", posts).Distinct().Pluck[int64](ctx, "user_id")
	if err != nil || len(heirs) != 1 || heirs[0] != editor.ID {
		t.Fatalf("the posts went to %v, not the editor %d: %v", heirs, editor.ID, err)
	}
	if tokens, err := db.Table("halogen_access_tokens").WhereEq("user_id", writer.ID).Count(ctx); err != nil || tokens != 0 {
		t.Fatal(tokens, err)
	}
	halogentest.AssertSecurityEvent(t, events, func(e accounts.AccountDeleted) bool {
		return e.Panel == "/write" && e.Actor == fmt.Sprint(writer.ID)
	})
}

func TestAStaffWriterAndAnImpersonatingAdminKeepTheAccount(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	author, contributor := tests.Staff(t, ctx, models.RoleAuthor), tests.Staff(t, ctx, models.RoleContributor)
	admin := tests.Staff(t, ctx, models.RoleAdmin)

	client.ActingAs(author).Get("/write/forge/profile").AssertOK().
		AssertProp("accountDeletion.denial", "Quản trị viên đóng tài khoản nhân sự từ danh sách Nhân sự.")
	halogentest.WithPasswordConfirmed(client.ActingAs(author), author).
		Delete("/write/forge/profile").AssertStatus(http.StatusForbidden)

	// The impersonation's session replaces the client's, so it comes last.
	impersonated := halogentest.ImpersonatedBy(client.WithContext(func(ctx context.Context) context.Context {
		return halogentest.WithMultiFactorChallengePassed(ctx, contributor)
	}), "/admin", admin, contributor)
	impersonated.Delete("/write/forge/profile").AssertStatus(http.StatusForbidden)

	for _, user := range []*models.User{author, contributor} {
		if exists, err := model.Query[models.User]().WhereEq("id", user.ID).Exists(ctx); err != nil || !exists {
			t.Fatal("the account went", user.ID, err)
		}
	}
}
