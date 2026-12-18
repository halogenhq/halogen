package admin

//#region integrations/assistant/limits
import (
	"time"

	"go.laravel.com/rate"

	"halogenhq.dev/halogen/assistant"
)

// LimitedAssistant holds each member of the team to five messages a minute
// and 200,000 tokens a day, and keeps a conversation for 30 days.
func LimitedAssistant() *assistant.Assistant {
	return assistant.New().
		RateLimit(rate.PerMinute(5)).
		DailyTokenBudget(200_000).
		MaxSteps(6).
		Retention(30 * 24 * time.Hour)
}

//#endregion integrations/assistant/limits
