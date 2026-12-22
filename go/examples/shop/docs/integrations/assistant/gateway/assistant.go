// Package gateway holds the assistant behind a gateway, for "Assistant".
package gateway

//#region integrations/assistant/gateway
import "halogenhq.dev/halogen/assistant"

// Assistant sends its messages through the company's gateway.
func Assistant(key string) *assistant.Assistant {
	return assistant.New().Provider(
		assistant.NewAnthropic(key).
			BaseURL("https://ai-gateway.example.com/v1").
			DefaultModel("claude-sonnet-5-5"),
	)
}

//#endregion integrations/assistant/gateway
