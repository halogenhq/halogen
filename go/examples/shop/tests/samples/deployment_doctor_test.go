package samples

import (
	"encoding/json/v2"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/db"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	shop "shop/admin"
	"shop/docs/test-and-deploy/doctor/admin"
	"shop/docs/test-and-deploy/doctor/findings"
	"shop/models"
	"shop/policies"
	"shop/tests"
)

func report(t *testing.T, client *laraveltest.Client) []string {
	t.Helper()
	var reports struct {
		Panels []struct {
			Findings  []string `json:"findings"`
			Resources []struct {
				Findings []string `json:"findings"`
				Growth   []string `json:"growth"`
			} `json:"resources"`
		} `json:"panels"`
	}
	if err := json.Unmarshal([]byte(client.Command("halogen:doctor --json").AssertSuccessful().Stdout), &reports); err != nil {
		t.Fatal(err)
	}
	var found []string
	for _, panel := range reports.Panels {
		found = append(found, panel.Findings...)
		for _, resource := range panel.Resources {
			found = append(append(found, resource.Findings...), resource.Growth...)
		}
	}
	for _, finding := range found {
		t.Log(finding)
	}

	return found
}

// The application's panel, the last of its packages, is the one that the doctor checks.
func checking(panel *halogen.Panel[models.User]) laraveltest.Option {
	return laraveltest.OptionFunc(func(_ testing.TB, o *laravel.Options) {
		o.Packages[len(o.Packages)-1] = panel
	})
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
	client := tests.New(t, checking(shop.ForProducts(halogen.NewPanel("admin", policies.ViewPanel)).Renderer(react.New()).
		Resources(findings.Listings(), findings.Coupons(), findings.ProductNames(), shop.Tags().Slug("labels").WithoutProjection())))
	found := report(t, client)
	for _, want := range []string{"products.weight", "products.name` is `NOT NULL`", "products.description` allows", "`coupons` doesn't exist", "is unique with no unique index", "WithoutProjection"} {
		assertFinds(t, found, want)
	}
}

func TestTheDoctorFindsALargeTable(t *testing.T) {
	client := tests.New(t, checking(shop.ForProducts(halogen.NewPanel("admin", policies.ViewPanel)).Renderer(react.New()).Resources(shop.Tags())))
	if _, err := db.Exec(client.Context(), `INSERT INTO tags (name, slug, created_at, updated_at)
		WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 100000)
		SELECT 'tag ' || i, 'tag-' || i, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP FROM n`); err != nil {
		t.Skipf("the engine's insert: %v", err)
	}
	found := report(t, client)
	assertFinds(t, found, "rows or more, which each page of the list counts")
}

func TestTheDoctorFindsThePanelsOwnDefaultsAndTables(t *testing.T) {
	client := tests.New(t, laraveltest.Env(map[string]string{"APP_ENV": "production", "QUEUE_CONNECTION": "sync", "SESSION_DRIVER": "cookie"}),
		checking(shop.Panel().WithoutHistoryEncryption().AllowPublicFilesDisk()))
	if _, err := db.Exec(client.Context(), "DROP TABLE imported_rows"); err != nil {
		t.Fatal(err)
	}
	found := report(t, client)
	for _, want := range []string{"WithoutHistoryEncryption", "AllowPublicFilesDisk", "is `sync`", "SESSION_DRIVER", "imported_rows"} {
		assertFinds(t, found, want)
	}
}

func TestTheIndexesClearTheFindingsAndTheProbeAdmitsTheRelease(t *testing.T) {
	client := tests.New(t, checking(shop.ForProducts(admin.Panel()).
		DatabaseNotifications(shop.Notifications).
		Resources(shop.Orders(), shop.Customers(), shop.OrderItems(), shop.Products(), shop.Categories(), shop.Tags())))
	if found := report(t, client); len(found) > 0 {
		t.Errorf("the doctor still finds %q", found)
	}
	client.Client.NewBrowser().Get("/admin/ready").AssertNoContent()
}
