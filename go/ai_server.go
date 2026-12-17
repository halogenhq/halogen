package halogen

import (
	"context"
	"fmt"
	"log/slog"
	"net/http"
	"slices"
	"strings"

	"go.laravel.com/auth"
	"go.laravel.com/middleware"
	"go.laravel.com/routing"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/oauth"
)

// The panel is the resource server of its MCP server and of its HTTP API. Each request brings its credential, a personal
// access token or an OAuth token that was issued for the MCP server, and never the panel's session cookie.

const (
	mcpPath = "/mcp"
	// What a program may send at once.
	programBody = 4 << 20
	oauthBody   = 64 << 10
)

// caller is who a request acts as: the user that its credential names, and what the credential lets a program do.
type caller struct {
	user  auth.Authenticatable
	grant ai.Grant
	// What a confirmation and a task are bound to. A client keeps its own across the tokens that it refreshes.
	credential string
	// The client's name, its OAuth registration's or its access token's, and the token's ID.
	client, token string
}

func (p *panel) rootURL(ctx context.Context) string {
	return strings.TrimSuffix(p.ownURL(ctx, p.path), "/")
}

func (p *panel) mcpURL(ctx context.Context) string {
	return p.rootURL(ctx) + mcpPath
}

// The panel's path without the slash of a panel at the root.
func (p *panel) basePath() string {
	return strings.TrimSuffix(p.path, "/")
}

func originOfURL(url string) string {
	scheme, rest, ok := strings.Cut(url, "://")
	if !ok {
		return url
	}
	host, _, _ := strings.Cut(rest, "/")

	return scheme + "://" + host
}

// The well-known path precedes the server's own (RFC 9728, section 3.1).
func (p *panel) resourceMetadataURL(ctx context.Context) string {
	resource := p.mcpURL(ctx)
	origin := originOfURL(resource)

	return origin + "/.well-known/oauth-protected-resource" + strings.TrimPrefix(resource, origin)
}

// The routes of a program run outside the panel's session. A page at /{tenant}, or the impersonation link's
// /{impersonation}/{user}, would take a GET of a path that only a POST has.
func (p *panel) aiRoutes(route *routing.Router) {
	if p.ai.mcp == nil {
		return
	}
	name, base := "halogen."+p.id+".", p.basePath()
	limited := func(route *routing.Route, bucket string, perMinute int, body int64) *routing.Route {
		return route.Middleware(middleware.ThrottlePerMinute(perMinute).WithBucket(bucket)).Limits(web.Limits{Body: body})
	}
	postOnly := func(path string) {
		route.Match([]string{http.MethodGet, http.MethodPut, http.MethodPatch, http.MethodDelete}, path, refuseMethod)
	}
	limited(route.Get("/.well-known/oauth-protected-resource"+base+mcpPath, p.showProtectedResource).Name(name+"mcp.metadata"), "halogen.mcp-metadata", 60, oauthBody)
	limited(route.Post(base+mcpPath, p.callMCP).Name(name+"mcp"), "halogen.mcp", 600, programBody)
	if p.tenancy != nil {
		postOnly(base + mcpPath)
		tenants, path := route, base+p.tenantRoutePath()+mcpPath
		if p.tenantOptions.domain != "" {
			tenants, path = route.Domain(p.tenantOptions.domain), base+mcpPath
		}
		limited(tenants.Post(path, p.callMCP).Name(name+"tenant.mcp"), "halogen.mcp", 600, programBody)
	}
	if p.ai.endpoints == nil {
		return
	}
	limited(route.Get("/.well-known/oauth-authorization-server"+base, p.ai.endpoints.Metadata).Name(name+"oauth.metadata"), "halogen.oauth-metadata", 60, oauthBody)
	limited(route.Post(base+"/oauth/token", p.ai.endpoints.Token).Name(name+"oauth.token"), "halogen.oauth-token", 60, oauthBody).Middleware(oauth.ReadForm)
	limited(route.Post(base+"/oauth/revoke", p.ai.endpoints.Revoke).Name(name+"oauth.revoke"), "halogen.oauth-revoke", 60, oauthBody).Middleware(oauth.ReadForm)
	postOnly(base + "/oauth/token")
	postOnly(base + "/oauth/revoke")
	if p.ai.oauth.Registration {
		limited(route.Post(base+"/oauth/register", p.ai.endpoints.Register).Name(name+"oauth.register"), "halogen.oauth-register", 10, oauthBody).Middleware(oauth.ReadMetadata)
		postOnly(base + "/oauth/register")
	}
}

func refuseMethod(*web.Request) *web.Response {
	return web.Fail(&web.Error{Status: http.StatusMethodNotAllowed, Header: http.Header{"Allow": {http.MethodPost}}})
}

func (p *panel) showProtectedResource(r *web.Request) *web.Response {
	var issuers []string
	if p.ai.oauth != nil {
		issuers = append(issuers, p.rootURL(r))
	}

	return oauth.Document(oauth.ProtectedResourceMetadata(p.mcpURL(r), p.brandName, issuers...))
}

// It returns who the client acts as, or the answer that refuses it.
func (p *panel) authenticateClient(r *web.Request) (*caller, *web.Response, error) {
	resource := p.mcpURL(r)
	if origin := r.Header.Get("Origin"); origin != "" && !p.ai.mcp.Allows(origin, originOfURL(resource)) {
		return nil, web.Text("The request's origin may not reach this server.").WithStatus(http.StatusForbidden), nil
	}
	bearer := r.BearerToken()
	if bearer == "" {
		return nil, p.unauthenticated(r, ""), nil
	}
	caller, err := p.callerOf(r, bearer, resource)
	if err != nil {
		return nil, nil, err
	}
	if caller == nil {
		return nil, p.unauthenticated(r, "invalid_token"), nil
	}
	allowed, err := isAllowed(p.admits(r, caller.user))
	if err != nil {
		return nil, nil, err
	}
	if !allowed {
		return nil, web.Text("The panel doesn't admit the token's user.").WithStatus(http.StatusForbidden), nil
	}

	return caller, nil, nil
}

// An OAuth token works only where audience is the server that it was issued for, and nowhere without one. A token whose
// user is gone names nobody.
func (p *panel) callerOf(ctx context.Context, bearer, audience string) (*caller, error) {
	found, id := &caller{}, ""
	if p.ai.tokens != nil {
		token, err := p.ai.tokens.Authenticate(ctx, bearer)
		if err != nil {
			return nil, err
		}
		if token != nil {
			id, found.grant, found.credential = token.User, token.Grant, "token:"+token.ID
			found.client, found.token = token.Name, token.ID
		}
	}
	if id == "" && audience != "" && p.ai.oauth != nil {
		token, err := p.ai.oauth.Authenticate(ctx, bearer)
		if err != nil {
			return nil, err
		}
		if token != nil && token.Resource == audience {
			id, found.grant, found.credential = token.User, token.Grant, "oauth:"+token.Client
			found.token = token.ID
			if found.client, err = p.clientName(ctx, id, token.Client); err != nil {
				return nil, err
			}
		}
	}
	if id == "" {
		return nil, nil
	}
	user, err := p.users.Find(ctx, id)
	if user == nil || err != nil {
		return nil, err
	}
	found.user = user

	return found, nil
}

// The name that the client registered, or its ID once its registration is gone.
func (p *panel) clientName(ctx context.Context, user, id string) (string, error) {
	connections, err := p.ai.oauth.Connections(ctx, user)
	if err != nil {
		return "", err
	}
	for _, connection := range connections {
		if connection.ID == id {
			return connection.Name, nil
		}
	}

	return id, nil
}

func (p *panel) unauthenticated(ctx context.Context, failure string) *web.Response {
	value := fmt.Sprintf("Bearer resource_metadata=%q, scope=%q", p.resourceMetadataURL(ctx), ai.ScopeRead)
	if failure != "" {
		value += fmt.Sprintf(", error=%q", failure)
	}

	return web.Text("").WithStatus(http.StatusUnauthorized).WithHeader("WWW-Authenticate", value)
}

// The panel's ability of user, who isn't the request's own.
func (p *panel) admits(r *web.Request, user auth.Authenticatable) error {
	_, err := p.decided(context.WithValue(p.users.With(r, user), panelKey{}, p), user.AuthIdentifier())

	return err
}

// What the panel's stack gives the request of the caller, without its session. The tenant that the URL names must be one
// of the user's and one that the credential works in. Either refusal is the same 404, so that a credential doesn't tell
// which tenants exist.
func (p *panel) actingAs(r *web.Request, caller *caller) (*web.Request, error) {
	ctx, err := p.languages.resolve(r, caller.user)
	if err != nil {
		return nil, err
	}
	ctx = asksOnce(p.serves(bind.WithFormDefaults(p.users.With(ctx, caller.user), p.formDefaults)), r)
	tenants, limited := caller.grant.Tenants()
	if p.tenancy == nil || r.PathValue("tenant") == "" {
		if limited {
			return nil, web.Errorf(http.StatusForbidden, "The credential is limited to some tenants: call the server under the URL of one of them.")
		}

		return r.WithContext(ctx), nil
	}
	current, err := p.tenancy.identify(r.WithContext(ctx), caller.user)
	if err != nil {
		return nil, err
	}
	if limited && !slices.Contains(tenants, current.ID()) {
		return nil, web.Errorf(http.StatusNotFound, "Not Found")
	}

	return r.WithContext(p.withTenant(ctx, current)), nil
}

// The stores build the events of package ai without the panel. It logs them as the panel's own, never with a secret.
func (p *panel) dispatchAI(r *web.Request, e any) {
	switch named := e.(type) {
	case ai.AccessTokenCreated:
		named.Panel = p.path
		slog.InfoContext(r, "Panel access token created", "panel", named.Panel, "actor", named.Actor, "token", named.Token, "grant", named.Grant.String(), "expires_at", named.ExpiresAt)
		e = named
	case ai.AccessTokenRevoked:
		named.Panel = p.path
		slog.InfoContext(r, "Panel access token revoked", "panel", named.Panel, "actor", named.Actor, "user", named.User, "token", named.Token)
		e = named
	case ai.ClientAuthorized:
		named.Panel = p.path
		slog.InfoContext(r, "Panel AI client authorized", "panel", named.Panel, "actor", named.Actor, "client", named.Client, "grant", named.Grant.String(), "issuer", named.Issuer)
		e = named
	case ai.ClientRevoked:
		named.Panel = p.path
		slog.InfoContext(r, "Panel AI client revoked", "panel", named.Panel, "actor", named.Actor, "user", named.User, "client", named.Client)
		e = named
	case ai.ScopeElevated:
		named.Panel = p.path
		slog.InfoContext(r, "Panel AI scope elevated", "panel", named.Panel, "actor", named.Actor, "client", named.Client, "added", named.Added.String())
		e = named
	case ai.GrantRefused:
		named.Panel = p.path
		slog.WarnContext(r, "Panel AI grant refused", "panel", named.Panel, "issuer", named.Issuer, "client", named.Client, "reason", named.Reason, "ip", named.IP)
		e = named
	}
	dispatch(r, e)
}
