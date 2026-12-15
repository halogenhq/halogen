package halogen_test

import (
	"context"
	"strings"
	"testing"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/halogentest"
)

func TestMultiFactorAuthenticationChecksTheProfileAndUserAtBoot(t *testing.T) {
	m := accounts.NewMultiFactorAuthentication[member]().App(accounts.NewAppAuthentication().Recoverable().RecoveryCodeCount(0)).
		Email(accounts.NewEmailAuthentication()).Email(accounts.NewEmailAuthentication().CodeExpiryMinutes(0))
	panel := halogen.NewPanel("admin", func() auth.Ability[member] { return func(context.Context, *member) error { return nil } }).
		Renderer(halogentest.NewFixtureRenderer()).MultiFactorAuthentication(m)
	err := panel.Check()
	for _, want := range []string{"Profile", "app_authentication_secret", "app_authentication_last_step", "app_authentication_recovery_codes", "RecoveryCodeCount", "has_email_authentication", "MailAddress", "CodeExpiryMinutes", "email provider twice"} {
		if err == nil || !strings.Contains(err.Error(), want) {
			t.Errorf("missing %q in %v", want, err)
		}
	}
}
