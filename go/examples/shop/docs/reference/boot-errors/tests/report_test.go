package tests

import (
	"os"
	"shop/admin"
	"shop/bootstrap"
	"testing"

	laravel "go.laravel.com"

	"halogenhq.dev/halogen/navigation"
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
		NavigationItems(navigation.NewItem("Storefront"))
	options.Packages[len(options.Packages)-1] = broken
	_, err := laravel.New(options)
	const want = "laravel: the package *halogen.Panel[shop/models.User]: halogen: the Storefront navigation item leads nowhere: set its URL or URLFunc\n" +
		`halogen: the admin panel's Labels resource: its slug "Labels" isn't in kebab case: set one with Slug, such as "labels"`
	if err == nil || err.Error() != want {
		t.Fatalf("Shop starts with %v, not the report that docs/reference/error-messages.md quotes:\n%s", err, want)
	}
}
