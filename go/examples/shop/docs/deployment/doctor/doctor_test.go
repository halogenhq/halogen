// Package doctor reads what halogen:doctor finds of the declarations of the
// Go edition's page "Check a release with halogen:doctor".
package doctor

import (
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/db"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	shop "shop/admin"
	"shop/docs/deployment/doctor/admin"
	"shop/docs/deployment/doctor/findings"
	"shop/docs/deployment/doctor/migrations"
	"shop/models"
	"shop/policies"
	"shop/tests"
)

func report(t *testing.T, client *laraveltest.Client, panel *halogen.Panel[models.User]) []string {
	t.Helper()
	if err := panel.Check(); err != nil {
		t.Fatal(err)
	}
	checked, err := panel.Checkup(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	found := append([]string{}, checked.Findings...)
	for _, resource := range checked.Resources {
		found = append(found, resource.Findings...)
	}
	for _, finding := range found {
		t.Log(finding)
	}

	return found
}

func assertFinds(t *testing.T, found []string, want string) {
	t.Helper()
	for _, finding := range found {
		if strings.Contains(finding, want) {
			return
		}
	}
	t.Errorf("the doctor doesn't find %q", want)
}

func TestTheDoctorFindsTheTablesThatTheDeclarationsDisagreeWith(t *testing.T) {
	client := tests.New(t)
	found := report(t, client, halogen.NewPanel("admin", policies.ViewPanel()).Renderer(react.New()).
		Resources(findings.Listings(), findings.Coupons(), findings.ProductNames(), shop.Tags().Slug("labels").WithoutProjection()))
	for _, want := range []string{"products.weight", "products.name` is `NOT NULL`", "products.description` allows", "`coupons` doesn't exist", "is unique with no unique index", "WithoutProjection"} {
		assertFinds(t, found, want)
	}
}

func TestTheDoctorFindsALargeTable(t *testing.T) {
	client := tests.New(t)
	if _, err := db.Exec(client.Context(), `INSERT INTO tags (name, slug, created_at, updated_at)
		WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 100000)
		SELECT 'tag ' || i, 'tag-' || i, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP FROM n`); err != nil {
		t.Skipf("the engine's insert: %v", err)
	}
	found := report(t, client, halogen.NewPanel("admin", policies.ViewPanel()).Renderer(react.New()).Resources(shop.Tags()))
	assertFinds(t, found, "rows, which each page of the list counts")
}

func TestTheDoctorFindsThePanelsOwnDefaultsAndTables(t *testing.T) {
	client := tests.New(t, laraveltest.Env(map[string]string{"APP_ENV": "production", "QUEUE_CONNECTION": "sync"}))
	if _, err := db.Exec(client.Context(), "DROP TABLE imported_rows"); err != nil {
		t.Fatal(err)
	}
	found := report(t, client, shop.Panel().WithoutHistoryEncryption().AllowPublicFilesDisk())
	for _, want := range []string{"WithoutHistoryEncryption", "AllowPublicFilesDisk", "is `sync`", "imported_rows"} {
		assertFinds(t, found, want)
	}
}

func TestTheIndexesClearTheFindingsAndTheProbeAdmitsTheRelease(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, o *laravel.Options) {
		o.Packages[len(o.Packages)-1] = admin.Panel().
			DatabaseNotifications(shop.Notifications).
			Resources(shop.Orders(), shop.Customers(), shop.OrderItems(), shop.Products(), shop.Categories(), shop.Tags())
	}))
	// A server database's copy is migrated once per test binary, so the
	// indexes go in within the test's own transaction.
	for _, migration := range migrations.All {
		if err := migration.Run(client.Context()); err != nil {
			t.Fatal(err)
		}
	}
	if found := report(t, client, shop.Panel()); len(found) > 0 {
		t.Errorf("the doctor still finds %q", found)
	}
	client.Client.NewBrowser().Get("/admin/ready").AssertNoContent()
}
