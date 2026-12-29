// Package credentials holds what the panel reads of the stores of
// credentials that package ai declares.
package credentials

import (
	"context"
	"crypto/sha256"
	"encoding/hex"
	"time"

	"go.laravel.com/db"
)

// Tokens is an ai.AccessTokens's settings.
type Tokens struct {
	Table       string
	MaxLifetime time.Duration
}

// HasTable reports whether the database has the tokens' table.
func (t Tokens) HasTable(ctx context.Context) (bool, error) {
	return db.From(ctx).Schema().HasTable(ctx, t.Table)
}

// TokensBinding is the settings that an ai.AccessTokens holds.
type TokensBinding func() Tokens

// BindAccessTokens returns the settings.
func (b TokensBinding) BindAccessTokens() Tokens { return b() }

// OAuth is an ai.OAuthServer's settings.
type OAuth struct {
	// TablePrefix is what the names of the server's tables start with.
	TablePrefix string
	// Registration is whether clients may register themselves.
	Registration bool
}

// OAuthBinding is the settings that an ai.OAuthServer holds.
type OAuthBinding func() OAuth

// BindOAuthServer returns the settings.
func (b OAuthBinding) BindOAuthServer() OAuth { return b() }

// Hash returns the SHA-256 of secret, in lowercase hex, which is what a store
// keeps of it.
func Hash(secret string) string {
	sum := sha256.Sum256([]byte(secret))

	return hex.EncodeToString(sum[:])
}
