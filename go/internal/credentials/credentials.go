// Package credentials holds what the panel reads of the stores of
// credentials that package ai declares.
package credentials

import (
	"context"
	"time"

	"go.laravel.com/date"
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

// CountWithoutPanel returns how many tokens that are neither revoked nor
// expired have no panel, which every panel refuses.
func (t Tokens) CountWithoutPanel(ctx context.Context) (int, error) {
	now := date.Now(ctx).UTC().Truncate(db.From(ctx).TimePrecision())

	return db.Table(t.Table).WhereEq("panel", "").WhereNull("revoked_at").WhereGt("expires_at", now).Count(ctx)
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
