// Package admin holds the examples for docs/production/deployment.md.
package admin

//#region production/deployment/session-lock
import (
	"time"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel holds a session for thirty seconds at most and makes the next write
// wait for five.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		SessionLock(30 * time.Second).
		SessionLockWait(5 * time.Second)
}

//#endregion production/deployment/session-lock
