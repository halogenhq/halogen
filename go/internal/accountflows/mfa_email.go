package accountflows

import (
	"context"
	"crypto/rand"
	"fmt"
	"math/big"
	"strings"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/cache"
	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/hash"
	"go.laravel.com/mail"
	"go.laravel.com/rate"

	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/internal/accountsession"
	"halogenhq.dev/halogen/internal/names"
	"halogenhq.dev/halogen/internal/turn"
	"halogenhq.dev/halogen/schema"
)

type emailFactor struct{ m *MultiFactor }

func (emailFactor) ID() string                   { return "email" }
func (emailFactor) Label(context.Context) string { return "" }

func (f emailFactor) IsEnabled(user auth.Authenticatable) bool { return f.m.hasEmail(user) }

func (emailFactor) Input() schema.MultiFactorChallengeInput {
	return schema.MultiFactorChallengeInput{Type: schema.MultiFactorChallengeInputTypeCode, Length: new(6)}
}

func (f emailFactor) Prepare(ctx context.Context, challenge accountsession.Challenge) (accountsession.Prepared, error) {
	err := f.m.sendEmailCode(ctx, challenge)

	return accountsession.Prepared{CodeSent: err == nil}, err
}

func (f emailFactor) Verify(ctx context.Context, challenge accountsession.Challenge, answer string) (bool, error) {
	return f.m.VerifyEmailCode(ctx, challenge, answer)
}

type emailCode struct {
	Hash      string
	ExpiresAt time.Time
}

func stateKey(name string, challenge accountsession.Challenge) string {
	return names.CacheKey(name, challenge.Panel, challenge.User.AuthIdentifier(), challenge.Session)
}

// A code replaces the one of this browser alone, twice a minute per user.
func (m *MultiFactor) sendEmailCode(ctx context.Context, challenge accountsession.Challenge) error {
	if _, err := rate.Attempt(ctx, "halogen.email.send:"+challenge.Panel+":"+challenge.User.AuthIdentifier(), rate.PerMinute(2)); err != nil {
		return err
	}
	n, err := rand.Int(rand.Reader, big.NewInt(1000000))
	if err != nil {
		return err
	}
	code := fmt.Sprintf("%06d", n)
	digest, err := hash.Make(ctx, code)
	if err != nil {
		return err
	}
	ttl := m.settings.Email.CodeExpiry
	// The mail says how many minutes the code lasts, a part of one as a whole.
	minutes := int((ttl + time.Minute - 1) / time.Minute)
	key := stateKey("halogen.email.code", challenge)

	return turn.Run(ctx, key+":lock", 10*time.Second, 10*time.Second, func(ctx context.Context) error {
		if err := cache.Put(ctx, key, emailCode{digest, date.Now(ctx).Add(ttl)}, ttl); err != nil {
			return err
		}
		return mail.To(challenge.User.(mail.Recipient)).Locale(m.ReaderLocale(ctx, challenge.User)).Queue(ctx, accounts.EmailAuthenticationCode{Code: code, ExpiresInMinutes: minutes})
	})
}

// VerifyEmailCode spends a matching, unexpired code under its cache lock.
func (m *MultiFactor) VerifyEmailCode(ctx context.Context, challenge accountsession.Challenge, code string) (bool, error) {
	key := stateKey("halogen.email.code", challenge)
	var accepted bool
	err := turn.Run(ctx, key+":lock", 10*time.Second, 10*time.Second, func(ctx context.Context) error {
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

// SaveEmailAuthentication saves the user's choice after a code passed.
func (m *MultiFactor) SaveEmailAuthentication(ctx context.Context, user auth.Authenticatable, enabled bool) error {
	_, err := m.row(user).Update(ctx, db.Values{emailColumn: enabled})

	return err
}
