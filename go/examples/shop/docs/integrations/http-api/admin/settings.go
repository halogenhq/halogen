package admin

//#region integrations/http-api/settings
import (
	"go.laravel.com/rate"

	"halogenhq.dev/halogen/api"
)

// Settings searches the panel and raises both limits.
func Settings() *api.API {
	return api.New().
		Search().
		RateLimit(rate.PerMinute(300)).
		WriteRateLimit(rate.PerMinute(60))
}

//#endregion integrations/http-api/settings
