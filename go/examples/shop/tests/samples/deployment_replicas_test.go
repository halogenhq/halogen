package samples

import (
	"context"
	"path/filepath"
	"testing"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/db"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	"go.laravel.com/web"

	"halogenhq.dev/halogen"

	shop "shop/admin"
	"shop/bootstrap"
	"shop/docs/test-and-deploy/deployment/admin"
	"shop/models"
)

// Shop with panel, whose reads go to a copy of its seeded database that gets no later write.
func onALaggingReplica(t *testing.T, panel *halogen.Panel[models.User]) *laraveltest.Client {
	t.Helper()
	directory := t.TempDir()
	replica := filepath.Join(directory, "replica.sqlite")
	env := map[string]string{"APP_ENV": "testing", "DATABASE_URL": "sqlite:" + filepath.Join(directory, "primary.sqlite")}
	primary := laraveltest.New(t, bootstrap.Options(), laraveltest.Env(env))
	primary.Command("migrate --seed").AssertSuccessful()
	if _, err := db.From(primary.Context()).Exec(primary.Context(), "vacuum into ?", replica); err != nil {
		t.Fatal(err)
	}
	env["DB_READ_HOSTS"] = "sqlite://" + replica
	options := bootstrap.Options()
	options.Packages = []laravel.Package{panel}

	return laraveltest.New(t, options, laraveltest.Env(env)).FreezeSecond()
}

func TestASaveShowsToItsSessionWhileTheReplicaLags(t *testing.T) {
	for name, test := range map[string]struct {
		panel  *halogen.Panel[models.User]
		window time.Duration
	}{
		"the framework's window": {shop.Panel(), 2 * time.Second},
		"a longer one":           {admin.PanelOnSlowReplicas().DatabaseNotifications(shop.Notifications).Resources(shop.Customers()), 10 * time.Second},
	} {
		t.Run(name, func(t *testing.T) {
			client := onALaggingReplica(t, test.panel)
			user, err := model.Query[models.User]().First(client.Context())
			if err != nil {
				t.Fatal(err)
			}
			const edit = "/admin/customers/1/edit"
			team := client.ActingAs(&user)
			before := team.Get(edit).AssertOK()
			name, version := before.Prop[string]("record.name"), before.Prop[string]("record.$version")
			team.From(edit).WithHeader("If-Match", version).PatchJSON("/admin/customers/1", map[string]string{
				"name": "Ada Lovelace", "email": "ada@example.com", "country": "GB",
			}).AssertRedirect(edit)

			client.Travel(test.window - time.Millisecond)
			after := team.Get(edit).AssertOK().AssertProp("record.name", "Ada Lovelace")
			if after.Prop[string]("record.$version") == version {
				t.Error("the page holds the version of before the save")
			}
			client.NewBrowser().ActingAs(&user).Get(edit).AssertOK().AssertProp("record.name", name)

			client.Travel(time.Millisecond)
			team.Get(edit).AssertOK().AssertProp("record.name", name).AssertProp("record.$version", version)
		})
	}
}

// The panel's own window keeps its mark in the session, which a reload doesn't save and may lose.
func TestAReloadThatWritesTheDatabasePassesALongerWindow(t *testing.T) {
	panel := admin.PanelOnSlowReplicas().DatabaseNotifications(shop.Notifications).Resources(shop.Customers()).Middleware(web.MiddlewareFunc(func(r *web.Request, next web.Next) *web.Response {
		if err := touch(r); err != nil {
			return web.Fail(err)
		}

		return next(r)
	}))
	c := client(t, panel)
	user, err := model.Query[models.User]().First(c.Context())
	if err != nil {
		t.Fatal(err)
	}
	c.ActingAs(&user).Get("/admin/customers").AssertOK().ReloadOnly("records").AssertOK()
}

func touch(ctx context.Context) error {
	_, err := db.Table("customers").WhereEq("id", 1).Update(ctx, db.Values{"phone": "+44 20 7946 0000"})

	return err
}
