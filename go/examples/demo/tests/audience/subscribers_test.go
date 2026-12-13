package audience

import (
	"net/url"
	"strconv"
	"testing"
	"time"

	"go.laravel.com/db"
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

func TestAReadersVietnameseNameIsFoundWithOrWithoutAccents(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	if db.From(ctx).Dialect() == db.SQLite {
		t.Skip("SQLite's like folds the case of ASCII letters only, until Laravel for Go folds the others (LG9)")
	}
	forge, err := model.Query[models.Publication]().WhereEq("slug", "forge").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	// Confirmed readers, whom the list shows by default.
	confirmed := time.Now()
	reader := func(first, last, email string) models.Subscriber {
		subscriber := models.Subscriber{
			PublicationID: forge.ID, FirstName: first, LastName: &last, Email: email, Interests: db.JSON[[]string]{V: []string{}},
			Status: models.SubscriberStatusSubscribed, ConfirmedAt: &confirmed,
		}
		if err := model.Create(ctx, &subscriber); err != nil {
			t.Fatal(err)
		}
		return subscriber
	}
	// The seed's readers have names without accents, none of which these
	// searches find.
	thuy := reader("Thùy", "Đoàn", "reader1@example.org")
	duc := reader("Đức", "Lưu", "reader2@example.org")
	reader("Thu", "Hà", "reader3@example.org")
	moderator := halogentest.ActAsFirst[models.User](t, ctx, "role")(client.Client.NewBrowser(), "moderator")

	for search, found := range map[string]models.Subscriber{
		"thuy doan": thuy,
		"THÙY":      thuy,
		"Đoàn":      thuy,
		"duc luu":   duc,
		"ĐỨC":       duc,
	} {
		list := halogentest.LoadTable(t, moderator.Get("/admin/forge/subscribers?search="+url.QueryEscape(search)).AssertOK())
		halogentest.AssertCountTableRecords(t, list, 1)
		halogentest.AssertCanSeeTableRecords(t, list, found.ID)
	}
}

func TestTheMailingListPaintsBeforeItsReadersArrive(t *testing.T) {
	client := tests.New(t)
	moderator := halogentest.ActAsFirst[models.User](t, client.Context(), "role")(client.Client.NewBrowser(), "moderator")

	// The list's first response holds its frame and widgets, and defers its
	// readers and what goes with them, which the page asks for at once.
	list := moderator.Get("/admin/forge/subscribers").AssertOK().
		AssertProp("resource.table.isLazyLoaded", true).
		AssertPropMissing("records").
		AssertPropMissing("query").
		AssertDeferredIn("default", "records", "can", "recordActions", "bulkActions", "recordVersions", "filterIndicators", "query")
	loaded := halogentest.LoadTable(t, list)
	// Of each twenty readers, fifteen subscribed and confirmed.
	halogentest.AssertCountTableRecords(t, loaded, 375)
	all := halogentest.LoadTable(t, moderator.Get("/admin/forge/subscribers?filter[]=").AssertOK())
	halogentest.AssertCountTableRecords(t, all, 500)
	loaded.AssertProp("query.page", 1)
}

func TestSupportReadsAReaderOnTheirViewPage(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	forge, err := model.Query[models.Publication]().WhereEq("slug", "forge").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	an := models.Subscriber{PublicationID: forge.ID, Email: "an@example.com", FirstName: "An", Status: models.SubscriberStatusSubscribed, Interests: db.JSON[[]string]{V: []string{"weekly", "events"}}}
	if err := model.Create(ctx, &an); err != nil {
		t.Fatal(err)
	}
	actAs := halogentest.ActAsFirst[models.User](t, ctx, "role")
	page := "/admin/forge/subscribers/" + strconv.FormatInt(an.ID, 10)

	actAs(client.Client.NewBrowser(), "moderator").Get(page).AssertOK().
		AssertProp("resource.infolist.components.0.name", "email").
		AssertProp("resource.infolist.components.0.icon", "mail").
		AssertProp("resource.infolist.components.0.inlineLabel", true).
		AssertProp("resource.infolist.components.1.badge", true).
		AssertProp("resource.infolist.components.2.bulleted", true).
		AssertProp("record.email", "an@example.com").
		AssertProp("record.status", "subscribed").
		AssertProp("record.editions", []any{"The Weekly Forge", "Meetups and events"})
	actAs(client.Client.NewBrowser(), "viewer").Get(page).AssertForbidden()
}
