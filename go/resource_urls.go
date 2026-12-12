package halogen

import (
	"context"
	"errors"
	"net/url"
	"reflect"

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

// recordAuthorizer is what a record action of M for U has, whose type names
// it.
type recordAuthorizer[M, U any] interface {
	Authorize(ctx context.Context, user *U, record *M) error
}

// ActionURL returns the URL of the resource's list in the panel of the
// request on ctx, under its tenant, which opens the modal of the record
// action A on record, such as a notification's link:
//
//	orders.ActionURL[admin.MarkAsShipped](ctx, order)
//
// The list checks the action's authorization as the modal opens.
func (r *Resource[M, U]) ActionURL[A recordAuthorizer[M, U]](ctx context.Context, record *M) (string, error) {
	location, err := r.IndexURL(ctx)
	if err != nil {
		return "", err
	}
	key, err := r.RouteKey(record)
	if err != nil {
		return "", err
	}
	t := reflect.TypeFor[A]()
	for t.Kind() == reflect.Pointer {
		t = t.Elem()
	}

	return location + "?" + url.Values{"action": {Kebab(t.Name())}, "record": {key}}.Encode(), nil
}
