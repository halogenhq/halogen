package login

import (
	"context"
	"errors"
	"strings"

	"go.laravel.com/auth"
	"go.laravel.com/queue"
	"go.laravel.com/rate"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/schema"

	"demo/admin/newsroom"
	"demo/models"
)

// WatchForGuesses hears of each login that the website or a panel holds off
// after too many wrong passwords, and queues a warning to the address, at
// most one an hour.
func WatchForGuesses(ctx context.Context, e auth.LoginThrottled) error {
	login := strings.ToLower(e.Login)
	_, err := rate.Attempt(ctx, "guesses:"+login, rate.PerHour(1))
	if _, warned := errors.AsType[*rate.TooManyAttemptsError](err); warned {
		return nil
	}
	if err != nil {
		return err
	}
	// The job looks the address up, so the response takes as long for one that nobody has.
	_, err = queue.Dispatch(ctx, WarnOfGuesses{Login: login, IP: e.IP})

	return err
}

// WarnOfGuesses tells the staff member whose address is Login, if one has
// it, that someone at IP may be guessing their password.
type WarnOfGuesses struct {
	Login string
	IP    string
}

// Handle leaves the warning in the staff member's notifications.
func (j WarnOfGuesses) Handle(ctx context.Context) error {
	user, err := auth.ModelUsers[models.User]{}.FindByEmail(ctx, j.Login)
	if err != nil || user == nil {
		return err
	}

	return halogen.NewNotification(newsroom.Words.Label("login.held_off")).
		Body(newsroom.Words.LabelWith("login.held_off_body", map[string]string{"ip": j.IP})).
		Status(schema.StatusWarning).Icon(schema.IconKeyRound).
		SendToDatabase(ctx, user)
}
