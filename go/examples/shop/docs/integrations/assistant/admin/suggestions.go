package admin

import (
	"halogenhq.dev/halogen/assistant"

	"shop/models"
)

//#region integrations/assistant/suggestions-with

// AssistantForEachRole starts an admin and the rest of the team with questions of their own.
func AssistantForEachRole() *assistant.Assistant {
	return assistant.New().SuggestionsFunc(func(user *models.User) []string {
		if user.Role == models.RoleAdmin {
			return []string{"How did sales go this week?", "Which products run low?"}
		}

		return []string{"Which orders wait to ship?", "What did we ship today?"}
	})
}

//#endregion integrations/assistant/suggestions-with
