package audience

import (
	"strconv"
	"testing"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/halogentest"

	"demo/models"
	"demo/tests"
)

func TestAReaderAddedByTheTeamIsLowercasedAndTheCreateReturnsToTheList(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	actAs := halogentest.ActAsFirst[models.User](t, ctx, "role")
	// The admin reads the panel in English.
	admin := actAs(client.Client.NewBrowser(), "admin")

	// The team adds one reader after another, so the create returns to the
	// list, with the reader's address and a link to their record.
	list := admin.From("/admin/forge/subscribers/create").
		PostJSON("/admin/forge/subscribers", map[string]any{"email": "  Mai.Pham@Example.com ", "first_name": "Mai"}).
		AssertRedirect("/admin/forge/subscribers").
		AssertInertia("Halogen/Resources/Index")
	mai, err := model.Query[models.Subscriber]().WhereEq("email", "mai.pham@example.com").First(ctx)
	if err != nil {
		t.Fatalf("the reader isn't stored lowercased: %v", err)
	}
	if mai.Status != models.SubscriberStatusPending || mai.Source != "panel" || mai.Locale != "en" {
		t.Errorf("the reader is stored as %+v", mai)
	}
	list.AssertFlash("toasts.0.title", "Subscriber created").
		AssertFlash("toasts.0.status", "success").
		AssertFlash("toasts.0.body", "mai.pham@example.com").
		AssertFlash("toasts.0.actions.0.label", "View").
		// The request's host, which httptest's requests name example.com.
		AssertFlash("toasts.0.actions.0.url", "http://example.com/admin/forge/subscribers/"+strconv.FormatInt(mai.ID, 10))

	// "Create & create another" stays on the create page.
	admin.WithoutRedirects().
		PostJSON("/admin/forge/subscribers?_another=1", map[string]any{"email": "an.nguyen@example.com", "first_name": "An"}).
		AssertRedirect("/admin/forge/subscribers/create")

	// Readers' addresses are private to the community team.
	actAs(client.Client.NewBrowser(), "author").Get("/admin/forge/subscribers").AssertForbidden()
}
