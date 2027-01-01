package documents_test

import (
	"cmp"
	"context"
	"os"
	"strconv"
	"strings"
	"testing"
	"testing/fstest"
	"time"

	pdf "github.com/spatie/laravel-pdf-go"
	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/db/mysql"
	"go.laravel.com/db/postgres"
	"go.laravel.com/db/sqlite"
	"go.laravel.com/eventtest"
	"go.laravel.com/lang"
	"go.laravel.com/laraveltest"
	"go.laravel.com/mail"
	"go.laravel.com/mailtest"
	"go.laravel.com/model"
	migration "go.laravel.com/schema"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/console"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	documents "github.com/halogenhq/halogen-documents/go"
	"github.com/halogenhq/halogen-documents/go/documentstest"
)

// Order is an order of the shop, which prints as an invoice.
type Order struct {
	model.Model

	ID        int64     `json:"id"`
	Number    string    `json:"number"`
	Customer  string    `json:"customer"`
	Email     string    `json:"email"`
	Locale    string    `json:"locale"`
	Total     int64     `json:"total"`
	CreatedAt time.Time `json:"created_at"`
	UpdatedAt time.Time `json:"updated_at"`
}

func createOrders(ctx context.Context) error {
	return migration.Create(ctx, "orders", func(t *migration.Blueprint) {
		t.ID()
		t.String("number")
		t.String("customer")
		t.String("email")
		t.String("locale")
		t.BigInteger("total")
		t.Timestamps()
	})
}

// member is a member of the staff: the first manages the documents, the second
// sees them, and the third works on orders alone.
type member struct {
	ID   int64  `json:"id"`
	Name string `json:"name"`
}

func (m member) AuthIdentifier() string   { return strconv.FormatInt(m.ID, 10) }
func (member) AuthPassword() string       { return "" }
func (member) AuthRememberToken() string  { return "" }
func (m member) CanViewDocuments() bool   { return m.ID <= 2 }
func (m member) CanManageDocuments() bool { return m.ID == 1 }

var (
	ada = member{ID: 1, Name: "Ada"}
	bao = member{ID: 2, Name: "Bao"}
	cam = member{ID: 3, Name: "Cam"}
)

func everyone() auth.Ability[member] {
	return func(context.Context, *member) error { return nil }
}

func anyOrder(*Order) auth.Ability[member] { return everyone() }

func viewOrder(order *Order) auth.Ability[member] {
	return func(context.Context, *member) error { return auth.Allow(!strings.HasPrefix(order.Number, "SECRET")) }
}

type invoice struct{}

func (invoice) ID() string { return "invoice" }

func (invoice) Definition(d *documents.Definition[Order]) *documents.Definition[Order] {
	return d.Label("Invoice").
		PluralLabel("Invoices").
		View("documents.invoice").
		FileNameFunc(func(_ context.Context, order *Order, _ string) string { return "Invoice " + order.Number }).
		LocaleFunc(func(order *Order) string { return order.Locale }).
		Kept().
		Retention(365 * 24 * time.Hour).
		RecipientFunc(func(order *Order) string { return order.Email }).
		MailFunc(func(_ context.Context, order *Order, file mail.Attachment) mail.Mailable {
			return mail.Message{Subject: "Invoice " + order.Number, Text: "It is attached.", Attachments: []mail.Attachment{file}}
		})
}

func (invoice) Authorize(ctx context.Context, user *member, order *Order) error {
	return viewOrder(order)(ctx, user)
}

func (invoice) AuthorizeChanges(_ context.Context, user *member, _ *Order) error {
	return auth.Allow(user.ID != cam.ID)
}

func (invoice) Data(ctx context.Context, order *Order, _ string) (any, error) {
	title := "Invoice"
	if lang.Locale(ctx) == "vi" {
		title = "Hóa đơn"
	}

	return map[string]any{"Title": title, "Number": order.Number, "Customer": order.Customer, "Total": order.Total}, nil
}

// rivalInvoice is an invoice that someone else makes again while it prints.
type rivalInvoice struct{ invoice }

func (rivalInvoice) Data(ctx context.Context, order *Order, key string) (any, error) {
	if _, err := documents.Remake(ctx, invoice{}, order, key); err != nil {
		return nil, err
	}

	return invoice{}.Data(ctx, order, key)
}

// statement is a customer's statement of a month, which each opening makes
// again.
type statement struct{}

func (statement) ID() string { return "statement" }

func (statement) Definition(d *documents.Definition[Order]) *documents.Definition[Order] {
	return d.PluralLabel("Statements").
		View("documents.statement").
		KeysFunc("Month", func(context.Context) ([]schema.SelectOption, error) {
			return []schema.SelectOption{{Value: "2026-12", Label: "December 2026"}, {Value: "2026-11", Label: "November 2026"}}, nil
		})
}

func (statement) Authorize(ctx context.Context, user *member, order *Order) error {
	return viewOrder(order)(ctx, user)
}

func (statement) Data(_ context.Context, order *Order, key string) (any, error) {
	return map[string]any{"Customer": order.Customer, "Month": key}, nil
}

// unprintable has no view.
type unprintable struct{ statement }

func (unprintable) Definition(d *documents.Definition[Order]) *documents.Definition[Order] { return d }

var views = fstest.MapFS{
	"documents/invoice.html":   {Data: []byte(`<h1>{{ .Title }} {{ .Number }}</h1><p>{{ .Customer }}</p><p>{{ .Total }}</p>`)},
	"documents/statement.html": {Data: []byte(`<h1>{{ .Customer }}, {{ .Month }}</h1>`)},
}

func printsWith(fake *pdf.FakeDriver) func(*pdf.Config) {
	return func(config *pdf.Config) {
		config.Drivers = map[string]pdf.Driver{"fake": fake}
		config.Driver = "fake"
	}
}

func plugin(fake *pdf.FakeDriver) *documents.Plugin[member] {
	return documents.New[member](printsWith(fake)).Document(invoice{}).Document(statement{})
}

func panel(plugin *documents.Plugin[member]) *halogen.Panel[member] {
	orders := halogen.For[member]().NewResource[Order]().
		Policy(halogen.Policy[Order, member]{ViewAny: everyone, Create: everyone, View: viewOrder, Update: anyOrder, Delete: anyOrder}).
		RecordTitleAttribute(func(o *Order) *string { return &o.Number }).
		Form(func(o *Order) *form.Form { return form.New(form.NewTextInput(&o.Number).Required()) }).
		Table(func(o *Order) *table.Table { return table.New(table.NewTextColumn(&o.Number)) }).
		RecordActions(
			documents.NewOpenAction(invoice{}),
			documents.NewEmailAction(invoice{}),
			documents.NewRemakeAction(invoice{}),
			documents.NewOpenAction(statement{}),
		).
		ToolbarActions(
			documents.NewOpenBulkAction(invoice{}),
			documents.NewEmailBulkAction(invoice{}),
			documents.NewOpenBulkAction(statement{}),
		)

	return halogen.NewPanel("admin", everyone).Renderer(react.New()).Plugins(plugin).Resources(orders)
}

// newApp returns an application with the shop's panel, on SQLite in memory or
// on the database that DATABASE_URL names, and the fake that records what it
// prints.
func newApp(t testing.TB) (*laraveltest.Client, *pdf.FakeDriver) {
	t.Helper()
	fake := &pdf.FakeDriver{}
	client := laraveltest.New(t, laravel.Options{
		Drivers:    []db.Driver{sqlite.Driver, postgres.Driver, mysql.Driver},
		Packages:   []laravel.Package{panel(plugin(fake)), console.New[member]()},
		Migrations: []db.Migration{{Name: "2027_01_01_000001_create_orders_table", Run: createOrders}},
		Views:      views,
	},
		laraveltest.Env(map[string]string{"DATABASE_URL": cmp.Or(os.Getenv("DATABASE_URL"), "sqlite::memory:")}),
		laraveltest.RefreshDatabase,
	)

	return client, fake
}

func order(t testing.TB, client *laraveltest.Client, order Order) *Order {
	t.Helper()
	if err := model.Create(client.Context(), &order); err != nil {
		t.Fatal(err)
	}

	return &order
}

func linh(t testing.TB, client *laraveltest.Client) *Order {
	t.Helper()

	return order(t, client, Order{Number: "1001", Customer: "Linh", Email: "linh@example.com", Total: 1_500_000})
}

func keep(t testing.TB, client *laraveltest.Client, order *Order) *documents.KeptDocument {
	t.Helper()
	kept, err := documents.Keep(client.Context(), invoice{}, order, "")
	if err != nil {
		t.Fatal(err)
	}

	return kept
}

// newest returns the newest kept invoice of order, which must exist.
func newest(t testing.TB, client *laraveltest.Client, order *Order) *documents.KeptDocument {
	t.Helper()

	return documentstest.AssertDocumentKept(t, client.Context(), invoice{}, order, "")
}

// tells reports whether an action reported that an email went to the address.
func tells(changes []halogen.ActionChange, to string) bool {
	return len(changes) == 1 && changes[0].Name == "recipient" && changes[0].Label == "Email address" && string(changes[0].New) == strconv.Quote(to)
}

func as(client *laraveltest.Client, user member) *webtest.Client {
	return client.ActingAs(&user).From("/admin/orders").Client
}

func page(order *Order) string { return "/admin/orders/" + strconv.FormatInt(order.ID, 10) }

func open(client *laraveltest.Client, order *Order) schema.FileDetails {
	return halogentest.CallAction(as(client, ada), page(order), "open-invoice", nil).
		AssertRedirect("/admin/orders").
		Flash[schema.FileDetails]("file")
}

const kept, sent = "halogen_documents", "halogen_document_sends"

func TestThePluginConforms(t *testing.T) {
	schemas := os.DirFS(t.TempDir())
	halogentest.AssertPluginConforms(t, panel(plugin(&pdf.FakeDriver{})), "documents", schemas)
	halogentest.AssertPluginConforms(t, panel(documents.New[member]().NavigationGroup("Administration")), "documents", schemas)
	halogentest.AssertPluginConforms(t, panel(documents.New[member]().Cluster(halogen.NewCluster("Shop"))), "documents", schemas)
	checked := halogen.NewPanel("admin", func() auth.Ability[documents.CheckUser] {
		return func(context.Context, *documents.CheckUser) error { return nil }
	}).Renderer(react.New()).Plugins(documents.New[documents.CheckUser]())
	halogentest.AssertPluginConforms(t, checked, "documents", schemas)
}

func TestADocumentThatCantPrintStopsTheBoot(t *testing.T) {
	for want, broken := range map[string]*documents.Plugin[member]{
		"has no View":        documents.New[member]().Document(unprintable{}),
		`the ID "invoice"`:   documents.New[member]().Document(invoice{}).Document(invoice{}),
		`the ID "statement"`: documents.New[member]().Document(statement{}).Document(statement{}),
	} {
		if err := broken.CheckSettings(); err == nil || !strings.Contains(err.Error(), want) {
			t.Errorf("the plugin reports %v, not %q", err, want)
		}
	}
}

func TestEachDocumentsActionsHaveAbilitiesOfTheirOwn(t *testing.T) {
	shop := panel(plugin(&pdf.FakeDriver{}))
	halogentest.AssertPanelBoots(t, shop)
	names := map[string]bool{}
	for _, ability := range shop.Abilities(t.Context()) {
		names[ability.Name] = true
	}
	for _, name := range []string{"OpenInvoice", "OpenSelectedInvoice", "EmailInvoice", "EmailSelectedInvoice", "RemakeInvoice", "OpenStatement"} {
		if !names[name+"::authorize"] {
			t.Errorf("no role can grant %s::authorize", name)
		}
	}
}

func TestAnInvoiceOpensOverThePageAndStaysAsItWasMade(t *testing.T) {
	client, _ := newApp(t)
	order := linh(t, client)

	file := open(client, order)
	if file.Name != "Invoice 1001.pdf" || file.Viewer != schema.FileViewerPDF {
		t.Fatalf("the invoice shows as %+v", file)
	}
	as(client, ada).Get(*file.URL).AssertOK().AssertHeader("Content-Type", "application/pdf")

	first := newest(t, client, order)
	if first.Version != 1 || first.MadeBy == nil || *first.MadeBy != "Ada" {
		t.Errorf("the kept file is %+v", first)
	}
	open(client, order)
	client.AssertDatabaseCount(kept, 1)

	files, err := documents.KeptFiles[Order](client.Context(), []int64{order.ID, 999})
	if err != nil || len(files[order.ID]) != 1 || len(files[999]) != 0 {
		t.Errorf("the order's entry has %v: %v", files, err)
	}
}

func TestTheInvoiceIsMadeAgainAsTheNextVersionAndTheOlderFileStays(t *testing.T) {
	client, _ := newApp(t)
	order := linh(t, client)
	keep(t, client, order)

	halogentest.CallAction(as(client, cam), page(order), "remake-invoice", nil).AssertForbidden()
	made := halogentest.CallAction(as(client, ada), page(order), "remake-invoice", nil)
	halogentest.AssertNotified(t, made, schema.StatusSuccess, "The document is made again.")
	client.AssertDatabaseCount(kept, 2)
	if version := newest(t, client, order).Version; version != 2 {
		t.Errorf("the newest invoice is version %d", version)
	}
}

func TestAnInvoiceThatTwoUsersMakeAgainAtOnceGetsAVersionForEach(t *testing.T) {
	client, _ := newApp(t)
	order := linh(t, client)
	keep(t, client, order)
	made, err := documents.Remake(client.Context(), rivalInvoice{}, order, "")
	if err != nil || made.Version != 3 {
		t.Fatalf("the invoice is made again as %+v: %v", made, err)
	}
	client.AssertDatabaseCount(kept, 3)
}

func TestTheViewEscapesTheRecordAndSpeaksItsLanguage(t *testing.T) {
	client, fake := newApp(t)
	keep(t, client, order(t, client, Order{Number: "1001", Customer: "<script>alert(1)</script>", Locale: "vi"}))
	printed := fake.Requests()
	if len(printed) != 1 {
		t.Fatalf("%d documents were printed", len(printed))
	}
	html := printed[0].HTML
	if !strings.Contains(html, "Hóa đơn 1001") || !strings.Contains(html, "&lt;script&gt;") || strings.Contains(html, "<script>") {
		t.Errorf("the invoice reads %s", html)
	}
}

func TestAStatementIsOfTheMonthThatTheUserChoseAndIsKeptNowhere(t *testing.T) {
	client, fake := newApp(t)
	order := linh(t, client)

	file := halogentest.CallAction(as(client, ada), page(order), "open-statement", map[string]any{"key": "2026-11"}).
		AssertRedirect("/admin/orders").
		Flash[schema.FileDetails]("file")
	if want := "Statement " + strconv.FormatInt(order.ID, 10) + " 2026-11.pdf"; file.Name != want {
		t.Errorf("the statement is named %q, not %q", file.Name, want)
	}
	if html := fake.Requests()[0].HTML; !strings.Contains(html, "Linh, 2026-11") {
		t.Errorf("the statement reads %s", html)
	}
	halogentest.CallAction(as(client, ada), page(order), "open-statement", map[string]any{"key": "2025-01"}).AssertInvalid("key")
	client.AssertDatabaseEmpty(kept)
}

func TestTheDocumentsOfASelectionOpenInOneFile(t *testing.T) {
	client, _ := newApp(t)
	first, second := linh(t, client), order(t, client, Order{Number: "1002", Customer: "Minh"})
	file := halogentest.CallBulkAction(as(client, ada), "/admin/orders", "open-selected-invoice", []any{first.ID, second.ID}, nil).
		AssertRedirect("/admin/orders").
		Flash[schema.FileDetails]("file")
	if file.Name != "Invoices.pdf" {
		t.Errorf("the selection opens as %+v", file)
	}
	client.AssertDatabaseCount(kept, 2)
}

func TestAUserOpensNoDocumentOfARecordThatTheyMayNot(t *testing.T) {
	client, fake := newApp(t)
	secret := order(t, client, Order{Number: "SECRET-1", Customer: "Linh"})
	halogentest.CallAction(as(client, ada), page(secret), "open-invoice", nil).AssertForbidden()
	if printed := fake.Requests(); len(printed) != 0 {
		t.Errorf("%d documents were printed", len(printed))
	}
}

func TestAnEmailCarriesTheKeptInvoiceAndIsRemembered(t *testing.T) {
	client, _ := newApp(t)
	emails, events := mailtest.New(client), eventtest.New(client)
	order := linh(t, client)

	run := halogentest.CallAction(as(client, bao), page(order), "email-invoice", map[string]any{"to": "accounts@example.com"})
	halogentest.AssertNotified(t, run, schema.StatusSuccess, "The email is on its way.")
	emails.AssertQueued(func(_ mail.Message, email mail.QueuedEmail) bool {
		return email.HasTo("accounts@example.com") && len(email.Attachments) == 1 && email.Attachments[0].Name() == "Invoice 1001.pdf"
	})
	send := documentstest.AssertDocumentSent(t, client.Context(), invoice{}, order, "", "accounts@example.com")
	if send.SentBy == nil || *send.SentBy != "Bao" {
		t.Errorf("the email is remembered as %+v", send)
	}
	halogentest.AssertActionEvent(t, events, func(e halogen.ActionRan) bool { return tells(e.ActionChanges, "accounts@example.com") })
}

func TestASelectionIsEmailedToEachRecordsOwnAddress(t *testing.T) {
	client, _ := newApp(t)
	emails, events := mailtest.New(client), eventtest.New(client)
	first, nobody := linh(t, client), order(t, client, Order{Number: "1002", Customer: "Walk-in"})

	halogentest.CallBulkAction(as(client, ada), "/admin/orders", "email-selected-invoice", []any{first.ID, nobody.ID}, nil).
		AssertRedirect("/admin/orders")
	emails.AssertQueuedTimes[mail.Message](1)
	emails.AssertQueued(func(_ mail.Message, email mail.QueuedEmail) bool { return email.HasTo("linh@example.com") })
	client.AssertDatabaseCount(sent, 1)
	halogentest.AssertActionEvent(t, events, func(e halogen.BulkActionRan) bool { return tells(e.ActionChanges, "linh@example.com") })
}

func TestTheDocumentsPageListsOpensEmailsAndDeletesTheKeptFiles(t *testing.T) {
	const documents = "/admin/generated-documents"
	client, _ := newApp(t)
	emails := mailtest.New(client)
	order := linh(t, client)
	invoice := keep(t, client, order)
	at := documents + "/" + strconv.FormatInt(invoice.ID, 10)

	as(client, cam).Get(documents).AssertForbidden()
	as(client, bao).Get(documents).AssertOK().
		AssertProp("records.total", 1).
		AssertProp("records.data.0.name", "Invoice 1001.pdf").
		AssertProp("records.data.0.label", "Invoice").
		AssertProp("records.data.0.record", "1001")
	as(client, bao).Get(documents+"?filter[document]=statement").AssertOK().AssertProp("records.total", 0)
	as(client, bao).Get(documents+"?filter[made_at]=today").AssertOK().AssertProp("records.total", 1)
	as(client, bao).Get(documents+"?filter[made_at]=yesterday").AssertOK().AssertProp("records.total", 0)

	opened := halogentest.CallAction(as(client, bao), at, "open-kept-document", nil).AssertRedirect("/admin/orders").Flash[schema.FileDetails]("file")
	if opened.Name != "Invoice 1001.pdf" {
		t.Errorf("the page opens %+v", opened)
	}

	to := map[string]any{"to": "accounts@example.com"}
	halogentest.CallAction(as(client, bao), at, "email-kept-document", to).AssertForbidden()
	halogentest.AssertNotified(t, halogentest.CallAction(as(client, ada), at, "email-kept-document", to), schema.StatusSuccess, "The email is on its way.")
	emails.AssertQueuedTimes[mail.Message](1)
	if _, err := db.Table("orders").WhereEq("id", order.ID).Delete(client.Context()); err != nil {
		t.Fatal(err)
	}
	halogentest.AssertNotified(t, halogentest.CallAction(as(client, ada), at, "email-kept-document", to), schema.StatusDanger, "The record no longer exists.")

	halogentest.CallAction(as(client, bao), at, "delete", nil).AssertForbidden()
	halogentest.CallAction(as(client, ada).WithoutRedirects(), at, "delete", nil).AssertFound()
	client.AssertDatabaseEmpty(kept)
	client.Disk("local").AssertMissing(invoice.Path)
}

func TestThePruneDeletesTheFilesPastTheirRetention(t *testing.T) {
	client, _ := newApp(t)
	invoice := keep(t, client, linh(t, client))
	client.Travel(364 * 24 * time.Hour)
	client.Command("halogen:prune").AssertSuccessful()
	client.AssertDatabaseCount(kept, 1)
	client.Travel(2 * 24 * time.Hour)
	client.Command("halogen:prune").AssertSuccessful()
	client.AssertDatabaseEmpty(kept)
	client.Disk("local").AssertMissing(invoice.Path)
}

func TestThePluginBringsItsVietnamese(t *testing.T) {
	client, _ := newApp(t)
	if got := lang.Get(lang.WithLocale(client.Context(), "vi"), "No documents"); got != "Chưa có tài liệu" {
		t.Errorf("the plugin says %q in Vietnamese", got)
	}
}

// The actions of a document that can't be emailed or kept stop the program as
// it starts.
func TestAnActionThatADocumentCantHavePanics(t *testing.T) {
	for want, place := range map[string]func() action.Item{
		"has no MailFunc": func() action.Item { return documents.NewEmailAction(statement{}) },
		"keeps no file":   func() action.Item { return documents.NewRemakeAction(statement{}) },
	} {
		func() {
			defer func() {
				if err, ok := recover().(error); !ok || !strings.Contains(err.Error(), want) {
					t.Errorf("the action panics with %v, not %q", err, want)
				}
			}()
			place()
		}()
	}
}
