package accountflows

import (
	"cmp"
	"context"
	"crypto/rand"
	"crypto/subtle"
	"slices"
	"time"

	"github.com/pquerna/otp/totp"
	"go.laravel.com/auth"
	"go.laravel.com/crypt"
	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/hash"

	"halogenhq.dev/halogen/internal/accountsession"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/schema"
)

type appFactor struct{ m *MultiFactor }

func (appFactor) ID() string                   { return "app" }
func (appFactor) Label(context.Context) string { return "" }

func (f appFactor) IsEnabled(user auth.Authenticatable) bool { return f.m.secret(user) != "" }

func (appFactor) Input() schema.MultiFactorChallengeInput {
	return schema.MultiFactorChallengeInput{Type: schema.MultiFactorChallengeInputTypeCode, Length: new(6)}
}

func (appFactor) Prepare(context.Context, accountsession.Challenge) (accountsession.Prepared, error) {
	return accountsession.Prepared{}, nil
}

func (f appFactor) Verify(ctx context.Context, challenge accountsession.Challenge, answer string) (bool, error) {
	return f.m.VerifyApp(ctx, challenge.User, answer)
}

// AppSecret returns a fresh setup key and its otpauth URL, issued by the
// app's brand or else brand.
func (m *MultiFactor) AppSecret(brand, account string) (string, string, error) {
	key, err := totp.Generate(totp.GenerateOpts{Issuer: cmp.Or(m.settings.App.Brand, brand), AccountName: account, SecretSize: 20})
	if err != nil {
		return "", "", err
	}

	return key.Secret(), key.URL(), nil
}

// AppCode returns the code of the user's authenticator at the context's
// time.
func (m *MultiFactor) AppCode(ctx context.Context, user auth.Authenticatable) (string, error) {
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

// VerifyApp spends a strictly later time step.
func (m *MultiFactor) VerifyApp(ctx context.Context, user auth.Authenticatable, code string) (bool, error) {
	if m.secret(user) == "" {
		return false, nil
	}
	step, match, err := matchingStep(m.secret(user), code, date.Now(ctx))
	if err != nil || !match {
		return false, err
	}
	n, err := m.row(user).WhereNotNull(secretColumn).WhereGroup(func(q rows.Rows) rows.Rows {
		return q.WhereNull(stepColumn).OrWhere(stepColumn, "<", step)
	}).Update(ctx, db.Values{stepColumn: step})

	return n == 1, err
}

// HasRecovery reports whether the user has an unused recovery code.
func (m *MultiFactor) HasRecovery(user auth.Authenticatable) bool {
	return m.settings.App != nil && m.settings.App.Recoverable && m.secret(user) != "" && len(m.codes(user)) > 0
}

// SpendRecoveryCode spends an unused recovery code.
func (m *MultiFactor) SpendRecoveryCode(ctx context.Context, user auth.Authenticatable, code string) (bool, error) {
	if !m.HasRecovery(user) {
		return false, nil
	}
	var accepted bool
	err := db.Transaction(ctx, func(ctx context.Context) error {
		current, err := m.row(user).LockForUpdate().First(ctx)
		if err != nil {
			return err
		}
		codes := m.codes(current.(auth.Authenticatable))
		for i, digest := range codes {
			if hash.Check(code, digest) {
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

// EnableApp saves the encrypted secret, the confirmed step and any recovery
// hashes together.
func (m *MultiFactor) EnableApp(ctx context.Context, user auth.Authenticatable, secret, code string) ([]string, bool, error) {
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

func (m *MultiFactor) recoveryCodes(ctx context.Context, values db.Values) ([]string, error) {
	app := m.settings.App
	if !app.Recoverable {
		return nil, nil
	}
	codes := make([]string, app.RecoveryCodeCount)
	hashes := make([]string, app.RecoveryCodeCount)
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
func (m *MultiFactor) RegenerateRecoveryCodes(ctx context.Context, user auth.Authenticatable) ([]string, error) {
	values := db.Values{}
	codes, err := m.recoveryCodes(ctx, values)
	if err != nil {
		return nil, err
	}
	_, err = m.row(user).WhereNotNull(secretColumn).Update(ctx, values)

	return codes, err
}

// DisableApp removes both the authenticator and its recovery codes.
func (m *MultiFactor) DisableApp(ctx context.Context, user auth.Authenticatable) error {
	values := db.Values{secretColumn: nil, stepColumn: nil}
	if m.settings.App.Recoverable {
		values[recoveryColumn] = nil
	}
	_, err := m.row(user).Update(ctx, values)

	return err
}
