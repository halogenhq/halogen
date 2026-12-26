package tests

import (
	"os"
	"regexp"
	"testing"

	laravel "go.laravel.com"

	"shop/bootstrap"
	"shop/docs/reference/boot-errors/admin"
)

func TestAFailedStartReportsEveryProblem(t *testing.T) {
	t.Setenv("APP_ENV", "testing")
	if os.Getenv("DATABASE_URL") == "" {
		t.Setenv("DATABASE_URL", "sqlite::memory:")
	}
	options := bootstrap.Options()
	options.Packages[len(options.Packages)-1] = admin.Panel()
	_, err := laravel.New(options)
	const want = "laravel: the package *halogen.Panel[shop/models.User]: admin/panel.go:18: halogen: the Storefront navigation item leads nowhere: set its URL or URLFunc\n" +
		`admin/tags.go: halogen: the admin panel's Labels resource: its slug "Labels" isn't in kebab case: set one with Slug, such as "labels"`
	if err == nil {
		t.Fatal("Shop starts")
	}
	// Shop's own file moves its lines.
	if got := regexp.MustCompile(`tags\.go:\d+`).ReplaceAllString(err.Error(), "tags.go"); got != want {
		t.Fatalf("Shop starts with %s, not the report that docs/reference/error-messages.go.md quotes:\n%s", got, want)
	}
}
