package accountsession

import (
	"go.laravel.com/auth"
	"go.laravel.com/session"
)

// One login leaves one event, whichever of the application's panels and pages it came through.
const toldKey = "halogen.login_told"

// PutTold keeps that a panel told of the login of the one whose ID is id,
// who may act as user.
func PutTold(session *session.Session, user auth.Authenticatable, id string) {
	session.Put(KeyOf(toldKey, user), id)
}

// WasTold reports whether a panel told of the login of the one whose ID is
// id, who may act as user.
func WasTold(session *session.Session, user auth.Authenticatable, id string) bool {
	told, ok := session.Value[string](KeyOf(toldKey, user))

	return ok && told == id
}

// ForgetTold lets the next panel that user opens tell of their login.
func ForgetTold(session *session.Session, user auth.Authenticatable) {
	session.Forget(KeyOf(toldKey, user))
}
