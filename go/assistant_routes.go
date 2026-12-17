package halogen

import (
	"net/http"

	"go.laravel.com/routing"
	"go.laravel.com/web"
)

// The assistant's routes and its saved screens', under the panel's path or
// its tenant's. Each answers 404 until its handler takes its place.
func (p *panel) assistantRoutes(route *routing.Router) {
	if p.ai.assistant == nil {
		return
	}
	missing := func(*web.Request) *web.Response { return web.Abort(http.StatusNotFound) }
	route.Prefix("/assistant/conversations").Name("assistant.conversations.").Group(func(route *routing.Router) {
		route.Get("/", missing).Name("index")
		route.Post("/", missing).Name("store")
		route.Get("/{conversation}", missing).Name("show")
		route.Patch("/{conversation}", missing).Name("update")
		route.Delete("/{conversation}", missing).Name("destroy")
		route.Post("/{conversation}/messages", missing).Name("messages")
		route.Post("/{conversation}/approvals", missing).Name("approvals")
		route.Get("/{conversation}/run", missing).Name("run.show")
		route.Delete("/{conversation}/run", missing).Name("run.destroy")
		route.Get("/{conversation}/calls/{call}", missing).Name("calls.show")
		route.Get("/{conversation}/calls/{call}/screen", missing).Name("calls.screen")
		route.Get("/{conversation}/calls/{call}/screen/{part}", missing).Name("calls.screen.part")
	})
	if p.ai.screens == nil {
		return
	}
	route.Prefix("/screens").Name("screens.").Group(func(route *routing.Router) {
		route.Get("/", missing).Name("index")
		route.Post("/", missing).Name("store")
		route.Get("/{screen}", missing).Name("show")
		route.Patch("/{screen}", missing).Name("update")
		route.Delete("/{screen}", missing).Name("destroy")
		route.Get("/{screen}/{part}", missing).Name("part")
	})
}
