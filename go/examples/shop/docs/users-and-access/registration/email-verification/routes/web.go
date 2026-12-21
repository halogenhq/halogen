// Package routes holds the samples for docs/users-and-access/registration.md.
package routes

//#region users-and-access/registration/email-verification-3
import (
	"go.laravel.com/config"
	"go.laravel.com/middleware"
	"go.laravel.com/routing"

	"shop/docs/users-and-access/registration/email-verification/verification"
)

// Web registers the page that verification links open, under the name by
// which Laravel Go's links reach it.
func Web(route *routing.Router, _ *config.Config) {
	route.Get("/email/verify/{id}/{hash}", verification.Verify).Name("verification.verify").
		Middleware(middleware.ThrottlePerMinute(6).WithBucket("verification-verify"))
}

//#endregion users-and-access/registration/email-verification-3
