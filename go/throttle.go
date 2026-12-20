package halogen

import (
	"go.laravel.com/auth"
	"go.laravel.com/middleware"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/accountflows"
)

// networkThrottle counts a guest's requests by network, where Laravel for Go
// 0.4's Throttle counts them by the whole address.
type networkThrottle struct {
	limit middleware.Throttle
}

func throttlePerMinute(limit int, bucket string) networkThrottle {
	return networkThrottle{middleware.ThrottlePerMinute(limit).WithBucket(bucket)}
}

// Handle throttles the request of a user by their key, and any other by its network.
func (t networkThrottle) Handle(r *web.Request, next web.Next) *web.Response {
	limit := t.limit
	if auth.ID(r) == "" {
		limit = limit.WithKey("ip:" + accountflows.Network(r.IP()))
	}

	return limit.Handle(r, next)
}
