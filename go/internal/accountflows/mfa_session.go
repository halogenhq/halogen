package accountflows

import (
	"context"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/crypt"
	"go.laravel.com/date"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/accountsession"
	"halogenhq.dev/halogen/internal/panelsession"
)

const (
	failedKey   = "halogen.multi_factor_challenge_failed"
	passedKey   = "halogen.multi_factor_challenge_passed"
	pendingKey  = "halogen.multi_factor_challenge"
	preparedKey = "halogen.multi_factor_prepared"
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
	return context.WithValue(ctx, passedUser{}, accountsession.Confirm(user, time.Time{}))
}

// HasPassed reports whether this browser completed the user's second step
// for the panel at the path panel, which an impersonation started there
// stands for.
func HasPassed(r *web.Request, panel string, user auth.Authenticatable) bool {
	if user.AuthIdentifier() == "" {
		return false
	}
	if accountsession.HasMark(r, r.Session(), passedKey, user) {
		return true
	}
	if acting, ok := r.Context().Value(passedUser{}).(accountsession.Confirmed); ok && acting.IsOf(user) {
		return true
	}
	state, ok := impersonation(r)

	return ok && state.Panel == panel
}

// Pass records the challenge on the session that the login regenerated.
func Pass(r *web.Request, user auth.Authenticatable) {
	Forget(r)
	accountsession.PutMark(r, r.Session(), passedKey, user)
}

// Forget clears the state of a second step that is under way.
func Forget(r *web.Request) {
	r.Session().Forget(pendingKey, preparedKey, failedKey, setupKey)
}

// ForgetPassed clears the second step's state as a user of user's type logs
// in, which leaves another type's.
func ForgetPassed(r *web.Request, user auth.Authenticatable) {
	Forget(r)
	r.Session().Forget(passedKey, accountsession.KeyOf(passedKey, user))
}

// The user whom the application's guard last let in to a panel with this
// session.
const enteredKey = "halogen.guarded"

// Enter gives the session another ID and CSRF token when the application's
// guard lets another user than its last one in to the panel whose ID is
// panel, as Laravel's session guard does when somebody logs in, and drops
// what the session holds without naming whose it is.
func (a *Accounts) Enter(r *web.Request, panel string) {
	user := a.users.Current(r)
	if user == nil {
		return
	}
	s, key, id := r.Session(), enteredKey+":"+panel, user.AuthIdentifier()
	last, known := s.Value[string](key)
	switch {
	case known && last == id:
		return
	case known:
		s.Regenerate()
		ForgetPassed(r, user)
		s.Forget(confirmationReturnKey, a.services.Intended, "url.intended")
		panelsession.ForgetAnswers(s)
	case panelsession.IsReadOnly(r):
		return
	}
	s.Put(key, id)
}

// The providers that got a challenge of the user whose mark is User ready in
// this session, by their IDs, with whether each sent a code.
type preparedFactors struct {
	User      string
	CodesSent map[string]bool
}

func wasPrepared(r *web.Request, user auth.Authenticatable, id string) (codeSent, prepared bool) {
	factors, _ := r.Session().Value[preparedFactors](preparedKey)
	if factors.User != accountsession.Mark(r, user) {
		return false, false
	}
	codeSent, prepared = factors.CodesSent[id]

	return codeSent, prepared
}

// A reload of the page then sends no other code.
func markPrepared(r *web.Request, user auth.Authenticatable, id string, codeSent bool) {
	factors, _ := r.Session().Value[preparedFactors](preparedKey)
	if mark := accountsession.Mark(r, user); factors.User != mark {
		factors = preparedFactors{User: mark, CodesSent: map[string]bool{}}
	}
	factors.CodesSent[id] = codeSent
	r.Session().Put(preparedKey, factors)
}

// NoteFailed notes that the panel refused an answer to user's challenge, and
// reports whether it had refused one before.
func NoteFailed(r *web.Request, user auth.Authenticatable) bool {
	mark := accountsession.Mark(r, user)
	failed, _ := r.Session().Value[string](failedKey)
	r.Session().Put(failedKey, mark)

	return failed == mark
}

// Begin remembers a passed password without logging the user in.
func Begin(r *web.Request, panel string, user auth.Authenticatable, remember bool) error {
	r.Session().Forget(failedKey)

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
func (m *MultiFactor) Pending(r *web.Request, panel string) (user auth.Authenticatable, remember, expired bool, err error) {
	if !r.Session().Has(pendingKey) {
		return nil, false, false, nil
	}
	value, ok := read(r, pendingKey, panel)
	if !ok {
		return nil, false, true, nil
	}
	user, err = m.users.Find(r, value.ID)
	if err != nil {
		return nil, false, false, err
	}
	if user == nil || value.Password != user.AuthPassword() || !m.IsEnabled(user) {
		return nil, false, true, nil
	}

	return user, value.Remember, false, nil
}
