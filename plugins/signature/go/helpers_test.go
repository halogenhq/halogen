package signature_test

import (
	"cmp"
	"context"
	"net/http"
	"net/url"
	"os"
	"strconv"
	"strings"
	"testing"
	"time"
	"uuid"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/db/mysql"
	"go.laravel.com/db/postgres"
	"go.laravel.com/db/sqlite"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	"go.laravel.com/schema"
	"go.laravel.com/storage"
	"go.laravel.com/str"
	"go.laravel.com/web"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/ability"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/activitylog"
	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/api"
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/table"

	signature "github.com/halogenhq/halogen-signature/go"
)

// The application of the module's tests: deliveries, parcels and crates that
// somebody signs for, whose keys are integers, UUIDs and ULIDs, on SQLite in
// memory or on the database that DATABASE_URL names.

type delivery struct {
	ID      int64            `json:"id"`
	Title   string           `json:"title"`
	Receipt *signature.Value `json:"receipt" db:"-"`
}

type parcel struct {
	ID        uuid.UUID        `json:"id"`
	Title     string           `json:"title"`
	DeletedAt *time.Time       `json:"deleted_at"`
	Receipt   *signature.Value `json:"receipt" db:"-"`
}

type crate struct {
	ID      string           `json:"id"`
	Title   string           `json:"title"`
	Receipt *signature.Value `json:"receipt" db:"-"`
}

// Creating gives the crate its ULID.
func (c *crate) Creating(context.Context) error {
	c.ID = str.ULID()

	return nil
}

// user is a member of the staff. Ada clears a signature that isn't closed,
// Bao changes nothing, and Dan hands a delivery over.
type user struct {
	ID   int64  `json:"id"`
	Name string `json:"name"`
}

func (u user) AuthIdentifier() string  { return strconv.FormatInt(u.ID, 10) }
func (user) AuthPassword() string      { return "" }
func (user) AuthRememberToken() string { return "" }
func (u user) CanImpersonate() bool    { return u.ID == ada.ID }

var (
	ada = user{ID: 1, Name: "Ada"}
	bao = user{ID: 2, Name: "Bao"}
	dan = user{ID: 3, Name: "Dan"}
)

func everyone() auth.Ability[user] { return func(context.Context, *user) error { return nil } }

func everyoneButBao() auth.Ability[user] {
	return func(_ context.Context, u *user) error { return auth.Allow(u.ID != bao.ID) }
}

func onlyAda[M any](*M) auth.Ability[user] {
	return func(_ context.Context, u *user) error { return auth.Allow(u.ID == ada.ID) }
}

var clearReceipt = ability.NewRecord("DeliveryPolicy", "clear_signature", func(_ context.Context, u *user, d *delivery) error {
	return auth.Allow(u.ID == ada.ID && d.Title != "Closed")
})

func policy[M any]() halogen.Policy[M, user] {
	return halogen.Policy[M, user]{
		ViewAny:     everyone,
		Create:      everyoneButBao,
		View:        func(*M) auth.Ability[user] { return everyone() },
		Update:      func(*M) auth.Ability[user] { return everyoneButBao() },
		Delete:      onlyAda[M],
		Restore:     onlyAda[M],
		ForceDelete: onlyAda[M],
	}
}

const statement = "I received the parcels in good order."

func receipt() *signature.Signature[delivery] {
	return signature.New[delivery]("receipt").Label("Received by").Statement(statement).ClearableFor(clearReceipt)
}

type handOverInput struct {
	Receipt *signature.Value `json:"receipt"`
	Late    bool             `json:"late"`
}

// handOver signs a delivery, in a transaction that a late one rolls back,
// once it wrote the delivery's title.
type handOver struct{}

func (handOver) Definition(d *action.Definition[delivery, handOverInput]) *action.Definition[delivery, handOverInput] {
	return d.Schema(func(in *handOverInput) []form.Component {
		return []form.Component{receipt().Input(&in.Receipt).Required(), form.NewToggle(&in.Late)}
	})
}

func (handOver) Authorize(_ context.Context, u *user, _ *delivery) error {
	return auth.Allow(u.ID == dan.ID)
}

func (handOver) Handle(ctx context.Context, d *delivery, _ *user, input handOverInput) (*action.Result, error) {
	d.Title = "At the door"
	if err := model.Save(ctx, d); err != nil {
		return nil, err
	}
	err := db.Transaction(ctx, func(ctx context.Context) error {
		if _, err := receipt().Sign(ctx, d, input.Receipt); err != nil {
			return err
		}
		if input.Late {
			return web.Errorf(http.StatusConflict, "The round is over.")
		}
		return nil
	})
	if err != nil {
		return nil, err
	}

	return action.Success("Handed over."), nil
}

// doomed is the title of a delivery whose save fails once it is signed.
const doomed = "Doomed"

var panels = halogen.For[user]()

func deliveries() *halogen.Resource[delivery, user] {
	return panels.NewResource[delivery]().
		Policy(policy[delivery]()).
		RecordTitleAttribute(func(d *delivery) *string { return &d.Title }).
		Form(func(d *delivery) *form.Form {
			return form.New(form.NewTextInput(&d.Title).Required(), receipt().Field(&d.Receipt))
		}).
		Infolist(func(d *delivery) *entries.Infolist { return entries.New(receipt().Entry(&d.Receipt)) }).
		Table(func(d *delivery) *table.Table {
			return table.New(table.NewTextColumn(&d.Title), receipt().Column()).Filters(receipt().Filter[user]())
		}).
		RecordActions(action.NewRecordAction(handOver{}), action.NewReplicateAction(), action.NewDeleteAction()).
		API(func(*delivery) *api.Access { return api.NewReadAccess().Create().Update() }).
		AfterCreate(failIfDoomed).
		AfterSave(failIfDoomed)
}

func failIfDoomed(_ context.Context, d *delivery) error {
	if d.Title == doomed {
		return web.Errorf(http.StatusConflict, "The save fails late.")
	}
	return nil
}

func parcels() *halogen.Resource[parcel, user] {
	signed := func() *signature.Signature[parcel] { return signature.New[parcel]("receipt") }

	return panels.NewResource[parcel]().
		Policy(policy[parcel]()).
		SoftDeletes(func(p *parcel) **time.Time { return &p.DeletedAt }).
		Form(func(p *parcel) *form.Form {
			return form.New(form.NewTextInput(&p.Title).Required(), signed().Field(&p.Receipt))
		}).
		Table(func(p *parcel) *table.Table {
			return table.New(table.NewTextColumn(&p.Title), signed().Column()).Filters(signed().Filter[user]())
		}).
		RecordActions(action.NewDeleteAction())
}

func crates() *halogen.Resource[crate, user] {
	signed := func() *signature.Signature[crate] { return signature.New[crate]("receipt") }

	return panels.NewResource[crate]().
		Policy(policy[crate]()).
		Form(func(c *crate) *form.Form {
			return form.New(form.NewTextInput(&c.Title).Required(), signed().Field(&c.Receipt))
		}).
		Table(func(c *crate) *table.Table {
			return table.New(table.NewTextColumn(&c.Title), signed().Column()).Filters(signed().Filter[user]())
		}).
		RecordActions(action.NewDeleteAction())
}

func plugin() *signature.Plugin[user] {
	return signature.NewPlugin[user]().Disk("local").Owner[delivery]().Owner[parcel]().Owner[crate]()
}

func panel() *halogen.Panel[user] {
	return halogen.NewPanel("admin", everyone).
		Renderer(react.New()).
		Timezone("Asia/Ho_Chi_Minh").
		Impersonation().
		ActivityLog(activitylog.New[user]("activity_log")).
		AccessTokens(ai.NewAccessTokens("halogen_access_tokens")).
		API(api.New()).
		Plugins(plugin()).
		Resources(deliveries(), parcels(), crates())
}

// morphs is how the table of the signatures keeps its records' keys.
type morphs func(table *schema.Blueprint, name string)

// signatures makes the README's table.
func signatures(ctx context.Context, morphs morphs) error {
	return schema.Create(ctx, "halogen_signatures", func(table *schema.Blueprint) {
		table.ID()
		morphs(table, "record")
		table.String("name")
		table.String("signer")
		table.String("method")
		table.Text("statement").Nullable()
		table.String("disk")
		table.String("path")
		table.String("collected_by").Nullable()
		table.Timestamp("signed_at")
		table.Unique("record_type", "record_id", "name")
	})
}

func createTables(ctx context.Context) error {
	return cmp.Or(
		schema.Create(ctx, "users", func(table *schema.Blueprint) {
			table.ID()
			table.String("name")
		}),
		schema.Create(ctx, "deliveries", func(table *schema.Blueprint) {
			table.ID()
			table.String("title")
		}),
		schema.Create(ctx, "parcels", func(table *schema.Blueprint) {
			table.UUID("id").Primary()
			table.String("title")
			table.Timestamp("deleted_at").Nullable()
		}),
		schema.Create(ctx, "crates", func(table *schema.Blueprint) {
			table.ULID("id").Primary()
			table.String("title")
		}),
		signatures(ctx, (*schema.Blueprint).Morphs),
		createHalogenTables(ctx),
	)
}

func createHalogenTables(ctx context.Context) error {
	return cmp.Or(
		schema.Create(ctx, "activity_log", func(table *schema.Blueprint) {
			table.ULID("id").Primary()
			table.ForeignID("user_id").Nullable()
			table.String("panel")
			table.String("resource").Nullable()
			table.String("record_key").Nullable()
			table.Text("record_title").Nullable()
			table.String("event")
			table.String("batch").Nullable()
			table.String("tenant").Nullable()
			table.JSON("origin").Nullable()
			table.JSON("changes")
			table.ULID("restored_from").Nullable()
			table.Timestamp("created_at")
		}),
		schema.Create(ctx, "halogen_access_tokens", func(table *schema.Blueprint) {
			table.ULID("id").Primary()
			table.ForeignID("user_id")
			table.String("panel")
			table.String("name")
			table.String("token_hash").Length(64)
			table.JSON("scopes")
			table.Timestamp("expires_at")
			table.Timestamp("last_used_at").Nullable()
			table.Timestamp("revoked_at").Nullable()
			table.Timestamp("created_at")
		}),
	)
}

var database = laraveltest.Env(map[string]string{"DATABASE_URL": cmp.Or(os.Getenv("DATABASE_URL"), "sqlite::memory:")})

func newApp(t *testing.T, panel *halogen.Panel[user], with ...laraveltest.Option) *laraveltest.Client {
	t.Helper()
	client := laraveltest.New(t, laravel.Options{
		Drivers:    []db.Driver{sqlite.Driver, postgres.Driver, mysql.Driver},
		Packages:   []laravel.Package{panel},
		Migrations: []db.Migration{{Name: "2027_01_01_000001_create_tables", Run: createTables}},
	}, append([]laraveltest.Option{database, laraveltest.RefreshDatabase, laraveltest.FakeDisk("local")}, with...)...)
	for _, member := range []user{ada, bao, dan} {
		if err := model.Create(client.Context(), &member); err != nil {
			t.Fatal(err)
		}
	}

	return client
}

// keyedApp keeps another kind of key in the table of the signatures. A test
// program migrates a server's database once, so the test swaps the table.
// MySQL and MariaDB commit the test's transaction as they do, so the test is
// skipped there.
func keyedApp(t *testing.T, morphs morphs) *laraveltest.Client {
	t.Helper()
	client := newApp(t, panel())
	if dialect := db.From(client.Context()).Dialect(); dialect == db.MySQL || dialect == db.MariaDB {
		t.Skip("the database commits as it changes a table")
	}
	if err := cmp.Or(schema.Drop(client.Context(), "halogen_signatures"), signatures(client.Context(), morphs)); err != nil {
		t.Fatal(err)
	}

	return client
}

func deliveriesApp(t *testing.T) *laraveltest.Client {
	t.Helper()

	return newApp(t, panel())
}

// browser returns a browser of its own that sends its requests as u, once a
// page has started its session, which the uploads belong to.
func browser(client *laraveltest.Client, u *user) *webtest.Client {
	b := client.Client.NewBrowser().WithContext(func(ctx context.Context) context.Context { return auth.WithUser(ctx, u) })
	b.Get("/admin/deliveries").AssertOK()

	return b
}

// writer returns b as it sends a form's JSON, which a failed write answers
// with its errors.
func writer(b *webtest.Client) *webtest.Client {
	return b.WithHeader("Accept", "application/json").WithoutRedirects()
}

const onDeliveries = "resource=deliveries"

func upload(b *webtest.Client, target string, file webtest.File) *webtest.Response {
	return b.WithHeader("Accept", "application/json").Upload("/admin/uploads?"+target+"&field=receipt", nil, file)
}

// signedBy is what the element sends of an accepted signature, whose
// picture b uploads for target.
func signedBy(b *webtest.Client, target, signer string) map[string]any {
	token := upload(b, target, webtest.FakeImage("file", "signature.png", 40, 20)).AssertOK().JSON[map[string]string]()["token"]

	return map[string]any{"signer": signer, "method": "drawn", "upload": token}
}

func create(b *webtest.Client, title string, receipt any) *webtest.Response {
	return writer(b).PostJSON("/admin/deliveries", map[string]any{"title": title, "receipt": receipt})
}

func update(b *webtest.Client, d delivery, title string, receipt any) *webtest.Response {
	return writer(b).WithHeader("If-Match", "*").PatchJSON(pathOf(d), map[string]any{"title": title, "receipt": receipt})
}

func pathOf(d delivery) string { return "/admin/deliveries/" + strconv.FormatInt(d.ID, 10) }

func latestDelivery(t *testing.T, client *laraveltest.Client) delivery {
	t.Helper()
	found, err := model.Query[delivery]().OrderByDesc("id").First(client.Context())
	if err != nil {
		t.Fatal(err)
	}

	return found
}

func signedDelivery(t *testing.T, client *laraveltest.Client, title string) delivery {
	t.Helper()
	b := browser(client, &ada)
	create(b, title, signedBy(b, onDeliveries, "Nguyễn Thị Ánh")).AssertFound()

	return latestDelivery(t, client)
}

func unsignedDelivery(t *testing.T, client *laraveltest.Client, title string) delivery {
	t.Helper()
	d := delivery{Title: title}
	if err := model.Create(client.Context(), &d); err != nil {
		t.Fatal(err)
	}

	return d
}

// signerOf returns the name on d's receipt, or "" where nobody signed.
func signerOf(t *testing.T, client *laraveltest.Client, d delivery) string {
	t.Helper()
	signed, err := receipt().Find(client.Context(), &d)
	if err != nil {
		t.Fatal(err)
	}
	if signed == nil {
		return ""
	}

	return signed.Signer
}

// pictures returns the paths of the signatures' files.
func pictures(t *testing.T, client *laraveltest.Client) []string {
	t.Helper()
	var found []string
	for path, err := range storage.Use("local").AllFiles(client.Context(), "") {
		if err != nil {
			t.Fatal(err)
		}
		if strings.HasPrefix(path, "signatures/") {
			found = append(found, path)
		}
	}

	return found
}

func targetOf(d delivery, action string) string {
	return url.Values{"resource": {"deliveries"}, "record": {strconv.FormatInt(d.ID, 10)}, "action": {action}}.Encode()
}
