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

// One endpoint takes the runs, so no two actions may share a name.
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

func (s *panelShell[U]) menuItem(r *web.Request, item *navigation.MenuItem[U]) (schema.MenuItem, bool, error) {
	return resolveMenuItem(r, item, s.menuActions[item])
}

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

func (s *panelShell[U]) menuAction(name string) (*bind.Action, bool) {
	for _, action := range s.menuActions {
		if action.Schema.Name == name {
			return action, true
		}
	}

	return nil, false
}

func (p *Panel[U]) userMenuRoute(route *routing.Router) *routing.Route {
	return route.Post("/user-menu/actions/{action}", p.runUserMenuAction).Middleware(web.MiddlewareFunc(handlePrecognitiveRequests))
}

func (p *Panel[U]) runUserMenuAction(r *web.Request) *web.Response {
	action, ok := p.shell.menuAction(r.PathValue("action"))
	if !ok {
		return web.Fail(web.Errorf(http.StatusNotFound, "Not Found"))
	}

	return p.runMenuAction(r, action, "user-menu|"+action.Schema.Name)
}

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
