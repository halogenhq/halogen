package admin

//#region integrations/assistant/key-bindings
import "halogenhq.dev/halogen/assistant"

// AssistantOnModI opens with Cmd+I or Ctrl+I.
func AssistantOnModI() *assistant.Assistant {
	return assistant.New().KeyBindings("mod+i")
}

//#endregion integrations/assistant/key-bindings
