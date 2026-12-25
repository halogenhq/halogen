package turn_test

import (
	"context"
	"errors"
	"testing"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/cache"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen/internal/turn"
	"halogenhq.dev/halogen/internal/turn/turntest"
)

func TestATurnCanceledWhileTheStoreTakesItsLockLeavesNone(t *testing.T) {
	store := turntest.New()
	client := laraveltest.New(t, laravel.Options{Cache: store})
	ctx, cancel := context.WithCancel(client.Context())
	store.Cancel = cancel
	err := turn.Run(ctx, "turn", time.Minute, time.Second, func(context.Context) error {
		t.Error("the work of a request that has gone ran")
		return nil
	})
	if !errors.Is(err, context.Canceled) {
		t.Errorf("the turn answered %v", err)
	}
	if held, err := cache.Lock("turn", time.Minute).IsLocked(client.Context()); held || err != nil {
		t.Errorf("the lock is held (%v), %v", held, err)
	}
}
