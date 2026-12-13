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

// routeOf returns the name of resource's routes, its slug or a nested
// resource's under its parent's, and the parameters that its routes take
// before their own: a nested resource's parent record's, which a request
// binds or Under names.
func routeOf(resource AnyResource) (string, []any, error) {
	if nested, ok := resource.(interface {
		nestedRoute() (string, string, bool, error)
	}); ok {
		name, key, ok, err := nested.nestedRoute()
		if err != nil {
			return resource.Labels().Slug, nil, err
		}
		if ok {
			return name, []any{"parent", key}, nil
		}
	}

	return resource.Labels().Slug, nil, nil
}

// pageURL returns the URL of resource's page verb, index, create, show or
// edit, of the record whose route key is key for show and edit, in the
// panel of the request on ctx, under its tenant. A simple resource's create
// and edit open its list's modal, at ?create=1 and ?edit={key}.
func pageURL(ctx context.Context, resource AnyResource, verb, key string) (string, error) {
	return resourcePageURL(func(slug, verb string, params ...any) (string, error) {
		return panelURL(ctx, slug, verb, params...)
	}, resource, verb, key)
}

// resourcePageURL returns pageURL's URL of resource through route, which
// builds the URL of a route of a panel. The resource boots first, so one
// that a function builds afresh takes its cluster's and its parent's place
// in the URL as the one that the panel lists does.
func resourcePageURL(route func(slug, verb string, params ...any) (string, error), resource AnyResource, verb, key string) (string, error) {
	if err := resource.Boot(); err != nil {
		return "", err
	}
	name, params, err := routeOf(resource)
	if err != nil {
		return "", err
	}
	switch {
	case resource.IsSimple() && verb == "create":
		index, err := route(name, "index", params...)
		return index + "?create=1", err
	case resource.IsSimple() && verb == "edit":
		index, err := route(name, "index", params...)
		return index + "?" + url.Values{"edit": {key}}.Encode(), err
	case verb == "show" && len(params) > 0:
		// A nested record's View page answers through its parent record's
		// route, whose shape it shares.
		index, err := route(name, "index", params...)
		return index + "/" + url.PathEscape(key), err
	case key != "":
		params = append(params, "record", key)
	}

	return route(name, verb, params...)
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
// A is one of the resource's record actions, named as its definition names
// it. The list checks the action's authorization as the modal opens.
func (r *Resource[M, U]) ActionURL[A recordAuthorizer[M, U]](ctx context.Context, record *M) (string, error) {
	action, err := r.placedRecordAction(reflect.TypeFor[A]())
	if err != nil {
		return "", err
	}
	location, err := r.IndexURL(ctx)
	if err != nil {
		return "", err
	}
	key, err := r.RouteKey(record)
	if err != nil {
		return "", err
	}

	return location + "?" + url.Values{"action": {action.Schema.Name}, "record": {key}}.Encode(), nil
}

// hasEditPage reports whether resource's records have an edit page, which
// WithoutEditPage leaves out.
func hasEditPage(resource AnyResource) bool {
	if paged, ok := resource.(interface{ hasEditPage() bool }); ok {
		return paged.hasEditPage()
	}

	return true
}
