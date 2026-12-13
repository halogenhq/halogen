// Package accountsession holds what a panel's account pages keep in the
// session, which halogentest seeds to start a test past them.
package accountsession

import "time"

// ConfirmedKey is the session key of the user's last password
// confirmation.
const ConfirmedKey = "halogen.password_confirmed"

// Confirmed is when the user whose ID is User last confirmed their
// password, or a second factor in its place.
type Confirmed struct {
	User string
	At   time.Time
}

// ImpersonatorKey is the session key of an impersonation.
const ImpersonatorKey = "halogen.impersonator"

// Impersonation is the user whose ID is Actor acting as the one whose ID is
// Target, from the panel at the path Panel.
type Impersonation struct{ Panel, Actor, Target string }
