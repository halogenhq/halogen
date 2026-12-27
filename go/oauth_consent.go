package halogen

import (
	"crypto/sha256"
	"encoding/hex"
	"errors"
	"net/http"
	"slices"
	"strings"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/cache"
	"go.laravel.com/inertia"
	"go.laravel.com/routing"
	"go.laravel.com/str"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/internal/accountflows"
	"halogenhq.dev/halogen/internal/oauth"
	"halogenhq.dev/halogen/internal/pages"
	"halogenhq.dev/halogen/schema"
)

const (
	authorizePath = "/oauth/authorize"
	// How long the user has to answer the consent page.
	pendingConsent = 10 * time.Minute
)

// The consent page belongs to the panel's user and not to a tenant of theirs.
func (p *panel) consentRoutes(member *routing.Router) {
	if p.ai.oauth == nil {
		return
	}
	member = member.Middleware(web.MiddlewareFunc(refuseImpersonator))
	member.Get(authorizePath, p.showConsent).Name("oauth.authorize")
	member.Post(authorizePath, p.storeConsent)
}

// A client would keep acting as the user after the impersonation.
func refuseImpersonator(r *web.Request, next web.Next) *web.Response {
	if accountflows.IsImpersonated(r) {
		return web.Abort(http.StatusForbidden)
	}

	return next(r)
}

// A client or a redirect URI that isn't trusted shows an error and goes nowhere. Any other wrong request goes back to
// the client with its error. Each answer carries RFC 9207's iss.
func (p *panel) showConsent(r *web.Request) *web.Response {
	asked, err := oauth.ParseParameters(r.URL.RawQuery)
	if err != nil {
		return web.Fail(web.Errorf(http.StatusBadRequest, "%s", err))
	}
	if asked["client_id"] == "" {
		return web.Fail(web.Errorf(http.StatusBadRequest, "the request has no `client_id`"))
	}
	client, err := p.ai.oauth.Client(r, asked["client_id"])
	if err != nil {
		return p.refusedClient(r, asked["client_id"], err)
	}
	redirectURI, err := asked.RedirectURI(client)
	if err != nil {
		return web.Fail(web.Errorf(http.StatusBadRequest, "%s", err))
	}
	doors, err := p.doors(r, p.users.Current(r))
	if err != nil {
		return web.Fail(err)
	}
	reached := make([]string, len(doors))
	for i, d := range doors {
		reached[i] = d.url
	}
	pending, invalid := asked.Authorization(client, redirectURI, reached)
	if invalid != nil {
		return sendBack(r, oauth.Answer(redirectURI, asked["state"], p.rootURL(r), "error", invalid.Code, "error_description", invalid.Description))
	}
	target := doors[slices.Index(reached, pending.Resource)]
	user := auth.ID(r)
	consent, given, err := p.ai.oauth.Consent(r, user, client, p.serverURL(r, target.server))
	if err != nil {
		return web.Fail(err)
	}
	offer, err := p.clientOffer(r, target.server)
	if err != nil {
		return web.Fail(err)
	}
	if within := target.narrow(oauth.WhereAllowed(pending.Grant, consent)); given && target.reachedBy(consent) && within.IsWithin(consent) && offers(offer.scopes, within) {
		return p.authorized(r, pending, within)
	}
	// What the client may do at the panel's other servers shows as granted too.
	granted, err := p.ai.oauth.Granted(r, user, client)
	if err != nil {
		return web.Fail(err)
	}

	id := str.Random(40)
	if err := cache.Put(r, p.pendingKey(r, id), *pending, pendingConsent); err != nil {
		return web.Fail(err)
	}
	resources := consentResources(offer)
	props := pages.OAuthAuthorize{
		Client: schema.OAuthClientInfo{Name: client.Name, Host: client.HostAt(pending.RedirectURI), LogoURI: client.LogoURI, ClientURI: client.ClientURI},
		Server: schema.OAuthServer{URL: target.url, Label: p.doorLabel(r, target)},
		URL:    p.rootURL(r) + authorizePath, Request: id, RedirectURI: pending.RedirectURI, IsStepUp: len(granted) > 0,
		Scopes: p.consentScopes(r, pending.Grant, granted, offer.scopes), Resources: resources, SelectedResources: []string{},
		TenantOptions: offer.tenantOptions(), SelectedTenants: offer.selectedTenants(consent),
	}
	for _, scope := range pending.Grant.Scopes() {
		if scope.Resource != "" && !slices.Contains(props.SelectedResources, scope.Resource) {
			props.SelectedResources = append(props.SelectedResources, scope.Resource)
		}
	}

	// No other site may frame the page to trick a click.
	return pages.RenderInBrowser(r, props).WithHeader("Cache-Control", "no-store").
		WithHeader("X-Frame-Options", "DENY").WithHeader("Content-Security-Policy", "frame-ancestors 'none'")
}

type consentAnswer struct {
	Request   string   `json:"request"`
	Allow     bool     `json:"allow"`
	Scopes    []string `json:"scopes"`
	Resources []string `json:"resources"`
	Tenants   []string `json:"tenants"`
}

func (p *panel) storeConsent(r *web.Request) *web.Response {
	var answer consentAnswer
	if err := r.ValidateInto(&answer); err != nil {
		return web.Fail(err)
	}
	if answer.Allow {
		if err := p.accounts.CheckConfirmed(r); err != nil {
			return web.Fail(err)
		}
	}
	pending, found, err := p.takePending(r, answer.Request)
	if err != nil {
		return web.Fail(err)
	}
	if !found {
		expired := p.trans(r, "oauth.consent.expired", nil)
		return consentErrorPage(http.StatusBadRequest, expired, expired)
	}
	// The user may have left the tenant since the page showed.
	target, err := p.door(r, p.users.Current(r), pending.Resource)
	if err != nil {
		return web.Fail(err)
	}
	if target == nil {
		return sendBack(r, oauth.Answer(pending.RedirectURI, pending.State, p.rootURL(r), "error", "access_denied"))
	}
	offer, err := p.clientOffer(r, target.server)
	if err != nil {
		return web.Fail(err)
	}
	slugs := make([]string, len(offer.resources))
	for i, resource := range offer.resources {
		slugs[i] = resource.Value
	}
	// A forged answer may tick a scope or a resource that the page didn't show.
	ticked := slices.DeleteFunc(slices.Clone(answer.Scopes), func(scope string) bool { return !slices.Contains(offer.scopes, ai.Scope(scope)) })
	grant := chosenGrant(pending.Grant, ticked, answer.Resources, slugs)
	if len(answer.Tenants) > 0 {
		grant = grant.OnlyTenantIDs(offer.tenantIDs(answer.Tenants)...)
	}
	// An answer that leaves out the tenant whose URL the client asked for gives it nothing there.
	if !answer.Allow || target.narrow(grant).IsEmpty() {
		return sendBack(r, oauth.Answer(pending.RedirectURI, pending.State, p.rootURL(r), "error", "access_denied"))
	}
	client, err := p.ai.oauth.KnownClient(r, pending.ClientID)
	if err != nil {
		return p.refusedClient(r, pending.ClientID, err)
	}
	allowed, err := p.ai.oauth.Allow(r, auth.ID(r), client, p.serverURL(r, target.server), grant)
	if err != nil {
		return web.Fail(err)
	}
	if allowed != nil {
		p.dispatchAI(r, allowed)
	}

	return p.authorized(r, &pending, target.narrow(grant))
}

func (p *panel) authorized(r *web.Request, pending *oauth.Authorization, grant ai.Grant) *web.Response {
	code, err := p.ai.oauth.IssueCode(r, auth.ID(r), pending, grant)
	if err != nil {
		return web.Fail(err)
	}

	return sendBack(r, oauth.Answer(pending.RedirectURI, pending.State, p.rootURL(r), "code", code))
}

// The page names the host of a client whose ID is its document's URL.
func (p *panel) refusedClient(r *web.Request, clientID string, err error) *web.Response {
	refusal, ok := errors.AsType[*oauth.Error](err)
	if !ok {
		return web.Fail(err)
	}
	var host string
	if strings.HasPrefix(clientID, "https://") {
		host = oauth.HostOf(clientID)
	}
	status, key := http.StatusBadRequest, "oauth.consent.unknown"
	switch {
	case refusal.Status() == http.StatusServiceUnavailable:
		status, key = http.StatusServiceUnavailable, "oauth.consent.unreachable"
	case host != "":
		key = "oauth.consent.unreadable"
	}

	return consentErrorPage(status, refusal.Description, p.trans(r, key, map[string]string{"host": host}))
}

func consentErrorPage(status int, message, description string) *web.Response {
	return inertia.RenderPage(pages.Error{Error: schema.PageError{Status: status, Message: message}, Description: &description}).
		WithStatus(status)
}

// The pending request is in the cache, not the session, which each request writes whole as it ends: one that overlapped
// the consent page would drop it. No other user, session or panel answers it, and the hash keeps the session's ID out of
// the cache.
func (p *panel) pendingKey(r *web.Request, id string) string {
	sum := sha256.Sum256([]byte(strings.Join([]string{p.channelPath(), auth.ID(r), r.Session().ID(), id}, "\x00")))

	return "halogen.oauth_request:" + hex.EncodeToString(sum[:])
}

// A cache's read and its removal are two steps, so the mark that only one request can add decides who answers.
func (p *panel) takePending(r *web.Request, id string) (pending oauth.Authorization, found bool, err error) {
	key := p.pendingKey(r, id)
	pending, found, err = cache.Get[oauth.Authorization](r, key)
	if err != nil || !found {
		return pending, false, err
	}
	if found, err = cache.Add(r, key+":answered", true, pendingConsent); err != nil || !found {
		return pending, false, err
	}

	return pending, true, cache.Forget(r, key)
}

// An Inertia visit can't follow a redirect to another site, so it gets a full page load. The client's registration or
// its metadata document checked the redirect URI, and nothing else leaves the panel here, whatever a store holds.
func sendBack(r *web.Request, location string) *web.Response {
	if !oauth.IsRedirectURI(location) {
		return web.Fail(web.Errorf(http.StatusBadRequest, "the client's redirect URI is neither HTTPS nor on the loopback address"))
	}
	if r.Header.Get("X-Inertia") != "" {
		return inertia.Location(location)
	}

	return web.Redirect(location).WithStatus(http.StatusSeeOther)
}

// Never more than the client asked for. listed is the resources that the user may open, and an answer that names
// resources keeps to those, which may be none.
func chosenGrant(asked ai.Grant, scopes, resources, listed []string) ai.Grant {
	ticked := ai.GrantOf(slices.DeleteFunc(asked.Scopes(), func(scope ai.ResourceScope) bool {
		return !slices.Contains(scopes, string(scope.Scope))
	})...)
	if len(resources) == 0 {
		return ticked
	}

	return ticked.Only(slices.DeleteFunc(slices.Clone(resources), func(slug string) bool { return !slices.Contains(listed, slug) })...)
}

// Whether grant asks for nothing but the scopes that the user's role is offered at the client's server: no client gets
// more.
func offers(offered []ai.Scope, grant ai.Grant) bool {
	return !slices.ContainsFunc(grant.Scopes(), func(asked ai.ResourceScope) bool { return !slices.Contains(offered, asked.Scope) })
}

// A scope that any of the client's consents grants shows as granted.
func (p *panel) consentScopes(r *web.Request, asked ai.Grant, granted []ai.Grant, offered []ai.Scope) []schema.ConsentScope {
	has := func(grant ai.Grant, scope ai.Scope) bool {
		return slices.ContainsFunc(grant.Scopes(), func(held ai.ResourceScope) bool { return held.Scope == scope })
	}
	scopes := []schema.ConsentScope{}
	for _, scope := range offered {
		if has(asked, scope) {
			isGranted := slices.ContainsFunc(granted, func(grant ai.Grant) bool { return has(grant, scope) })
			scopes = append(scopes, schema.ConsentScope{Scope: string(scope), Label: p.trans(r, "oauth.scopes."+string(scope), nil), IsGranted: isGranted})
		}
	}

	return scopes
}

func consentResources(offer tokenOffer) []schema.ConsentResource {
	resources := make([]schema.ConsentResource, len(offer.resources))
	for i, resource := range offer.resources {
		resources[i] = schema.ConsentResource{Slug: resource.Value, Label: resource.Label}
	}

	return resources
}
