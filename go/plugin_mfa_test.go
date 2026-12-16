package halogen_test

import (
	"context"
	"strconv"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/config"
	"go.laravel.com/crypt"
	"go.laravel.com/db"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
)

func TestMultiFactorAuthenticationChecksTheProfileAndUserAtBoot(t *testing.T) {
	m := accounts.NewMultiFactorAuthentication().App(accounts.NewAppAuthentication().Recoverable().RecoveryCodeCount(0)).
		Email(accounts.NewEmailAuthentication()).Email(accounts.NewEmailAuthentication().CodeExpiry(0)).
		Passkeys(accounts.NewPasskeyAuthentication())
	panel := halogen.NewPanel("admin", func() auth.Ability[member] { return func(context.Context, *member) error { return nil } }).
		Renderer(halogentest.NewFixtureRenderer()).MultiFactorAuthentication(m)
	err := panel.Check()
	for _, want := range []string{"Profile", "app_authentication_secret", "app_authentication_last_step", "app_authentication_recovery_codes", "RecoveryCodeCount", "has_email_authentication", "MailAddress", "CodeExpiry", "email provider twice", "passkeys column"} {
		if err == nil || !strings.Contains(err.Error(), want) {
			t.Errorf("missing %q in %v", want, err)
		}
	}
}

type passkeyMember struct {
	ID       int64                        `json:"id"`
	Passkeys *db.JSON[[]accounts.Passkey] `json:"-"`
}

func (m passkeyMember) AuthIdentifier() string  { return strconv.FormatInt(m.ID, 10) }
func (passkeyMember) AuthPassword() string      { return "" }
func (passkeyMember) AuthRememberToken() string { return "" }

func TestPasskeysNeedTheApplicationAtADomain(t *testing.T) {
	for url, problem := range map[string]string{
		"https://shop.example.com": "",
		"http://localhost:8000":    "",
		"http://127.0.0.1:8000":    `halogen: the admin panel's passkeys need an application URL whose host is a domain, such as https://example.com or http://localhost, but APP_URL is "http://127.0.0.1:8000"`,
	} {
		members := func() auth.Ability[passkeyMember] { return func(context.Context, *passkeyMember) error { return nil } }
		profile := halogen.NewPage[address]("Profile", members).
			Form(func(p *address) *form.Form { return form.New(form.NewTextInput(&p.Email)) }).
			MountFunc(func(context.Context, *passkeyMember) (*address, error) { return &address{}, nil }).
			SubmitFunc(func(context.Context, *passkeyMember, address) (*halogen.Notification, error) { return nil, nil })
		panel := halogen.NewPanel("admin", members).
			Renderer(halogentest.NewFixtureRenderer()).Profile(profile).
			MultiFactorAuthentication(accounts.NewMultiFactorAuthentication().Passkeys(accounts.NewPasskeyAuthentication()))
		app, err := laravel.New(laravel.Options{
			Packages: []laravel.Package{panel},
			Env: config.NewEnv(map[string]string{
				"APP_ENV": string(config.Testing), "APP_KEY": crypt.GenerateKey(crypt.AES256CBC), "APP_URL": url,
				"CACHE_STORE": "memory", "SESSION_DRIVER": "memory",
			}),
		})
		if problem == "" {
			if err != nil {
				t.Errorf("%s: %v", url, err)
				continue
			}
			_ = app.Close()
		} else if err == nil || !strings.Contains(err.Error(), problem) {
			t.Errorf("%s: %v", url, err)
		}
	}
}
