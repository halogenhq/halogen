package tests

import (
	"testing"

	laravel "go.laravel.com"

	httpapi "shop/docs/integrations/http-api/admin"
)

// withAPI serves the page's admin panel in place of Shop's, beside its panel
// of the API alone.
func withAPI(_ testing.TB, options *laravel.Options) {
	options.Packages[len(options.Packages)-1] = httpapi.Panel()
	options.Packages = append(options.Packages, httpapi.Integrations())
}
