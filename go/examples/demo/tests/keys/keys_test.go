// Package keys tests a publisher whose editors, imprints and collections have
// UUID keys and no updated_at, which nothing of The Forge has, with its cache,
// its workflows and its batches in the database, whose string columns hold 255
// characters.
package keys

import (
	"cmp"
	"context"
	"os"
	"strings"
	"testing"
	"time"
	"uuid"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/cache"
	"go.laravel.com/config"
	"go.laravel.com/db"
	"go.laravel.com/db/mysql"
	"go.laravel.com/db/postgres"
	"go.laravel.com/db/sqlite"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	"go.laravel.com/notificationtest"
	"go.laravel.com/queue"
	dbschema "go.laravel.com/schema"
	"go.laravel.com/workflow"
	"go.laravel.com/workflowtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/databasenotifications"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/imports"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

type Editor struct {
	model.Model

	ID            uuid.UUID `json:"id"`
	Name          string    `json:"name"`
	Email         string    `json:"email"`
	Password      string    `json:"-"`
	RememberToken *string   `json:"-"`
	IsActive      bool      `json:"is_active"`
}

func (e Editor) AuthIdentifier() string { return e.ID.String() }

func (e Editor) AuthPassword() string { return e.Password }

func (e Editor) AuthRememberToken() string {
	if e.RememberToken == nil {
		return ""
	}

	return *e.RememberToken
}

func (e *Editor) Tenants(ctx context.Context) ([]Imprint, error) {
	return model.Query[Imprint]().Get(ctx)
}

func (e *Editor) CanAccessTenant(context.Context, *Imprint) (bool, error) { return true, nil }

type Imprint struct {
	model.Model

	ID   uuid.UUID `json:"id"`
	Name string    `json:"name"`
}

func (i Imprint) TenantName() string { return i.Name }

type Collection struct {
	model.Model

	ID    uuid.UUID `json:"id"`
	Title string    `json:"title"`

	Books  []Book  `json:"books,omitzero" model:"has_many"`
	Genres []Genre `json:"genres,omitzero" model:"belongs_to_many"`
}

type Genre struct {
	model.Model

	ID   uuid.UUID `json:"id"`
	Name string    `json:"name"`
}

type Book struct {
	model.Model

	ID           uuid.UUID `json:"id"`
	CollectionID uuid.UUID `json:"collection_id"`
	Title        string    `json:"title"`
}

var migrations = []db.Migration{
	{Name: "0001_01_01_000000_create_catalog_tables", Run: createCatalogTables},
	{Name: "0001_01_01_000001_create_cache_table", Run: cache.CreateTables},
	{Name: "0001_01_01_000002_create_jobs_table", Run: queue.CreateTables},
	{Name: "0001_01_01_000003_create_workflow_tables", Run: workflow.CreateTables},
	{Name: "0001_01_01_000004_create_imported_rows_table", Run: createImportedRowsTable},
	{Name: "0001_01_01_000005_create_notifications_table", Run: createNotificationsTable},
}

func createCatalogTables(ctx context.Context) error {
	return cmp.Or(
		dbschema.Create(ctx, "editors", func(table *dbschema.Blueprint) {
			table.UUID("id").Primary()
			table.String("name")
			table.String("email").Unique()
			table.String("password")
			table.RememberToken()
			table.Boolean("is_active")
		}),
		dbschema.Create(ctx, "imprints", func(table *dbschema.Blueprint) {
			table.UUID("id").Primary()
			table.String("name")
		}),
		dbschema.Create(ctx, "collections", func(table *dbschema.Blueprint) {
			table.UUID("id").Primary()
			table.String("title")
		}),
		dbschema.Create(ctx, "books", func(table *dbschema.Blueprint) {
			table.UUID("id").Primary()
			table.ForeignUUID("collection_id").Constrained()
			table.String("title")
		}),
		dbschema.Create(ctx, "genres", func(table *dbschema.Blueprint) {
			table.UUID("id").Primary()
			table.String("name")
		}),
		dbschema.Create(ctx, "collection_genre", func(table *dbschema.Blueprint) {
			table.ForeignUUID("collection_id").Constrained()
			table.ForeignUUID("genre_id").Constrained()
			table.Primary("collection_id", "genre_id")
		}),
	)
}

func createImportedRowsTable(ctx context.Context) error {
	return dbschema.Create(ctx, "imported_rows", func(table *dbschema.Blueprint) {
		table.String("import_id").Length(26)
		table.BigInteger("line")

		table.Primary("import_id", "line")
	})
}

// The bell of each page counts the editor's unread notifications in it.
func createNotificationsTable(ctx context.Context) error {
	return dbschema.Create(ctx, "notifications", func(table *dbschema.Blueprint) {
		table.ULID("id").Primary()
		table.ForeignUUID("user_id").References("editors").CascadeOnDelete()
		table.JSON("data")
		table.Timestamp("read_at").Nullable()
		table.Timestamp("created_at")
	})
}

func anyEditor(context.Context, *Editor) error { return nil }

func activeEditor(_ context.Context, editor *Editor) error {
	if !editor.IsActive {
		return auth.Deny("The editor is away.")
	}

	return nil
}

func policy[M any]() halogen.Policy[M, Editor] {
	active := func() auth.Ability[Editor] { return activeEditor }
	activeOn := func(*M) auth.Ability[Editor] { return activeEditor }

	return halogen.Policy[M, Editor]{
		ViewAny: func() auth.Ability[Editor] { return anyEditor }, Create: active, Update: activeOn, Delete: activeOn,
	}
}

var panels = halogen.For[Editor]()

func panel() *halogen.Panel[Editor] {
	manager := panels.NewRelationManager(func(c *Collection) *[]Book { return &c.Books }).
		Form(func(b *Book) *form.Form { return form.New(form.NewTextInput(&b.Title).Required()) }).
		Table(func(b *Book) *table.Table { return table.New(table.NewTextColumn(&b.Title)) }).
		Import(func(b *Book) *imports.Importer { return imports.New(imports.NewColumn(&b.Title).RequiredMapping()) })
	collections := panels.NewResource[Collection]().WithoutTenantScope().Policy(policy[Collection]()).
		Form(func(c *Collection) *form.Form {
			return form.New(form.NewTextInput(&c.Title).Required(), form.NewBelongsToManySelect(&c.Genres, func(g *Genre) *string { return &g.Name }))
		}).
		Table(func(c *Collection) *table.Table { return table.New(table.NewTextColumn(&c.Title)) }).
		RelationManagers(manager)
	genres := panels.NewResource[Genre]().WithoutTenantScope().Policy(policy[Genre]()).
		Form(func(g *Genre) *form.Form { return form.New(form.NewTextInput(&g.Name).Required()) }).
		Table(func(g *Genre) *table.Table { return table.New(table.NewTextColumn(&g.Name)) })
	books := panels.NewResource[Book]().WithoutCreatePage().WithoutTenantScope().Policy(policy[Book]()).
		Table(func(b *Book) *table.Table { return table.New(table.NewTextColumn(&b.Title)) })

	return halogen.NewPanel("admin", func() auth.Ability[Editor] { return anyEditor }).
		Renderer(react.New()).
		Tenant[Imprint]().
		DatabaseNotifications(databasenotifications.New("notifications")).
		Resources(collections, genres, books)
}

type publisher struct {
	*laraveltest.Client
	editor     Editor
	collection Collection
	genres     []Genre
	manager    string
	edit       string
}

func newPublisher(t *testing.T) publisher {
	t.Helper()
	env := map[string]string{
		"APP_URL": "http://localhost", "CACHE_STORE": "database", "QUEUE_CONNECTION": "sync", "WORKFLOW_STORE": "database",
	}
	if os.Getenv("DATABASE_URL") == "" {
		env["DATABASE_URL"] = "sqlite::memory:"
	}
	client := laraveltest.New(t, laravel.Options{
		Middleware: func(m *laravel.Middleware, _ *config.Config) { m.Web.Append(auth.Session[Editor]{}) },
		Drivers:    []db.Driver{postgres.Driver, mysql.Driver, sqlite.Driver},
		Migrations: migrations,
		Packages:   []laravel.Package{panel()},
	}, laraveltest.Env(env), laraveltest.RefreshDatabase, laraveltest.FakeDisk("local"))

	ctx := client.Context()
	editor := Editor{Name: "Lan Pham", Email: "lan.pham@example.com", Password: "unused", IsActive: true}
	imprint, collection := Imprint{Name: "Red River"}, Collection{Title: "Deltas"}
	genres := []Genre{{Name: "Rivers"}, {Name: "Travel"}}
	err := cmp.Or(model.Create(ctx, &editor), model.Create(ctx, &imprint), model.Create(ctx, &collection),
		model.Create(ctx, &genres[0]), model.Create(ctx, &genres[1]))
	if err != nil {
		t.Fatal(err)
	}
	record := "/admin/" + imprint.ID.String() + "/collections/" + collection.ID.String()

	return publisher{
		Client: client, editor: editor, collection: collection, genres: genres,
		manager: record + "/relations/books", edit: record + "/edit",
	}
}

func (p publisher) importSheet() {
	browser := p.ActingAs(&p.editor).From(p.edit)
	halogentest.Import(browser.Client, p.manager, "books.csv", []byte("Title\r\nThe Mekong in Flood\r\n"), nil).AssertRedirect(p.edit)
}

func (p publisher) assertImported(t *testing.T) {
	t.Helper()
	books, err := model.Query[Book]().Get(p.Context())
	if err != nil || len(books) != 1 || books[0].Title != "The Mekong in Flood" {
		t.Errorf("the collection holds %+v: %v", books, err)
	}
}

func TestAManagersImportRunsUnderUUIDKeys(t *testing.T) {
	p := newPublisher(t)
	notificationtest.New(p)

	p.importSheet()

	runs, err := workflow.Runs(p.Context(), workflow.Filter{Limit: 10})
	if err != nil || len(runs) != 1 || runs[0].Status != workflow.Completed {
		t.Errorf("the import left the runs %+v: %v", runs, err)
	}
	p.assertImported(t)
}

// The import stops while its editor is away, and goes on from its notification once they are back.
func TestAManagersImportIsTriedAgainUnderUUIDKeys(t *testing.T) {
	p := newPublisher(t)
	ctx := p.Context()
	workflows, notifications := workflowtest.New(p), notificationtest.New(p)
	p.importSheet()
	// A batch that the queue doesn't keep, so the run writes the rows itself once its callback is late.
	run := halogentest.RunImportWorkflow(t, p, workflows, "collections", workflowtest.WithStep("dispatch batch 0", queue.BatchID("01KCB4Q4ZQ0000000000000000")))
	setActive := func(active bool) {
		p.editor.IsActive = active
		if err := model.Save(ctx, &p.editor); err != nil {
			t.Fatal(err)
		}
	}
	setActive(false)
	p.Travel(11 * time.Minute)
	run.Advance().AssertFailed()
	setActive(true)

	var retry string
	halogentest.AssertDatabaseNotificationSent[*halogen.Notification](t, notifications, &p.editor, func(n schema.Notification) bool {
		for _, action := range n.Actions {
			if action.RunURL != nil {
				retry = *action.RunURL
				return true
			}
		}
		return false
	})
	p.ActingAs(&p.editor).From(p.edit).PostJSON(retry, map[string]any{}).AssertRedirect(p.edit).AssertFlash("toasts.0.title", "Import resumed")
	run.Advance().AssertCompleted()
	p.assertImported(t)
}

// A collection has no updated_at, so its version is a hash of its edit
// record, whose genres a save that changes them alone moves: a save from the
// version before it writes nothing.
func TestASaveOfTheGenresAloneMovesTheHashThatVersionsACollection(t *testing.T) {
	p := newPublisher(t)
	browser := p.ActingAs(&p.editor).WithoutRedirects()
	record := strings.TrimSuffix(p.edit, "/edit")
	version := browser.Get(p.edit).AssertOK().Prop[any]("record.version")
	save := func(genre Genre) map[string]any {
		return map[string]any{"title": "Deltas", "genres": []string{genre.ID.String()}, "version": version}
	}
	rivers, travel := p.genres[0], p.genres[1]

	browser.From(p.edit).PatchJSON(record, save(rivers)).AssertRedirect(p.edit)
	p.ActingAs(&p.editor).From(p.edit).PatchJSON(record, save(travel)).
		AssertFlash("conflict.theirs.genres", []any{rivers.ID.String()})
	collection := p.collection
	if err := model.Load(p.Context(), &collection, "genres"); err != nil {
		t.Fatal(err)
	}
	if len(collection.Genres) != 1 || collection.Genres[0].Name != "Rivers" {
		t.Errorf("the collection has the genres %+v", collection.Genres)
	}
}
