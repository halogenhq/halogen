// Package oauth is the protocol of a panel's authorization server, OAuth 2.1
// as MCP's authorization specification profiles it: the metadata documents,
// the authorization request, the codes and tokens, the clients' metadata
// documents and an identity provider's assertions. The panel's handlers read
// the requests and answer them.
//
// A token is bound to one URL of the panel's MCP server or its HTTP API (RFC
// 8707), at the panel's URL or under a tenant, and stands on the user's
// consent to that server, which is kept under the server's URL at the panel's
// own: a consent to the MCP server never opens the API. A token is stored
// first and checked against its consent after, which a revocation deletes
// before it revokes the tokens, so no token that was issued meanwhile stays
// active.
package oauth

import (
	"context"
	"errors"
	"net/http"
	"net/url"
	"strings"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/db"
	"go.laravel.com/str"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/internal/credentials"
	"halogenhq.dev/halogen/internal/dialect"
)

const (
	accessTokenLifetime  = time.Hour
	refreshTokenLifetime = 30 * 24 * time.Hour
	codeLifetime         = 5 * time.Minute

	// How long a code or a token that expired or was revoked stays in its table.
	kept = 24 * time.Hour

	// Shorter than a personal access token, which tells the two apart.
	secretLength = 64
)

// Server is the authorization server over the tables of its declaration.
type Server struct {
	store store
	// Registration is whether a client may register itself.
	Registration bool
}

// New returns the server that declared describes.
func New(declared *ai.OAuthServer) *Server {
	settings := declared.BindOAuthServer()

	return &Server{store: store{prefix: settings.TablePrefix}, Registration: settings.Registration}
}

// Among sets how the server tells the rows of another panel, which may keep
// them in the same tables: by whether elsewhere holds for the URL of the
// server that a consent, a code or a token is for.
func (s *Server) Among(elsewhere func(resource string) bool) { s.store.elsewhere = elsewhere }

// Error is an answer of the token, the revocation or the registration
// endpoint (RFC 6749, section 5.2).
type Error struct {
	// Code is the error's code, such as invalid_grant.
	Code string
	// Description says what went wrong, for the client's developer.
	Description string
}

func (e *Error) Error() string { return e.Code + ": " + e.Description }

// Status returns the answer's status.
func (e *Error) Status() int {
	switch e.Code {
	case "invalid_client":
		return http.StatusUnauthorized
	case "temporarily_unavailable":
		return http.StatusServiceUnavailable
	default:
		return http.StatusBadRequest
	}
}

// Response returns the error as the endpoint answers it.
func (e *Error) Response() *web.Response {
	return web.JSON(map[string]string{"error": e.Code, "error_description": e.Description}).
		WithStatus(e.Status()).WithHeader("Cache-Control", "no-store")
}

// InvalidRequest returns the error of a request that misses a parameter,
// repeats one or is malformed.
func InvalidRequest(description string) *Error { return &Error{"invalid_request", description} }

// InvalidClient returns the error of an unknown client, or of one that the
// request can't authenticate.
func InvalidClient(description string) *Error { return &Error{"invalid_client", description} }

// InvalidTarget returns the error of a request for another resource.
func InvalidTarget(description string) *Error { return &Error{"invalid_target", description} }

func invalidGrant(description string) *Error { return &Error{"invalid_grant", description} }

// ErrorResponse returns what the endpoint answers for err: an *Error as it
// is, and any other, which it reports, as a server error that says nothing
// of it.
func ErrorResponse(ctx context.Context, err error) *web.Response {
	refusal, ok := errors.AsType[*Error](err)
	if !ok {
		laravel.Report(ctx, err)
		refusal = &Error{"server_error", "the authorization server failed"}
	}

	return refusal.Response()
}

// Tokens is the token endpoint's answer (RFC 6749, section 5.1).
type Tokens struct {
	AccessToken  string `json:"access_token"`
	TokenType    string `json:"token_type"`
	ExpiresIn    int    `json:"expires_in"`
	RefreshToken string `json:"refresh_token,omitempty"`
	Scope        string `json:"scope"`
}

// GoString returns the answer without its tokens, which no log holds.
func (t Tokens) GoString() string { return "the OAuth tokens for " + t.Scope }

// String returns what GoString does.
func (t Tokens) String() string { return t.GoString() }

// Response returns the tokens as the endpoint answers them.
func (t Tokens) Response() *web.Response {
	return web.JSON(t).WithHeader("Cache-Control", "no-store")
}

// HasTables reports whether the database has every table of the server.
func (s *Server) HasTables(ctx context.Context) (bool, error) {
	for _, table := range s.store.tables() {
		if has, err := db.From(ctx).Schema().HasTable(ctx, table); err != nil || !has {
			return false, err
		}
	}

	return true, nil
}

// Prune deletes the codes and the tokens that expired or were revoked more
// than a day ago, and returns how many.
func (s *Server) Prune(ctx context.Context) (int, error) {
	return s.store.prune(ctx, dialect.Now(ctx).Add(-kept))
}

// ForgetUser deletes user's codes, tokens, consents and identities, and
// returns how many.
func (s *Server) ForgetUser(ctx context.Context, user string) (int64, error) {
	var deleted int64
	for _, table := range []string{s.store.codes(), s.store.tokens(), s.store.consents(), s.store.identities()} {
		rows, err := db.Table(table).WhereEq("user_id", user).Delete(ctx)
		if err != nil {
			return deleted, err
		}
		deleted += rows
	}

	return deleted, nil
}

// Connections returns user's consents, one for each client and server, the
// newest first.
func (s *Server) Connections(ctx context.Context, user string) ([]Connection, error) {
	return s.store.connections(ctx, user)
}

// Disconnect ends the access of the client whose row is id to user's account
// at every server, whose tokens stop at their next request. It returns the
// client, or nil when it has none.
func (s *Server) Disconnect(ctx context.Context, user, id string) (*Connection, error) {
	connections, err := s.store.connections(ctx, user)
	if err != nil {
		return nil, err
	}
	for _, connection := range connections {
		if connection.ID != id {
			continue
		}
		revoked, err := s.store.revokeConsent(ctx, user, id)
		if err != nil || !revoked {
			return nil, err
		}

		return &connection, nil
	}

	return nil, nil
}

// Authenticate returns the active access token that bearer is, or nil. The
// caller checks its Resource.
func (s *Server) Authenticate(ctx context.Context, bearer string) (*Token, error) {
	if len(bearer) != secretLength || strings.ContainsFunc(bearer, isNotAlphanumeric) {
		return nil, nil
	}
	token, err := s.store.findToken(ctx, "token_hash", credentials.Hash(bearer))
	if err != nil || token == nil || !token.isActive(dialect.Now(ctx)) {
		return nil, err
	}

	return token, nil
}

func isNotAlphanumeric(char rune) bool {
	return (char < '0' || char > '9') && (char < 'A' || char > 'Z') && (char < 'a' || char > 'z')
}

// Client returns the client whose ID is clientID, reading the metadata
// document at a URL.
func (s *Server) Client(ctx context.Context, clientID string) (*Client, error) {
	if !isMetadataURL(clientID) {
		return s.KnownClient(ctx, clientID)
	}
	document, err := readClientMetadata(ctx, clientID)
	if err != nil {
		if refusal, ok := errors.AsType[*refusedFetch](err); ok {
			return nil, InvalidClient("the client's metadata document: " + refusal.reason)
		}
		if unavailable, ok := errors.AsType[*unavailableFetch](err); ok {
			laravel.Report(ctx, err)
			return nil, &Error{"temporarily_unavailable", "the client's metadata document: " + unavailable.reason}
		}
		return nil, err
	}
	shown := func(uri *string) *string {
		if uri == nil {
			return nil
		}

		return httpsOnly(*uri)
	}
	client := Client{
		ClientID: clientID, Name: HostOf(clientID), ClientURI: shown(document.ClientURI), LogoURI: shown(document.LogoURI),
		RedirectURIs: document.RedirectURIs,
	}
	if document.ClientName != nil {
		client.Name = *document.ClientName
	}

	return s.store.saveClient(ctx, client)
}

// KnownClient returns the stored client whose ID is clientID, without reading
// its metadata document again.
func (s *Server) KnownClient(ctx context.Context, clientID string) (*Client, error) {
	client, err := s.store.client(ctx, clientID)
	if err != nil {
		return nil, err
	}
	if client == nil || client.IsRegistered && !s.Registration {
		return nil, InvalidClient("the client is unknown")
	}

	return client, nil
}

// Consent returns what user themselves let client do at the server whose URL
// is server, or false. An identity provider's grant isn't theirs, so the
// consent page still asks them.
func (s *Server) Consent(ctx context.Context, user string, client *Client, server string) (ai.Grant, bool, error) {
	consent, err := s.store.consent(ctx, user, client.ID, server)
	if err != nil || consent == nil || consent.Issuer != nil {
		return ai.Grant{}, false, err
	}

	return consent.Scopes.V, true, nil
}

// Granted returns what user themselves let client do at each of the panel's
// servers.
func (s *Server) Granted(ctx context.Context, user string, client *Client) ([]ai.Grant, error) {
	return s.store.ownConsents(ctx, user, client.ID)
}

// Allow keeps grant as user's consent to client at the server whose URL is
// server, over what they allowed there before, and returns the event of what
// it changed, or nil.
func (s *Server) Allow(ctx context.Context, user string, client *Client, server string, grant ai.Grant) (any, error) {
	earlier, had, err := s.Consent(ctx, user, client, server)
	if err != nil {
		return nil, err
	}
	if !had {
		if err := s.store.saveConsent(ctx, user, client.ID, server, grant, nil); err != nil {
			return nil, err
		}

		return ai.ClientAuthorized{Actor: user, Client: client.ClientID, Grant: grant, Name: client.Name}, nil
	}
	consent := over(grant, earlier)
	if same(consent, earlier) {
		return nil, nil
	}
	if err := s.store.saveConsent(ctx, user, client.ID, server, consent, nil); err != nil {
		return nil, err
	}
	// The tokens that the client holds already reach the tenants or hold the scopes that the consent just lost.
	if !earlier.IsWithin(consent) {
		if err := s.store.revokeTokens(ctx, user, client.ID); err != nil {
			return nil, err
		}
	}
	added := beyond(grant, earlier)
	if added.IsEmpty() {
		return nil, nil
	}

	return ai.ScopeElevated{Actor: user, Client: client.ClientID, Added: added, Name: client.Name}, nil
}

// IssueCode returns an authorization code of user for grant, which lasts five
// minutes and works once.
func (s *Server) IssueCode(ctx context.Context, user string, asked *Authorization, grant ai.Grant) (string, error) {
	secret := str.Random(secretLength)

	return secret, s.store.createCode(ctx, credentials.Hash(secret), code{
		User: user, Client: asked.Client, RedirectURI: asked.RedirectURI, CodeChallenge: asked.CodeChallenge,
		Grant: grant, Resource: asked.Resource, ExpiresAt: dialect.Now(ctx).Add(codeLifetime),
	})
}

// ConsentOf returns the URL of the consent that a token bound to resource
// stands on, its server's at the panel's own URL, or false for a resource
// that is no server of the panel.
type ConsentOf func(resource string) (string, bool)

// Exchange trades an authorization code for tokens of resource (RFC 6749,
// section 4.1.3), which must be the code's. The code is spent before its
// checks, so a failed exchange uses it up.
func (s *Server) Exchange(ctx context.Context, client *Client, secret, redirectURI, verifier, resource string, consentOf ConsentOf) (*Tokens, error) {
	code, err := s.store.takeCode(ctx, credentials.Hash(secret))
	if err != nil {
		return nil, err
	}
	switch {
	case code == nil:
		return nil, invalidGrant("the code is invalid or was used")
	case code.Client != client.ID:
		return nil, invalidGrant("the code was issued to another client")
	case !code.ExpiresAt.After(dialect.Now(ctx)):
		return nil, invalidGrant("the code expired")
	case code.RedirectURI != redirectURI:
		return nil, invalidGrant("the redirect URI isn't the authorization request's")
	case !verifies(code.CodeChallenge, verifier):
		return nil, invalidGrant("the code verifier doesn't match the code challenge")
	case code.Resource != resource:
		return nil, InvalidTarget("the resource isn't the authorization request's")
	}
	server, ok := consentOf(resource)
	if !ok {
		return nil, InvalidTarget("the resource is no server of the panel")
	}

	return s.issue(ctx, code.User, client, code.Grant, resource, server, true, ai.Grant.IsWithin)
}

// Refresh trades a refresh token for new tokens (RFC 6749, section 6), for
// scope or, when it's empty, for all that the token had, bound to the refresh
// token's resource, which asked names again unless it's empty. One that is
// used again revokes every token that client holds of its user.
func (s *Server) Refresh(ctx context.Context, client *Client, secret string, scope ai.Grant, asked string, consentOf ConsentOf) (*Tokens, error) {
	token, err := s.store.findToken(ctx, "refresh_token_hash", credentials.Hash(secret))
	if err != nil {
		return nil, err
	}
	switch {
	case token == nil:
		return nil, invalidGrant("the refresh token is invalid")
	case token.Client != client.ID:
		return nil, invalidGrant("the refresh token was issued to another client")
	case s.store.isElsewhere(token.Resource):
		return nil, invalidGrant("the refresh token was issued by another panel")
	case token.RevokedAt != nil:
		return nil, s.replayed(ctx, token)
	case !token.isRefreshable(dialect.Now(ctx)):
		return nil, invalidGrant("the refresh token expired")
	case asked != "" && asked != token.Resource:
		return nil, InvalidTarget("the resource isn't the refresh token's")
	}
	server, ok := consentOf(token.Resource)
	if !ok {
		return nil, InvalidTarget("the resource is no server of the panel")
	}
	grant := token.Grant
	if scope = WhereAllowed(scope, grant); !scope.IsEmpty() {
		if !scope.IsWithin(grant) {
			return nil, &Error{"invalid_scope", "a refresh can't widen the grant"}
		}
		grant = scope
	}
	row, tokens := mint(ctx, client, grant, token.Resource, true)
	rotated, err := s.store.rotateToken(ctx, token.ID, token.User, row)
	if err != nil {
		return nil, err
	}
	if rotated == "" {
		// Another request rotated it first, so one of the two replays it.
		return nil, s.replayed(ctx, token)
	}

	return s.held(ctx, token.User, client, server, rotated, grant, ai.Grant.IsWithin, tokens)
}

func (s *Server) replayed(ctx context.Context, token *Token) error {
	if err := s.store.revokeTokens(ctx, token.User, token.Client); err != nil {
		return err
	}

	return invalidGrant("the refresh token was used already")
}

// Revoke ends the access or the refresh token of client (RFC 7009). An
// unknown token, or another client's, is no error.
func (s *Server) Revoke(ctx context.Context, client *Client, secret string) error {
	hashed := credentials.Hash(secret)
	for _, column := range []string{"token_hash", "refresh_token_hash"} {
		token, err := s.store.findToken(ctx, column, hashed)
		if err != nil {
			return err
		}
		if token == nil {
			continue
		}
		if token.Client == client.ID {
			_, err = s.store.revokeToken(ctx, token.ID)
		}

		return err
	}

	return nil
}

// IssueFor returns an access token of user for client, which the identity
// provider issuer granted, without a refresh token: the client asks the
// provider again instead. The token is for the panel's MCP server at its own
// URL, resource, which is also its consent's. It keeps the grant as a consent
// that names issuer, unless the user gave theirs.
func (s *Server) IssueFor(ctx context.Context, user string, client *Client, grant ai.Grant, issuer, resource string) (*Tokens, error) {
	earlier, err := s.store.consent(ctx, user, client.ID, resource)
	if err != nil {
		return nil, err
	}
	if earlier == nil || earlier.Issuer != nil {
		if err := s.store.saveConsent(ctx, user, client.ID, resource, grant, &issuer); err != nil {
			return nil, err
		}
	} else {
		// The tenants that the user limited the client to hold, whoever grants it access.
		grant = WhereAllowed(grant, earlier.Scopes.V)
	}

	// The provider may grant scopes that the user's own consent lacks.
	return s.issue(ctx, user, client, grant, resource, resource, false, reachesNoFurther)
}

// Whether a token's grant may stand on consent.
type fits func(grant, consent ai.Grant) bool

// The token works at resource and stands on the consent to the server whose URL is server.
func (s *Server) issue(ctx context.Context, user string, client *Client, grant ai.Grant, resource, server string, refresh bool, fits fits) (*Tokens, error) {
	row, tokens := mint(ctx, client, grant, resource, refresh)
	id, err := s.store.createToken(ctx, user, row)
	if err != nil {
		return nil, err
	}

	return s.held(ctx, user, client, server, id, row.grant, fits, tokens)
}

// Stored already, so a revocation that came meanwhile either revoked the token or left it without a consent.
func (s *Server) held(ctx context.Context, user string, client *Client, server, id string, grant ai.Grant, fits fits, tokens *Tokens) (*Tokens, error) {
	consent, err := s.store.consent(ctx, user, client.ID, server)
	if err != nil {
		return nil, err
	}
	if consent != nil && fits(grant, consent.Scopes.V) {
		return tokens, nil
	}
	if _, err := s.store.revokeToken(ctx, id); err != nil {
		return nil, err
	}

	return nil, invalidGrant("the user revoked the client's access or limited it further")
}

func mint(ctx context.Context, client *Client, grant ai.Grant, resource string, refresh bool) (newToken, *Tokens) {
	at := dialect.Now(ctx)
	tokens := &Tokens{
		AccessToken: str.Random(secretLength), TokenType: "Bearer",
		ExpiresIn: int(accessTokenLifetime.Seconds()), Scope: grant.String(),
	}
	row := newToken{
		client: client.ID, tokenHash: credentials.Hash(tokens.AccessToken), grant: grant, resource: resource,
		expiresAt: at.Add(accessTokenLifetime),
	}
	if refresh {
		tokens.RefreshToken = str.Random(secretLength)
		row.refreshTokenHash = new(credentials.Hash(tokens.RefreshToken))
		row.refreshExpiresAt = new(at.Add(refreshTokenLifetime))
	}

	return row, tokens
}

// SaveClient stores client as the one of its ClientID, and returns it with
// its row's ID.
func (s *Server) SaveClient(ctx context.Context, client Client) (*Client, error) {
	return s.store.saveClient(ctx, client)
}

// HostOf returns the host of the URL address without its port, in lowercase,
// or "" for what isn't a URL.
func HostOf(address string) string {
	parsed, err := url.Parse(address)
	if err != nil {
		return ""
	}

	return strings.ToLower(parsed.Hostname())
}
