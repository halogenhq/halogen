package halogen

import (
	"context"
	"fmt"
	"net/url"
	"reflect"

	"halogenhq.dev/halogen/internal/bind"
)

// RunURL returns the endpoint that runs the record action A on record, in
// the panel of the request on ctx, under its tenant: what a notification's
// action posts to, with NotificationAction.RunURL, which runs A as the
// record's own trigger runs it, without a modal, under A's Authorize and
// rate limit:
//
//	approve, err := comments.RunURL[admin.Approve](ctx, comment)
//
// A is one of the resource's record actions, which collects no input, since
// a notification has no modal. The resource needn't be the value that the
// panel lists: one that a function builds afresh finds A as well.
func (r *Resource[M, U]) RunURL[A recordAuthorizer[M, U]](ctx context.Context, record *M) (string, error) {
	if err := r.Boot(); err != nil {
		return "", err
	}
	t := reflect.TypeFor[A]()
	for t.Kind() == reflect.Pointer {
		t = t.Elem()
	}
	var action *bind.Action
	for _, place := range []actionPlace{placeRecord, placeEditHeader, placeViewHeader} {
		if found, ok := findActionOf(r.boundActions(place), t); ok && found.Kind != bind.ActionPage {
			action = found
			break
		}
	}
	if action == nil {
		return "", fmt.Errorf("halogen: the %s resource has no record action %s to run: add it to the resource's record actions", r.labels.Slug, t.Name())
	}
	if len(action.Inputs) > 0 {
		return "", fmt.Errorf("halogen: the %s action collects input, which a notification's run has no modal for: run an action without one", action.Schema.Name)
	}
	location, err := r.IndexURL(ctx)
	if err != nil {
		return "", err
	}
	key, err := r.RouteKey(record)
	if err != nil {
		return "", err
	}

	return location + "/" + url.PathEscape(key) + "/actions/" + action.Schema.Name, nil
}
