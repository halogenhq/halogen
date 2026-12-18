package halogen

import "go.laravel.com/routing"

// The assistant's routes and its saved screens', under the panel's path or
// its tenant's.
func (p *panel) assistantRoutes(route *routing.Router) {
	if p.ai.assistant == nil {
		return
	}
	// A running answer streams for long, so its requests only read the session, and hold no lock on it. A stream's request
	// accepts text/event-stream, and its errors go back as JSON whatever it accepts.
	reading(route).JSON().Prefix("/assistant/conversations").Name("assistant.conversations.").Group(func(route *routing.Router) {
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
		route.Get("/{conversation}/calls/{call}/screen/{part}", p.showCallScreenPart).Name("calls.screen.part")
	})
	// A screen's page ages the flash, as any page does.
	route.Get("/assistant/conversations/{conversation}/calls/{call}/screen", p.showCallScreen).Name("assistant.conversations.calls.screen")
	if p.ai.screens == nil {
		return
	}
	route.Prefix("/screens").Name("screens.").Group(func(route *routing.Router) {
		route.Get("/", p.indexScreens).Name("index")
		route.Post("/", p.storeScreen).Name("store")
		route.Get("/{screen}", p.showScreen).Name("show")
		route.Patch("/{screen}", p.updateScreen).Name("update")
		route.Delete("/{screen}", p.destroyScreen).Name("destroy")
		route.Get("/{screen}/{part}", p.showScreenPart).Name("part")
	})
}
