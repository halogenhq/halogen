// Package routes registers The Forge's own routes, beside the panels'.
package routes

import (
	"net/http"

	"go.laravel.com/auth"
	"go.laravel.com/config"
	"go.laravel.com/middleware"
	"go.laravel.com/routing"
	"go.laravel.com/web"

	"demo/handlers/comments"
	"demo/handlers/login"
	"demo/handlers/posts"
	"demo/handlers/styleguide"
	"demo/handlers/subscriptions"
	"demo/handlers/verification"
	"demo/handlers/welcome"
)

// Web registers the magazine's home page, under the name home, where a
// writer's login falls back, its house style, its login page, under the name
// login by which the contributors' portal sends its guests there, which sends
// a logged-in visitor home, the page that verification links open, under the
// name verification.verify by which Laravel for Go's links reach it,
// throttled so that no one can guess links, the page that confirms a
// reader's subscription, which only the signed link of their mail opens, a
// post before it's published, which only the signed link of the panel's
// Preview opens, the form that readers comment on a post with, throttled so
// that no one floods the moderation queue, a public post under its title's
// slug and its own, and a 404 for any other address.
func Web(route *routing.Router, _ *config.Config) {
	route.Get("/", welcome.Show).Name("home")
	route.Get("/style-guide", styleguide.Show).Name("style-guide")
	route.Middleware(auth.RedirectIfAuthenticated{}).Group(func(route *routing.Router) {
		route.Get("/login", login.Show).Name("login")
		route.Post("/login", login.Store)
	})
	route.Get("/email/verify/{id}/{hash}", verification.Verify).Name("verification.verify").
		Middleware(middleware.ThrottlePerMinute(6).WithBucket("verification-verify"))
	route.Get("/subscriptions/{subscriber}/confirm", subscriptions.Confirm).Name("subscriptions.confirm").
		Middleware(middleware.ValidateSignature{})
	route.Get("/posts/{post}/preview", posts.Preview).Name("posts.preview").
		Middleware(middleware.ValidateSignature{})
	route.Post("/posts/{post}/comments", comments.Store).Name("comments.store").
		Middleware(middleware.ThrottlePerMinute(6).WithBucket("comments-store"))
	// Under /read, since /{publication}/posts/{slug} would match the panels'
	// /admin/{tenant}/posts as closely, and the router refuses both.
	route.Get("/read/{publication}/{post:slug}", posts.Show).Name("posts.show")

	route.Fallback(func(*web.Request) *web.Response { return web.Abort(http.StatusNotFound) })
}
