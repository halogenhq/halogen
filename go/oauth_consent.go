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
	member.Get(authorizePath, p.showConsent).Name("oauth.authorize")
	member.Post(authorizePath, p.storeConsent)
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
		return refusedClient(err)
	}
	redirectURI, err := asked.RedirectURI(client)
	if err != nil {
		return web.Fail(web.Errorf(http.StatusBadRequest, "%s", err))
	}
	pending, invalid := asked.Authorization(client, redirectURI, p.mcpURL(r))
	if invalid != nil {
		return sendBack(r, oauth.Answer(redirectURI, asked["state"], p.rootURL(r), "error", invalid.Code, "error_description", invalid.Description))
	}
	user := auth.ID(r)
	consent, given, err := p.ai.oauth.Consent(r, user, client)
	if err != nil {
		return web.Fail(err)
	}
	offer, err := p.aiOffer(r)
	if err != nil {
		return web.Fail(err)
	}
	if given && pending.Grant.IsWithin(consent) && offers(offer.scopes, pending.Grant) {
		return p.authorized(r, pending, pending.Grant)
	}

	id := str.Random(40)
	if err := cache.Put(r, p.pendingKey(r, id), *pending, pendingConsent); err != nil {
		return web.Fail(err)
	}
	resources, err := p.consentResources(r)
	if err != nil {
		return web.Fail(err)
	}
	props := pages.OAuthAuthorize{
		Client: schema.OAuthClientInfo{Name: client.Name, Host: client.Host(), LogoURI: client.LogoURI, ClientURI: client.ClientURI},
		URL:    p.rootURL(r) + authorizePath, Request: id, RedirectURI: pending.RedirectURI, IsStepUp: given,
		Scopes: p.consentScopes(r, pending.Grant, consent, offer.scopes), Resources: resources, SelectedResources: []string{},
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
}

func (p *panel) storeConsent(r *web.Request) *web.Response {
	var answer consentAnswer
	if err := r.ValidateInto(&answer); err != nil {
		return web.Fail(err)
	}
	pending, err := p.takePending(r, answer.Request)
	if err != nil {
		return web.Fail(err)
	}
	resources, err := p.consentResources(r)
	if err != nil {
		return web.Fail(err)
	}
	slugs := make([]string, len(resources))
	for i, resource := range resources {
		slugs[i] = resource.Slug
	}
	offer, err := p.aiOffer(r)
	if err != nil {
		return web.Fail(err)
	}
	// A forged answer may tick a scope that the page didn't show.
	ticked := slices.DeleteFunc(slices.Clone(answer.Scopes), func(scope string) bool { return !slices.Contains(offer.scopes, ai.Scope(scope)) })
	grant := chosenGrant(pending.Grant, ticked, answer.Resources, slugs)
	if !answer.Allow || grant.IsEmpty() {
		return sendBack(r, oauth.Answer(pending.RedirectURI, pending.State, p.rootURL(r), "error", "access_denied"))
	}
	client, err := p.ai.oauth.KnownClient(r, pending.ClientID)
	if err != nil {
		return refusedClient(err)
	}
	allowed, err := p.ai.oauth.Allow(r, auth.ID(r), client, grant)
	if err != nil {
		return web.Fail(err)
	}
	if allowed != nil {
		p.dispatchAI(r, allowed)
	}

	return p.authorized(r, pending, grant)
}

func (p *panel) authorized(r *web.Request, pending *oauth.Authorization, grant ai.Grant) *web.Response {
	code, err := p.ai.oauth.IssueCode(r, auth.ID(r), pending, grant)
	if err != nil {
		return web.Fail(err)
	}

	return sendBack(r, oauth.Answer(pending.RedirectURI, pending.State, p.rootURL(r), "code", code))
}

func refusedClient(err error) *web.Response {
	if refusal, ok := errors.AsType[*oauth.Error](err); ok {
		return web.Fail(web.Errorf(http.StatusBadRequest, "%s", refusal.Description))
	}

	return web.Fail(err)
}

// The pending request is in the cache, not the session, which each request writes whole as it ends: one that overlapped
// the consent page would drop it. No other user, session or panel answers it, and the hash keeps the session's ID out of
// the cache.
func (p *panel) pendingKey(r *web.Request, id string) string {
	sum := sha256.Sum256([]byte(strings.Join([]string{p.channelPath(), auth.ID(r), r.Session().ID(), id}, "\x00")))

	return "halogen.oauth_request:" + hex.EncodeToString(sum[:])
}

// A cache's read and its removal are two steps, so the mark that only one request can add decides who answers.
func (p *panel) takePending(r *web.Request, id string) (*oauth.Authorization, error) {
	key := p.pendingKey(r, id)
	pending, found, err := cache.Get[oauth.Authorization](r, key)
	if err != nil {
		return nil, err
	}
	if found {
		if found, err = cache.Add(r, key+":answered", true, pendingConsent); err != nil {
			return nil, err
		}
	}
	if !found {
		return nil, web.Errorf(http.StatusBadRequest, "%s", p.trans(r, "oauth.consent.expired", nil))
	}

	return &pending, cache.Forget(r, key)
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

// Never more than the client asked for. listed is the resources that the user may open.
func chosenGrant(asked ai.Grant, scopes, resources, listed []string) ai.Grant {
	ticked := ai.GrantOf(slices.DeleteFunc(asked.Scopes(), func(scope ai.ResourceScope) bool {
		return !slices.Contains(scopes, string(scope.Scope))
	})...)
	narrowed := slices.DeleteFunc(slices.Clone(resources), func(slug string) bool { return !slices.Contains(listed, slug) })
	if len(narrowed) == 0 {
		return ticked
	}

	return ticked.Only(narrowed...)
}

// Whether grant asks for nothing but the scopes that the user's role is offered for a personal access token: no
// client gets more.
func offers(offered []ai.Scope, grant ai.Grant) bool {
	return !slices.ContainsFunc(grant.Scopes(), func(asked ai.ResourceScope) bool { return !slices.Contains(offered, asked.Scope) })
}

func (p *panel) consentScopes(r *web.Request, asked, granted ai.Grant, offered []ai.Scope) []schema.ConsentScope {
	has := func(grant ai.Grant, scope ai.Scope) bool {
		return slices.ContainsFunc(grant.Scopes(), func(held ai.ResourceScope) bool { return held.Scope == scope })
	}
	scopes := []schema.ConsentScope{}
	for _, scope := range offered {
		if has(asked, scope) {
			scopes = append(scopes, schema.ConsentScope{Scope: string(scope), Label: p.trans(r, "oauth.scopes."+string(scope), nil), IsGranted: has(granted, scope)})
		}
	}

	return scopes
}

func (p *panel) consentResources(r *web.Request) ([]schema.ConsentResource, error) {
	resources := []schema.ConsentResource{}
	for _, resource := range p.resources {
		if resource.isNested() {
			continue
		}
		lists, err := isAllowed(resource.authorizeViewAny(r))
		if err != nil {
			return nil, err
		}
		if lists {
			resources = append(resources, schema.ConsentResource{Slug: resource.labels.Slug, Label: resource.labels.In(r).NavigationLabel})
		}
	}

	return resources, nil
}
