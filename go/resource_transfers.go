package halogen

import (
	"strings"

	"go.laravel.com/auth"
	"go.laravel.com/web"
)

func resourceOrigin[U auth.Authenticatable](r *web.Request, p *Panel[U], res AnyResource) origin {
	name, params, _ := routeOf(res)
	at := originOf(r, p, name)
	if len(params) > 0 {
		at.Parent = r.PathValue("parent")
	}
	return at
}

func (p *Panel[U]) transferResource(at origin) AnyResource {
	if at.Parent == "" {
		return p.resourceBySlug(at.Resource)
	}
	i := strings.LastIndexByte(at.Resource, '/')
	if i < 0 {
		return nil
	}
	parent := p.resourceBySlug(at.Resource[:i])
	if parent == nil {
		return nil
	}
	return p.nestedChild(parent, at.Resource[i+1:])
}

func (pg *resourcePages[U]) resolveTransfer(r *web.Request, relation string) (transfers[U], error) {
	bound, err := pg.resolve(r)
	if err != nil {
		return nil, err
	}
	if relation != "" {
		return bound.managedTransfers(r, relation)
	}
	return bound.resource.(transfers[U]), nil
}

type transferAction[U auth.Authenticatable] func(transfers[U], *Panel[U], *web.Request) *web.Response

func (pg *resourcePages[U]) transferHandler(manager bool) func(transferAction[U]) web.Handler {
	return func(handler transferAction[U]) web.Handler {
		return func(r *web.Request) *web.Response {
			var relation string
			if manager {
				relation = r.PathValue("relation")
			}
			resource, err := pg.resolveTransfer(r, relation)
			if err != nil {
				return web.Fail(err)
			}
			return handler(resource, pg.panel, r)
		}
	}
}
