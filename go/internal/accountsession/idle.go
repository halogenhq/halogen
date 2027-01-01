package accountsession

import (
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/session"
)

// IdleLogoutKey is the session key of the limit in seconds that ended this
// browser's last login, until the next one.
const IdleLogoutKey = "halogen.idle_logout"

const expiredKey = "halogen.login_expired"

const activeKey = "halogen.active"

// When one whom the application logged in for a request came into the session, whose login nobody noted.
const enteredKey = "halogen.entered"

// PutActive keeps now as when the one whose ID is id, who may act as user,
// last did something.
func PutActive(session *session.Session, user auth.Authenticatable, id string, now time.Time) {
	note(session, activeKey, user, id, now)
}

// PutEntered keeps now as when the one whose ID is id, who may act as user,
// came into the session without a login.
func PutEntered(session *session.Session, user auth.Authenticatable, id string, now time.Time) {
	note(session, enteredKey, user, id, now)
	PutActive(session, user, id, now)
}

// ActiveAt returns when the one whose ID is id, who may act as user, last did
// something or logged in, and false where a remember cookie alone made the
// login.
func ActiveAt(session *session.Session, user auth.Authenticatable, id string) (time.Time, bool) {
	return notedAt(session, user, id, activeKey, LoggedInKey, enteredKey)
}

// LoggedInAt returns when the one whose ID is id, who may act as user, logged
// in, and false where a remember cookie alone made the login.
func LoggedInAt(session *session.Session, user auth.Authenticatable, id string) (time.Time, bool) {
	return notedAt(session, user, id, LoggedInKey, enteredKey)
}

// PutExpired keeps that the browser's login lasted as long as the panel
// allows.
func PutExpired(session *session.Session) {
	session.Put(expiredKey, true)
}

// HasExpired reports whether this browser's last login lasted as long as the
// panel allows.
func HasExpired(session *session.Session) bool {
	return session.Has(expiredKey)
}

// ForgetEnd drops why the browser's last login ended.
func ForgetEnd(session *session.Session) {
	session.Forget(IdleLogoutKey, expiredKey)
}

func note(session *session.Session, key string, user auth.Authenticatable, id string, now time.Time) {
	session.Put(KeyOf(key, user), Confirmed{User: id, Type: userType(user), At: now})
}

func notedAt(session *session.Session, user auth.Authenticatable, id string, keys ...string) (time.Time, bool) {
	var last time.Time
	for _, key := range keys {
		mark, ok := ConfirmedOf(session, key, user)
		if ok && mark.User == id && mark.Type == userType(user) && mark.At.After(last) {
			last = mark.At
		}
	}

	return last, !last.IsZero()
}
