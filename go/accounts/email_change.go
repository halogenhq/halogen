package accounts

import (
	"context"
	"errors"

	"go.laravel.com/auth"
	"go.laravel.com/mail"

	"halogenhq.dev/halogen/internal/accountsession"
)

// HasEmailChangeVerification saves an address once its link passes, which
// halogen.Panel.EmailChangeVerification requires of the panel's users.
type HasEmailChangeVerification interface {
	auth.MustVerifyEmail
	mail.Recipient
	ChangeEmail(ctx context.Context, email string) error
}

// EmailChangeRequested records the pair of mails sent to the user.
type EmailChangeRequested struct{ Panel, Actor string }

// EmailChanged records acceptance of a replacement address.
type EmailChanged struct{ Panel, Actor, IP string }

// EmailChangeReverted records a cancelled or reversed change.
type EmailChangeReverted struct{ Panel, Actor, IP string }

// EmailChangeVerification asks the proposed address to verify itself.
type EmailChangeVerification struct{ URL, Email string }

// Build returns the verification mail.
func (verification EmailChangeVerification) Build(context.Context) mail.Message {
	return mail.Message{Subject: "Verify your new email address", Text: "Verify " + verification.Email + " within 60 minutes by opening this link:\n" + verification.URL}
}

// EmailChangeNotice lets the original address cancel or undo a change.
type EmailChangeNotice struct{ URL, Email string }

// Build returns the security notice.
func (notice EmailChangeNotice) Build(context.Context) mail.Message {
	return mail.Message{Subject: "Your email address is changing", Text: "A change to " + notice.Email + " was requested. Keep your original address by opening this link within 24 hours:\n" + notice.URL}
}

// RequestEmailChange keeps the signed-in user's address until they follow
// the link sent to email, and sends the current address a link that undoes
// the change. It runs in a panel request whose panel has
// EmailChangeVerification, such as a profile's save.
func RequestEmailChange(ctx context.Context, user HasEmailChangeVerification, email string) error {
	scope := accountsession.From(ctx)
	if scope == nil || scope.Change == nil {
		return errors.New("halogen: RequestEmailChange needs the panel's EmailChangeVerification")
	}
	if user.AuthIdentifier() != auth.ID(ctx) {
		return auth.Deny("Only the signed-in user can change their address.")
	}

	return scope.Change(scope.Request.WithContext(ctx), user, email)
}
