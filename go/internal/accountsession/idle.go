package accountsession

import (
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/session"
)

// IdleLogoutKey is the session key of the limit in seconds that ended this
// browser's last login, until the next one.
const IdleLogoutKey = "halogen.idle_logout"

const activeKey = "halogen.active"

// PutActive keeps now as when the one whose ID is id, who may act as user,
// last did something.
func PutActive(session *session.Session, user auth.Authenticatable, id string, now time.Time) {
	session.Put(KeyOf(activeKey, user), Confirmed{User: id, Type: userType(user), At: now})
}

// ActiveAt returns when the one whose ID is id, who may act as user, last did
// something or logged in, and false where a remember cookie alone made the
// login.
func ActiveAt(session *session.Session, user auth.Authenticatable, id string) (time.Time, bool) {
	var last time.Time
	for _, key := range []string{activeKey, LoggedInKey} {
		mark, ok := ConfirmedOf(session, key, user)
		if ok && mark.User == id && mark.Type == userType(user) && mark.At.After(last) {
			last = mark.At
		}
	}

	return last, !last.IsZero()
}
