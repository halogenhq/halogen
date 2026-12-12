package audience

import (
	"reflect"
	"strings"
	"testing"

	"github.com/xuri/excelize/v2"
	"go.laravel.com/model"
	"go.laravel.com/queuetest"

	"halogenhq.dev/halogen/halogentest"

	"demo/models"
	"demo/tests"
)

func TestAMeetupsSignUpSheetUpdatesTheReadersOnTheListAndAddsTheRest(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	actAs := halogentest.ActAsFirst[models.User](t, ctx, "role")
	forge, err := model.Query[models.Publication]().WhereEq("slug", "forge").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	known, err := model.Query[models.Subscriber]().WhereEq("publication_id", forge.ID).WhereNotNull("last_name").OrderBy("id").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	fake := queuetest.New(client)

	// The organizer's sheet names the address "E-mail", which the import
	// guesses, and leaves a known reader's last name blank, which keeps the
	// one on the list.
	sheet := "E-mail,First name,Last name,Interests,Locale\r\n" +
		strings.ToUpper(known.Email) + ",Renamed,,\"weekly, events\",en\r\n" +
		"mai.tran@example.com,Mai,Tran,releases,vi\r\n"
	admin := actAs(client.Client.NewBrowser(), "admin")
	halogentest.Import(admin.From("/admin/forge/subscribers"), "/admin/forge/subscribers", "meetup.csv", []byte(sheet), nil).
		AssertRedirect("/admin/forge/subscribers").
		AssertFlash("toasts.0.title", "Import started").
		AssertFlash("toasts.0.body", "2 rows are being imported. You'll get a notification once they're done.")
	batch := halogentest.AssertImportQueued(t, fake, "subscribers", 1)
	for _, job := range batch.Jobs {
		client.Attempt(job).AssertSucceeded()
	}
	halogentest.RunBatchThen(t, ctx, batch)
	client.Attempt(halogentest.QueuedImportFinish(t, fake, "subscribers")).AssertSucceeded()

	updated, err := model.Query[models.Subscriber]().Find(ctx, known.ID)
	if err != nil {
		t.Fatal(err)
	}
	if updated.FirstName != "Renamed" || updated.LastName == nil || *updated.LastName != *known.LastName ||
		!reflect.DeepEqual(updated.Interests.V, []string{"weekly", "events"}) || updated.Locale != "en" || updated.Source != known.Source {
		t.Errorf("the known reader is now %+v", updated)
	}
	mai, err := model.Query[models.Subscriber]().WhereEq("email", "mai.tran@example.com").First(ctx)
	if err != nil {
		t.Fatalf("the new reader isn't on the list: %v", err)
	}
	if mai.PublicationID != forge.ID || mai.Source != "import" || mai.Status != models.SubscriberStatusPending || mai.Locale != "vi" {
		t.Errorf("the new reader is %+v", mai)
	}
	for path := range client.Disk("local").AllFiles(ctx, "halogen-files") {
		t.Errorf("the import left %s behind", path)
	}
}

func TestAnImportRefusesAFileItCantTakeAndAMappingWithoutItsRequiredColumns(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	actAs := halogentest.ActAsFirst[models.User](t, ctx, "role")
	// The dialog reads the refusals as JSON.
	admin := actAs(client.Client.NewBrowser(), "admin").WithHeader("Accept", "application/json")
	fake := queuetest.New(client)
	list := "/admin/forge/subscribers"

	halogentest.Import(admin, list, "empty.csv", []byte("Email,First name\r\n"), nil).
		AssertUnprocessable().
		AssertJSONPath("errors.file.0", "The file has no rows to import.")
	wide := strings.Repeat("a,", 200) + "a\r\n" + strings.Repeat("b,", 200) + "b\r\n"
	halogentest.Import(admin, list, "wide.csv", []byte(wide), nil).
		AssertUnprocessable().
		AssertJSONPath("errors.file.0", "A row of the file has more than 200 columns.")
	halogentest.Import(admin, list, "names.csv", []byte("Email,Name\r\nann@example.com,Ann\r\n"), nil).
		AssertUnprocessable().
		AssertInvalidMessage("mapping.first_name", "Choose the file's column for First name.")
	fake.AssertNothingBatched()

	// The example sheet holds a reader in each column.
	example := halogentest.ReadCSV(t, []byte(admin.Get(list+"/imports/example").AssertOK().Body))
	if want := [][]string{{"Email", "First name", "Last name", "Editions", "Language"}, {"ann@example.com", "Ann", "Lee", "weekly, events", "en"}}; !reflect.DeepEqual(example, want) {
		t.Errorf("the example sheet holds %q, want %q", example, want)
	}

	// A writer neither imports nor reads the example.
	author := actAs(client.Client.NewBrowser(), "author")
	halogentest.Import(author, list, "names.csv", []byte("Email,First name\r\nann@example.com,Ann\r\n"), nil).AssertForbidden()
	author.Get(list + "/imports/example").AssertForbidden()
}

func TestAMeetupsWorkbookAddsTheReadersOfItsFirstSheet(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	actAs := halogentest.ActAsFirst[models.User](t, ctx, "role")
	before, err := model.Query[models.Subscriber]().Count(ctx)
	if err != nil {
		t.Fatal(err)
	}
	fake := queuetest.New(client)

	// The organizer's workbook keeps the sign-ups on its first sheet and
	// the venue's notes on another, which is no list.
	workbook := excelize.NewFile()
	t.Cleanup(func() {
		if err := workbook.Close(); err != nil {
			t.Error(err)
		}
	})
	if err := workbook.SetSheetName("Sheet1", "Sign-ups"); err != nil {
		t.Fatal(err)
	}
	if _, err := workbook.NewSheet("Notes"); err != nil {
		t.Fatal(err)
	}
	for cell, value := range map[string]string{
		"Sign-ups!A1": "Email address", "Sign-ups!B1": "First name", "Sign-ups!C1": "Editions",
		"Sign-ups!A2": "Mai@Example.com", "Sign-ups!B2": "Mai", "Sign-ups!C2": "events",
		"Notes!A1": "Doors at 18:30",
	} {
		sheet, at, _ := strings.Cut(cell, "!")
		if err := workbook.SetCellValue(sheet, at, value); err != nil {
			t.Fatal(err)
		}
	}
	file, err := workbook.WriteToBuffer()
	if err != nil {
		t.Fatal(err)
	}

	moderator := actAs(client.Client.NewBrowser(), "moderator")
	halogentest.Import(moderator.From("/admin/forge/subscribers"), "/admin/forge/subscribers", "meetup.xlsx", file.Bytes(), nil).
		AssertRedirect("/admin/forge/subscribers")
	batch := halogentest.AssertImportQueued(t, fake, "subscribers", 1)
	for _, job := range batch.Jobs {
		client.Attempt(job).AssertSucceeded()
	}
	halogentest.RunBatchThen(t, ctx, batch)
	client.Attempt(halogentest.QueuedImportFinish(t, fake, "subscribers")).AssertSucceeded()

	mai, err := model.Query[models.Subscriber]().WhereEq("email", "mai@example.com").First(ctx)
	if err != nil {
		t.Fatalf("Mai isn't on the list: %v", err)
	}
	if mai.FirstName != "Mai" || !reflect.DeepEqual(mai.Interests.V, []string{"events"}) {
		t.Errorf("Mai is %+v", mai)
	}
	if after, err := model.Query[models.Subscriber]().Count(ctx); err != nil || after != before+1 {
		t.Errorf("the list holds %d readers, %v, want %d: the other sheet is no list", after, err, before+1)
	}
}
