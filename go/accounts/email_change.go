package accounts

import (
	"context"
	"errors"
	"strconv"
	"strings"

	"go.laravel.com/auth"
	"go.laravel.com/config"
	"go.laravel.com/mail"

	"halogenhq.dev/halogen/internal/accountsession"
	"halogenhq.dev/halogen/internal/localize"
	"halogenhq.dev/halogen/internal/messages"
)

// HasEmailChangeVerification saves an address once its link passes, which
// halogen.Panel.EmailChangeVerification requires of the panel's users.
type HasEmailChangeVerification interface {
	auth.MustVerifyEmail
	mail.Recipient
	ChangeEmail(ctx context.Context, email string) error
}

// EmailChangeRequested records the pair of mails sent to the user.
type EmailChangeRequested struct{ Panel, Actor, IP string }

// EmailChanged records acceptance of a replacement address.
type EmailChanged struct{ Panel, Actor, IP string }

// EmailChangeReverted records a cancelled or reversed change.
type EmailChangeReverted struct{ Panel, Actor, IP string }

// EmailChangeVerification asks the proposed address to verify itself, in the
// language of the user who asked for the change.
type EmailChangeVerification struct{ URL, Email string }

// Build returns the verification mail.
func (verification EmailChangeVerification) Build(ctx context.Context) mail.Message {
	return mail.Message{
		Subject: messages.Message(ctx, "mail.email_change.subject"),
		Text: paragraphs(
			mailText(ctx, "mail.email_change.intro", verification.Email),
			verification.URL,
			mailExpiry(ctx, "mail.email_change.expiry", 60)+" "+messages.Message(ctx, "mail.email_change.unexpected"),
		),
	}
}

// EmailChangeNotice lets the original address cancel or undo a change, in
// the user's language.
type EmailChangeNotice struct{ URL, Email string }

// Build returns the security notice.
func (notice EmailChangeNotice) Build(ctx context.Context) mail.Message {
	return mail.Message{
		Subject: messages.Message(ctx, "mail.email_change_notice.subject"),
		Text: paragraphs(
			mailText(ctx, "mail.email_change_notice.intro", notice.Email),
			messages.Message(ctx, "mail.email_change_notice.unexpected"),
			notice.URL,
			mailExpiry(ctx, "mail.email_change_notice.expiry", 24),
		),
	}
}

func paragraphs(text ...string) string { return strings.Join(text, "\n\n") }

func mailText(ctx context.Context, key, email string) string {
	return localize.Replace(messages.Message(ctx, key), map[string]string{"app": config.From(ctx).App.Name, "email": email})
}

func mailExpiry(ctx context.Context, key string, count int) string {
	return localize.Replace(messages.Choice(ctx, key, count), map[string]string{"count": strconv.Itoa(count)})
}

// RequestEmailChange keeps the signed-in user's address until they follow
// the link sent to email, and sends the current address a link that undoes
// the change. It runs in a panel request whose panel has
// EmailChangeVerification, such as a profile's save, and needs what
// [RequirePasswordConfirmation] does.
func RequestEmailChange(ctx context.Context, user HasEmailChangeVerification, email string) error {
	scope := accountsession.From(ctx)
	if scope == nil || scope.Change == nil {
		return errors.New("halogen: RequestEmailChange needs the panel's EmailChangeVerification")
	}
	if user.AuthIdentifier() != auth.ID(ctx) {
		return auth.Deny("Only the signed-in user can change their address.")
	}
	if email == user.EmailForVerification() {
		return nil
	}
	if err := RequirePasswordConfirmation(ctx); err != nil {
		return err
	}

	return scope.Change(scope.Request.WithContext(ctx), user, email)
}
