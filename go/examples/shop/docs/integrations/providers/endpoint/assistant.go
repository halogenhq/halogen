// Package endpoint holds the assistant on a compatible endpoint, for "Choose the assistant's provider".
package endpoint

//#region integrations/providers/compatible-endpoint
import "halogenhq.dev/halogen/assistant"

// Assistant answers on Groq's endpoint, under the key that the app keeps for it.
func Assistant(groqKey string) *assistant.Assistant {
	return assistant.New().Provider(
		assistant.NewOpenAICompatible("https://api.groq.com/openai/v1").
			APIKey(groqKey).
			DefaultModel("openai/gpt-oss-120b"),
	)
}

//#endregion integrations/providers/compatible-endpoint
