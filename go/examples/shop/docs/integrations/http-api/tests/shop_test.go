package tests

import (
	"testing"

	laravel "go.laravel.com"

	httpapi "shop/docs/integrations/http-api/admin"
)

// withFeed serves the page's panel of the API alone beside Shop's.
func withFeed(_ testing.TB, options *laravel.Options) {
	options.Packages = append(options.Packages, httpapi.Integrations())
}
