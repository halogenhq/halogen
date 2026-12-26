package halogen

import (
	"strings"

	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
)

func resourceOrigin(r *web.Request, p *panel, res *resource) origin {
	name, params, _ := routeOf(res)
	at := originOf(r, p, name)
	if len(params) > 0 {
		at.Parent = r.PathValue("parent")
	}
	return at
}

func (p *panel) transferResource(at origin) *resource {
	if at.Parent == "" {
		return p.listAt(at.Resource)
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

func (pg *resourcePages) resolveTransfer(r *web.Request, relation string, transfer bind.Builtin) (*resource, error) {
	bound, err := pg.resolve(r)
	if err != nil {
		return nil, err
	}
	if relation != "" {
		return bound.managedTransfers(r, relation, transfer)
	}
	return bound.resource, nil
}

type transferAction func(*resource, *panel, *web.Request) *web.Response

func (pg *resourcePages) transferHandler(manager bool, transfer bind.Builtin) func(transferAction) web.Handler {
	return func(handler transferAction) web.Handler {
		return func(r *web.Request) *web.Response {
			var relation string
			if manager {
				relation = r.PathValue("relation")
			}
			resource, err := pg.resolveTransfer(r, relation, transfer)
			if err != nil {
				return web.Fail(err)
			}
			return handler(resource, pg.panel, r)
		}
	}
}

func (r *resource) dialogOptions() []*bind.DialogOptions {
	var options []*bind.DialogOptions
	if r.resolved.export != nil && r.resolved.export.Options != nil {
		options = append(options, r.resolved.export.Options)
	}
	if r.resolved.imports != nil && r.resolved.imports.Options != nil {
		options = append(options, r.resolved.imports.Options)
	}

	return options
}
