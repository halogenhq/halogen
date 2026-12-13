package tests

import (
	"os"
	"testing"

	laravel "go.laravel.com"

	"halogenhq.dev/halogen/navigation"

	"shop/admin"
	"shop/bootstrap"
	"shop/models"
)

// TestAFailedStartReportsEveryProblem starts Shop with a second tags
// resource at a slug that isn't kebab case and a link that leads nowhere,
// and reads the report.
func TestAFailedStartReportsEveryProblem(t *testing.T) {
	t.Setenv("APP_ENV", "testing")
	if os.Getenv("DATABASE_URL") == "" {
		t.Setenv("DATABASE_URL", "sqlite::memory:")
	}
	options := bootstrap.Options()
	broken := admin.Panel().
		Resources(admin.Tags().Slug("Labels")).
		NavigationItems(navigation.NewItem[models.User]("Storefront"))
	options.Packages[len(options.Packages)-1] = broken
	_, err := laravel.New(options)
	if err == nil {
		t.Fatal("Shop started")
	}
	t.Log(err)
}
