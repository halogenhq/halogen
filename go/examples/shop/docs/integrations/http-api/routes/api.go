// Package routes holds the route of a private file for "HTTP API".
package routes

import "shop/docs/integrations/http-api/policies"

//#region integrations/http-api/files
import (
	"net/http"

	"go.laravel.com/auth"
	"go.laravel.com/config"
	"go.laravel.com/model"
	"go.laravel.com/routing"
	"go.laravel.com/storage"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/ai"

	"shop/admin"
	"shop/models"
)

// API lets a script download a product's manual with its access token.
func API(route *routing.Router, _ *config.Config) {
	route.Get("/products/{product}/manual", downloadManual)
}

func downloadManual(r *web.Request) *web.Response {
	token, err := admin.AccessTokens.Authenticate(r, "/admin", r.BearerToken())
	if err != nil {
		return web.Fail(err)
	}
	if token == nil {
		return web.Abort(http.StatusUnauthorized)
	}
	if !token.Grant.Allows(ai.ScopeRead, "products") {
		return web.Abort(http.StatusForbidden)
	}
	user, err := model.Find[models.User](r, token.User)
	if err != nil {
		return web.Fail(err)
	}
	product, err := model.Find[models.Product](r, r.PathValue("product"))
	if err != nil {
		return web.Fail(err)
	}
	if err := auth.AuthorizeFor(r, &user, policies.ViewProduct(&product)); err != nil {
		return web.Fail(err)
	}
	if product.Manual == nil {
		return web.Abort(http.StatusNotFound)
	}

	return web.DiskDownload(storage.Use("local"), *product.Manual, "")
}

//#endregion integrations/http-api/files
