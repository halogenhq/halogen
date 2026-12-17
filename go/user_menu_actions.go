package halogen

import (
	"context"
	"fmt"
	"net/http"
	"reflect"

	"go.laravel.com/routing"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// One endpoint takes the runs of a menu, so no two of its actions may share a name.
func bindMenuItems(menu string, user reflect.Type, items []*bind.MenuItem) (map[*bind.MenuItem]*bind.Action, []error) {
	var problems []error
	actions := map[*bind.MenuItem]*bind.Action{}
	names := map[string]bool{}
	for _, item := range items {
		if err := item.Problem(); err != nil {
			problems = append(problems, fmt.Errorf("halogen: %s: %w", menu, err))
			continue
		}
		name := item.Label
		if item.Action != nil {
			action, err := item.Action.BindPanelAction(bind.ActionTarget{User: user})
			if err != nil {
				problems = append(problems, fmt.Errorf("halogen: %s: %w", menu, err))
				continue
			}
			name = action.Schema.Name
			if names[name] {
				problems = append(problems, fmt.Errorf("halogen: %s has the action %s twice: show it once", menu, name))
				continue
			}
			names[name], actions[item] = true, action
		}
		if err := item.Users.Check(user); err != nil {
			problems = append(problems, fmt.Errorf("halogen: %s: the %s item %w", menu, name, err))
		}
	}

	return actions, problems
}

func (s *panelShell) menuItem(r *web.Request, item *bind.MenuItem) (schema.MenuItem, bool, error) {
	return resolveMenuItem(r, item, s.menuActions[item])
}

func resolveMenuItem(ctx context.Context, item *bind.MenuItem, action *bind.Action) (schema.MenuItem, bool, error) {
	shown, ok, err := item.Resolve(ctx)
	if err != nil || !ok || item.Action == nil {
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

func (s *panelShell) menuAction(name string) (*bind.Action, bool) {
	for _, action := range s.menuActions {
		if action.Schema.Name == name {
			return action, true
		}
	}

	return nil, false
}

// It returns the route that runs an action.
func (p *panel) userMenuRoutes(route *routing.Router) *routing.Route {
	reading(route).Post("/user-menu/actions/{action}/form-state", modalState(p.runUserMenuAction))
	reading(route).Get("/user-menu/actions/{action}/fields/{field}/options", modalOptions(p.runUserMenuAction))

	return precognitive(route).Post("/user-menu/actions/{action}", p.runUserMenuAction)
}

func (p *panel) runUserMenuAction(r *web.Request) *web.Response {
	action, ok := p.shell.menuAction(r.PathValue("action"))
	if !ok {
		return web.Fail(web.Errorf(http.StatusNotFound, "Not Found"))
	}

	return p.runMenuAction(r, action, "panel|"+action.Schema.Name)
}

func (p *panel) runMenuAction(r *web.Request, action *bind.Action, throttle string) *web.Response {
	pages := &resourcePages{panel: p}
	if err := pages.offers(r, action, nil); err != nil {
		return web.Fail(err)
	}
	if answer := pages.asked(r, action); answer != nil {
		return answer
	}
	if err := pages.throttle(r, action.RateLimit, throttle); err != nil {
		return web.Fail(err)
	}
	input, err := action.Prepare(r)
	if err != nil {
		return web.Fail(err)
	}
	var result *bind.Result
	err = pages.runTransaction(r, action, false, func(r *web.Request) error {
		result, err = action.Handle(r, nil, input)
		return err
	})
	if err != nil {
		return pages.actionFailed(r, err)
	}

	return p.respond(r, result)
}
