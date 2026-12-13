// Package metrics holds the request timing of the Go edition's page "Add
// panel middleware" (docs/go/panels/middleware.md).
package metrics

//#region panels/middleware/1
import (
	"fmt"
	"time"

	"go.laravel.com/web"
)

// Timing reports how long the rest of the request took in the
// Server-Timing header.
type Timing struct{}

func (Timing) Handle(r *web.Request, next web.Next) *web.Response {
	started := time.Now()
	res := next(r)
	res.Header.Set("Server-Timing", fmt.Sprintf("app;dur=%d", time.Since(started).Milliseconds()))

	return res
}

//#endregion panels/middleware/1
