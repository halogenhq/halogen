package admin

//#region integrations/http-api/settings
import (
	"halogenhq.dev/halogen/api"
)

// Settings searches the panel and raises both limits.
func Settings() *api.API {
	return api.New().
		Search().
		RateLimit(300).
		WriteRateLimit(60)
}

//#endregion integrations/http-api/settings
