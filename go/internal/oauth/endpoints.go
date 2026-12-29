package oauth

import (
	"context"
	"encoding/json/v2"
	"errors"
	"io"
	"net/http"
	"net/url"
	"slices"
	"strings"

	"go.laravel.com/auth"
	"go.laravel.com/rate"
	"go.laravel.com/str"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/internal/dialect"
	"halogenhq.dev/halogen/internal/users"
)

// Endpoints are the server's endpoints that a client calls without the user:
// its metadata, the token endpoint, the revocation and the registration.
type Endpoints struct {
	Server *Server
	// Provider is the organization's identity provider, nil without one or
	// without an MCP server, the only server that its grant issues tokens
	// for.
	Provider *IdentityProvider
	Users    users.Users
	// Issuer returns the URL that identifies the server, the panel's, and
	// Canonical that URL whichever host the request names, which an identity
	// provider's assertion is for.
	Issuer, Canonical func(ctx context.Context) string
	// MCP is the path of the panel's MCP server under those URLs.
	MCP string
	// ConsentOf returns the URL of the consent that a token bound to resource
	// stands on, or false for a resource that is no server of the panel.
	ConsentOf func(ctx context.Context, resource string) (string, bool)
	// Admit asks the panel's ability of user.
	Admit func(r *web.Request, user auth.Authenticatable) error
	// Dispatch logs an event of package ai and tells the application's
	// listeners.
	Dispatch func(r *web.Request, event any)
}

// The route's own limit counts a network, and this one a client.
var clientLimit = rate.PerMinute(60)

// Metadata answers the server's metadata document (RFC 8414).
func (e *Endpoints) Metadata(r *web.Request) *web.Response {
	issuer := e.Issuer(r)

	// An assertion for the server at another of the application's hosts is refused.
	return Document(e.Server.Metadata(issuer, e.Provider != nil && issuer == e.Canonical(r)))
}

// Document answers a metadata document, which any cache may keep for an hour.
func Document(metadata any) *web.Response {
	return web.JSON(metadata).WithHeader("Cache-Control", "public, max-age=3600")
}

// Token answers the token endpoint (RFC 6749, section 3.2).
func (e *Endpoints) Token(r *web.Request) *web.Response {
	parameters, err := form(r)
	if err != nil {
		return failure(r, err)
	}
	id := parameters["client_id"]
	if id == "" {
		return InvalidClient("the request has no `client_id`").Response()
	}
	// An identity provider's grant needs no browser, so its client may come here before its document was ever read. A
	// server without one reads no document for a request that anyone may send.
	known := e.Server.KnownClient
	if parameters["grant_type"] == JWTBearer && e.Provider != nil {
		known = e.Server.Client
	}
	client, err := known(r, id)
	if err != nil {
		return failure(r, err)
	}
	// Counted once the client is known, so that made-up IDs neither spend a client's budget nor fill the cache.
	_, err = rate.Attempt(r, "halogen.oauth-token.client:"+client.ClientID, clientLimit)
	if tooMany, ok := errors.AsType[*rate.TooManyAttemptsError](err); ok {
		return web.Fail(tooMany).WithHeader("Cache-Control", "no-store")
	}
	if err != nil {
		return web.Fail(err)
	}
	tokens, err := e.tokens(r, client, parameters)
	if err != nil {
		return failure(r, err)
	}

	return tokens.Response()
}

func (e *Endpoints) tokens(r *web.Request, client *Client, parameters Parameters) (*Tokens, error) {
	asked := strings.TrimRight(parameters["resource"], "/")
	consentOf := func(resource string) (string, bool) { return e.ConsentOf(r, resource) }
	switch parameters["grant_type"] {
	case "authorization_code":
		code, redirectURI, verifier := parameters["code"], parameters["redirect_uri"], parameters["code_verifier"]
		if code == "" || redirectURI == "" || verifier == "" {
			return nil, InvalidRequest("the request needs `code`, `redirect_uri` and `code_verifier`")
		}
		if asked == "" {
			return nil, InvalidRequest("the request has no `resource`")
		}

		return e.Server.Exchange(r, client, code, redirectURI, verifier, asked, consentOf)
	case "refresh_token":
		if parameters["refresh_token"] == "" {
			return nil, InvalidRequest("the request has no `refresh_token`")
		}
		scope, err := ai.ParseGrant(parameters["scope"])
		if err != nil {
			return nil, &Error{"invalid_scope", "the `scope` names a scope that the panel doesn't have"}
		}

		return e.Server.Refresh(r, client, parameters["refresh_token"], scope, asked, consentOf)
	case JWTBearer:
		if parameters["assertion"] == "" {
			return nil, InvalidRequest("the request has no `assertion`")
		}

		issuer := e.Canonical(r)

		return e.assert(r, client, AssertionRequest{
			Assertion: parameters["assertion"], ClientID: client.ClientID, Issuer: issuer, Resource: issuer + e.MCP,
		})
	case "":
		return nil, InvalidRequest("the request has no `grant_type`")
	}

	return nil, &Error{"unsupported_grant_type", "the server issues tokens for authorization codes, refresh tokens and identity providers' assertions"}
}

func (e *Endpoints) assert(r *web.Request, client *Client, request AssertionRequest) (*Tokens, error) {
	assertion, user, err := e.accept(r, request)
	if err != nil {
		if refusal, ok := errors.AsType[*Error](err); ok {
			e.Dispatch(r, ai.GrantRefused{
				Issuer: NamedIssuer(request.Assertion), Client: client.ClientID, Reason: refusal.Description, IP: r.IP(),
			})
		}
		return nil, err
	}
	e.Dispatch(r, ai.ClientAuthorized{Actor: user, Client: client.ClientID, Grant: assertion.Grant, Issuer: assertion.Issuer, Name: client.Name})

	return e.Server.IssueFor(r, user, client, assertion.Grant, assertion.Issuer, request.Resource)
}

func (e *Endpoints) accept(r *web.Request, request AssertionRequest) (*Assertion, string, error) {
	assertion, err := e.Provider.Accept(r, request)
	if err != nil {
		return nil, "", err
	}
	user, err := e.asserted(r, assertion)
	if err != nil {
		return nil, "", err
	}
	if user == nil {
		return nil, "", &Error{"access_denied", "the assertion's subject matches no user"}
	}
	err = e.Admit(r, user)
	if _, denied := errors.AsType[*auth.Denial](err); denied {
		return nil, "", &Error{"access_denied", "the panel denies the assertion's user"}
	}

	return assertion, user.AuthIdentifier(), err
}

// The linked user, or the one whose verified address the provider asserts, who is linked then. It creates none.
func (e *Endpoints) asserted(ctx context.Context, assertion *Assertion) (auth.Authenticatable, error) {
	linked, err := e.Server.LinkedUser(ctx, assertion.Identity)
	if err != nil {
		return nil, err
	}
	if linked != "" {
		return e.Users.Find(ctx, linked)
	}
	if assertion.Email == "" {
		return nil, nil
	}
	user, err := e.Users.FindByEmail(ctx, assertion.Email)
	if err != nil || user == nil {
		return nil, err
	}
	if verified, ok := user.(auth.MustVerifyEmail); !ok || !verified.HasVerifiedEmail() {
		return nil, nil
	}

	return user, e.Server.LinkIdentity(ctx, assertion.Identity, user.AuthIdentifier())
}

// Revoke answers the revocation endpoint (RFC 7009), which tells a client
// nothing of a token that isn't its own.
func (e *Endpoints) Revoke(r *web.Request) *web.Response {
	parameters, err := form(r)
	if err != nil {
		return failure(r, err)
	}
	if parameters["client_id"] == "" {
		return InvalidClient("the request has no `client_id`").Response()
	}
	client, err := e.Server.KnownClient(r, parameters["client_id"])
	if err != nil {
		return failure(r, err)
	}
	if parameters["token"] == "" {
		return InvalidRequest("the request has no `token`").Response()
	}
	if err := e.Server.Revoke(r, client, parameters["token"]); err != nil {
		return failure(r, err)
	}

	return web.Text("").WithHeader("Cache-Control", "no-store")
}

func failure(r *web.Request, err error) *web.Response {
	if _, tooLarge := errors.AsType[*http.MaxBytesError](err); tooLarge {
		return web.Fail(err)
	}

	return ErrorResponse(r, err)
}

// ReadForm and ReadMetadata answer a body that doesn't parse with the
// endpoint's error (RFC 6749, section 5.2, and RFC 7591, section 3.2.2). The
// router parses the body before the handler, and would answer an error page.
var (
	ReadForm     = readBody(InvalidRequest("the parameters are malformed"))
	ReadMetadata = readBody(&Error{"invalid_client_metadata", "the body isn't a client's JSON metadata"})
)

func readBody(malformed *Error) web.MiddlewareFunc {
	return func(r *web.Request, next web.Next) *web.Response {
		if failed, ok := errors.AsType[*web.Error](r.ParseInput()); ok && failed.Status == http.StatusBadRequest {
			return malformed.Response()
		}

		return next(r)
	}
}

// Every client is public, so one that sends a secret isn't known.
func form(r *web.Request) (Parameters, error) {
	if r.Header.Get("Authorization") != "" {
		return nil, InvalidClient("the server's clients are public and send no secret")
	}
	body, err := io.ReadAll(r.Body)
	if err != nil {
		return nil, err
	}
	parameters, err := ParseParameters(string(body))
	if err != nil {
		return nil, InvalidRequest(err.Error())
	}
	if _, sent := parameters["client_secret"]; sent {
		return nil, InvalidClient("the server's clients are public and send no secret")
	}

	return parameters, nil
}

const (
	maxRedirectURIs = 10
	maxClientName   = 100
)

type registration struct {
	RedirectURIs            []string  `json:"redirect_uris"`
	ClientName              string    `json:"client_name"`
	ClientURI               string    `json:"client_uri"`
	LogoURI                 string    `json:"logo_uri"`
	TokenEndpointAuthMethod *string   `json:"token_endpoint_auth_method"`
	GrantTypes              *[]string `json:"grant_types"`
	ResponseTypes           []string  `json:"response_types"`
}

type registered struct {
	ClientID                string   `json:"client_id"`
	ClientIDIssuedAt        int64    `json:"client_id_issued_at"`
	ClientName              string   `json:"client_name"`
	RedirectURIs            []string `json:"redirect_uris"`
	TokenEndpointAuthMethod string   `json:"token_endpoint_auth_method"`
	GrantTypes              []string `json:"grant_types"`
	ResponseTypes           []string `json:"response_types"`
}

// Register answers the registration endpoint (RFC 7591).
func (e *Endpoints) Register(r *web.Request) *web.Response {
	body, err := io.ReadAll(r.Body)
	if err != nil {
		return failure(r, err)
	}
	var asked registration
	if err := json.Unmarshal(body, &asked); err != nil {
		return invalidMetadata("the body isn't a client's JSON metadata")
	}
	grantTypes := []string{"authorization_code"}
	if asked.GrantTypes != nil {
		grantTypes = *asked.GrantTypes
	}
	other := func(kind string) bool { return kind != "authorization_code" && kind != "refresh_token" }
	switch {
	case !hasRedirectURIs(asked.RedirectURIs):
		return (&Error{"invalid_redirect_uri", "a client registers one to ten redirect URIs, each HTTPS or HTTP on the loopback address, without a fragment"}).Response()
	case asked.TokenEndpointAuthMethod != nil && *asked.TokenEndpointAuthMethod != "none":
		return invalidMetadata("every client is public: its `token_endpoint_auth_method` is `none`")
	case slices.ContainsFunc(grantTypes, other):
		return invalidMetadata("a client may use the authorization code and the refresh token alone")
	case slices.ContainsFunc(asked.ResponseTypes, func(kind string) bool { return kind != "code" }):
		return invalidMetadata("the server issues authorization codes alone")
	}
	name := []rune(strings.TrimSpace(asked.ClientName))
	if len(name) == 0 {
		name = []rune(HostOf(asked.RedirectURIs[0]))
	}
	client, err := e.Server.SaveClient(r, Client{
		ClientID: "halogen-client-" + strings.ToLower(str.Random(32)), Name: string(name[:min(len(name), maxClientName)]),
		ClientURI: httpsOnly(asked.ClientURI), LogoURI: httpsOnly(asked.LogoURI), RedirectURIs: asked.RedirectURIs, IsRegistered: true,
	})
	if err != nil {
		return failure(r, err)
	}

	return web.JSON(registered{
		ClientID: client.ClientID, ClientIDIssuedAt: dialect.Now(r).Unix(), ClientName: client.Name, RedirectURIs: client.RedirectURIs,
		TokenEndpointAuthMethod: "none", GrantTypes: grantTypes, ResponseTypes: []string{"code"},
	}).WithStatus(http.StatusCreated).WithHeader("Cache-Control", "no-store")
}

func invalidMetadata(description string) *web.Response {
	return (&Error{"invalid_client_metadata", description}).Response()
}

func httpsOnly(uri string) *string {
	if !strings.HasPrefix(uri, "https://") {
		return nil
	}

	return &uri
}

// IsRedirectURI reports whether uri may take a user back to a client: HTTPS,
// or HTTP on the loopback address, with a host and without a fragment.
func IsRedirectURI(uri string) bool {
	parsed, err := url.Parse(uri)
	if err != nil || parsed.Hostname() == "" || strings.ContainsAny(uri, "# \t\r\n") {
		return false
	}
	switch parsed.Scheme {
	case "https":
		return true
	case "http":
		return slices.Contains([]string{"127.0.0.1", "::1", "localhost"}, parsed.Hostname())
	}

	return false
}

func hasRedirectURIs(uris []string) bool {
	return len(uris) > 0 && len(uris) <= maxRedirectURIs && !slices.ContainsFunc(uris, func(uri string) bool { return !IsRedirectURI(uri) })
}
