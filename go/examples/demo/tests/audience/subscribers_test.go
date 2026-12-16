package audience

import (
	"context"
	"errors"
	"net/url"
	"strconv"
	"strings"
	"testing"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/db"
	"go.laravel.com/laraveltest"
	"go.laravel.com/mail"
	"go.laravel.com/mailtest"
	"go.laravel.com/model"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"demo/models"
	"demo/tests"
)

func TestAReaderAddedByTheTeamIsLowercasedAndAskedToConfirm(t *testing.T) {
	client := tests.New(t)
	emails := mailtest.New(client)
	ctx := client.Context()
	// The admin reads the panel in English.
	admin := tests.As(t, client, models.RoleAdmin)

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
	// The hook's toast shows beside the create's.
	list.AssertFlash("toasts.0.title", "Confirmation email sent").
		AssertFlash("toasts.0.status", "info").
		AssertFlash("toasts.0.color", "info").
		AssertFlash("toasts.1.title", "Subscriber created").
		AssertFlash("toasts.1.status", "success").
		AssertFlash("toasts.1.body", "mai.pham@example.com").
		AssertFlash("toasts.1.actions.0.label", "View").
		// The request's host, which httptest's requests name example.com.
		AssertFlash("toasts.1.actions.0.url", "http://example.com/admin/forge/subscribers/"+strconv.FormatInt(mai.ID, 10))

	// The link in the email confirms the address, and no other link does.
	sent := emails.Queued[mail.Message]()
	if len(sent) != 1 || !sent[0].HasTo("mai.pham@example.com") || sent[0].Subject != "Confirm your subscription to The Forge" {
		t.Fatalf("the team's reader got %d emails", len(sent))
	}
	_, link, _ := strings.Cut(sent[0].Text, "at this address:\n\n")
	website := client.NewBrowser()
	website.Get("/subscriptions/" + strconv.FormatInt(mai.ID, 10) + "/confirm").AssertForbidden()
	if status := client.Find[models.Subscriber](mai.ID).Status; status != models.SubscriberStatusPending {
		t.Errorf("an unsigned link made the reader %s", status)
	}
	website.Get(link).AssertOK()
	if confirmed := client.Find[models.Subscriber](mai.ID); confirmed.Status != models.SubscriberStatusSubscribed || confirmed.ConfirmedAt == nil {
		t.Errorf("the reader who confirmed is %s, since %v", confirmed.Status, confirmed.ConfirmedAt)
	}

	// "Create & create another" stays on the create page.
	admin.WithoutRedirects().
		PostJSON("/admin/forge/subscribers?_another=1", map[string]any{"email": "an.nguyen@example.com", "first_name": "An"}).
		AssertRedirect("/admin/forge/subscribers/create")

	// Readers' addresses are private to the community team.
	tests.As(t, client, models.RoleAuthor).Get("/admin/forge/subscribers").AssertForbidden()
}

func TestTheTeamAddsAReaderWithoutTheConfirmationEmail(t *testing.T) {
	client := tests.New(t)
	emails := mailtest.New(client)
	moderator := tests.As(t, client, models.RoleModerator)
	const list = "/admin/forge/subscribers"

	toggle := halogentest.ReadFormPage(t, moderator.Get(list+"/create")).Field("send_confirmation")
	if toggle["default"] != true {
		t.Errorf("the toggle starts as %v", toggle["default"])
	}

	reader := func(email string, fields map[string]any) models.Subscriber {
		t.Helper()
		fields["email"], fields["first_name"] = email, "An"
		moderator.From(list+"/create").PostJSON(list, fields).AssertRedirect(list)
		found, err := model.Query[models.Subscriber]().WhereEq("email", email).First(client.Context())
		if err != nil {
			t.Fatal(err)
		}
		return found
	}
	// One confirmed at a meetup's desk, and one is subscribed already, whose form hides the toggle.
	an := reader("an@example.com", map[string]any{"send_confirmation": false})
	if an.Status != models.SubscriberStatusPending {
		t.Errorf("the reader is %s", an.Status)
	}
	reader("binh@example.com", map[string]any{"send_confirmation": true, "status": models.SubscriberStatusSubscribed})
	emails.AssertNothingSent()
	emails.AssertQueuedTimes[mail.Message](0)

	// The record holds nothing of it, so neither of its other pages shows it.
	page := list + "/" + strconv.FormatInt(an.ID, 10)
	halogentest.ReadFormPage(t, moderator.Get(page+"/edit").AssertPropMissing("record.send_confirmation")).
		AssertFormFieldHidden("send_confirmation")
	moderator.Get(page).AssertOK().AssertPropMissing("record.send_confirmation")
}

// The readers' writes run in no transaction, so each is saved by the time its listeners run.
func TestAReaderWhoseListenersFailIsSavedAllTheSame(t *testing.T) {
	errListDown := errors.New("the mailing service is down")
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Listeners = append(options.Listeners,
			laravel.Listen(func(context.Context, halogen.RecordCreated) error { return errListDown }),
			laravel.Listen(func(context.Context, halogen.RecordUpdated) error { return errListDown }),
			laravel.Listen(func(context.Context, halogen.RecordDeleted) error { return errListDown }),
			laravel.Listen(func(context.Context, halogen.ActionRan) error { return errListDown }),
		)
	}))
	admin := tests.As(t, client, models.RoleAdmin)
	saved := func(page *webtest.Response, toast string) {
		t.Helper()
		halogentest.AssertNotified(t, page.AssertOK().AssertReported(errListDown), schema.StatusSuccess, toast)
	}

	saved(admin.PostJSON("/admin/forge/subscribers", map[string]any{"email": "mai.pham@example.com", "first_name": "Mai"}), "Subscriber created")
	mai, err := model.Query[models.Subscriber]().WhereEq("email", "mai.pham@example.com").First(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	reader := "/admin/forge/subscribers/" + strconv.FormatInt(mai.ID, 10)

	saved(admin.PatchJSON(reader, map[string]any{"email": "mai.pham@example.com", "first_name": "Mai Anh", "status": models.SubscriberStatusPending}), "Subscriber saved")
	if name := client.Find[models.Subscriber](mai.ID).FirstName; name != "Mai Anh" {
		t.Errorf("the reader is %s", name)
	}

	saved(halogentest.CallAction(admin.From("/admin/forge/subscribers"), reader, "delete", nil), "Deleted.")
	client.AssertDatabaseMissing("subscribers", db.Values{"id": mai.ID})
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
	reader := func(first, last, email string) models.Subscriber {
		subscriber := models.Subscriber{
			PublicationID: forge.ID, FirstName: first, LastName: &last, Email: email, Interests: db.JSON[[]string]{V: []string{}},
			Status: models.SubscriberStatusSubscribed, ConfirmedAt: new(time.Now()),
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
	moderator := tests.As(t, client, models.RoleModerator)

	for search, found := range map[string]models.Subscriber{
		"thuy doan": thuy,
		"THÙY":      thuy,
		"Đoàn":      thuy,
		"duc luu":   duc,
		"ĐỨC":       duc,
	} {
		list := halogentest.LoadTable(t, moderator.Get("/admin/forge/subscribers?search="+url.QueryEscape(search)).AssertOK())
		halogentest.ReadList(t, list).
			AssertCountTableRecords(1).
			AssertCanSeeTableRecords(found.ID)
	}
}

func TestTheMailingListPaintsBeforeItsReadersArrive(t *testing.T) {
	client := tests.New(t)
	moderator := tests.As(t, client, models.RoleModerator)

	// The list's first response holds its frame and widgets, and defers its
	// readers and what goes with them, which the page asks for at once.
	list := moderator.Get("/admin/forge/subscribers").AssertOK().
		AssertProp("resource.table.lazyLoaded", true).
		AssertPropMissing("records").
		AssertPropMissing("query").
		AssertDeferredIn("default", "records", "can", "recordActions", "bulkActions", "recordVersions", "filterIndicators", "query")
	loaded := halogentest.LoadTable(t, list)
	// Of each twenty readers, fifteen subscribed and confirmed.
	halogentest.ReadList(t, loaded).AssertCountTableRecords(375)
	all := halogentest.LoadTable(t, moderator.Get("/admin/forge/subscribers?filter[]=").AssertOK())
	halogentest.ReadList(t, all).AssertCountTableRecords(500)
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
	page := "/admin/forge/subscribers/" + strconv.FormatInt(an.ID, 10)

	tests.As(t, client, models.RoleModerator).Get(page).AssertOK().
		AssertProp("resource.infolist.components.0.name", "email").
		AssertProp("resource.infolist.components.0.icon", "mail").
		AssertProp("resource.infolist.components.0.inlineLabel", true).
		AssertProp("resource.infolist.components.1.badge", true).
		AssertProp("resource.infolist.components.2.bulleted", true).
		AssertProp("record.email", "an@example.com").
		AssertProp("record.status", "subscribed").
		AssertProp("record.editions", []any{"The Weekly Forge", "Meetups and events"})
	tests.As(t, client, models.RoleViewer).Get(page).AssertForbidden()
}
