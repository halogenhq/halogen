package panel

import (
	"strconv"
	"testing"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/halogentest"

	"demo/models"
	"demo/tests"
)

// The Feature flags plugin: the editors see in the Operations cluster who may
// share previews, and the rest of the staff see none of it. The module's own
// tests cover the lists and the other actions.
func TestTheEditorsAndTheAdminsSeeTheFlagsAndTheRestDont(t *testing.T) {
	client := tests.New(t)
	for _, role := range []models.Role{models.RoleAdmin, models.RoleEditor} {
		tests.As(t, client, role).Get("/admin/forge/operations/feature-flags").AssertOK()
	}
	for _, role := range []models.Role{models.RoleAuthor, models.RoleModerator, models.RoleViewer} {
		tests.As(t, client, role).Get("/admin/forge/operations/feature-flags").AssertForbidden()
	}
}

func TestAWriterSharesPreviewsOnceTheEditorInChiefOpensThem(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	writer := tests.Hire(t, ctx, models.RoleAuthor, "writer@example.com")
	post := models.Post{PublicationID: tests.Forge(t, ctx).ID, UserID: writer.ID, Title: "Quotes to check", Slug: "quotes-to-check"}
	if err := model.Create(ctx, &post); err != nil {
		t.Fatal(err)
	}
	share := func() int {
		return halogentest.CallAction(tests.AsUser(client, writer).WithoutRedirects(), "/admin/forge/posts/"+strconv.FormatInt(post.ID, 10), "share-preview", nil).Status
	}
	if status := share(); status != 403 {
		t.Fatalf("the writer's run answers %d before the flag is on", status)
	}

	open := func(role models.Role) int {
		return halogentest.CallAction(tests.As(t, client, role).WithoutRedirects(), "/admin/forge/operations/feature-flags/shared_previews", "turn-on-for",
			map[string]any{"holder": "0|" + strconv.FormatInt(writer.ID, 10)}).Status
	}
	if status := open(models.RoleEditor); status != 403 {
		t.Errorf("an editor's run answers %d", status)
	}
	if status := open(models.RoleAdmin); status != 302 {
		t.Fatalf("the editor-in-chief's run answers %d", status)
	}
	if status := share(); status != 302 {
		t.Errorf("the writer's run answers %d once the flag is on", status)
	}
}
