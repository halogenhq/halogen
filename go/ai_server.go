package halogen

import (
	"cmp"
	"context"
	"errors"
	"fmt"
	"log/slog"
	"net/http"
	"net/url"
	"slices"
	"strings"

	"go.laravel.com/auth"
	"go.laravel.com/config"
	"go.laravel.com/middleware"
	"go.laravel.com/routing"
	"go.laravel.com/urls"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/internal/maintenance"
	"halogenhq.dev/halogen/internal/oauth"
)

// The panel is the resource server of its MCP server and of its HTTP API. Each request brings its credential, a personal
// access token or an OAuth token that was issued for the URL that it calls (RFC 8707), and never the panel's session
// cookie.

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
	return p.serverURL(ctx, tokenServerMCP)
}

// The panel's URL whatever the request names: at APP_URL's origin, on the panel's domain if it has one. What an identity
// provider signs for the panel names it, and the application may answer on the host of another of the provider's servers.
func (p *panel) canonicalURL(ctx context.Context) string {
	return appOrigin(ctx, p.serving.domain) + p.basePath()
}

// APP_URL's origin, on domain in place of its host if one is given, as the framework writes a request's: without a path,
// in lower case and without its scheme's default port.
func appOrigin(ctx context.Context, domain string) string {
	origin := config.From(ctx).App.URL
	if app, err := url.Parse(origin); err == nil && app.Host != "" {
		if port := app.Port(); domain != "" && port != "" {
			domain += ":" + port
		}
		origin = app.Scheme + "://" + cmp.Or(domain, app.Host)
	}

	return strings.TrimSuffix((&urls.Generator{Root: origin}).To("/"), "/")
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

// The metadata of the server at resource, whose well-known path precedes the server's own (RFC 9728, section 3.1).
func metadataURL(resource string) string {
	origin := originOfURL(resource)

	return origin + protectedResourcePath + strings.TrimPrefix(resource, origin)
}

// The routes of a program run outside the panel's session. A page at /{tenant}, or the impersonation link's
// /{impersonation}/{user}, would take a GET of a path that only a POST has. The authorization server issues the tokens
// of the MCP server and of the HTTP API.
func (p *panel) aiRoutes(route *routing.Router) {
	name, base := "halogen."+p.id+".", p.basePath()
	limited := func(route *routing.Route, bucket string, perMinute int, body int64) *routing.Route {
		return route.Middleware(middleware.ThrottlePerMinute(perMinute).WithBucket(bucket)).Limits(web.Limits{Body: body})
	}
	served := func(route *routing.Route, bucket string, perMinute int, body int64) *routing.Route {
		return limited(route, bucket, perMinute, body).Middleware(web.MiddlewareFunc(maintenance.Report))
	}
	postOnly := func(path string) {
		route.Match([]string{http.MethodGet, http.MethodPut, http.MethodPatch, http.MethodDelete}, path, refuseMethod)
	}
	if p.ai.mcp != nil {
		limited(route.Get(protectedResourcePath+base+mcpPath, p.showProtectedResource).Name(name+"mcp.metadata"), "halogen.mcp-metadata", 60, oauthBody)
		served(route.Post(base+mcpPath, p.callMCP).Name(name+"mcp"), "halogen.mcp", max(perNetwork, p.ai.mcp.RateLimit), programBody)
	}
	if p.ai.mcp != nil && p.tenancy != nil {
		postOnly(base + mcpPath)
		tenants, path := route, base+p.tenantRoutePath()+mcpPath
		if p.tenantOptions.domain != "" {
			tenants, path = route.Domain(p.tenantOptions.domain), base+mcpPath
		}
		// Each tenant's URL has its own metadata, since a client checks that it names the very URL that it called.
		limited(tenants.Get(protectedResourcePath+path, p.showProtectedResource).Name(name+"tenant.mcp.metadata"), "halogen.mcp-metadata", 60, oauthBody)
		served(tenants.Post(path, p.callMCP).Name(name+"tenant.mcp"), "halogen.mcp", max(perNetwork, p.ai.mcp.RateLimit), programBody)
	}
	if p.ai.endpoints == nil {
		return
	}
	limited(route.Get("/.well-known/oauth-authorization-server"+base, p.ai.endpoints.Metadata).Name(name+"oauth.metadata"), "halogen.oauth-metadata", 60, oauthBody)
	served(route.Post(base+"/oauth/token", p.ai.endpoints.Token).Name(name+"oauth.token"), "halogen.oauth-token", 60, oauthBody).Middleware(oauth.ReadForm)
	served(route.Post(base+"/oauth/revoke", p.ai.endpoints.Revoke).Name(name+"oauth.revoke"), "halogen.oauth-revoke", 60, oauthBody).Middleware(oauth.ReadForm)
	postOnly(base + "/oauth/token")
	postOnly(base + "/oauth/revoke")
	if p.ai.oauth.Registration {
		served(route.Post(base+"/oauth/register", p.ai.endpoints.Register).Name(name+"oauth.register"), "halogen.oauth-register", 10, oauthBody).Middleware(oauth.ReadMetadata)
		postOnly(base + "/oauth/register")
	}
}

func refuseMethod(*web.Request) *web.Response {
	return web.Fail(&web.Error{Status: http.StatusMethodNotAllowed, Header: http.Header{"Allow": {http.MethodPost}}})
}

// The metadata of the URL that the client called names that URL, the panel's or a tenant's, as the client checks.
func (p *panel) showProtectedResource(r *web.Request) *web.Response {
	resource, err := p.calledURL(r, tokenServerMCP)
	if err != nil {
		return web.Fail(err)
	}

	return oauth.Document(oauth.ProtectedResourceMetadata(resource, p.brandName, p.issuers(r)...))
}

// The authorization server that issues the tokens of the panel's servers, none without OAuth.
func (p *panel) issuers(ctx context.Context) []string {
	if p.ai.oauth == nil {
		return nil
	}

	return []string{p.rootURL(ctx)}
}

// It returns who the client acts as at resource, the URL that it called, or the answer that refuses it. A token of the
// MCP server at the panel's URL works under each tenant that its grant reaches too.
func (p *panel) authenticateClient(r *web.Request, resource string) (*caller, *web.Response, error) {
	if origin := r.Header.Get("Origin"); origin != "" && !p.ai.mcp.Allows(origin, originOfURL(resource)) {
		return nil, web.Text("The request's origin may not reach this server.").WithStatus(http.StatusForbidden), nil
	}
	bearer := r.BearerToken()
	if bearer == "" {
		return nil, unauthenticated(resource, "", ""), nil
	}
	caller, err := p.callerOf(r, bearer, p.mcpURL(r), resource)
	if errors.Is(err, ai.ErrTokenWithoutPanel) {
		return nil, unauthenticated(resource, "invalid_token", tokenWithoutPanel), nil
	}
	if err != nil {
		return nil, nil, err
	}
	if caller == nil {
		return nil, unauthenticated(resource, "invalid_token", ""), nil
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

// A personal access token works only at the panel that issued it, and an OAuth token only where one of audiences is the
// URL that it was issued for, and nowhere without one. A token whose user is gone names nobody.
func (p *panel) callerOf(ctx context.Context, bearer string, audiences ...string) (*caller, error) {
	found, id := &caller{}, ""
	if p.ai.tokens != nil {
		token, err := p.ai.tokens.Authenticate(ctx, p.channelPath(), bearer)
		if err != nil {
			return nil, err
		}
		if token != nil {
			id, found.grant, found.credential = token.User, token.Grant, "token:"+token.ID
			found.client, found.token = token.Name, token.ID
		}
	}
	if id == "" && len(audiences) > 0 && p.ai.oauth != nil {
		token, err := p.ai.oauth.Authenticate(ctx, bearer)
		if err != nil {
			return nil, err
		}
		if token != nil && slices.Contains(audiences, token.Resource) {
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

// What the challenge describes of a token without a panel, since its client holds its secret.
const tokenWithoutPanel = "The token was issued before tokens belonged to a panel, and no panel accepts it: create a new one."

// The challenge at resource, the URL that the client called, names that URL's metadata.
func unauthenticated(resource, failure, description string) *web.Response {
	return web.Text("").WithStatus(http.StatusUnauthorized).WithHeader("WWW-Authenticate", bearerChallenge(metadataURL(resource), failure, description))
}

// RFC 6750's challenge, which leads a client to the metadata at metadata.
func bearerChallenge(metadata, failure, description string) string {
	value := fmt.Sprintf("Bearer resource_metadata=%q, scope=%q", metadata, ai.ScopeRead)
	if failure != "" {
		value += fmt.Sprintf(", error=%q", failure)
	}
	if description != "" {
		value += fmt.Sprintf(", error_description=%q", description)
	}

	return value
}

// The panel's ability of user, who isn't the request's own.
func (p *panel) admits(r *web.Request, user auth.Authenticatable) error {
	_, err := p.decided(context.WithValue(p.users.With(r, user), panelKey{}, p), user.AuthIdentifier())

	return err
}

// What the panel's stack gives the request of the caller, without its session. In a panel with tenants, a call runs
// under a tenant, as the panel's pages do, since its checks and the grant hooks that answer them hold per tenant. The
// tenant that the URL names must be one of the user's and one that the credential works in. Either refusal is the same
// 404, so that a credential doesn't tell which tenants exist.
func (p *panel) actingAs(r *web.Request, caller *caller) (*web.Request, error) {
	ctx, err := p.languages.resolve(r, caller.user)
	if err != nil {
		return nil, err
	}
	ctx = asksOnce(p.serves(p.forms(p.users.With(ctx, caller.user), r.URL.RawQuery)), r)
	tenants, limited := caller.grant.Tenants()
	if p.tenancy == nil {
		if limited {
			return nil, web.Errorf(http.StatusForbidden, "The credential is limited to some tenants: call the server under the URL of one of them.")
		}

		return r.WithContext(ctx), nil
	}
	if r.PathValue("tenant") == "" {
		return nil, web.Errorf(http.StatusForbidden, "The panel has tenants: call the server under the URL of one of yours.")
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

// The client grants build their events without the panel. It logs them as the panel's own, never with a secret.
func (p *panel) dispatchAI(r *web.Request, e any) {
	switch named := e.(type) {
	case ai.ClientAuthorized:
		named.Panel, named.IP = p.path, r.IP()
		slog.InfoContext(r, "Panel AI client authorized", "panel", named.Panel, "actor", named.Actor, "client", named.Client, "grant", named.Grant.String(), "issuer", named.Issuer, "ip", named.IP)
		e = named
	case ai.ClientRevoked:
		named.Panel, named.IP = p.path, r.IP()
		slog.InfoContext(r, "Panel AI client revoked", "panel", named.Panel, "actor", named.Actor, "user", named.User, "client", named.Client, "ip", named.IP)
		e = named
	case ai.ScopeElevated:
		named.Panel, named.IP = p.path, r.IP()
		slog.InfoContext(r, "Panel AI scope elevated", "panel", named.Panel, "actor", named.Actor, "client", named.Client, "added", named.Added.String(), "ip", named.IP)
		e = named
	case ai.GrantRefused:
		named.Panel = p.path
		slog.WarnContext(r, "Panel AI grant refused", "panel", named.Panel, "issuer", named.Issuer, "client", named.Client, "reason", named.Reason, "ip", named.IP)
		e = named
	}
	dispatch(r, e)
}
