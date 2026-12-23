package oauth

import (
	"context"
	"errors"
	"slices"
	"strings"
	"time"

	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/str"

	"halogenhq.dev/halogen/ai"
)

// Client is a client of the panel's authorization server.
type Client struct {
	// ID is the row's ULID, which the consents, the codes and the tokens name.
	ID string
	// ClientID is what the client sends: the URL of its metadata document, or
	// the ID that its registration gave it.
	ClientID     string
	Name         string
	ClientURI    *string
	LogoURI      *string
	RedirectURIs []string
	// IsRegistered is whether the client registered itself.
	IsRegistered bool
}

// Host returns what the account page shows beside the name that the client
// gives itself: the host of its ID, or every host that a registered client may
// send its user to, since the consent doesn't keep which one it was for.
func (c Client) Host() string {
	if !c.IsRegistered {
		return hostOf(c.ClientID)
	}
	var hosts []string
	for _, uri := range c.RedirectURIs {
		if host := hostOf(uri); host != "" && !slices.Contains(hosts, host) {
			hosts = append(hosts, host)
		}
	}

	return strings.Join(hosts, ", ")
}

// HostAt returns the host of a consent that goes to redirectURI, which a
// registered client is known by.
func (c Client) HostAt(redirectURI string) string {
	if c.IsRegistered {
		return hostOf(redirectURI)
	}

	return hostOf(c.ClientID)
}

// Connection is a client that may act as a user at one of the panel's
// servers.
type Connection struct {
	Client
	// Resource is the URL of the server, at the panel's own URL.
	Resource string
	Grant    ai.Grant
	// Issuer is the identity provider that granted the access, and empty for
	// the user's own consent.
	Issuer      string
	ConnectedAt time.Time
}

// Token is an access token as its table holds it, without its hashes.
type Token struct {
	ID               string
	User             string
	Client           string
	Grant            ai.Grant
	Resource         string
	ExpiresAt        time.Time
	RefreshExpiresAt *time.Time
	RevokedAt        *time.Time
}

func (t Token) isActive(at time.Time) bool {
	return t.RevokedAt == nil && t.ExpiresAt.After(at)
}

func (t Token) isRefreshable(at time.Time) bool {
	return t.RevokedAt == nil && t.RefreshExpiresAt != nil && t.RefreshExpiresAt.After(at)
}

type code struct {
	User          string
	Client        string
	RedirectURI   string
	CodeChallenge string
	Grant         ai.Grant
	Resource      string
	ExpiresAt     time.Time
}

type newToken struct {
	client           string
	tokenHash        string
	refreshTokenHash *string
	grant            ai.Grant
	resource         string
	expiresAt        time.Time
	refreshExpiresAt *time.Time
}

type store struct {
	prefix string
	// Whether another panel, which may keep its rows in the same tables, serves the URL resource.
	elsewhere func(resource string) bool
}

func (s store) isElsewhere(resource string) bool { return s.elsewhere != nil && s.elsewhere(resource) }

func (s store) clients() string    { return s.prefix + "_clients" }
func (s store) consents() string   { return s.prefix + "_consents" }
func (s store) codes() string      { return s.prefix + "_authorization_codes" }
func (s store) tokens() string     { return s.prefix + "_tokens" }
func (s store) identities() string { return s.prefix + "_identities" }

func (s store) tables() []string {
	return []string{s.clients(), s.consents(), s.codes(), s.tokens(), s.identities()}
}

// To the connection's precision.
func now(ctx context.Context) time.Time {
	return date.Now(ctx).UTC().Truncate(db.From(ctx).TimePrecision())
}

func first[T any](ctx context.Context, query *db.Query) (*T, error) {
	rows, err := query.Limit(1).Get[T](ctx)
	if err != nil || len(rows) == 0 {
		return nil, err
	}

	return &rows[0], nil
}

type clientRow struct {
	ID           string
	ClientID     string
	Name         string
	ClientURI    *string
	LogoURI      *string
	RedirectURIs db.JSON[[]string]
	IsRegistered bool
}

func (r clientRow) client() Client {
	return Client{
		ID: r.ID, ClientID: r.ClientID, Name: r.Name, ClientURI: r.ClientURI, LogoURI: r.LogoURI,
		RedirectURIs: r.RedirectURIs.V, IsRegistered: r.IsRegistered,
	}
}

func (s store) client(ctx context.Context, clientID string) (*Client, error) {
	row, err := first[clientRow](ctx, db.Table(s.clients()).WhereEq("client_id", clientID))
	if err != nil || row == nil {
		return nil, err
	}

	return new(row.client()), nil
}

// Inserts the client, or updates the one with its client_id.
func (s store) saveClient(ctx context.Context, client Client) (*Client, error) {
	at := now(ctx)
	_, err := db.Table(s.clients()).Upsert(ctx, []db.Values{{
		"id":            str.ULID(),
		"client_id":     client.ClientID,
		"name":          client.Name,
		"client_uri":    client.ClientURI,
		"logo_uri":      client.LogoURI,
		"redirect_uris": db.NewJSON(client.RedirectURIs),
		"is_registered": client.IsRegistered,
		"created_at":    at,
		"updated_at":    at,
	}}, []string{"client_id"}, []string{"name", "client_uri", "logo_uri", "redirect_uris", "is_registered", "updated_at"})
	if err != nil {
		return nil, err
	}
	saved, err := s.client(ctx, client.ClientID)
	if err == nil && saved == nil {
		return nil, errors.New("halogen: the OAuth client was deleted while it was saved")
	}

	return saved, err
}

type consentRow struct {
	Resource string
	Scopes   db.JSON[ai.Grant]
	Issuer   *string
}

// The IDs of the rows of query that aren't another panel's.
func (s store) here(ctx context.Context, query *db.Query) ([]string, error) {
	rows, err := query.Select("id", "resource").Get[struct{ ID, Resource string }](ctx)
	if err != nil {
		return nil, err
	}
	var ids []string
	for _, row := range rows {
		if !s.isElsewhere(row.Resource) {
			ids = append(ids, row.ID)
		}
	}

	return ids, nil
}

func (s store) consentsOf(user, client string) *db.Query {
	return db.Table(s.consents()).WhereEq("user_id", user).WhereEq("oauth_client_id", client)
}

// resource is the URL of the consent's server.
func (s store) consent(ctx context.Context, user, client, resource string) (*consentRow, error) {
	return first[consentRow](ctx, s.consentsOf(user, client).WhereEq("resource", resource).Select("resource", "scopes", "issuer"))
}

// The user's own consents to the client, at each server.
func (s store) ownConsents(ctx context.Context, user, client string) ([]ai.Grant, error) {
	rows, err := s.consentsOf(user, client).WhereNull("issuer").Select("resource", "scopes", "issuer").Get[consentRow](ctx)
	if err != nil {
		return nil, err
	}
	grants := make([]ai.Grant, 0, len(rows))
	for _, row := range rows {
		if !s.isElsewhere(row.Resource) {
			grants = append(grants, row.Scopes.V)
		}
	}

	return grants, nil
}

func (s store) saveConsent(ctx context.Context, user, client, resource string, grant ai.Grant, issuer *string) error {
	at := now(ctx)
	_, err := db.Table(s.consents()).Upsert(ctx, []db.Values{{
		"id":              str.ULID(),
		"user_id":         user,
		"oauth_client_id": client,
		"resource":        resource,
		"scopes":          db.NewJSON(grant),
		"issuer":          issuer,
		"created_at":      at,
		"updated_at":      at,
	}}, []string{"user_id", "oauth_client_id", "resource"}, []string{"scopes", "issuer", "updated_at"})

	return err
}

func (s store) connections(ctx context.Context, user string) ([]Connection, error) {
	type row struct {
		OAuthClientID string `db:"oauth_client_id"`
		Resource      string
		Scopes        db.JSON[ai.Grant]
		Issuer        *string
		CreatedAt     time.Time
	}
	consents, err := db.Table(s.consents()).WhereEq("user_id", user).
		OrderByDesc("created_at").OrderByDesc("id").Get[row](ctx)
	consents = slices.DeleteFunc(consents, func(consent row) bool { return s.isElsewhere(consent.Resource) })
	if err != nil || len(consents) == 0 {
		return nil, err
	}
	ids := make([]string, len(consents))
	for i, consent := range consents {
		ids[i] = consent.OAuthClientID
	}
	found, err := db.Table(s.clients()).WhereIn("id", ids).Get[clientRow](ctx)
	if err != nil {
		return nil, err
	}
	clients := map[string]Client{}
	for _, row := range found {
		clients[row.ID] = row.client()
	}
	connections := make([]Connection, 0, len(consents))
	for _, consent := range consents {
		client, ok := clients[consent.OAuthClientID]
		if !ok {
			continue
		}
		connection := Connection{Client: client, Resource: consent.Resource, Grant: consent.Scopes.V, ConnectedAt: consent.CreatedAt}
		if consent.Issuer != nil {
			connection.Issuer = *consent.Issuer
		}
		connections = append(connections, connection)
	}

	return connections, nil
}

// The consents at every server go first, so that a token issued meanwhile is among those revoked or finds no consent once
// it's stored.
func (s store) revokeConsent(ctx context.Context, user, client string) (bool, error) {
	consents, err := s.here(ctx, s.consentsOf(user, client))
	if err != nil || len(consents) == 0 {
		return false, err
	}
	deleted, err := db.Table(s.consents()).WhereIn("id", consents).Delete(ctx)
	if err != nil || deleted == 0 {
		return false, err
	}
	if err := s.revokeTokens(ctx, user, client); err != nil {
		return true, err
	}
	codes, err := s.here(ctx, db.Table(s.codes()).WhereEq("user_id", user).WhereEq("oauth_client_id", client))
	if err != nil || len(codes) == 0 {
		return true, err
	}
	_, err = db.Table(s.codes()).WhereIn("id", codes).Delete(ctx)

	return true, err
}

func (s store) createCode(ctx context.Context, hashed string, code code) error {
	return db.Table(s.codes()).Insert(ctx, db.Values{
		"id":              str.ULID(),
		"user_id":         code.User,
		"oauth_client_id": code.Client,
		"code_hash":       hashed,
		"redirect_uri":    code.RedirectURI,
		"code_challenge":  code.CodeChallenge,
		"scopes":          db.NewJSON(code.Grant),
		"resource":        code.Resource,
		"expires_at":      code.ExpiresAt,
		"created_at":      now(ctx),
	})
}

// Of two requests with one code, only the one whose delete finds the row gets it.
func (s store) takeCode(ctx context.Context, hashed string) (*code, error) {
	type codeRow struct {
		ID            string
		UserID        string
		OAuthClientID string `db:"oauth_client_id"`
		RedirectURI   string
		CodeChallenge string
		Scopes        db.JSON[ai.Grant]
		Resource      string
		ExpiresAt     time.Time
	}
	row, err := first[codeRow](ctx, db.Table(s.codes()).WhereEq("code_hash", hashed))
	if err != nil || row == nil {
		return nil, err
	}
	deleted, err := db.Table(s.codes()).WhereEq("id", row.ID).Delete(ctx)
	if err != nil || deleted == 0 {
		return nil, err
	}

	return &code{
		User: row.UserID, Client: row.OAuthClientID, RedirectURI: row.RedirectURI, CodeChallenge: row.CodeChallenge,
		Grant: row.Scopes.V, Resource: row.Resource, ExpiresAt: row.ExpiresAt,
	}, nil
}

func (s store) createToken(ctx context.Context, user string, token newToken) (string, error) {
	id := str.ULID()
	err := db.Table(s.tokens()).Insert(ctx, db.Values{
		"id":                 id,
		"user_id":            user,
		"oauth_client_id":    token.client,
		"token_hash":         token.tokenHash,
		"refresh_token_hash": token.refreshTokenHash,
		"scopes":             db.NewJSON(token.grant),
		"resource":           token.resource,
		"expires_at":         token.expiresAt,
		"refresh_expires_at": token.refreshExpiresAt,
		"revoked_at":         nil,
		"created_at":         now(ctx),
	})

	return id, err
}

// column is token_hash or refresh_token_hash.
func (s store) findToken(ctx context.Context, column, hashed string) (*Token, error) {
	type tokenRow struct {
		ID               string
		UserID           string
		OAuthClientID    string `db:"oauth_client_id"`
		Scopes           db.JSON[ai.Grant]
		Resource         string
		ExpiresAt        time.Time
		RefreshExpiresAt *time.Time
		RevokedAt        *time.Time
	}
	row, err := first[tokenRow](ctx, db.Table(s.tokens()).WhereEq(column, hashed))
	if err != nil || row == nil {
		return nil, err
	}

	return &Token{
		ID: row.ID, User: row.UserID, Client: row.OAuthClientID, Grant: row.Scopes.V, Resource: row.Resource,
		ExpiresAt: row.ExpiresAt, RefreshExpiresAt: row.RefreshExpiresAt, RevokedAt: row.RevokedAt,
	}, nil
}

func (s store) revokeToken(ctx context.Context, id string) (bool, error) {
	revoked, err := db.Table(s.tokens()).WhereEq("id", id).WhereNull("revoked_at").Update(ctx, db.Values{"revoked_at": now(ctx)})

	return revoked > 0, err
}

// In one transaction, so that the loser of two refreshes, which revokes the client's tokens, finds the winner's.
func (s store) rotateToken(ctx context.Context, id, user string, next newToken) (string, error) {
	var rotated string
	err := db.Transaction(ctx, func(ctx context.Context) error {
		revoked, err := s.revokeToken(ctx, id)
		if err != nil || !revoked {
			return err
		}
		rotated, err = s.createToken(ctx, user, next)

		return err
	})

	return rotated, err
}

func (s store) revokeTokens(ctx context.Context, user, client string) error {
	held, err := s.here(ctx, db.Table(s.tokens()).WhereEq("user_id", user).WhereEq("oauth_client_id", client).WhereNull("revoked_at"))
	if err != nil {
		return err
	}
	for ids := range slices.Chunk(held, 500) {
		if _, err := db.Table(s.tokens()).WhereIn("id", ids).WhereNull("revoked_at").Update(ctx, db.Values{"revoked_at": now(ctx)}); err != nil {
			return err
		}
	}

	return nil
}

func (s store) prune(ctx context.Context, before time.Time) (int, error) {
	codes, err := db.Table(s.codes()).WhereLt("expires_at", before).Delete(ctx)
	if err != nil {
		return 0, err
	}
	tokens, err := db.Table(s.tokens()).
		WhereLt("revoked_at", before).
		OrWhereGroup(func(q *db.Query) *db.Query {
			return q.WhereLt("expires_at", before).WhereGroup(func(q *db.Query) *db.Query {
				return q.WhereNull("refresh_expires_at").OrWhereLt("refresh_expires_at", before)
			})
		}).
		Delete(ctx)

	return int(codes + tokens), err
}

// Identity is a user of the trusted identity provider.
type Identity struct {
	Issuer string
	// Tenant is empty for an issuer with one tenant.
	Tenant  string
	Subject string
}

func (i Identity) tenant() *string {
	if i.Tenant == "" {
		return nil
	}

	return &i.Tenant
}

func (s store) identity(identity Identity) *db.Query {
	query := db.Table(s.identities()).WhereEq("issuer", identity.Issuer).WhereEq("subject", identity.Subject)
	if identity.Tenant == "" {
		return query.WhereNull("tenant")
	}

	return query.WhereEq("tenant", identity.Tenant)
}

func (s store) linkedUser(ctx context.Context, identity Identity) (string, error) {
	row, err := first[struct{ UserID string }](ctx, s.identity(identity).Select("user_id"))
	if err != nil || row == nil {
		return "", err
	}

	return row.UserID, nil
}

func (s store) linkIdentity(ctx context.Context, identity Identity, user string) error {
	_, err := db.Table(s.identities()).InsertOrIgnore(ctx, db.Values{
		"id":         str.ULID(),
		"user_id":    user,
		"issuer":     identity.Issuer,
		"tenant":     identity.tenant(),
		"subject":    identity.Subject,
		"created_at": now(ctx),
	})

	return err
}
