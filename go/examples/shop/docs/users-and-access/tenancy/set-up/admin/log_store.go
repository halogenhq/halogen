package admin

//#region users-and-access/tenancy/tenant-middleware
import (
	"go.laravel.com/log"
	"go.laravel.com/web"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/tenancy"

	"shop/models"
	"shop/policies"
)

// LogStore names the store on each line that the request logs.
func LogStore(r *web.Request, next web.Next) *web.Response {
	if store, ok := tenancy.ID(r); ok {
		return next(r.WithContext(log.With(r, "store", store)))
	}

	return next(r)
}

// LoggedPanel logs which store each request is for.
func LoggedPanel() *halogen.Panel[models.User] {
	return halogen.NewPanel("shops", policies.ViewPanel).
		Renderer(react.New()).
		Tenant[models.Store]().
		TenantMiddleware(web.MiddlewareFunc(LogStore))
}

//#endregion users-and-access/tenancy/tenant-middleware
