// Package network holds the panel of docs/production/security.md that opens
// from the shop's own network alone.
package network

//#region production/security/network-middleware
import (
	"slices"

	"go.laravel.com/web"
)

// The addresses of the office and the warehouse.
var shopNetwork = []string{"203.0.113.10", "203.0.113.20"}

// OnlyFromTheShop refuses the requests from everywhere else.
type OnlyFromTheShop struct{}

func (OnlyFromTheShop) Handle(r *web.Request, next web.Next) *web.Response {
	if !slices.Contains(shopNetwork, r.IP()) {
		return web.Abort(403)
	}

	return next(r)
}

//#endregion production/security/network-middleware
