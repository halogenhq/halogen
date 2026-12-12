package halogen_test

import (
	"context"
	"slices"
	"strings"
	"testing"

	"go.laravel.com/crypt"
	"go.laravel.com/mail"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/auth"
	"halogenhq.dev/halogen/halogentest"
)

type staffMember struct {
	member
	AppAuthenticationSecret   *crypt.Encrypted[string] `json:"-"`
	AppAuthenticationLastStep *int64                   `json:"-"`
	HasEmailAuthentication    bool
}

func (u staffMember) MailAddress() mail.Address { return mail.Address{Email: u.Email} }

func TestMultiFactorAuthenticationKeepsProviderOrder(t *testing.T) {
	m := auth.NewMultiFactorAuthentication[staffMember]().Email(auth.NewEmailAuthentication()).App(auth.NewAppAuthentication())
	if err := m.Check(); err != nil {
		t.Fatal(err)
	}
	user := &staffMember{HasEmailAuthentication: true, AppAuthenticationSecret: new(crypt.NewEncrypted("enabled"))}
	if got := m.Enabled(user); !slices.Equal(got, []string{"email", "app"}) {
		t.Fatalf("providers in challenge order: %v", got)
	}
}

func TestMultiFactorAuthenticationChecksTheProfileAndUserAtBoot(t *testing.T) {
	m := auth.NewMultiFactorAuthentication[member]().App(auth.NewAppAuthentication().Recoverable().RecoveryCodeCount(0)).
		Email(auth.NewEmailAuthentication()).Email(auth.NewEmailAuthentication().CodeExpiryMinutes(0))
	panel := halogen.NewPanel("admin", func(context.Context, *member) error { return nil }).
		Renderer(halogentest.NewFixtureRenderer()).MultiFactorAuthentication(m)
	err := panel.Check()
	for _, want := range []string{"Profile", "app_authentication_secret", "app_authentication_last_step", "app_authentication_recovery_codes", "RecoveryCodeCount", "has_email_authentication", "MailAddress", "CodeExpiryMinutes", "email provider twice"} {
		if err == nil || !strings.Contains(err.Error(), want) {
			t.Errorf("missing %q in %v", want, err)
		}
	}
}
