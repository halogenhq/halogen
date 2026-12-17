package tests

import (
	"testing"

	laravel "go.laravel.com"

	"shop/admin"
	httpapi "shop/docs/integrations/http-api/admin"
)

// withAPI serves the admin panel of "Serve an HTTP API" in place of Shop's,
// whose orders the warehouse's script reads, corrects and ships.
func withAPI(_ testing.TB, options *laravel.Options) {
	options.Packages[len(options.Packages)-1] = admin.ContentLocales(httpapi.Panel())
}
