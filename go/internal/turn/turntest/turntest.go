// Package turntest is a cache store whose locks outlive the request that
// asked for them.
package turntest

import (
	"cmp"
	"context"
	"time"

	"go.laravel.com/cache"
)

// Store takes the lock of a request that is canceled before the answer, as
// a database can.
type Store struct {
	cache.Store
	// Cancel cancels the request that takes a lock, once the lock is taken.
	Cancel context.CancelFunc
}

// New returns a Store in memory.
func New() *Store { return &Store{Store: cache.NewMemoryStore()} }

// AcquireLock takes the lock and answers as a canceled request sees it.
func (s *Store) AcquireLock(ctx context.Context, name, owner string, ttl time.Duration) (bool, error) {
	acquired, err := s.Store.AcquireLock(context.WithoutCancel(ctx), name, owner, ttl)
	if s.Cancel != nil {
		s.Cancel()
	}

	return acquired, cmp.Or(err, ctx.Err())
}
