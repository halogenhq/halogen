package halogen

import (
	"go.laravel.com/auth"
	"go.laravel.com/routing"
	"go.laravel.com/web"
)

// routes registers the panel's routes under its path, each named
// halogen.<panel>.<slug>.<verb> with Laravel's resource verbs: index,
// create, store, edit and update, and actions for the endpoint that runs a
// record's action. Every route runs the panel's own stack, and lets in the
// users whom the panel's access ability allows.
func (p *Panel[U]) routes(route *routing.Router) {
	route.Prefix(p.path).Name("halogen." + p.id + ".").Middleware(p.stack()...).Group(func(route *routing.Router) {
		route = route.Middleware(auth.Authenticate{}, web.MiddlewareFunc(p.admit))
		route.Get("/", p.home).Name("home")
		for _, resource := range p.resources {
			pages := &resourcePages[U]{panel: p, resource: resource}
			slug := resource.Labels().Slug
			route.Prefix("/" + slug).Name(slug + ".").Group(func(route *routing.Router) {
				route.Get("/", pages.index).Name("index")
				route.Get("/create", pages.create).Name("create")
				route.Post("/", pages.store).Name("store")
				route.Get("/{record}/edit", pages.edit).Name("edit")
				route.Match([]string{"PUT", "PATCH"}, "/{record}", pages.update).Name("update")
				route.Post("/{record}/actions/{action}", pages.action).Name("actions")
			})
		}
	})
}

// home sends the user to the first resource that they may list.
func (p *Panel[U]) home(r *web.Request) *web.Response {
	panel, err := p.panel(r)
	if err != nil {
		return web.Fail(err)
	}
	if url, ok := panel.HomeURL.Value(); ok {
		return web.Redirect(url)
	}

	return web.Fail(auth.DenyAsNotFound())
}

// routeName returns the name of a resource's route.
func (p *Panel[U]) routeName(slug, verb string) string {
	return "halogen." + p.id + "." + slug + "." + verb
}
