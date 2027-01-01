// Package handlers holds the page of HTML of docs/panels/custom-pages.md.
package handlers

//#region panels/pages/own-html
import (
	_ "embed"

	"go.laravel.com/auth"
	"go.laravel.com/config"
	"go.laravel.com/routing"
	"go.laravel.com/web"

	"shop/policies"
)

//go:embed packing-board.html
var packingBoard string

// Web registers the board for the users who are logged in.
func Web(route *routing.Router, _ *config.Config) {
	route.Middleware(auth.Authenticate{}).Group(func(route *routing.Router) {
		route.Get("/packing-board", PackingBoard)
	})
}

// PackingBoard shows the board to everyone who may open the panel.
func PackingBoard(r *web.Request) *web.Response {
	if err := auth.Authorize(r, policies.ViewPanel()); err != nil {
		return web.Fail(err)
	}

	return web.HTML(packingBoard)
}

//#endregion panels/pages/own-html
