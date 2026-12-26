package tests

import (
	"context"
	"strings"
	"testing"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

type nameOnly struct {
	Name string `json:"name"`
}

func TestTheBootRefusesASignUpWithoutTheLogin(t *testing.T) {
	page := accounts.NewRegistration(func(p *nameOnly) *form.Form { return form.New(form.NewTextInput(&p.Name)) },
		func(context.Context, nameOnly, string) (*models.User, error) { return nil, nil })
	err := halogen.NewPanel("admin", policies.ViewPanel).Renderer(react.New()).Registration(page).Check()
	const want = "halogen: registration: add the login field email to the registration form"
	if err == nil || !strings.HasSuffix(err.Error(), want) {
		t.Fatalf("the boot error is %v, want %s", err, want)
	}
}
