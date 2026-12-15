package accountflows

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

// WithChallengePassed records the second step on a context that acts as
// the user, as auth.WithUser records the first.
func WithChallengePassed(ctx context.Context, user auth.Authenticatable) context.Context {
	return context.WithValue(ctx, passedUser{}, user.AuthIdentifier())
}

// HasPassed reports whether this browser completed the user's second step.
func HasPassed(r *web.Request, user auth.Authenticatable) bool {
	id := user.AuthIdentifier()

	return id != "" && (r.Session().Get(passedKey) == id || r.Context().Value(passedUser{}) == id)
}

// Pass records the challenge on the session that the login regenerated.
func Pass(r *web.Request, user auth.Authenticatable) {
	Forget(r)
	r.Session().Put(passedKey, user.AuthIdentifier())
}

// Forget clears the second step's state when a login starts or expires.
func Forget(r *web.Request) {
	r.Session().Forget(pendingKey, preparedKey, setupKey, passedKey)
}

// IsPrepared reports whether this challenge already sent its code by email.
func IsPrepared(r *web.Request, user auth.Authenticatable) bool {
	return r.Session().Get(preparedKey) == user.AuthIdentifier()
}

// MarkPrepared keeps a page reload from sending another code.
func MarkPrepared(r *web.Request, user auth.Authenticatable) {
	r.Session().Put(preparedKey, user.AuthIdentifier())
}

// Begin remembers a passed password without logging the user in.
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

// SetupSecret returns the signed-in user's setup secret while it lasts.
func SetupSecret(r *web.Request, panel string) string {
	if value, ok := read(r, setupKey, panel); ok && value.ID == auth.ID(r) {
		return value.Secret
	}

	return ""
}

// Pending reloads the account whose password passed and checks that its
// password and second step still stand.
func (m *MultiFactor[U]) Pending(r *web.Request, panel string) (user *U, remember, expired bool, err error) {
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
