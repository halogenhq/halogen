// Package auth configures a panel's second factor.
package auth

import (
	"errors"
	"fmt"
	"reflect"
	"slices"

	"go.laravel.com/auth"
	"go.laravel.com/crypt"
	"go.laravel.com/db"
	"go.laravel.com/mail"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

const (
	secretColumn   = "app_authentication_secret"
	stepColumn     = "app_authentication_last_step"
	recoveryColumn = "app_authentication_recovery_codes"
	emailColumn    = "has_email_authentication"
)

// MultiFactorAuthentication offers app and email codes, and the host's and
// the plugins' own providers, to a panel's users.
type MultiFactorAuthentication[U auth.Authenticatable] struct {
	app       *AppAuthentication
	email     *EmailAuthentication
	providers []MultiFactorAuthenticationProvider[U]
	order     []string
	required  func(*U) bool
	key       string
	fields    map[string][]int
}

// NewMultiFactorAuthentication returns a second step for users who enable a provider.
func NewMultiFactorAuthentication[U auth.Authenticatable]() *MultiFactorAuthentication[U] {
	return &MultiFactorAuthentication[U]{}
}

// App offers codes from an authenticator app.
func (m *MultiFactorAuthentication[U]) App(app *AppAuthentication) *MultiFactorAuthentication[U] {
	m.order = append(m.order, "app")
	m.app = app
	return m
}

// Email offers codes sent to the user's MailAddress.
func (m *MultiFactorAuthentication[U]) Email(email *EmailAuthentication) *MultiFactorAuthentication[U] {
	m.order = append(m.order, "email")
	m.email = email
	return m
}

// Required requires a second factor of every member.
func (m *MultiFactorAuthentication[U]) Required() *MultiFactorAuthentication[U] {
	return m.RequiredFor(func(*U) bool { return true })
}

// RequiredFor requires a second factor of users whom the policy names.
func (m *MultiFactorAuthentication[U]) RequiredFor(required func(*U) bool) *MultiFactorAuthentication[U] {
	m.required = required
	return m
}

// Check binds the provider columns at panel boot. Only the email switch may be public.
func (m *MultiFactorAuthentication[U]) Check() error {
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
	for i, id := range m.order {
		if slices.Contains(m.order[:i], id) {
			problems = append(problems, fmt.Errorf("multi-factor authentication lists the %s provider twice", id))
		}
		_, custom := m.ProviderOf(id)
		if !custom && ((id == "app" && m.app == nil) || (id == "email" && m.email == nil)) {
			problems = append(problems, fmt.Errorf("multi-factor authentication needs settings for %s", id))
		}
	}
	if len(m.order) == 0 {
		problems = append(problems, errors.New("multi-factor authentication needs at least one provider: add App, Email or a Provider"))
	}
	if m.app != nil {
		check(secretColumn, reflect.TypeFor[*crypt.Encrypted[string]]())
		check(stepColumn, reflect.TypeFor[*int64]())
		if m.app.recoverable {
			check(recoveryColumn, reflect.TypeFor[*crypt.Encrypted[[]string]]())
			if m.app.count < 1 {
				problems = append(problems, errors.New("RecoveryCodeCount must be positive"))
			}
		}
	}
	if m.email != nil {
		check(emailColumn, reflect.TypeFor[bool]())
		if _, ok := any(new(U)).(mail.Recipient); !ok {
			problems = append(problems, fmt.Errorf("%s needs MailAddress() mail.Address for email authentication", t))
		}
		if m.email.minutes < 1 {
			problems = append(problems, errors.New("CodeExpiryMinutes must be positive"))
		}
	}
	return errors.Join(problems...)
}

func (m *MultiFactorAuthentication[U]) row(user *U) *model.Builder[U] {
	return model.Query[U]().WhereEq(m.key, (*user).AuthIdentifier())
}

func (m *MultiFactorAuthentication[U]) secret(user *U) string {
	if m.app != nil {
		v := reflect.ValueOf(user).Elem().FieldByIndex(m.fields[secretColumn]).Interface().(*crypt.Encrypted[string])
		if v != nil {
			return v.Value
		}
	}
	return ""
}

func (m *MultiFactorAuthentication[U]) codes(user *U) []string {
	if m.app != nil && m.app.recoverable {
		v := reflect.ValueOf(user).Elem().FieldByIndex(m.fields[recoveryColumn]).Interface().(*crypt.Encrypted[[]string])
		if v != nil {
			return v.Value
		}
	}
	return nil
}

// State returns only the settings and counts the profile may show.
func (m *MultiFactorAuthentication[U]) State(user *U) schema.MultiFactorAuthenticationState {
	state := schema.MultiFactorAuthenticationState{IsRequired: m.IsRequired(user)}
	if m.app != nil {
		state.App = &schema.AppAuthenticationState{
			IsEnabled: m.secret(user) != "", CodeLength: 6,
			IsRecoverable: m.app.recoverable, CanRegenerateRecoveryCodes: m.app.recoverable && !m.app.noRegeneration,
			RecoveryCodesRemaining: int64(len(m.codes(user))),
		}
	}
	if m.email != nil {
		state.Email = &schema.EmailAuthenticationState{IsEnabled: m.hasEmail(user), CodeLength: 6}
	}
	return state
}

// IsRequired reports whether the user must set up a second factor.
func (m *MultiFactorAuthentication[U]) IsRequired(user *U) bool {
	return m.required != nil && m.required(user)
}

func (m *MultiFactorAuthentication[U]) hasEmail(user *U) bool {
	return m.email != nil && reflect.ValueOf(user).Elem().FieldByIndex(m.fields[emailColumn]).Bool()
}

// IsEnabled reports whether the user has a second factor.
func (m *MultiFactorAuthentication[U]) IsEnabled(user *U) bool {
	return len(m.Enabled(user)) > 0
}

// Enabled lists the IDs of the user's active providers in challenge order.
func (m *MultiFactorAuthentication[U]) Enabled(user *U) []string {
	var ids []string
	for _, id := range m.order {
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
func (m *MultiFactorAuthentication[U]) HasApp() bool { return m.app != nil }

// HasEmail reports whether the panel offers codes by email.
func (m *MultiFactorAuthentication[U]) HasEmail() bool { return m.email != nil }
