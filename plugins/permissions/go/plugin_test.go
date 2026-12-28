package permissions_test

import (
	"cmp"
	"context"
	"os"
	"strconv"
	"strings"
	"sync"
	"testing"

	spatie "github.com/spatie/laravel-permission-go"
	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/db/mysql"
	"go.laravel.com/db/postgres"
	"go.laravel.com/db/sqlite"
	"go.laravel.com/lang"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	"go.laravel.com/schema"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/ability"
	"halogenhq.dev/halogen/activitylog"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/table"

	permissions "github.com/halogenhq/halogen-permissions/go"
)

type user struct {
	ID   int64  `json:"id"`
	Name string `json:"name"`
}

func (u user) AuthIdentifier() string  { return strconv.FormatInt(u.ID, 10) }
func (user) AuthPassword() string      { return "" }
func (user) AuthRememberToken() string { return "" }

func (user) Tenants(ctx context.Context) ([]publication, error) {
	return model.Query[publication]().OrderBy("id").Get(ctx)
}

func (user) CanAccessTenant(context.Context, *publication) (bool, error) { return true, nil }

// A publication of the magazine, whose staff keep their roles apart from
// another's.
type publication struct {
	ID   int64  `json:"id"`
	Slug string `json:"slug"`
	Name string `json:"name"`
}

func (publication) RouteKeyName() string { return "slug" }

func (p publication) TenantName() string { return p.Name }

// A post, which its author alone edits, and nobody deletes once it is
// published, whatever a role grants.
type post struct {
	ID        int64  `json:"id"`
	Title     string `json:"title"`
	UserID    int64  `json:"user_id"`
	Published bool   `json:"published" db:",default"`
}

// Ada is the super admin, Bao the editor, who manages the users and the
// roles, Cam a writer, and Dan has no role.
var ada, bao, cam, dan = user{ID: 1, Name: "Ada"}, user{ID: 2, Name: "Bao"}, user{ID: 3, Name: "Cam"}, user{ID: 4, Name: "Dan"}

var panels = halogen.For[user]()

func everyone() auth.Ability[user] {
	return func(context.Context, *user) error { return nil }
}

func everyoneOn[M any](*M) auth.Ability[user] { return everyone() }

func authorOf(p *post) auth.Ability[user] {
	return func(_ context.Context, u *user) error { return auth.Allow(p.UserID == u.ID) }
}

func draft(p *post) auth.Ability[user] {
	return func(context.Context, *user) error { return auth.Allow(!p.Published) }
}

func usersResource() *halogen.Resource[user, user] {
	return panels.NewResource[user]().
		WithoutTenantScope().
		Policy(halogen.Policy[user, user]{
			ViewAny: everyone,
			View:    everyoneOn[user],
			Create:  everyone,
			Update:  everyoneOn[user],
			Delete:  everyoneOn[user],
		}).
		Form(func(u *user) *form.Form { return form.New(form.NewTextInput(&u.Name).Required()) }).
		Table(func(u *user) *table.Table { return table.New(table.NewTextColumn(&u.Name)) })
}

func postsResource() *halogen.Resource[post, user] {
	return panels.NewResource[post]().
		WithoutTenantScope().
		Policy(halogen.Policy[post, user]{
			Owner:   "PostPolicy",
			ViewAny: everyone,
			View:    everyoneOn[post],
			Create:  everyone,
			Update:  authorOf,
			Delete:  draft,
			Export:  everyone,
		}).
		Form(func(p *post) *form.Form {
			return form.New(form.NewTextInput(&p.Title).Required(), form.NewHidden(&p.UserID).FillOnCreateFunc(func(ctx context.Context) (int64, error) {
				return auth.User[user](ctx).ID, nil
			}))
		}).
		Table(func(p *post) *table.Table { return table.New(table.NewTextColumn(&p.Title)) })
}

func panelOf(id string, plugin *permissions.Plugin[user]) *halogen.Panel[user] {
	return halogen.NewPanel(id, everyone).Renderer(react.New()).
		ActivityLog(activityLog).
		Plugins(plugin).
		Resources(usersResource(), postsResource())
}

func panel() *halogen.Panel[user] {
	return panelOf("admin", permissions.New[user]())
}

// enterNewsroom lets every member into a publication's newsroom by a named
// rule, which the panel checks before it knows the publication.
var enterNewsroom = ability.New("NewsroomPolicy", "enter", func(context.Context, *user) error { return nil })

// Each publication's staff under /admin/{publication}.
func panelWithTenants() *halogen.Panel[user] {
	return halogen.NewPanel("admin", enterNewsroom).Renderer(react.New()).
		ActivityLog(activityLog).
		Plugins(permissions.New[user]()).
		Resources(usersResource(), postsResource()).
		Tenant[publication]()
}

var activityLog = activitylog.New[user]("activity_log")

var migrations = []db.Migration{
	{Name: "0001_01_01_000000_create_users_table", Run: func(ctx context.Context) error {
		return schema.Create(ctx, "users", func(table *schema.Blueprint) {
			table.ID()
			table.String("name")
		})
	}},
	{Name: "0001_01_01_000001_create_posts_table", Run: func(ctx context.Context) error {
		return schema.Create(ctx, "posts", func(table *schema.Blueprint) {
			table.ID()
			table.String("title")
			table.ForeignID("user_id")
			table.Boolean("published").Default(false)
		})
	}},
	{Name: "0001_01_01_000002_create_publications_table", Run: func(ctx context.Context) error {
		return schema.Create(ctx, "publications", func(table *schema.Blueprint) {
			table.ID()
			table.String("slug").Unique()
			table.String("name")
		})
	}},
	{Name: "0001_01_01_000003_create_activity_log_table", Run: func(ctx context.Context) error {
		return schema.Create(ctx, "activity_log", func(table *schema.Blueprint) {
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
		})
	}},
}

// newApp returns an application of panels on SQLite, or on the database that
// DATABASE_URL names, with the users, the posts and the roles of the seed.
func newApp(t *testing.T, panels ...*halogen.Panel[user]) *laraveltest.Client {
	t.Helper()
	return newAppWith(t, laravel.Options{}, panels...)
}

func newAppWith(t *testing.T, options laravel.Options, panels ...*halogen.Panel[user]) *laraveltest.Client {
	t.Helper()
	options.Drivers = []db.Driver{sqlite.Driver, postgres.Driver, mysql.Driver}
	options.Migrations = migrations
	for _, panel := range panels {
		options.Packages = append(options.Packages, panel)
	}
	client := laraveltest.New(t, options,
		laraveltest.Env(map[string]string{
			"DATABASE_URL":     cmp.Or(os.Getenv("DATABASE_URL"), "sqlite::memory:"),
			"PERMISSION_TEAMS": "true",
		}),
		laraveltest.RefreshDatabase,
	)
	ctx := client.Context()
	for _, held := range []*user{&ada, &bao, &cam, &dan} {
		if err := model.Create(ctx, new(*held)); err != nil {
			t.Fatal(err)
		}
	}

	return client
}

// seed gives the panel whose ID is guard its roles: the super-admin role to
// Ada, an editor's to Bao and a writer's to Cam.
func seed(t *testing.T, ctx context.Context, guard string) {
	t.Helper()
	superAdmin, err := spatie.From(ctx).CreateGlobalRole(ctx, "super-admin", guard)
	if err != nil {
		t.Fatal(err)
	}
	give(t, ctx, guard, ada, superAdmin)
	give(t, ctx, guard, bao, role(t, ctx, guard, "editor",
		"UserPolicy::view_any", "UserPolicy::view", "UserPolicy::update",
		"RolePolicy::view_any", "RolePolicy::view", "RolePolicy::create", "RolePolicy::update", "RolePolicy::delete",
		"PostPolicy::view_any", "PostPolicy::view", "PostPolicy::update"))
	give(t, ctx, guard, cam, role(t, ctx, guard, "writer", "PostPolicy::view_any", "PostPolicy::view", "PostPolicy::update", "PostPolicy::export"))
}

// role creates the role name of the panel whose ID is guard, in the team of
// ctx, granting abilities.
func role(t *testing.T, ctx context.Context, guard, name string, abilities ...string) spatie.Role {
	t.Helper()
	registrar := spatie.From(ctx)
	created, err := registrar.CreateRole(ctx, name, guard)
	if err != nil {
		t.Fatal(err)
	}
	grant(t, ctx, guard, created, abilities...)

	return created
}

func grant(t *testing.T, ctx context.Context, guard string, role spatie.Role, abilities ...string) {
	t.Helper()
	registrar := spatie.From(ctx)
	refs := make([]spatie.Ref, len(abilities))
	for i, name := range abilities {
		if _, err := registrar.FindOrCreatePermission(ctx, name, guard); err != nil {
			t.Fatal(err)
		}
		refs[i] = spatie.Name(name)
	}
	if err := registrar.GivePermissionToRole(ctx, spatie.ID(role.ID), guard, refs...); err != nil {
		t.Fatal(err)
	}
}

func holder(t *testing.T, ctx context.Context, guard string, u user) *spatie.User[spatie.Role, spatie.Permission] {
	t.Helper()
	held, err := spatie.From(ctx).User(spatie.Subject{Type: model.MorphName[user](), ID: u.AuthIdentifier(), Guard: guard})
	if err != nil {
		t.Fatal(err)
	}

	return held
}

func give(t *testing.T, ctx context.Context, guard string, u user, roles ...spatie.Role) {
	t.Helper()
	refs := make([]spatie.Ref, len(roles))
	for i, role := range roles {
		refs[i] = spatie.ID(role.ID)
	}
	if err := holder(t, ctx, guard, u).AssignRole(ctx, refs...); err != nil {
		t.Fatal(err)
	}
}

func rolesOf(t *testing.T, ctx context.Context, guard string, u user) []string {
	t.Helper()
	names, err := holder(t, ctx, guard, u).RoleNames(ctx)
	if err != nil {
		t.Fatal(err)
	}

	return names
}

func key(id int64) string { return strconv.FormatInt(id, 10) }

func TestThePluginConforms(t *testing.T) {
	halogentest.AssertPluginConforms(t, panel(), "permissions", os.DirFS("."))
	halogentest.AssertPluginConforms(t, panelOf("admin", permissions.New[user]().SuperAdmin("root").NavigationGroup("Staff")), "permissions", os.DirFS("."))
	halogentest.AssertPluginConforms(t, panelOf("admin", permissions.New[user]().Cluster(halogen.NewCluster("Staff"))), "permissions", os.DirFS("."))
	checked := halogen.NewPanel("admin", func() auth.Ability[permissions.CheckUser] {
		return func(context.Context, *permissions.CheckUser) error { return nil }
	}).Renderer(react.New()).Plugins(permissions.New[permissions.CheckUser]())
	halogentest.AssertPluginConforms(t, checked, "permissions", os.DirFS("."))
}

func TestTheBootFailsWithWildcardsOn(t *testing.T) {
	t.Setenv("PERMISSION_WILDCARD", "true")
	_, err := laravel.New(laravel.Options{Packages: []laravel.Package{panel()}})
	if err == nil || !strings.Contains(err.Error(), "wildcard permissions are on") {
		t.Errorf("the boot says %v", err)
	}
}

func TestTheBootFailsInAPanelWithTenantsWithoutSpatiesTeams(t *testing.T) {
	_, err := laravel.New(laravel.Options{Packages: []laravel.Package{panelWithTenants()}})
	if err == nil || !strings.Contains(err.Error(), "Spatie's teams are off") {
		t.Errorf("the boot says %v", err)
	}
}

func TestTheBootRefusesASuperAdminRoleWithoutAName(t *testing.T) {
	_, err := laravel.New(laravel.Options{Packages: []laravel.Package{panelOf("admin", permissions.New[user]().SuperAdmin(" "))}})
	if err == nil || !strings.Contains(err.Error(), "its SuperAdmin names no role") {
		t.Errorf("the boot says %v", err)
	}
}

func TestSpatiesTablesNameTheirIndexesWithinMySQLsLimit(t *testing.T) {
	ctx := newApp(t, panel()).Context()
	for _, table := range []string{"permissions", "roles", "role_has_permissions", "model_has_roles", "model_has_permissions"} {
		indexes, err := schema.Indexes(ctx, table)
		if err != nil {
			t.Fatal(err)
		}
		for _, index := range indexes {
			if len(index.Name) > 64 {
				t.Errorf("the %s table's index %s is longer than MySQL's 64 characters", table, index.Name)
			}
		}
	}
}

// queries counts the queries that read the roles' grants.
// queries keeps the reads of Spatie's tables.
type queries struct {
	mu  sync.Mutex
	sql []string
}

func (q *queries) listen(_ context.Context, query db.ExecutedQuery) {
	if strings.Contains(query.SQL, "roles") || strings.Contains(query.SQL, "permissions") {
		q.mu.Lock()
		q.sql = append(q.sql, query.SQL)
		q.mu.Unlock()
	}
}

func (q *queries) take() []string {
	q.mu.Lock()
	defer q.mu.Unlock()
	taken := q.sql
	q.sql = nil

	return taken
}

func TestThePluginBringsItsVietnamese(t *testing.T) {
	ctx := lang.WithLocale(newApp(t, panel()).Context(), "vi")
	if label := lang.Get(ctx, "roles"); label != "vai trò" {
		t.Errorf("the label is %q", label)
	}
}
