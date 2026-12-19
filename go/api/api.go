// Package api declares a panel's HTTP API, through which scripts read and
// write its records as one of its users with a personal access token, or an
// OAuth token that the panel's authorization server issued for the API: the
// API's settings, and what each resource opens to it.
//
// A call goes through the pages' own policies, tenants, hidden fields,
// validation and hooks. What a script may do is what the resource opens, the
// token grants and the user's policies allow, all three.
package api

import (
	"reflect"

	"go.laravel.com/rate"

	"halogenhq.dev/halogen/internal/bind"
)

// API is the settings of a panel's HTTP API, which Panel.API serves at the
// panel's /api, or under each tenant at /{tenant}/api.
type API struct {
	apiBinding

	settings bind.API
}

// Its own name keeps the binding's type out of the documentation.
type apiBinding = bind.APIBinding

// New returns an API that takes 120 calls a minute from a user across their
// tokens, of which 30 may write or run actions, with no search and no action
// of a page:
//
//	panel.AccessTokens(ai.NewAccessTokens("halogen_access_tokens")).API(api.New())
func New() *API {
	a := &API{settings: bind.API{RateLimit: rate.PerMinute(120), WriteRateLimit: rate.PerMinute(30)}}
	a.apiBinding = a.bindAPI

	return a
}

// RateLimit sets how many calls a user makes across their tokens, such as
// rate.PerMinute(300). A call over it is a 429 with Retry-After.
func (a *API) RateLimit(limit rate.Limit) *API {
	a.settings.RateLimit = limit

	return a
}

// WriteRateLimit sets how many of those calls may write a record or run an
// action, counted apart, 30 a minute unless set.
func (a *API) WriteRateLimit(limit rate.Limit) *API {
	a.settings.WriteRateLimit = limit

	return a
}

// Search serves GET {panel}/api/search?search=, the panel's global search
// over the resources whose access opens their reads.
func (a *API) Search() *API {
	a.settings.Search = true

	return a
}

// Action serves A at POST {panel}/api/actions/{name}: an action that the
// panel's Actions adds, under its own access check, or the header action of
// one of the panel's pages, under the page's check too:
//
//	api.New().Action[actions.ClearCache]()
//
// The panel fails to boot when nothing of it runs A, or when several do.
func (a *API) Action[A any]() *API {
	a.settings.Actions = bind.AddActionRef(a.settings.Actions, bind.ActionRefOf(reflect.TypeFor[A]()))

	return a
}

func (a *API) bindAPI() bind.API { return a.settings }
