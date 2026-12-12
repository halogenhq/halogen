package auth

import (
	"cmp"
	"context"
	"crypto/rand"
	"crypto/subtle"
	"slices"
	"time"

	"github.com/pquerna/otp/totp"
	"go.laravel.com/crypt"
	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/hash"
	"go.laravel.com/model"
)

// AppAuthentication accepts six-digit codes from an authenticator app.
type AppAuthentication struct {
	brand                       string
	recoverable, noRegeneration bool
	count                       int
}

// NewAppAuthentication returns app authentication without recovery codes.
func NewAppAuthentication() *AppAuthentication { return &AppAuthentication{count: 8} }

// BrandName names the issuer in the authenticator instead of the panel's brand.
func (a *AppAuthentication) BrandName(name string) *AppAuthentication {
	a.brand = name
	return a
}

// Recoverable gives the user eight single-use codes on setup by default.
func (a *AppAuthentication) Recoverable() *AppAuthentication {
	a.recoverable = true
	return a
}

// RecoveryCodeCount sets how many recovery codes to issue at once.
func (a *AppAuthentication) RecoveryCodeCount(count int) *AppAuthentication {
	a.count = count
	return a
}

// WithoutRecoveryCodeRegeneration keeps a user from replacing recovery codes.
func (a *AppAuthentication) WithoutRecoveryCodeRegeneration() *AppAuthentication {
	a.noRegeneration = true
	return a
}

// AppSecret returns a fresh setup key and its otpauth URL.
func (m *MultiFactorAuthentication[U]) AppSecret(brand, account string) (string, string, error) {
	key, err := totp.Generate(totp.GenerateOpts{Issuer: cmp.Or(m.app.brand, brand), AccountName: account, SecretSize: 20})
	if err != nil {
		return "", "", err
	}
	return key.Secret(), key.URL(), nil
}

// AppCode returns the code of the user's authenticator at the request's time.
func (m *MultiFactorAuthentication[U]) AppCode(ctx context.Context, user *U) (string, error) {
	return totp.GenerateCode(m.secret(user), date.Now(ctx))
}

func matchingStep(secret, code string, now time.Time) (int64, bool, error) {
	if secret == "" || len(code) != 6 {
		return 0, false, nil
	}
	for _, offset := range []time.Duration{0, -30 * time.Second, 30 * time.Second} {
		at := now.Add(offset)
		expected, err := totp.GenerateCode(secret, at)
		if err != nil {
			return 0, false, err
		}
		if subtle.ConstantTimeCompare([]byte(code), []byte(expected)) == 1 {
			return at.Unix() / 30, true, nil
		}
	}
	return 0, false, nil
}

// VerifyApp spends either an unused recovery code or a strictly later time step.
func (m *MultiFactorAuthentication[U]) VerifyApp(ctx context.Context, user *U, code, recovery string) (bool, error) {
	if m.secret(user) == "" {
		return false, nil
	}
	if recovery != "" {
		if !m.app.recoverable {
			return false, nil
		}
		var accepted bool
		err := db.Transaction(ctx, func(ctx context.Context) error {
			current, err := m.row(user).LockForUpdate().First(ctx)
			if err != nil {
				return err
			}
			codes := m.codes(&current)
			for i, digest := range codes {
				if hash.Check(recovery, digest) {
					remaining := slices.Delete(codes, i, i+1)
					_, err = m.row(user).Update(ctx, db.Values{recoveryColumn: crypt.NewEncrypted(remaining)})
					accepted = err == nil
					return err
				}
			}
			return nil
		})
		return accepted && err == nil, err
	}
	step, match, err := matchingStep(m.secret(user), code, date.Now(ctx))
	if err != nil || !match {
		return false, err
	}
	n, err := m.row(user).WhereNotNull(secretColumn).WhereGroup(func(q *model.Builder[U]) *model.Builder[U] {
		return q.WhereNull(stepColumn).OrWhere(stepColumn, "<", step)
	}).Update(ctx, db.Values{stepColumn: step})
	return n == 1, err
}

// EnableApp saves the encrypted secret, the confirmed step and any recovery hashes together.
func (m *MultiFactorAuthentication[U]) EnableApp(ctx context.Context, user *U, secret, code string) ([]string, bool, error) {
	step, match, err := matchingStep(secret, code, date.Now(ctx))
	if err != nil || !match {
		return nil, false, err
	}
	values := db.Values{secretColumn: crypt.NewEncrypted(secret), stepColumn: step}
	codes, err := m.recoveryCodes(ctx, values)
	if err != nil {
		return nil, false, err
	}
	n, err := m.row(user).WhereNull(secretColumn).Update(ctx, values)
	return codes, n == 1, err
}

func (m *MultiFactorAuthentication[U]) recoveryCodes(ctx context.Context, values db.Values) ([]string, error) {
	if !m.app.recoverable {
		return nil, nil
	}
	codes := make([]string, m.app.count)
	hashes := make([]string, m.app.count)
	for i := range codes {
		random := rand.Text()
		codes[i] = random[:10] + "-" + random[10:20]
		digest, err := hash.Make(ctx, codes[i])
		if err != nil {
			return nil, err
		}
		hashes[i] = digest
	}
	values[recoveryColumn] = crypt.NewEncrypted(hashes)
	return codes, nil
}

// RegenerateRecoveryCodes replaces all the user's recovery codes.
func (m *MultiFactorAuthentication[U]) RegenerateRecoveryCodes(ctx context.Context, user *U) ([]string, error) {
	values := db.Values{}
	codes, err := m.recoveryCodes(ctx, values)
	if err != nil {
		return nil, err
	}
	_, err = m.row(user).WhereNotNull(secretColumn).Update(ctx, values)
	return codes, err
}

// DisableApp removes both the authenticator and its recovery codes.
func (m *MultiFactorAuthentication[U]) DisableApp(ctx context.Context, user *U) error {
	values := db.Values{secretColumn: nil, stepColumn: nil}
	if m.app.recoverable {
		values[recoveryColumn] = nil
	}
	_, err := m.row(user).Update(ctx, values)
	return err
}
