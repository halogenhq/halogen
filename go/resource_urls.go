package halogen

import (
	"context"
	"errors"
	"net/url"
	"reflect"

	"go.laravel.com/urls"
)

func panelURL(ctx context.Context, slug, verb string, params ...any) (string, error) {
	panel, ok := ctx.Value(panelKey{}).(*panel)
	if !ok {
		return "", errors.New("halogen: a URL of the panel is in the panel of the request it serves, and the context carries none")
	}

	return urls.Route(ctx, panel.routeName(slug, verb), routeParams(ctx, params...)...)
}

func routeOf(resource *resource) (string, []any, error) {
	name, key, ok, err := resource.nestedRoute()
	if err != nil {
		return resource.Labels().Slug, nil, err
	}
	if ok {
		return name, []any{"parent", key}, nil
	}

	return resource.Labels().Slug, nil, nil
}

func pageURL(ctx context.Context, resource *resource, verb, key string) (string, error) {
	return resourcePageURL(func(slug, verb string, params ...any) (string, error) {
		return panelURL(ctx, slug, verb, params...)
	}, resource, verb, key)
}

// The resource boots first, so one that a function builds afresh takes its cluster's and its parent's place in the URL.
func resourcePageURL(route func(slug, verb string, params ...any) (string, error), resource *resource, verb, key string) (string, error) {
	if err := resource.boot(); err != nil {
		return "", err
	}
	name, params, err := routeOf(resource)
	if err != nil {
		return "", err
	}
	switch {
	case resource.lens != nil && verb == "index":
		name = resource.listPath()
	case resource.isSimple() && verb == "create":
		index, err := route(name, "index", params...)
		return index + "?create=1", err
	case resource.isSimple() && verb == "edit":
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
	action, err := r.engine.placedRecordAction(reflect.TypeFor[A]())
	if err != nil {
		return "", err
	}
	location, err := r.IndexURL(ctx)
	if err != nil {
		return "", err
	}
	key, err := r.engine.routeKeyOf(record)
	if err != nil {
		return "", err
	}

	return location + "?" + url.Values{"action": {action.Schema.Name}, "record": {key}}.Encode(), nil
}
