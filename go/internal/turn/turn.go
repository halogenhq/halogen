// Package turn runs a request's work under a cache lock.
package turn

import (
	"context"
	"time"

	"go.laravel.com/cache"
)

// Run runs work while it holds the lock name, for at most hold, and waits at
// most wait for it. The lock's own context is never canceled: a store that is
// canceled while it takes a lock can take it all the same, and nothing would
// then release it. Work doesn't start for a request that has gone.
func Run(ctx context.Context, name string, hold, wait time.Duration, work func(ctx context.Context) error) error {
	return cache.Lock(name, hold).BlockRun(context.WithoutCancel(ctx), wait, func(context.Context) error {
		if err := ctx.Err(); err != nil {
			return err
		}

		return work(ctx)
	})
}
