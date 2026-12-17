// Package ai holds what a resource opens to AI, its [Access], and the
// credentials with which a program acts as a user of a panel: the personal access tokens that a user creates on their profile, the
// panel's OAuth server, which AI clients connect through with the user's
// consent, and the scopes that both carry.
//
// A credential never reaches further than its user. What a call may do is what
// the resource opens, what the credential's [Grant] holds and what the user's
// policies allow, all three at once.
//
// [NewAccessTokens] and [NewOAuthServer] keep the credentials in tables of the
// application's database, whose migrations halogen:install --ai writes. The
// tables hold hashes: a token's plain text exists in the answer that creates
// it alone.
package ai

import (
	"context"
	"crypto/sha256"
	"encoding/hex"
	"time"

	"go.laravel.com/date"
	"go.laravel.com/db"
)

func hash(secret string) string {
	sum := sha256.Sum256([]byte(secret))

	return hex.EncodeToString(sum[:])
}

// To the connection's precision.
func now(ctx context.Context) time.Time {
	return date.Now(ctx).UTC().Truncate(db.From(ctx).TimePrecision())
}

// How long a credential that expired or was revoked stays in its table.
const kept = 24 * time.Hour
