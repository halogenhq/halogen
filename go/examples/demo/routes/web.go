// Package routes registers The Forge's own routes, beside the panels'.
package routes

import (
	"go.laravel.com/config"
	"go.laravel.com/middleware"
	"go.laravel.com/routing"

	"demo/handlers/login"
	"demo/handlers/verification"
)

// Web registers the magazine's login page, under the name login by which
// the contributors' portal sends its guests there, and the page that
// verification links open, under the name verification.verify by which
// Laravel for Go's links reach it, throttled so that no one can guess links.
func Web(route *routing.Router, _ *config.Config) {
	route.Get("/login", login.Show).Name("login")
	route.Post("/login", login.Store)
	route.Get("/email/verify/{id}/{hash}", verification.Verify).Name("verification.verify").
		Middleware(middleware.ThrottlePerMinute(6).WithBucket("verification-verify"))
}
