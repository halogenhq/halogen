package ai

import (
	"context"
	"crypto/subtle"
	"errors"
	"fmt"
	"hash/crc32"
	"net/http"
	"strings"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/db"
	"go.laravel.com/event"
	"go.laravel.com/str"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/accountsession"
	"halogenhq.dev/halogen/internal/credentials"
	"halogenhq.dev/halogen/internal/dialect"
)

const defaultMaxLifetime = 90 * 24 * time.Hour

type tokensBinding = credentials.TokensBinding

// AccessTokens keeps the users' personal access tokens in a table of the
// application's database, which a panel takes with AccessTokens. Several
// panels may share one table: each token belongs to the panel that issued it,
// which alone accepts it.
//
// A token is a prefix, its row's ULID, 40 random letters and digits, and the
// CRC32 of both, by which a secret scanner checks a leaked one offline. The
// table holds the SHA-256 of the random part.
type AccessTokens struct {
	tokensBinding

	table       string
	prefix      string
	maxLifetime time.Duration
}

// NewAccessTokens returns the tokens kept in table, such as
// "halogen_access_tokens", whose columns are id (a ULID), user_id, panel,
// name, token_hash, scopes (JSON), expires_at, last_used_at, revoked_at and
// created_at.
func NewAccessTokens(table string) *AccessTokens {
	t := &AccessTokens{table: table, prefix: "halogen_", maxLifetime: defaultMaxLifetime}
	t.tokensBinding = func() credentials.Tokens {
		return credentials.Tokens{Table: t.table, MaxLifetime: t.maxLifetime}
	}

	return t
}

// Prefix starts the tokens with prefix, such as "shop_", in place of
// halogen_, so that a scanner tells whose a leaked token is. The tokens that
// were created under another prefix keep working.
func (t *AccessTokens) Prefix(prefix string) *AccessTokens {
	t.prefix = prefix

	return t
}

// MaxLifetime sets the longest that a token lasts, 90 days unless set. Every
// token expires.
func (t *AccessTokens) MaxLifetime(lifetime time.Duration) *AccessTokens {
	t.maxLifetime = lifetime

	return t
}

// AccessToken is a user's personal access token as its table keeps it, without
// its plain text or its hash.
type AccessToken struct {
	// ID is the token's ULID, which its plain text holds.
	ID string
	// User is its user's key.
	User string
	// Panel is the panel that issued it, the only one that accepts it, by its
	// path after its domain, such as /admin or admin.example.com/. It is empty
	// for a token issued before tokens belonged to their panel, which no panel
	// accepts.
	Panel string
	// Name is the name that the user gave it, such as the client it is for.
	Name string
	// Grant is what it lets a client ask for.
	Grant Grant
	// LastUsedAt is when it last authenticated a request, to the minute, nil
	// for one that never did.
	LastUsedAt *time.Time
	// ExpiresAt is when it stops working.
	ExpiresAt time.Time
	// CreatedAt is when it was created.
	CreatedAt time.Time
}

// TokenOptions is a token to create.
type TokenOptions struct {
	// Name is the token's name.
	Name string
	// Grant is what the token lets a client ask for, at least one scope.
	Grant Grant
	// ExpiresIn is how long the token lasts, the longest lifetime when zero.
	ExpiresIn time.Duration
}

// CreatedAccessToken is a token that was just created, the only value that
// ever holds its plain text. It prints without it.
type CreatedAccessToken struct {
	AccessToken

	plainText string
}

// PlainText returns the token that a client sends as Authorization: Bearer.
// Answer it once, under Cache-Control: no-store.
func (t CreatedAccessToken) PlainText() string { return t.plainText }

// String returns the token's ID and name, so that a log never holds its plain
// text.
func (t CreatedAccessToken) String() string {
	return fmt.Sprintf("the access token %s, %q", t.ID, t.Name)
}

// GoString returns what String does.
func (t CreatedAccessToken) GoString() string { return t.String() }

// ErrTokenWithoutPanel is what Authenticate returns for a token issued
// before tokens belonged to their panel, which no panel accepts: its user
// creates a new one.
var ErrTokenWithoutPanel = errors.New("halogen: the token was issued before tokens belonged to a panel, and no panel accepts it")

type tokenRow struct {
	ID         string
	UserID     string
	Panel      string
	Name       string
	TokenHash  string
	Scopes     db.JSON[Grant]
	ExpiresAt  time.Time
	LastUsedAt *time.Time
	RevokedAt  *time.Time
	CreatedAt  time.Time
}

func (r tokenRow) token() AccessToken {
	return AccessToken{
		ID: r.ID, User: r.UserID, Panel: r.Panel, Name: r.Name, Grant: r.Scopes.V,
		LastUsedAt: r.LastUsedAt, ExpiresAt: r.ExpiresAt, CreatedAt: r.CreatedAt,
	}
}

func (t *AccessTokens) mine(panel, user string) *db.Query {
	return db.Table(t.table).WhereEq("user_id", user).WhereEq("panel", panel).WhereNull("revoked_at")
}

// Create stores token as one of the tokens of the user whose key is user, which
// the panel at panel, its path after its domain, alone accepts. It refuses a
// token without a scope, and one that would outlast the longest lifetime, with
// a 422. It dispatches [AccessTokenCreated].
func (t *AccessTokens) Create(ctx context.Context, panel, user string, token TokenOptions) (CreatedAccessToken, error) {
	if token.Grant.IsEmpty() {
		return CreatedAccessToken{}, web.Errorf(http.StatusUnprocessableEntity, "An access token needs at least one scope.")
	}
	lifetime := token.ExpiresIn
	if lifetime == 0 {
		lifetime = t.maxLifetime
	}
	if lifetime < 0 || lifetime > t.maxLifetime {
		return CreatedAccessToken{}, web.Errorf(http.StatusUnprocessableEntity, "An access token expires after its creation, within the panel's longest token lifetime.")
	}
	at, secret := dialect.Now(ctx), str.Random(secretLength)
	created := AccessToken{
		ID: str.ULID(), User: user, Panel: panel, Name: token.Name, Grant: token.Grant, ExpiresAt: at.Add(lifetime), CreatedAt: at,
	}
	err := db.Table(t.table).Insert(ctx, db.Values{
		"id":           created.ID,
		"user_id":      user,
		"panel":        panel,
		"name":         created.Name,
		"token_hash":   credentials.Hash(secret),
		"scopes":       db.NewJSON(created.Grant),
		"expires_at":   created.ExpiresAt,
		"last_used_at": nil,
		"revoked_at":   nil,
		"created_at":   at,
	})
	if err != nil {
		return CreatedAccessToken{}, err
	}
	dispatch(ctx, AccessTokenCreated{
		Panel: panelPath(panel), Actor: user, Token: created.ID, Name: created.Name, Grant: created.Grant, ExpiresAt: created.ExpiresAt, IP: requestIP(ctx),
	})

	return CreatedAccessToken{AccessToken: created, plainText: plainText(t.prefix, created.ID, secret)}, nil
}

// Authenticate returns the token that bearer, the credential of a request's
// Authorization header, is at the panel at panel, or nil for one that is
// malformed, unknown, expired, revoked or another panel's, and
// ErrTokenWithoutPanel for one without a panel. A malformed one reads no row.
// It records the token's use at most once a minute.
func (t *AccessTokens) Authenticate(ctx context.Context, panel, bearer string) (*AccessToken, error) {
	id, secret, ok := parseToken(bearer)
	if !ok {
		return nil, nil
	}
	rows, err := db.Table(t.table).WhereEq("id", id).Limit(1).Get[tokenRow](ctx)
	if err != nil || len(rows) == 0 {
		return nil, err
	}
	row, at := rows[0], dialect.Now(ctx)
	matches := subtle.ConstantTimeCompare([]byte(credentials.Hash(secret)), []byte(row.TokenHash)) == 1
	if !matches || row.RevokedAt != nil || !row.ExpiresAt.After(at) {
		return nil, nil
	}
	if row.Panel == "" {
		return nil, ErrTokenWithoutPanel
	}
	if row.Panel != panel {
		return nil, nil
	}
	token := row.token()
	if token.LastUsedAt == nil || !token.LastUsedAt.Add(time.Minute).After(at) {
		// The request is authenticated whether or not its use is recorded.
		if _, err := db.Table(t.table).WhereEq("id", id).Update(ctx, db.Values{"last_used_at": at}); err != nil {
			laravel.Report(ctx, err)
		} else {
			token.LastUsedAt = &at
		}
	}

	return &token, nil
}

// List returns user's tokens of the panel at panel that aren't revoked, the
// newest first, the expired ones among them.
func (t *AccessTokens) List(ctx context.Context, panel, user string) ([]AccessToken, error) {
	rows, err := t.mine(panel, user).OrderByDesc("created_at").OrderByDesc("id").Get[tokenRow](ctx)
	if err != nil {
		return nil, err
	}
	tokens := make([]AccessToken, len(rows))
	for i, row := range rows {
		tokens[i] = row.token()
	}

	return tokens, nil
}

// Revoke stops user's token id of the panel at panel at its next request, on
// behalf of the user whose key is actor, and reports whether user had it:
// another user's token, another panel's, or one revoked already, isn't theirs.
// It dispatches [AccessTokenRevoked] for one that they had.
func (t *AccessTokens) Revoke(ctx context.Context, panel, actor, user, id string) (bool, error) {
	rows, err := t.mine(panel, user).WhereEq("id", id).Get[tokenRow](ctx)
	if err != nil || len(rows) == 0 {
		return false, err
	}
	revoked, err := t.mine(panel, user).WhereEq("id", id).Update(ctx, db.Values{"revoked_at": dialect.Now(ctx)})
	if err != nil || revoked == 0 {
		return false, err
	}
	dispatch(ctx, AccessTokenRevoked{Panel: panelPath(panel), Actor: actor, User: user, Token: id, Name: rows[0].Name, IP: requestIP(ctx)})

	return true, nil
}

func requestIP(ctx context.Context) string {
	if scope := accountsession.From(ctx); scope != nil {
		return scope.Request.IP()
	}

	return ""
}

// The events name a panel by its path alone, and the table by its domain too.
func panelPath(panel string) string {
	return panel[max(0, strings.Index(panel, "/")):]
}

func dispatch(ctx context.Context, e interface{ log(ctx context.Context) }) {
	e.log(ctx)
	if err := event.Dispatch(ctx, e); err != nil {
		laravel.Report(ctx, err)
	}
}

// ForgetUser deletes user's tokens in every panel, and returns how many.
func (t *AccessTokens) ForgetUser(ctx context.Context, user string) (int64, error) {
	return db.Table(t.table).WhereEq("user_id", user).Delete(ctx)
}

// Prune deletes the tokens that expired or were revoked more than a day ago,
// and returns how many.
func (t *AccessTokens) Prune(ctx context.Context) (int, error) {
	before := dialect.Now(ctx).Add(-kept)
	deleted, err := db.Table(t.table).WhereLt("expires_at", before).OrWhereLt("revoked_at", before).Delete(ctx)

	return int(deleted), err
}

const (
	idLength       = 26
	secretLength   = 40
	checksumLength = 8
)

func plainText(prefix, id, secret string) string {
	return prefix + id + secret + checksum(id+secret)
}

func checksum(body string) string {
	return fmt.Sprintf("%08x", crc32.ChecksumIEEE([]byte(body)))
}

// Read from its end, so that a token outlives a change of the prefix.
func parseToken(bearer string) (id, secret string, ok bool) {
	start := len(bearer) - idLength - secretLength - checksumLength
	if start < 0 {
		return "", "", false
	}
	token := bearer[start:]
	for _, char := range []byte(token) {
		if (char < '0' || char > '9') && (char < 'A' || char > 'Z') && (char < 'a' || char > 'z') {
			return "", "", false
		}
	}
	body := token[:idLength+secretLength]
	if token[len(body):] != checksum(body) {
		return "", "", false
	}

	return body[:idLength], body[idLength:], true
}
