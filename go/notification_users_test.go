package halogen_test

import (
	"context"
	"reflect"
	"slices"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"
	"go.laravel.com/pagination"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/databasenotifications"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/internal/registry"
	"halogenhq.dev/halogen/schema"
)

type keptNotifications struct{ titles map[string][]string }

func (k *keptNotifications) Store(_ context.Context, user string, message databasenotifications.Message) error {
	k.titles[user] = append(k.titles[user], message.Title)
	return nil
}
func (k *keptNotifications) HasTable(context.Context) (bool, error) { return true, nil }
func (k *keptNotifications) UnreadCount(_ context.Context, user string) (int, error) {
	return len(k.titles[user]), nil
}
func (k *keptNotifications) Page(context.Context, string, pagination.Page) (*pagination.CursorPaginator[schema.DatabaseNotification], error) {
	return nil, nil
}
func (k *keptNotifications) MarkRead(context.Context, string, string) (bool, error) { return true, nil }
func (k *keptNotifications) MarkUnread(context.Context, string, string) (bool, error) {
	return true, nil
}
func (k *keptNotifications) Delete(context.Context, string, string) (bool, error) { return true, nil }
func (k *keptNotifications) MarkAllRead(context.Context, string) error            { return nil }
func (k *keptNotifications) Clear(_ context.Context, user string) error {
	delete(k.titles, user)
	return nil
}

func TestTheBellShowsNoneOfAnotherUserTypesNotifications(t *testing.T) {
	store := &keptNotifications{titles: map[string][]string{"1": {"Payroll is ready"}}}
	renderer := halogentest.NewFixtureRenderer()
	portalPanel := halogen.NewPanel("portal", letIn[colleague]).Renderer(renderer).DatabaseNotifications(store).ReadinessRoute()
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{
		halogen.NewPanel("admin", letIn[member]).Renderer(renderer).DatabaseNotifications(store),
		portalPanel,
	}})

	portal := client.ActingAs(newColleague(1, "ada")).Client
	portal.Get("/portal").AssertOK().AssertPropMissing("unreadDatabaseNotificationsCount").AssertPropMissing("panel.databaseNotifications")
	portal.Delete("/portal/database-notifications").AssertNotFound()
	client.ActingAs(&member{ID: 1}).Get("/admin").AssertOK().AssertProp("unreadDatabaseNotificationsCount", 1)
	if len(store.titles["1"]) != 1 {
		t.Errorf("the portal left %v", store.titles)
	}
	portal.Get("/portal/ready").AssertNoContent()
}

func TestAStoreKeepsTheNotificationsOfItsFirstPanelsUsers(t *testing.T) {
	store := databasenotifications.New("notifications")
	panels := &registry.Panels{}
	for id, kind := range map[string]reflect.Type{"admin": reflect.TypeFor[member](), "portal": reflect.TypeFor[colleague]()} {
		if err := panels.Add(mountedPanel{id, kind}, "", "/"+id); err != nil {
			t.Fatal(err)
		}
	}
	panels.Bell(*store, reflect.TypeFor[member]())
	if users := panels.Bell(*databasenotifications.New("notifications"), reflect.TypeFor[colleague]()); users != reflect.TypeFor[member]() {
		t.Errorf("the store keeps the notifications of %s", users)
	}
	type contact struct{}
	kept := []bool{
		panels.Notifies(*store, reflect.TypeFor[*member]()),
		panels.Notifies(*store, reflect.TypeFor[*colleague]()),
		panels.Notifies(*store, reflect.TypeFor[contact]()),
	}
	if !slices.Equal(kept, []bool{true, false, true}) {
		t.Errorf("the store keeps those of the panels' users and of another type %v", kept)
	}
}

type mountedPanel struct {
	id    string
	users reflect.Type
}

func (l mountedPanel) ID() string             { return l.id }
func (l mountedPanel) UserType() reflect.Type { return l.users }

// Two stores that hold the same rows, as two empty ones do, are two.
func TestTheBellOfAStoreOfItsOwnStaysOn(t *testing.T) {
	renderer := halogentest.NewFixtureRenderer()
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{
		halogen.NewPanel("admin", letIn[member]).Renderer(renderer).DatabaseNotifications(&keptNotifications{titles: map[string][]string{}}),
		halogen.NewPanel("portal", letIn[colleague]).Renderer(renderer).DatabaseNotifications(&keptNotifications{titles: map[string][]string{}}),
	}})

	client.ActingAs(newColleague(1, "ada")).Get("/portal").AssertOK().AssertProp("unreadDatabaseNotificationsCount", 0)
}
