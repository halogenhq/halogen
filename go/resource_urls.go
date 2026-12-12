package halogen

import (
	"context"
	"errors"

	"go.laravel.com/urls"
)

// panelURL returns the URL of the route verb, with params, of the resource
// or the custom page at slug in the panel of the request on ctx, under its
// tenant.
func panelURL(ctx context.Context, slug, verb string, params ...any) (string, error) {
	panel, ok := ctx.Value(panelKey{}).(interface {
		routeName(slug, verb string) string
	})
	if !ok {
		return "", errors.New("halogen: a URL of the panel is in the panel of the request it serves, and the context carries none")
	}

	return urls.Route(ctx, panel.routeName(slug, verb), routeParams(ctx, params...)...)
}
