package halogen

import (
	"context"
	"fmt"
	"net/http"
	"reflect"

	"go.laravel.com/routing"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/navigation"
	"halogenhq.dev/halogen/schema"
)

// bindMenu checks the user menu's items and binds their actions, refusing
// an item without a label or a URL, an action that the menu can't run and
// two actions of one name, whose runs one endpoint would take.
func (s *panelShell[U]) bindMenu() []error {
	var problems []error
	s.menuActions = map[*navigation.MenuItem[U]]*bind.Action{}
	names := map[string]bool{}
	for _, group := range s.menu {
		for _, item := range group {
			if err := item.Problem(); err != nil {
				problems = append(problems, fmt.Errorf("halogen: %w", err))
				continue
			}
			if item.Action() == nil {
				continue
			}
			action, err := item.Action().BindMenuAction(bind.ActionTarget{User: reflect.TypeFor[U]()})
			if err != nil {
				problems = append(problems, fmt.Errorf("halogen: the user menu: %w", err))
				continue
			}
			if names[action.Schema.Name] {
				problems = append(problems, fmt.Errorf("halogen: the user menu has the action %s twice: show it once", action.Schema.Name))
				continue
			}
			names[action.Schema.Name] = true
			s.menuActions[item] = action
		}
	}

	return problems
}

// menuItem returns item, resolved for the user of r, and false when it is
// hidden from them, as resolveMenuItem resolves it with its action.
func (s *panelShell[U]) menuItem(r *web.Request, item *navigation.MenuItem[U]) (schema.MenuItem, bool, error) {
	return resolveMenuItem(r, item, s.menuActions[item])
}

// resolveMenuItem returns item of a user or tenant menu, resolved for the
// user on ctx, and false when it is hidden from them: an action's item takes
// action's label, its icon and color unless the item sets its own, and its
// action as the user sees it, and is hidden when the action is, or when its
// Authorize denies them.
func resolveMenuItem[U any](ctx context.Context, item *navigation.MenuItem[U], action *bind.Action) (schema.MenuItem, bool, error) {
	shown, ok, err := item.Resolve(ctx)
	if err != nil || !ok || item.Action() == nil {
		return shown, ok, err
	}
	if action.Visible != nil && !action.Visible(ctx, nil) {
		return schema.MenuItem{}, false, nil
	}
	if allowed, err := isAllowed(action.Authorize(ctx, nil)); !allowed || err != nil {
		return schema.MenuItem{}, false, err
	}
	run, err := shownAction(ctx, action)
	if err != nil {
		return schema.MenuItem{}, false, err
	}
	shown.Label = run.Label
	if shown.Icon == "" {
		shown.Icon = run.Icon
	}
	if shown.Color == "" {
		shown.Color = run.Color
	}
	shown.Action = &run

	return shown, true, nil
}

// menuAction returns the user menu's action named name.
func (s *panelShell[U]) menuAction(name string) (*bind.Action, bool) {
	for _, action := range s.menuActions {
		if action.Schema.Name == name {
			return action, true
		}
	}

	return nil, false
}

// userMenuRoute registers the endpoint that runs the user menu's actions,
// POST user-menu/actions/{action}, under route.
func (p *Panel[U]) userMenuRoute(route *routing.Router) *routing.Route {
	return route.Post("/user-menu/actions/{action}", p.runUserMenuAction).Middleware(web.MiddlewareFunc(handlePrecognitiveRequests))
}

// runUserMenuAction runs an action of the user menu, POST
// {panel}/user-menu/actions/{action}, as runMenuAction runs it. An action
// that the menu doesn't have is a 404.
func (p *Panel[U]) runUserMenuAction(r *web.Request) *web.Response {
	action, ok := p.shell.menuAction(r.PathValue("action"))
	if !ok {
		return web.Fail(web.Errorf(http.StatusNotFound, "Not Found"))
	}

	return p.runMenuAction(r, action, "user-menu|"+action.Schema.Name)
}

// runMenuAction runs action, of the user menu or the tenant menu, for the
// logged-in user with the modal's input as the body, under the action's
// Authorize, in a transaction when the panel runs its writes in one, then
// shows its toast and goes where it leads, or back. A precognitive run
// validates the modal's input and runs nothing. An action that the menu
// hides, disables or denies the user is a 403, invalid input a 422 and a
// run over the action's rate limit, counted under throttle, a 429; any
// other error of the action's own that the user caused shows as a danger
// toast.
func (p *Panel[U]) runMenuAction(r *web.Request, action *bind.Action, throttle string) *web.Response {
	pages := &resourcePages[U]{panel: p}
	if err := pages.offers(r, action, nil); err != nil {
		return web.Fail(err)
	}
	if _, ok := precognitionOf(r); ok {
		_, err := action.Prepare(r)
		return prepared(r, err)
	}
	if err := pages.throttle(r, action.RateLimit, throttle); err != nil {
		return web.Fail(err)
	}
	input, err := action.Prepare(r)
	if err != nil {
		return web.Fail(err)
	}
	var result *bind.Result
	err = pages.transaction(r, func(r *web.Request) error {
		result, err = action.Handle(r, nil, input)
		return err
	})
	if err != nil {
		return pages.actionFailed(r, err)
	}

	return p.respond(r, result)
}
