package accountflows

import (
	"errors"
	"fmt"
	"reflect"
	"slices"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/crypt"
	"go.laravel.com/db"
	"go.laravel.com/mail"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/internal/accountsession"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

const (
	secretColumn   = "app_authentication_secret"
	stepColumn     = "app_authentication_last_step"
	recoveryColumn = "app_authentication_recovery_codes"
	emailColumn    = "has_email_authentication"
)

// MultiFactor is a panel's second factors: the settings of its
// accounts.MultiFactorAuthentication, and the user model's columns that
// they keep their state in, which Check binds.
type MultiFactor[U auth.Authenticatable] struct {
	settings accountsession.Factors[U, accounts.MultiFactorAuthenticationProvider[U]]
	key      string
	fields   map[string][]int
}

// NewMultiFactor returns the second factors of m.
func NewMultiFactor[U auth.Authenticatable](m *accounts.MultiFactorAuthentication[U]) *MultiFactor[U] {
	return &MultiFactor[U]{settings: m.BindMultiFactorAuthentication()}
}

// Check binds the providers' columns of the user model, at the panel's
// boot. Only the email switch may be public.
func (m *MultiFactor[U]) Check() error {
	t := reflect.TypeFor[U]()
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
		_, custom := m.ProviderOf(id)
		if !custom && ((id == "app" && app == nil) || (id == "email" && email == nil)) {
			problems = append(problems, fmt.Errorf("multi-factor authentication needs settings for %s", id))
		}
	}
	if len(m.settings.Order) == 0 {
		problems = append(problems, errors.New("multi-factor authentication needs at least one provider: add App, Email or a Provider"))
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
	if email != nil {
		check(emailColumn, reflect.TypeFor[bool]())
		if _, ok := any(new(U)).(mail.Recipient); !ok {
			problems = append(problems, fmt.Errorf("%s needs MailAddress() mail.Address for email authentication", t))
		}
		if email.CodeExpiry < time.Second {
			problems = append(problems, errors.New("CodeExpiry must be at least a second"))
		}
	}

	return errors.Join(problems...)
}

func (m *MultiFactor[U]) row(user *U) *model.Builder[U] {
	return model.Query[U]().WhereEq(m.key, (*user).AuthIdentifier())
}

func (m *MultiFactor[U]) secret(user *U) string {
	if m.settings.App != nil {
		v := reflect.ValueOf(user).Elem().FieldByIndex(m.fields[secretColumn]).Interface().(*crypt.Encrypted[string])
		if v != nil {
			return v.Value
		}
	}

	return ""
}

func (m *MultiFactor[U]) codes(user *U) []string {
	if app := m.settings.App; app != nil && app.Recoverable {
		v := reflect.ValueOf(user).Elem().FieldByIndex(m.fields[recoveryColumn]).Interface().(*crypt.Encrypted[[]string])
		if v != nil {
			return v.Value
		}
	}

	return nil
}

// State returns only the settings and the counts that the profile may show.
func (m *MultiFactor[U]) State(user *U) schema.MultiFactorAuthenticationState {
	state := schema.MultiFactorAuthenticationState{IsRequired: m.IsRequired(user)}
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

	return state
}

// IsRequired reports whether the user must set up a second factor.
func (m *MultiFactor[U]) IsRequired(user *U) bool {
	return m.settings.Required != nil && m.settings.Required(user)
}

func (m *MultiFactor[U]) hasEmail(user *U) bool {
	return m.settings.Email != nil && reflect.ValueOf(user).Elem().FieldByIndex(m.fields[emailColumn]).Bool()
}

// IsEnabled reports whether the user has a second factor.
func (m *MultiFactor[U]) IsEnabled(user *U) bool {
	return len(m.Enabled(user)) > 0
}

// Enabled lists the IDs of the user's active providers in the challenge's
// order.
func (m *MultiFactor[U]) Enabled(user *U) []string {
	var ids []string
	for _, id := range m.settings.Order {
		provider, custom := m.ProviderOf(id)
		switch {
		case custom && provider.IsEnabled(user),
			!custom && id == "app" && m.secret(user) != "",
			!custom && id == "email" && m.hasEmail(user):
			ids = append(ids, id)
		}
	}

	return ids
}

// HasApp reports whether the panel offers an authenticator app.
func (m *MultiFactor[U]) HasApp() bool { return m.settings.App != nil }

// HasEmail reports whether the panel offers codes by email.
func (m *MultiFactor[U]) HasEmail() bool { return m.settings.Email != nil }

// Providers returns the host's and the plugins' own providers, in the
// panel's order.
func (m *MultiFactor[U]) Providers() []accounts.MultiFactorAuthenticationProvider[U] {
	return slices.Clone(m.settings.Providers)
}

// ProviderOf returns the host's or a plugin's provider whose ID is id.
func (m *MultiFactor[U]) ProviderOf(id string) (accounts.MultiFactorAuthenticationProvider[U], bool) {
	at := slices.IndexFunc(m.settings.Providers, func(provider accounts.MultiFactorAuthenticationProvider[U]) bool { return provider.ID() == id })
	if at < 0 {
		return nil, false
	}

	return m.settings.Providers[at], true
}
