package auth

import (
	"context"
	"crypto/rand"
	"crypto/sha256"
	"fmt"
	"math/big"
	"strings"
	"time"

	"go.laravel.com/cache"
	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/hash"
	"go.laravel.com/mail"
	"go.laravel.com/rate"
	"go.laravel.com/web"
)

// EmailAuthentication offers a six-digit code by email.
type EmailAuthentication struct{ minutes int }

// NewEmailAuthentication gives a code four minutes to pass.
func NewEmailAuthentication() *EmailAuthentication { return &EmailAuthentication{minutes: 4} }

// CodeExpiryMinutes sets how long a mailed code lasts.
func (e *EmailAuthentication) CodeExpiryMinutes(minutes int) *EmailAuthentication {
	e.minutes = minutes
	return e
}

// EmailAuthenticationCode is the queued message that carries a sign-in code.
type EmailAuthenticationCode struct {
	Code             string
	ExpiresInMinutes int
}

// Build returns the sign-in email.
func (e EmailAuthenticationCode) Build() mail.Message {
	return mail.Message{
		Subject: "Your sign-in code",
		Text:    fmt.Sprintf("Enter %s to finish signing in. The code expires in %d minutes. If you didn't try to sign in, change your password.", e.Code, e.ExpiresInMinutes),
	}
}

type emailCode struct {
	Hash      string
	ExpiresAt time.Time
}

func (m *MultiFactorAuthentication[U]) emailKey(r *web.Request, panel string, user *U) string {
	return fmt.Sprintf("halogen.email.code:%s:%s:%x", panel, (*user).AuthIdentifier(), sha256.Sum256([]byte(r.Session().ID())))
}

// SendEmailCode replaces the code of this browser alone, twice a minute per user.
func (m *MultiFactorAuthentication[U]) SendEmailCode(r *web.Request, panel string, user *U) error {
	if _, err := rate.Attempt(r, "halogen.email.send:"+panel+":"+(*user).AuthIdentifier(), rate.PerMinute(2)); err != nil {
		return err
	}
	n, err := rand.Int(rand.Reader, big.NewInt(1000000))
	if err != nil {
		return err
	}
	code := fmt.Sprintf("%06d", n)
	digest, err := hash.Make(r, code)
	if err != nil {
		return err
	}
	ttl := time.Duration(m.email.minutes) * time.Minute
	key := m.emailKey(r, panel, user)
	return cache.Lock(key+":lock", 10*time.Second).BlockRun(r, 10*time.Second, func(ctx context.Context) error {
		if err := cache.Put(ctx, key, emailCode{digest, date.Now(ctx).Add(ttl)}, ttl); err != nil {
			return err
		}
		return mail.To(any(user).(mail.Recipient)).Queue(ctx, EmailAuthenticationCode{code, m.email.minutes})
	})
}

// VerifyEmailCode spends a matching, unexpired code under its cache lock.
func (m *MultiFactorAuthentication[U]) VerifyEmailCode(r *web.Request, panel string, user *U, code string) (bool, error) {
	key := m.emailKey(r, panel, user)
	var accepted bool
	err := cache.Lock(key+":lock", 10*time.Second).BlockRun(r, 10*time.Second, func(ctx context.Context) error {
		stored, found, err := cache.Get[emailCode](ctx, key)
		if err != nil || !found {
			return err
		}
		if date.Now(ctx).Before(stored.ExpiresAt) && hash.Check(strings.TrimSpace(code), stored.Hash) {
			accepted = true
			return cache.Forget(ctx, key)
		}
		return nil
	})
	return accepted && err == nil, err
}

// SaveEmailAuthentication persists the user's choice after a code passed.
func (m *MultiFactorAuthentication[U]) SaveEmailAuthentication(ctx context.Context, user *U, enabled bool) error {
	_, err := m.row(user).Update(ctx, db.Values{emailColumn: enabled})
	return err
}
