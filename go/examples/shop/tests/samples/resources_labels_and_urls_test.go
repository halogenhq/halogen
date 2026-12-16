package samples

import (
	"os"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/bootstrap"
	"shop/database/factories"
	labels "shop/docs/resources/labels-and-urls/admin"
	queue "shop/docs/resources/labels-and-urls/queue"
	"shop/models"
	"shop/policies"
)

func TestThePackingQueueListsTheOrdersToPack(t *testing.T) {
	orders := queue.Orders()
	client := serve(t, orders, queue.PackingQueue(orders))
	staff := client.Create(factories.User.State(factories.Staff))
	processing, err := model.Query[models.Order]().WhereEq("status", models.OrderStatusProcessing).Count(client.Context())
	if err != nil {
		t.Fatal(err)
	}

	client.ActingAs(&staff).Get("/admin/packing-queue").AssertOK().AssertProp("records.total", processing)
	client.ActingAs(&staff).Get("/admin/packing-queue/create").AssertNotFound()
	client.ActingAs(&staff).Get("/admin/orders/create").AssertOK()
}

func TestAResourceOnThePanelsOwnPathFailsTheBoot(t *testing.T) {
	const want = "laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's uploads resource has the slug uploads, one of the panel's own paths, whose routes would answer in its place: give it another"
	if err := teamBootError(t, labels.Team().Slug("uploads")); err == nil || err.Error() != want {
		t.Fatalf("expected %q, got %v", want, err)
	}
}

func TestASlugOutOfKebabCaseFailsTheBoot(t *testing.T) {
	const want = `laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's Team_Members resource: its slug "Team_Members" isn't in kebab case: set one with Slug, such as "team-members"`
	if err := teamBootError(t, labels.Team().Slug("Team_Members")); err == nil || err.Error() != want {
		t.Fatalf("expected %q, got %v", want, err)
	}
}

func teamBootError(t *testing.T, team *halogen.Resource[models.User, models.User]) error {
	t.Helper()
	t.Setenv("APP_ENV", "testing")
	if os.Getenv("DATABASE_URL") == "" {
		t.Setenv("DATABASE_URL", "sqlite::memory:")
	}
	options := bootstrap.Options()
	options.Packages = []laravel.Package{halogen.NewPanel("admin", policies.ViewPanel).Renderer(react.New()).Resources(team)}
	_, err := laravel.New(options)

	return err
}
