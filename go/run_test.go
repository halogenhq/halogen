package halogen

import (
	"context"
	"encoding/json/jsontext"
	"net/http"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/laraveltest"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/validate"
	"halogenhq.dev/halogen/schema"
)

type pingInput struct {
	Partner string `json:"partner"`
}

// The application has no database, so a run that opened the panel's transaction would fail.
func TestAProgramsRunLeavesThePanelsTransactionAsItsActionSays(t *testing.T) {
	client := laraveltest.New(t, laravel.Options{})
	panel := NewPanel("admin", func() auth.Ability[storyUser] { return func(context.Context, *storyUser) error { return nil } }).DatabaseTransactions()
	if problems := panel.engine.languages.boot(); len(problems) > 0 {
		t.Fatal(problems)
	}
	probe, in := bind.NewProbe[pingInput]()
	bound, err := form.New(form.NewTextInput(&in.Partner)).BindForm(probe)
	if err != nil {
		t.Fatal(err)
	}
	var pinged any
	ping := panelRun{panel: panel.engine, action: &bind.Action{
		Schema:              schema.Action{Name: "ping"},
		Kind:                bind.ActionPage,
		WithoutTransactions: true,
		Authorize:           func(context.Context, any) error { return nil },
		Inputs:              bound.Inputs,
		NewInput:            func() any { return new(pingInput) },
		Handle: func(_ context.Context, _, input any) (*bind.Result, error) {
			pinged = input
			return nil, nil
		},
	}}

	ready, err := ping.ready(submit(http.MethodPost, "").WithContext(auth.WithUser(client.Context(), &storyUser{ID: 1})), jsontext.Value(`{"partner":"anvil"}`), false)
	if err != nil {
		t.Fatal(err)
	}
	if _, err := ready.run(); err != nil || pinged != (pingInput{Partner: "anvil"}) {
		t.Errorf("the run pinged %v: %v", pinged, err)
	}
}

// A modal's run validates what its own check names, whatever the request that brought it asked.
func TestARunsModalValidatesAsTheRunAsks(t *testing.T) {
	probe, in := bind.NewProbe[pingInput]()
	bound, err := form.New(form.NewTextInput(&in.Partner).Required()).BindForm(probe)
	if err != nil {
		t.Fatal(err)
	}
	ping := &bind.Action{Inputs: bound.Inputs, NewInput: func() any { return new(pingInput) }}
	other := validate.Precognition{Only: []string{"other"}, Named: true}
	ctx := validate.WithPrecognition(requestContext(), other)

	if _, err := modalInput(ctx, ping, map[string]jsontext.Value{}, nil); web.StatusOf(err) != http.StatusUnprocessableEntity {
		t.Errorf("a run without its partner answers %v, not a 422", err)
	}
	if _, err := modalInput(ctx, ping, map[string]jsontext.Value{}, &other); err != nil {
		t.Errorf("a check of another field answers %v", err)
	}
}
