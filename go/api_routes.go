package halogen

import (
	"context"
	"errors"
	"math"
	"net/http"
	"slices"
	"strconv"
	"strings"
	"time"

	"go.laravel.com/middleware"
	"go.laravel.com/rate"
	"go.laravel.com/routing"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/httpapi"
	"halogenhq.dev/halogen/internal/maintenance"
	"halogenhq.dev/halogen/internal/oauth"
	"halogenhq.dev/halogen/schema"
)

const (
	apiPath = "/api"
	// RFC 9728, section 3.1: the well-known path precedes the resource's own.
	protectedResourcePath = "/.well-known/oauth-protected-resource"
	// How many calls a minute one network makes at least, which the limits per user narrow once the credential is
	// read (D49).
	perNetwork = 600
)

// The API's own paths beat a resource's, so a resource that the API opens takes none of them as its slug.
var apiSegments = []string{"actions", "runs", "search"}

// Under a record's path, so a resource nested under one that serves files takes another slug.
const apiFiles = "files"

// A pattern that ends in {path...} under the API would be as specific as a page's {exports}/{file} under a tenant, which
// the router refuses, so the API takes each depth that its paths reach, a nested resource's relation being the deepest.
var apiDepths = []string{"", "/{s1}", "/{s1}/{s2}", "/{s1}/{s2}/{s3}", "/{s1}/{s2}/{s3}/{s4}", "/{s1}/{s2}/{s3}/{s4}/{s5}", "/{s1}/{s2}/{s3}/{s4}/{s5}/{s6}", "/{s1}/{s2}/{s3}/{s4}/{s5}/{s6}/{rest...}"}

// Every method that a client sends, by name: the router refuses a pattern of all methods beside an impersonation link's
// GET /{impersonation}/{user}, whose path is the more general. GET stands for HEAD too.
var apiMethods = []string{http.MethodGet, http.MethodPost, http.MethodPut, http.MethodPatch, http.MethodDelete, http.MethodOptions}

type apiCallerKey struct{}

// networkLimit returns how many calls a minute one network makes before anyone reads its token: the larger of perNetwork
// and what the panel gives a user. A [rate.Limit] tells its number in its text alone, as in 120/1m0s.
func networkLimit(limit rate.Limit) int {
	most, every, _ := strings.Cut(limit.String(), "/")
	calls, err := strconv.ParseFloat(most, 64)
	span, spanErr := time.ParseDuration(every)
	if err != nil || spanErr != nil || span <= 0 {
		return perNetwork
	}

	return max(perNetwork, int(math.Ceil(calls*time.Minute.Seconds()/span.Seconds())))
}

// A panel with tenants serves its API under each tenant, through the tenant's path or its host. Every path under the
// API's root answers past the credential's check, so that none falls through to the panel's pages and their login.
func (p *panel) apiRoutes(route *routing.Router) {
	if p.ai.api == nil {
		return
	}
	routes, path := route, p.basePath()+apiPath
	if p.tenancy != nil {
		if p.tenantOptions.domain != "" {
			routes = route.Domain(p.tenantOptions.domain)
		} else {
			path = p.basePath() + p.tenantRoutePath() + apiPath
		}
	}
	name := "halogen." + p.id + ".api."
	routes.Get(protectedResourcePath+path, p.showAPIMetadata).Name(name + "metadata").
		Middleware(middleware.ThrottlePerMinute(60).WithBucket("halogen.api-metadata")).Limits(web.Limits{Body: oauthBody})
	api := routes.Middleware(
		web.MiddlewareFunc(httpapi.Problems),
		middleware.ThrottlePerMinute(networkLimit(p.ai.api.RateLimit)).WithBucket("halogen.api"),
		web.MiddlewareFunc(maintenance.Report),
		web.MiddlewareFunc(p.authenticateAPI),
	).Limits(web.Limits{Body: programBody, Fields: web.NoLimit})
	// Named at its root, which an OAuth token of a tenant's API is bound to.
	api.Match(apiMethods, path, p.serveAPI).Name("halogen." + p.id + ".api")
	for _, depth := range apiDepths[1:] {
		api.Match(apiMethods, path+depth, p.serveAPI)
	}
}

// The API's root under the request's tenant, such as /admin/forge/api.
func (p *panel) apiRoot(r *web.Request) string {
	return p.base(r) + apiPath
}

func (p *panel) apiMetadataURL(r *web.Request) string {
	return r.Root() + protectedResourcePath + p.apiRoot(r)
}

// It names the panel's authorization server when it has one, which issues tokens for this URL.
func (p *panel) showAPIMetadata(r *web.Request) *web.Response {
	resource := r.Root() + strings.TrimPrefix(r.URL.Path, protectedResourcePath)

	return oauth.Document(oauth.ProtectedResourceMetadata(resource, p.brandName, p.issuers(r)...))
}

// RFC 6750's challenge, which leads a script to the API's metadata.
func (p *panel) apiChallenge(r *web.Request, failure, detail, description string) *web.Response {
	challenge := bearerChallenge(p.apiMetadataURL(r), failure, description)

	return web.Fail(&web.Error{Status: http.StatusUnauthorized, Message: detail, Header: http.Header{"WWW-Authenticate": {challenge}}})
}

// A personal access token reaches the API, and an OAuth token that the panel's authorization server issued for this very
// URL (RFC 8707): the API at the panel's URL, or under the tenant that the request names. The panel's ability, the
// tenant and the limits per user come before any handler, and each refusal that the panel or a policy answers is a
// security event.
func (p *panel) authenticateAPI(r *web.Request, next web.Next) *web.Response {
	bearer := r.BearerToken()
	if bearer == "" {
		return p.apiChallenge(r, "", "Send a personal access token or an OAuth access token in an `Authorization: Bearer` header.", "")
	}
	audience, err := p.calledURL(r, tokenServerAPI)
	if err != nil {
		return web.Fail(err)
	}
	caller, err := p.callerOf(r, bearer, audience)
	if errors.Is(err, ai.ErrTokenWithoutPanel) {
		return p.apiChallenge(r, "invalid_token", tokenWithoutPanel, tokenWithoutPanel)
	}
	if err != nil {
		return web.Fail(err)
	}
	if caller == nil {
		return p.apiChallenge(r, "invalid_token", "The credential is unknown, expired, revoked or for another server: send a token that works here.", "")
	}
	r = r.WithContext(withOrigin(r.Context(), Origin{Kind: schema.ActivityOriginKindAPI, Client: caller.client, Token: caller.token}))
	denied := func() {
		dispatch(r, AuthorizationDenied{Panel: p.path, Actor: caller.user.AuthIdentifier(), Origin: OriginOf(r), Method: r.Method, Path: r.URL.Path})
	}
	refusal := p.admits(r, caller.user)
	if allowed, err := isAllowed(refusal); err != nil {
		return web.Fail(err)
	} else if !allowed {
		denied()
		return web.Fail(refusal)
	}
	acting, err := p.actingAs(r, caller)
	if err != nil {
		if web.StatusOf(err) == http.StatusForbidden {
			denied()
		}
		return web.Fail(err)
	}
	writes := !slices.Contains([]string{http.MethodGet, http.MethodHead, http.MethodOptions}, r.Method)
	if err := p.countCall(acting, caller, writes, p.ai.api.RateLimit, p.ai.api.WriteRateLimit, "halogen.api"); err != nil {
		return web.Fail(err)
	}
	res := next(acting.WithContext(context.WithValue(acting.Context(), apiCallerKey{}, caller)))
	if res.Status == http.StatusForbidden {
		denied()
	}

	return res
}

func apiCallerOf(ctx context.Context) *caller {
	found, _ := ctx.Value(apiCallerKey{}).(*caller)

	return found
}

// An apiPlace is the resource that a path under the API names, with its parent's key for a nested one, and what the
// path names past it: [], [key], [actions, name], [key, files, field] or [key, relationships, relation].
type apiPlace struct {
	resource  *resource
	parentKey string
	rest      []string
}

// The API's paths, as Rust's router matches them: a fixed segment beats a key.
func (p *panel) serveAPI(r *web.Request) *web.Response {
	var segments []string
	for _, name := range []string{"s1", "s2", "s3", "s4", "s5", "s6", "rest"} {
		if value := r.PathValue(name); value != "" {
			segments = append(segments, strings.Split(value, "/")...)
		}
	}
	api := p.ai.api
	switch {
	case len(segments) == 1 && segments[0] == "openapi.json":
		return p.apiDocument(r)
	case len(segments) == 1 && segments[0] == "search" && api.Search:
		return p.apiSearch(r)
	case len(segments) == 2 && segments[0] == "actions" && len(api.Actions) > 0:
		return p.apiPanelAction(r, segments[1])
	case len(segments) == 2 && segments[0] == "runs" && p.apiHasActions():
		return p.apiRun(r, segments[1])
	}
	place, ok := p.apiPlaceOf(segments)
	if !ok {
		return web.Abort(http.StatusNotFound)
	}
	exposure := place.resource.resolved.exposures[bind.InterfaceAPI]
	switch rest := place.rest; {
	case len(rest) == 0:
		return p.apiCollection(r, place)
	case len(rest) == 1:
		return p.apiRecord(r, place, rest[0])
	case len(rest) == 2 && rest[0] == "actions" && exposure.HasActions():
		return p.apiActions(r, place, rest[1])
	case len(rest) == 3 && rest[1] == apiFiles && len(place.resource.filePlaces()) > 0:
		return p.apiFile(r, place, rest[0], rest[2])
	case len(rest) == 3 && rest[1] == "relationships" && len(exposure.RelationManagers) > 0:
		return p.apiRelationships(r, place, rest[0], rest[2])
	}

	return web.Abort(http.StatusNotFound)
}

// The API serves a resource once, as the global search does: a clone beside it has the same records.
func (p *panel) apiResources() []*resource {
	var served []*resource
	seen := make(map[*resource]bool)
	for _, resource := range p.resources {
		if resource.resolved.exposures[bind.InterfaceAPI].IsOpen() && !seen[resource.registered()] {
			seen[resource.registered()] = true
			served = append(served, resource)
		}
	}

	return served
}

// A nested resource is served under its parent's key.
func (p *panel) apiServed(slug, parent string) (*resource, bool) {
	for _, resource := range p.apiResources() {
		if resource.labels.Slug != slug {
			continue
		}
		var parentSlug string
		if up := resource.parent(); up != nil {
			parentSlug = up.labels.Slug
		}
		if parentSlug == parent {
			return resource, true
		}
	}

	return nil, false
}

func (p *panel) apiPlaceOf(segments []string) (apiPlace, bool) {
	if len(segments) == 0 {
		return apiPlace{}, false
	}
	top, served := p.apiServed(segments[0], "")
	ownAction := served && len(segments) == 3 && segments[1] == "actions" && top.resolved.exposures[bind.InterfaceAPI].HasActions()
	if len(segments) >= 3 && !ownAction {
		if child, ok := p.apiServed(segments[2], segments[0]); ok {
			return apiPlace{resource: child, parentKey: segments[1], rest: segments[3:]}, true
		}
	}
	if !served {
		return apiPlace{}, false
	}

	return apiPlace{resource: top, rest: segments[1:]}, true
}

func (p *panel) apiHasActions() bool {
	return slices.ContainsFunc(p.resources, func(resource *resource) bool {
		return resource.resolved.exposures[bind.InterfaceAPI].HasActions()
	})
}

func methodNotAllowed(allow string) *web.Response {
	return web.Fail(&web.Error{Status: http.StatusMethodNotAllowed, Header: http.Header{"Allow": {allow}}})
}
