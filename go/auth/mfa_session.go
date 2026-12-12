package auth

import (
	"context"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/crypt"
	"go.laravel.com/date"
	"go.laravel.com/web"
)

const (
	passedKey   = "halogen.multi_factor_challenge_passed"
	pendingKey  = "halogen.multi_factor_challenge"
	preparedKey = "halogen.multi_factor_email_prepared"
	setupKey    = "halogen.multi_factor_setup"
)

type pending struct {
	ID, Panel, Password, Secret string
	Remember                    bool
	Expires                     time.Time
}

type passedUser struct{}

// WithMultiFactorChallengePassed records the second step on a context that
// acts as the user, as auth.WithUser records the first.
func WithMultiFactorChallengePassed(ctx context.Context, user auth.Authenticatable) context.Context {
	return context.WithValue(ctx, passedUser{}, user.AuthIdentifier())
}

// HasPassed reports whether this browser completed the user's second step.
func HasPassed(r *web.Request, user auth.Authenticatable) bool {
	id := user.AuthIdentifier()
	return id != "" && (r.Session().Get(passedKey) == id || r.Context().Value(passedUser{}) == id)
}

// Pass records the challenge on the session that login regenerated.
func Pass(r *web.Request, user auth.Authenticatable) {
	Forget(r)
	r.Session().Put(passedKey, user.AuthIdentifier())
}

// Forget clears second-factor state when a login starts or expires.
func Forget(r *web.Request) {
	r.Session().Forget(pendingKey, preparedKey, setupKey, passedKey)
}

// IsPrepared reports whether this challenge already requested email.
func IsPrepared(r *web.Request, user auth.Authenticatable) bool {
	return r.Session().Get(preparedKey) == user.AuthIdentifier()
}

// MarkPrepared keeps a page reload from requesting another code.
func MarkPrepared(r *web.Request, user auth.Authenticatable) {
	r.Session().Put(preparedKey, user.AuthIdentifier())
}

// Begin remembers a successful password check without logging the user in.
func Begin(r *web.Request, panel string, user auth.Authenticatable, remember bool) error {
	return store(r, pendingKey, pending{ID: user.AuthIdentifier(), Panel: panel, Password: user.AuthPassword(), Remember: remember})
}

// PrepareApp holds the setup secret until the user confirms it.
func PrepareApp(r *web.Request, panel string, secret string) error {
	return store(r, setupKey, pending{ID: auth.ID(r), Panel: panel, Secret: secret})
}

func store(r *web.Request, key string, value pending) error {
	value.Expires = date.Now(r).Add(10 * time.Minute)
	encrypted, err := crypt.Encrypt(r, value)
	if err == nil {
		r.Session().Put(key, encrypted)
	}
	return err
}

func read(r *web.Request, key, panel string) (pending, bool) {
	encrypted, ok := r.Session().Value[string](key)
	if !ok {
		return pending{}, false
	}
	value, err := crypt.Decrypt[pending](r, encrypted)
	return value, err == nil && value.Panel == panel && date.Now(r).Before(value.Expires)
}

// SetupSecret returns the active setup secret for the signed-in user.
func SetupSecret(r *web.Request, panel string) string {
	if value, ok := read(r, setupKey, panel); ok && value.ID == auth.ID(r) {
		return value.Secret
	}
	return ""
}

// Pending reloads the account and checks that its password and second step still stand.
func (m *MultiFactorAuthentication[U]) Pending(r *web.Request, panel string) (user *U, remember, expired bool, err error) {
	if !r.Session().Has(pendingKey) {
		return nil, false, false, nil
	}
	value, ok := read(r, pendingKey, panel)
	if !ok {
		return nil, false, true, nil
	}
	user, err = (auth.ModelUsers[U]{}).Find(r, value.ID)
	if err != nil {
		return nil, false, false, err
	}
	if user == nil || value.Password != (*user).AuthPassword() || !m.IsEnabled(user) {
		return nil, false, true, nil
	}
	return user, value.Remember, false, nil
}
