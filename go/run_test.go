package halogen

import (
	"context"
	"encoding/json/jsontext"
	"net/http"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// The application has no database, so a run that opens the panel's transaction fails.
func TestAProgramsRunLeavesThePanelsTransactionAsItsActionSays(t *testing.T) {
	client := laraveltest.New(t, laravel.Options{})
	panel := NewPanel("admin", func() auth.Ability[storyUser] { return func(context.Context, *storyUser) error { return nil } }).DatabaseTransactions()
	if problems := panel.engine.languages.boot(); len(problems) > 0 {
		t.Fatal(problems)
	}
	for name, alone := range map[string]bool{"ping": true, "ping-in-a-transaction": false} {
		var sent any
		ping := panelRun{panel: panel.engine, action: &bind.Action{
			Schema:              schema.Action{Name: name},
			Kind:                bind.ActionPage,
			WithoutTransactions: alone,
			Authorize:           func(context.Context, any) error { return nil },
			Prepare: func(_ context.Context, values map[string]jsontext.Value) (any, error) {
				return string(values["partner"]), nil
			},
			Handle: func(_ context.Context, _, input any) (*bind.Result, error) {
				sent = input
				return nil, nil
			},
		}}
		ready, err := ping.ready(submit(http.MethodPost, "").WithContext(auth.WithUser(client.Context(), &storyUser{ID: 1})), jsontext.Value(`{"partner":"anvil"}`), false)
		if err != nil {
			t.Fatal(err)
		}
		if _, err := ready.run(); (err == nil) != alone || (sent == `"anvil"`) != alone {
			t.Errorf("%s ran with %v: %v", name, sent, err)
		}
	}
}
