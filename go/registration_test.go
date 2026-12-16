package halogen_test

import (
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/databasenotifications"
	"halogenhq.dev/halogen/discussions"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"
)

// The host's own store, whose table is the users' notifications', counts its registrations.
type inbox struct {
	*databasenotifications.Notifications

	registered *int
}

func (i inbox) Register(app *laravel.Registrar) error {
	*i.registered++

	return i.Notifications.Register(app)
}

func TestAPanelBringsItsRendererAndItsStoresOnce(t *testing.T) {
	registered := 0
	store := inbox{databasenotifications.New("notifications"), &registered}
	panel := func(id string) *halogen.Panel[user] {
		return halogen.NewPanel(id, everyone).Renderer(halogentest.NewFixtureRenderer()).DatabaseNotifications(store)
	}
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel("admin"), panel("write")}})

	if registered != 1 {
		t.Errorf("two panels registered their store %d times", registered)
	}
	client.Get("/vendor/halogen-fixture/app.js").AssertOK()
	client.Get("/admin/login").AssertOK()
	client.Get("/write/login").AssertOK()
}

func TestAnApplicationHasOneStoreOfAType(t *testing.T) {
	notified := func(id, table string) *halogen.Panel[user] {
		return halogen.NewPanel(id, everyone).Renderer(halogentest.NewFixtureRenderer()).DatabaseNotifications(databasenotifications.New(table))
	}
	discussed := func(id, table string) *halogen.Panel[user] {
		return notified(id, "notifications").Discussions(discussions.New[user](table))
	}
	for name, test := range map[string]struct {
		packages []laravel.Package
		want     string
	}{
		"one table of notifications": {[]laravel.Package{notified("admin", "notifications"), notified("write", "notifications")}, ""},
		"two tables of notifications": {
			[]laravel.Package{notified("admin", "notifications"), notified("write", "alerts")},
			"halogen: the admin panel and the write panel have different databasenotifications.Notifications stores, and an application has one: give both the same",
		},
		"two tables of discussions": {
			[]laravel.Package{discussed("admin", "messages"), discussed("write", "comments")},
			"halogen: the admin panel and the write panel have different discussions.Discussions stores, and an application has one: give both the same",
		},
		"the application's and a panel's": {
			[]laravel.Package{notified("admin", "notifications"), databasenotifications.New("alerts")},
			"halogen: the admin panel and the application's Packages have different databasenotifications.Notifications stores",
		},
	} {
		t.Run(name, func(t *testing.T) {
			_, err := laravel.New(laravel.Options{Packages: test.packages})
			switch {
			case test.want == "" && err != nil:
				t.Errorf("the application doesn't start: %v", err)
			case test.want != "" && (err == nil || !strings.Contains(err.Error(), test.want)):
				t.Errorf("the application starts with %v, not a refusal that says %q", err, test.want)
			}
		})
	}
}

func TestEachApplicationKnowsItsOwnPanels(t *testing.T) {
	application := func(limit int) *laraveltest.Client {
		return laraveltest.New(t, laravel.Options{Packages: []laravel.Package{
			halogen.NewPanel("admin", everyone).Renderer(halogentest.NewFixtureRenderer()).Plugins(quota{limit}),
		}})
	}
	first, second := application(3), application(5)

	for limit, client := range map[int]*laraveltest.Client{3: first, 5: second} {
		if plugin, err := halogen.PluginOf[quota](client.Context()); err != nil || plugin.limit != limit {
			t.Errorf("the application with a quota of %d reads %d: %v", limit, plugin.limit, err)
		}
	}
}

type quota struct{ limit int }

func (quota) ID() string                    { return "quota" }
func (quota) Schema() int                   { return schema.VersionNumber }
func (quota) Register(*halogen.Panel[user]) {}
