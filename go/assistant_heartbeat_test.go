package halogen

import (
	"context"
	"errors"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen/assistant"
)

type failingStore struct {
	ConversationStore
	running bool
	err     error
}

func (s failingStore) Write(context.Context, string, assistant.Written) (bool, error) {
	return s.running, s.err
}

func TestARunReportsABeatThatFailsAndGoesOn(t *testing.T) {
	gone := errors.New("the database went away")
	beat := func(store failingStore) (*laraveltest.Client, bool) {
		client, cancelled := laraveltest.New(t, laravel.Options{}), false
		x := &run{panel: &panel{}, answerID: "01k7xrwx0e4cmfrgz8f5t0xfjn", cancel: func() { cancelled = true }}
		x.panel.ai.conversations = store
		x.write(client.Context())

		return client, cancelled
	}
	client, cancelled := beat(failingStore{err: gone})
	if client.AssertReported(gone); cancelled {
		t.Error("a beat that fails ends the run")
	}
	if client, cancelled = beat(failingStore{}); !cancelled {
		t.Error("a run whose row was stopped goes on")
	}
	client.AssertNothingReported()
}
