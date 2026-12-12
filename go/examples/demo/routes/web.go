// Package routes registers The Forge's own routes, beside the admin panel's.
package routes

import (
	"go.laravel.com/config"
	"go.laravel.com/middleware"
	"go.laravel.com/routing"

	"demo/handlers/verification"
)

// Web registers the page that verification links open, under the name
// verification.verify by which Laravel for Go's links reach it, throttled
// so that no one can guess links.
func Web(route *routing.Router, _ *config.Config) {
	route.Get("/email/verify/{id}/{hash}", verification.Verify).Name("verification.verify").
		Middleware(middleware.ThrottlePerMinute(6).WithBucket("verification-verify"))
}
