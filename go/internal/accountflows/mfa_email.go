package accountflows

import (
	"context"
	"crypto/rand"
	"crypto/sha256"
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
	"go.laravel.com/web"

	"halogenhq.dev/halogen/accounts"
)

type emailCode struct {
	Hash      string
	ExpiresAt time.Time
}

func (m *MultiFactor) emailKey(r *web.Request, panel string, user auth.Authenticatable) string {
	return fmt.Sprintf("halogen.email.code:%s:%s:%x", panel, user.AuthIdentifier(), sha256.Sum256([]byte(r.Session().ID())))
}

// SendEmailCode replaces the code of this browser alone, twice a minute per
// user.
func (m *MultiFactor) SendEmailCode(r *web.Request, panel string, user auth.Authenticatable) error {
	if _, err := rate.Attempt(r, "halogen.email.send:"+panel+":"+user.AuthIdentifier(), rate.PerMinute(2)); err != nil {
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
	ttl := m.settings.Email.CodeExpiry
	// The mail says how many minutes the code lasts, a part of one as a whole.
	minutes := int((ttl + time.Minute - 1) / time.Minute)
	key := m.emailKey(r, panel, user)

	return cache.Lock(key+":lock", 10*time.Second).BlockRun(r, 10*time.Second, func(ctx context.Context) error {
		if err := cache.Put(ctx, key, emailCode{digest, date.Now(ctx).Add(ttl)}, ttl); err != nil {
			return err
		}
		return mail.To(user.(mail.Recipient)).Queue(ctx, accounts.EmailAuthenticationCode{Code: code, ExpiresInMinutes: minutes})
	})
}

// VerifyEmailCode spends a matching, unexpired code under its cache lock.
func (m *MultiFactor) VerifyEmailCode(r *web.Request, panel string, user auth.Authenticatable, code string) (bool, error) {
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

// SaveEmailAuthentication saves the user's choice after a code passed.
func (m *MultiFactor) SaveEmailAuthentication(ctx context.Context, user auth.Authenticatable, enabled bool) error {
	_, err := m.row(user).Update(ctx, db.Values{emailColumn: enabled})

	return err
}
