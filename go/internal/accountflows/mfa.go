package accountflows

import (
	"context"
	"errors"
	"fmt"
	"reflect"
	"slices"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/crypt"
	"go.laravel.com/db"
	"go.laravel.com/mail"

	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/internal/accountsession"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/internal/users"
	"halogenhq.dev/halogen/schema"
)

const (
	secretColumn   = "app_authentication_secret"
	stepColumn     = "app_authentication_last_step"
	recoveryColumn = "app_authentication_recovery_codes"
	emailColumn    = "has_email_authentication"
	passkeysColumn = "passkeys"
)

// MultiFactor is a panel's second factors: the settings of its
// accounts.MultiFactorAuthentication, and the user model's columns that
// they keep their state in, which Check binds.
type MultiFactor struct {
	users    users.Users
	settings accountsession.Factors
	factors  []factor
	key      string
	fields   map[string][]int
}

// A built-in factor's label is empty, since the panel's messages name it.
type factor interface {
	ID() string
	Label(ctx context.Context) string
	IsEnabled(user auth.Authenticatable) bool
	Input() schema.MultiFactorChallengeInput
	Prepare(ctx context.Context, challenge accountsession.Challenge) (accountsession.Prepared, error)
	Verify(ctx context.Context, challenge accountsession.Challenge, answer string) (bool, error)
}

// NewMultiFactor returns the second factors of users as settings has them.
func NewMultiFactor(users users.Users, settings accountsession.Factors) *MultiFactor {
	m := &MultiFactor{users: users, settings: settings}
	for _, id := range settings.Order {
		custom := slices.IndexFunc(settings.Providers, func(provider accountsession.Provider) bool { return provider.ID() == id })
		switch {
		case custom >= 0:
			m.factors = append(m.factors, settings.Providers[custom])
		case id == "app" && settings.App != nil:
			m.factors = append(m.factors, appFactor{m})
		case id == "email" && settings.Email != nil:
			m.factors = append(m.factors, emailFactor{m})
		case id == "passkey" && settings.Passkeys:
			m.factors = append(m.factors, passkeyFactor{m})
		}
	}

	return m
}

// Check binds the providers' columns of the user model, at the panel's
// boot. Only the email switch may be public.
func (m *MultiFactor) Check() error {
	t := m.users.Type()
	key, err := bind.KeyColumn(t)
	if err != nil {
		return err
	}
	m.key = key
	m.fields = make(map[string][]int)
	var problems []error
	check := func(name string, want reflect.Type) {
		for _, field := range db.Fields(t) {
			if field.Column != name {
				continue
			}
			f := t.FieldByIndex(field.Index)
			if f.Type == want && (name == emailColumn || f.Tag.Get("json") == "-") {
				m.fields[name] = field.Index
				return
			}
		}
		tag := ""
		if name != emailColumn {
			tag = " tagged json:\"-\""
		}
		problems = append(problems, fmt.Errorf("%s needs a %s column of type %s%s for multi-factor authentication", t, name, want, tag))
	}
	app, email := m.settings.App, m.settings.Email
	for i, id := range m.settings.Order {
		if slices.Contains(m.settings.Order[:i], id) {
			problems = append(problems, fmt.Errorf("multi-factor authentication lists the %s provider twice", id))
		}
		if m.factor(id) == nil {
			problems = append(problems, fmt.Errorf("multi-factor authentication needs settings for %s", id))
		}
	}
	if len(m.settings.Order) == 0 {
		problems = append(problems, errors.New("multi-factor authentication needs at least one provider: add App, Email, Passkeys or a Provider"))
	}
	if app != nil {
		check(secretColumn, reflect.TypeFor[*crypt.Encrypted[string]]())
		check(stepColumn, reflect.TypeFor[*int64]())
		if app.Recoverable {
			check(recoveryColumn, reflect.TypeFor[*crypt.Encrypted[[]string]]())
			if app.RecoveryCodeCount < 1 {
				problems = append(problems, errors.New("RecoveryCodeCount must be positive"))
			}
		}
	}
	if m.settings.Passkeys {
		check(passkeysColumn, reflect.TypeFor[*db.JSON[[]accounts.Passkey]]())
	}
	if email != nil {
		check(emailColumn, reflect.TypeFor[bool]())
		if _, ok := m.users.New().(mail.Recipient); !ok {
			problems = append(problems, fmt.Errorf("%s needs MailAddress() mail.Address for email authentication", t))
		}
		if email.CodeExpiry < time.Second {
			problems = append(problems, errors.New("CodeExpiry must be at least a second"))
		}
	}

	return errors.Join(problems...)
}

func (m *MultiFactor) row(user auth.Authenticatable) rows.Rows {
	return m.users.Rows().Where(m.key, "=", user.AuthIdentifier())
}

func (m *MultiFactor) secret(user auth.Authenticatable) string {
	if m.settings.App != nil {
		v := reflect.ValueOf(user).Elem().FieldByIndex(m.fields[secretColumn]).Interface().(*crypt.Encrypted[string])
		if v != nil {
			return v.Value
		}
	}

	return ""
}

func (m *MultiFactor) codes(user auth.Authenticatable) []string {
	if app := m.settings.App; app != nil && app.Recoverable {
		v := reflect.ValueOf(user).Elem().FieldByIndex(m.fields[recoveryColumn]).Interface().(*crypt.Encrypted[[]string])
		if v != nil {
			return v.Value
		}
	}

	return nil
}

// State returns only the settings and the counts that the profile may show.
func (m *MultiFactor) State(user auth.Authenticatable) schema.MultiFactorAuthenticationState {
	state := schema.MultiFactorAuthenticationState{}
	if app := m.settings.App; app != nil {
		state.App = &schema.AppAuthenticationState{
			IsEnabled: m.secret(user) != "", CodeLength: 6,
			IsRecoverable: app.Recoverable, CanRegenerateRecoveryCodes: app.Recoverable && !app.WithoutRecoveryCodeRegeneration,
			RecoveryCodesRemaining: int64(len(m.codes(user))),
		}
	}
	if m.settings.Email != nil {
		state.Email = &schema.EmailAuthenticationState{IsEnabled: m.hasEmail(user), CodeLength: 6}
	}
	if m.settings.Passkeys {
		state.Passkeys = registeredPasskeys(m.passkeys(user))
	}

	return state
}

// IsRequired reports whether user must set up a second factor.
func (m *MultiFactor) IsRequired(ctx context.Context, user auth.Authenticatable) (bool, error) {
	if m.settings.Required == nil {
		return false, nil
	}

	return m.settings.Required.Allows(m.users.With(ctx, user))
}

// Requirement returns the ability that requires a second factor, nil for
// none.
func (m *MultiFactor) Requirement() *users.Named {
	return m.settings.Required
}

func (m *MultiFactor) hasEmail(user auth.Authenticatable) bool {
	return m.settings.Email != nil && reflect.ValueOf(user).Elem().FieldByIndex(m.fields[emailColumn]).Bool()
}

// IsEnabled reports whether the user has a second factor.
func (m *MultiFactor) IsEnabled(user auth.Authenticatable) bool {
	return len(m.Enabled(user)) > 0
}

// Enabled lists the IDs of the user's active providers in the challenge's
// order.
func (m *MultiFactor) Enabled(user auth.Authenticatable) []string {
	var ids []string
	for _, factor := range m.factors {
		if factor.IsEnabled(user) {
			ids = append(ids, factor.ID())
		}
	}

	return ids
}

// HasApp reports whether the panel offers an authenticator app.
func (m *MultiFactor) HasApp() bool { return m.settings.App != nil }

// HasEmail reports whether the panel offers codes by email.
func (m *MultiFactor) HasEmail() bool { return m.settings.Email != nil }

// HasPasskeys reports whether the panel offers passkeys.
func (m *MultiFactor) HasPasskeys() bool { return m.settings.Passkeys }

// Providers returns the host's and the plugins' own providers, in the
// panel's order.
func (m *MultiFactor) Providers() []accountsession.Provider {
	return slices.Clone(m.settings.Providers)
}

func (m *MultiFactor) factor(id string) factor {
	at := slices.IndexFunc(m.factors, func(factor factor) bool { return factor.ID() == id })
	if at < 0 {
		return nil
	}

	return m.factors[at]
}

// AccountName is what the user's authenticator shows their account as:
// their email address, or their ID without one.
func AccountName(user auth.Authenticatable) string {
	if recipient, ok := user.(mail.Recipient); ok {
		return recipient.MailAddress().Email
	}

	return user.AuthIdentifier()
}
