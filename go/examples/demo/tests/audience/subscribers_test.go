package audience

import (
	"context"
	"errors"
	"net/url"
	"slices"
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
	link, _, _ = strings.Cut(link, "\n")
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

	saved(halogentest.CallAction(admin.From("/admin/forge/subscribers"), reader, "delete", nil), "Subscriber deleted")
	client.AssertDatabaseMissing("subscribers", db.Values{"id": mai.ID})
}

func TestAReadersVietnameseNameIsFoundWithOrWithoutAccents(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	if db.From(ctx).Dialect() == db.SQLite {
		t.Skip("SQLite's like folds the case of ASCII letters only, until Laravel Go folds the others (LG9)")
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
	loaded.AssertProp("query.page", nil)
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

// Name sorts by the first name and the address, which every reader has,
// rather than by the last name, which some lack, so that no reader sorts
// apart from the others.
func TestTheNameSortsByFirstNameThenAddressAndIsSearched(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	forge := tests.Forge(t, ctx)
	named := func(first string, last *string, email string) models.Subscriber {
		subscriber := models.Subscriber{
			PublicationID: forge.ID, FirstName: first, LastName: last, Email: email, Interests: db.JSON[[]string]{V: []string{}},
			Status: models.SubscriberStatusSubscribed, ConfirmedAt: new(time.Now()),
		}
		if err := model.Create(ctx, &subscriber); err != nil {
			t.Fatal(err)
		}
		return subscriber
	}
	// The seed's readers have addresses elsewhere, so a search of the
	// address for the domain keeps to these four.
	binh := named("Binh", new("Tran"), "binh@names.example")
	anTran := named("An", new("Tran"), "an.tran@names.example")
	chi := named("Chi", nil, "chi@names.example")
	anLe := named("An", new("Le"), "an.le@names.example")
	moderator := tests.As(t, client, models.RoleModerator)
	list := func(query string) *webtest.Response {
		return halogentest.LoadTable(t, moderator.Get("/admin/forge/subscribers?search_columns[email]=names.example&"+query).AssertOK())
	}

	moderator.Get("/admin/forge/subscribers").AssertOK().AssertProp("resource.table.extremePaginationLinks", true)
	sorted := list("sort=name").
		AssertProp("records.data.0.name", "An Le").
		AssertProp("records.data.3.name", "Chi")
	var keys []float64
	for _, row := range sorted.Prop[[]map[string]any]("records.data") {
		keys = append(keys, row["id"].(float64))
	}
	if want := []float64{float64(anLe.ID), float64(anTran.ID), float64(binh.ID), float64(chi.ID)}; !slices.Equal(keys, want) {
		t.Errorf("sorted by name, the readers are %v, want %v", keys, want)
	}

	// The address and the name have searches of their own: "tran" names
	// two readers and is in one address.
	halogentest.ReadList(t, list("search_columns[name]=tran").AssertProp("query.searchColumns.name", "tran")).
		AssertCanSeeTableRecords(binh.ID, anTran.ID).
		AssertCountTableRecords(2)
	halogentest.ReadList(t, halogentest.LoadTable(t, moderator.Get("/admin/forge/subscribers?search_columns[email]=tran@names").AssertOK())).
		AssertCanSeeTableRecords(anTran.ID).
		AssertCountTableRecords(1)
	// A column without a search of its own searches nothing.
	halogentest.ReadList(t, list("search_columns[status]=tran").AssertPropMissing("query.searchColumns.status")).
		AssertCountTableRecords(4)
}

func TestStripesPartTheReadersLongList(t *testing.T) {
	client := tests.New(t)
	tests.As(t, client, models.RoleModerator).Get("/admin/forge/subscribers").AssertOK().
		AssertProp("resource.table.striped", true)
}

func TestTheNewsletterDeskReadsInHowManyLanguagesItsReadersRead(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	admin := tests.As(t, client, models.RoleAdmin)
	languages := func(query string) float64 {
		t.Helper()
		return admin.Get("/admin/forge/subscribers?" + query).AssertOK().ReloadOnly("allSummaries").Prop[float64]("allSummaries.email.custom.languages")
	}

	// The list keeps the confirmed subscribers by default, who read in both
	// of the magazine's languages.
	read, err := model.Query[models.Subscriber]().WhereEq("publication_id", tests.Forge(t, ctx).ID).WhereEq("status", models.SubscriberStatusSubscribed).WhereNotNull("confirmed_at").Distinct().Pluck[string](ctx, "locale")
	if err != nil {
		t.Fatal(err)
	}
	if got := languages(""); int(got) != len(read) || len(read) != 2 {
		t.Errorf("the readers read in %v languages, not %d", got, len(read))
	}
	// A search that keeps the readers of one language counts it alone.
	if got := languages("filter[builder][0][constraint]=locale&filter[builder][0][operator]=is&filter[builder][0][value]=vi"); got != 1 {
		t.Errorf("the Vietnamese readers read in %v languages", got)
	}
}
