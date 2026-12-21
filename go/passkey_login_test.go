package halogen_test

import (
	"context"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/config"
	"go.laravel.com/crypt"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
)

func TestTheFirstPanelWithAPasskeyLoginOnAHostAnswersItsPasskeyEndpoints(t *testing.T) {
	members := func() auth.Ability[passkeyMember] { return func(context.Context, *passkeyMember) error { return nil } }
	panel := func(id string) *halogen.Panel[passkeyMember] {
		profile := halogen.NewPage[address]("Profile", members).
			Form(func(p *address) *form.Form { return form.New(form.NewTextInput(&p.Email)) }).
			MountFunc(func(context.Context, *passkeyMember) (*address, error) { return &address{}, nil }).
			SubmitFunc(func(context.Context, *passkeyMember, address) (*halogen.Notification, error) { return nil, nil })

		return halogen.NewPanel(id, members).Renderer(halogentest.NewFixtureRenderer()).Profile(profile).
			MultiFactorAuthentication(accounts.NewMultiFactorAuthentication().Passkeys(accounts.NewPasskeyAuthentication())).
			PasskeyLogin()
	}
	client := laraveltest.New(t, laravel.Options{
		Packages: []laravel.Package{panel("admin"), panel("staff")},
		Env: config.NewEnv(map[string]string{
			"APP_ENV": string(config.Testing), "APP_KEY": crypt.GenerateKey(crypt.AES256CBC), "APP_URL": "http://example.com",
			"CACHE_STORE": "memory", "SESSION_DRIVER": "memory",
		}),
	})

	profile := "http://example.com/admin/profile"
	client.Get("/.well-known/passkey-endpoints").AssertOK().
		AssertJSON(map[string]string{"enroll": profile, "manage": profile}).
		AssertHeader("Cache-Control", "public, max-age=3600")
}
