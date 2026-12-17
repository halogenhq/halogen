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
	// A running answer streams for long, so its requests only read the session, and hold no lock on it.
	reading(route).Prefix("/assistant/conversations").Name("assistant.conversations.").Group(func(route *routing.Router) {
		route.Get("/", p.indexConversations).Name("index")
		route.Post("/", p.storeConversation).Name("store")
		route.Get("/{conversation}", p.showConversation).Name("show")
		route.Patch("/{conversation}", p.updateConversation).Name("update")
		route.Delete("/{conversation}", p.destroyConversation).Name("destroy")
		route.Post("/{conversation}/messages", p.storeMessage).Name("messages")
		route.Post("/{conversation}/approvals", p.storeApprovals).Name("approvals")
		route.Get("/{conversation}/run", p.showRun).Name("run.show")
		route.Delete("/{conversation}/run", p.destroyRun).Name("run.destroy")
		route.Get("/{conversation}/calls/{call}", p.showCall).Name("calls.show")
		route.Get("/{conversation}/calls/{call}/screen", p.showCallScreen).Name("calls.screen")
		route.Get("/{conversation}/calls/{call}/screen/{part}", p.showCallScreenPart).Name("calls.screen.part")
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
