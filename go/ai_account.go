package halogen

import (
	"bytes"
	"context"
	"encoding/json/v2"
	"net/http"
	"net/url"
	"slices"
	"strings"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/date"
	"go.laravel.com/inertia"
	"go.laravel.com/routing"
	"go.laravel.com/validation/rule"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/oauth"
	"halogenhq.dev/halogen/schema"
)

const (
	accessTokensPath = "/access-tokens"
	aiClientsPath    = "/ai-clients"
	// What reopens the modal once the user has confirmed their password.
	newTokenQuery = "new_token=1"
)

// The MCP server that a token connects to: none in a panel that serves its HTTP API alone.
func (p *panel) tokenMCPURL(ctx context.Context) *string {
	if p.ai.mcp == nil {
		return nil
	}
	url := p.mcpURL(ctx)

	return &url
}

func (p *panel) keepsAIAccess() bool {
	return p.ai.tokens != nil || p.ai.oauth != nil
}

func (p *panel) aiAccountRoutes(route *routing.Router) {
	if p.ai.tokens != nil {
		route.Post(accessTokensPath, p.storeAccessToken)
		route.Delete(accessTokensPath+"/{token}", p.revokeAccessToken)
	}
	if p.ai.oauth != nil {
		route.Delete(aiClientsPath+"/{client}", p.disconnectClient)
	}
}

func (p *panel) aiRecordRoutes(route *routing.Router, pages *resourcePages) {
	if !pages.resource.isOfUsers() || pages.resource.isNested() {
		return
	}
	if p.ai.tokens != nil {
		route.Delete("/{record}"+accessTokensPath+"/{token}", pages.revokeAccessToken).Name("access-tokens.destroy")
	}
	if p.ai.oauth != nil {
		route.Delete("/{record}"+aiClientsPath+"/{client}", pages.disconnectClient).Name("ai-clients.destroy")
	}
}

func (r *resource) isOfUsers() bool {
	return r.model != nil && r.model.Type() == r.users.Type()
}

// tokenOffer is what a new token of a user may cover, and the scopes of what a client's consent may grant. A token
// opens nothing by itself: each call still runs under its interface's access and the user's policies.
type tokenOffer struct {
	scopes    []ai.Scope
	resources []schema.AIResourceOption
	lifetimes []int
}

func (p *panel) tokenOffer(ctx context.Context) (tokenOffer, error) {
	offer, err := p.aiOffer(ctx, p.ai.api != nil)
	if err != nil {
		return tokenOffer{}, err
	}
	offer.lifetimes = tokenLifetimes(p.ai.tokens.LongestLifetime())

	return offer, nil
}

// A client's token is for the MCP server alone (RFC 8707), so its consent offers what the server opens.
func (p *panel) clientOffer(ctx context.Context) (tokenOffer, error) {
	return p.aiOffer(ctx, false)
}

func (p *panel) aiOffer(ctx context.Context, withAPI bool) (tokenOffer, error) {
	offer := tokenOffer{resources: []schema.AIResourceOption{}}
	offered := map[ai.Scope]bool{}
	for _, resource := range p.resources {
		exposures := p.openExposures(resource, withAPI)
		if resource.isNested() || len(exposures) == 0 {
			continue
		}
		lists, err := isAllowed(resource.authorizeViewAny(ctx))
		if err != nil {
			return tokenOffer{}, err
		}
		if !lists {
			continue
		}
		offer.resources = append(offer.resources, schema.AIResourceOption{Value: resource.labels.Slug, Label: resource.labels.In(ctx).NavigationLabel})
		var opened []ai.Scope
		for _, exposure := range exposures {
			offered[ai.ScopeRead] = offered[ai.ScopeRead] || exposure.Reads
			if exposure.Creates || exposure.Updates || len(exposure.RelationManagers) > 0 {
				opened = append(opened, ai.ScopeWrite)
			}
			if exposure.Deletes {
				opened = append(opened, ai.ScopeDelete)
			}
			if exposure.HasActions() {
				opened = append(opened, ai.ScopeActions)
			}
		}
		if len(opened) == 0 {
			continue
		}
		creates, err := isAllowed(resource.authorizeCreate(ctx))
		if err != nil {
			return tokenOffer{}, err
		}
		if creates {
			for _, scope := range opened {
				offered[scope] = true
			}
		}
	}
	for _, scope := range ai.Scopes() {
		if offered[scope] {
			offer.scopes = append(offer.scopes, scope)
		}
	}

	return offer, nil
}

// What the resource opens to the MCP server, and to the HTTP API with withAPI, that the panel serves.
func (p *panel) openExposures(resource *resource, withAPI bool) []bind.Exposure {
	var open []bind.Exposure
	if exposure := resource.exposures[bind.InterfaceMCP]; p.ai.mcp != nil && exposure.IsOpen() {
		open = append(open, exposure)
	}
	if exposure := resource.exposures[bind.InterfaceAPI]; withAPI && p.ai.api != nil && exposure.IsOpen() {
		open = append(open, exposure)
	}

	return open
}

// A forged request may name what the offer leaves out. It returns the field and the message of the refusal.
func (o tokenOffer) grant(asked newAccessToken) (grant ai.Grant, field, refusal string) {
	if len(asked.Scopes) == 0 {
		return ai.Grant{}, "scopes", "ai.tokens.scopes_required"
	}
	scopes := make([]ai.Scope, len(asked.Scopes))
	for i, scope := range asked.Scopes {
		scopes[i] = ai.Scope(scope)
		if !slices.Contains(o.scopes, scopes[i]) {
			return ai.Grant{}, "scopes", "ai.tokens.invalid_scopes"
		}
	}
	for _, slug := range asked.Resources {
		if !slices.ContainsFunc(o.resources, func(option schema.AIResourceOption) bool { return option.Value == slug }) {
			return ai.Grant{}, "resources", "ai.tokens.invalid_resources"
		}
	}
	if !slices.Contains(o.lifetimes, asked.ExpiresInDays) {
		return ai.Grant{}, "expiresInDays", "ai.tokens.invalid_expiry"
	}
	if grant = ai.NewGrant(scopes...); len(asked.Resources) > 0 {
		grant = grant.Only(asked.Resources...)
	}

	return grant, "", ""
}

func (o tokenOffer) options(confirmURL string) *schema.NewAccessTokenOptions {
	const usual = 30
	options := &schema.NewAccessTokenOptions{
		ConfirmURL: confirmURL, ExpiresInDays: o.lifetimes, Resources: o.resources, Scopes: scopeNames(o.scopes),
	}
	if slices.Contains(o.lifetimes, usual) {
		options.DefaultExpiresInDays = usual
	} else if len(o.lifetimes) > 0 {
		options.DefaultExpiresInDays = o.lifetimes[len(o.lifetimes)-1]
	}

	return options
}

const day = 24 * time.Hour

func tokenLifetimes(longest time.Duration) []int {
	offered := []int{}
	for _, days := range []int{7, 30, 90} {
		if time.Duration(days)*day <= longest {
			offered = append(offered, days)
		}
	}
	if whole := int(longest / day); len(offered) == 0 && whole > 0 {
		offered = append(offered, whole)
	}

	return offered
}

func scopeNames(scopes []ai.Scope) []string {
	named := make([]string, len(scopes))
	for i, scope := range scopes {
		named[i] = string(scope)
	}

	return named
}

// The tokens and the clients of user. record is the path of their View page, which an admin reads, and empty on the
// user's own page.
func (p *panel) aiAccess(ctx context.Context, user, record string) (*schema.AIAccessState, error) {
	state := &schema.AIAccessState{
		IsOwn: record == "", MCPURL: p.tokenMCPURL(ctx), Clients: []schema.AIClientItem{}, Tokens: []schema.AccessTokenItem{},
	}
	if p.ai.tokens != nil {
		tokens, err := p.ai.tokens.List(ctx, user)
		if err != nil {
			return nil, err
		}
		for _, token := range tokens {
			state.Tokens = append(state.Tokens, p.accessTokenItem(ctx, token))
		}
		location, err := p.urlHere(ctx, record+accessTokensPath)
		if err != nil {
			return nil, err
		}
		state.TokensURL = &location
		if state.IsOwn {
			offer, err := p.tokenOffer(ctx)
			if err != nil {
				return nil, err
			}
			state.NewToken = offer.options(p.rootURL(ctx) + "/confirm-password")
		}
	}
	if p.ai.oauth != nil {
		connections, err := p.ai.oauth.Connections(ctx, user)
		if err != nil {
			return nil, err
		}
		for _, connection := range connections {
			state.Clients = append(state.Clients, p.aiClientItem(ctx, connection))
		}
		location, err := p.urlHere(ctx, record+aiClientsPath)
		if err != nil {
			return nil, err
		}
		state.ClientsURL = &location
	}

	return state, nil
}

// The URL of path under the request's tenant, or under the panel.
func (p *panel) urlHere(ctx context.Context, path string) (string, error) {
	if current, ok := tenantOf(ctx); ok {
		return p.tenantURL(ctx, current.Segment, path)
	}

	return p.rootURL(ctx) + path, nil
}

func instant(at time.Time) string {
	return at.UTC().Format(time.RFC3339Nano)
}

func (p *panel) accessTokenItem(ctx context.Context, token ai.AccessToken) schema.AccessTokenItem {
	item := schema.AccessTokenItem{
		ID: token.ID, Name: token.Name, Grant: p.grantSummary(ctx, token.Grant),
		CreatedAt: instant(token.CreatedAt), ExpiresAt: instant(token.ExpiresAt), IsExpired: !token.ExpiresAt.After(date.Now(ctx)),
	}
	if token.LastUsedAt != nil {
		item.LastUsedAt = new(instant(*token.LastUsedAt))
	}

	return item
}

func (p *panel) aiClientItem(ctx context.Context, connection oauth.Connection) schema.AIClientItem {
	item := schema.AIClientItem{
		ID: connection.ID, Name: connection.Name, LogoURL: connection.LogoURI,
		Grant: p.grantSummary(ctx, connection.Grant), ConnectedAt: instant(connection.ConnectedAt),
	}
	if connection.Issuer != "" {
		item.Issuer = &connection.Issuer
	}
	if host := connection.Host(); host != "" {
		item.Host = &host
	}

	return item
}

// A resource that the panel lacks keeps its slug.
func (p *panel) grantSummary(ctx context.Context, grant ai.Grant) schema.AIGrantSummary {
	var scopes []ai.Scope
	var slugs []string
	everywhere := false
	for _, granted := range grant.Scopes() {
		scopes = append(scopes, granted.Scope)
		slugs = append(slugs, granted.Resource)
		everywhere = everywhere || granted.Resource == ""
	}
	summary := schema.AIGrantSummary{Scopes: scopeNames(slices.DeleteFunc(ai.Scopes(), func(scope ai.Scope) bool { return !slices.Contains(scopes, scope) }))}
	if everywhere {
		return summary
	}
	slices.Sort(slugs)
	slugs = slices.Compact(slugs)
	summary.Resources = []string{}
	for _, resource := range p.resources {
		if i := slices.Index(slugs, resource.labels.Slug); i >= 0 {
			summary.Resources = append(summary.Resources, resource.labels.In(ctx).NavigationLabel)
			slugs = slices.Delete(slugs, i, i+1)
		}
	}
	summary.Resources = append(summary.Resources, slugs...)

	return summary
}

// The prop of a page whose form places form.NewAIAccess where the user sees it.
func (p *panel) pageAIAccess(r *web.Request, form schema.Form) (*inertia.Prop, error) {
	if !p.keepsAIAccess() {
		return nil, nil
	}
	components, err := json.Marshal(form)
	if err != nil || !bytes.Contains(components, []byte(`"component":"AiAccess"`)) {
		return nil, err
	}

	return inertia.Lazy(func(context.Context) (*schema.AIAccessState, error) { return p.aiAccess(r, auth.ID(r), "") }), nil
}

// The prop of a user's View page, null for a viewer whom the policy's RevokeAIAccess refuses.
func (pg *resourcePages) aiAccessProp(r *web.Request, record any) *inertia.Prop {
	if !pg.panel.keepsAIAccess() || !pg.resource.isOfUsers() || pg.resource.isNested() {
		return nil
	}

	return inertia.Lazy(func(context.Context) (*schema.AIAccessState, error) {
		allowed, err := isAllowed(pg.resource.authorizeRevokeAIAccess(r, record))
		if err != nil || !allowed {
			return nil, err
		}
		key, err := pg.resource.routeKeyOf(record)
		if err != nil {
			return nil, err
		}

		return pg.panel.aiAccess(r, memberID(record), "/"+pg.resource.labels.Slug+"/"+url.PathEscape(key))
	})
}

func (r *resource) authorizeRevokeAIAccess(ctx context.Context, record any) error {
	if r.policy.revokeAIAccess == nil {
		return auth.Allow(false)
	}

	return r.asksAlone(ctx, r.policy.revokeAIAccess, record)
}

// The record of the users' resource is one of the panel's users.
func memberID(record any) string {
	return record.(auth.Authenticatable).AuthIdentifier()
}

type newAccessToken struct {
	Name          string   `json:"name"`
	Scopes        []string `json:"scopes"`
	Resources     []string `json:"resources"`
	ExpiresInDays int      `json:"expiresInDays"`
}

// The answer alone holds the token's plain text, with Cache-Control: no-store, so that no page's props, browser history
// or cache ever holds it.
func (p *panel) storeAccessToken(r *web.Request) *web.Response {
	var asked newAccessToken
	if err := r.ValidateInto(&asked, rule.Field(&asked.Name, rule.Required, rule.Max(255))); err != nil {
		return web.Fail(err)
	}
	offer, err := p.tokenOffer(r)
	if err != nil {
		return web.Fail(err)
	}
	grant, field, refusal := offer.grant(asked)
	if refusal != "" {
		return web.Invalid(field, p.trans(r, refusal, nil))
	}
	if err := p.accounts.ConfirmBefore(r, newTokenQuery); err != nil {
		return web.Fail(err)
	}
	user := auth.ID(r)
	created, err := p.ai.tokens.Create(r, user, ai.NewAccessToken{
		Name: strings.TrimSpace(asked.Name), Grant: grant, ExpiresIn: time.Duration(asked.ExpiresInDays) * day,
	})
	if err != nil {
		return web.Fail(err)
	}
	p.dispatchAI(r, ai.AccessTokenCreated{Actor: user, Token: created.ID, Name: created.Name, Grant: created.Grant, ExpiresAt: created.ExpiresAt})

	return web.JSON(schema.CreatedAccessToken{
		PlainText: created.PlainText(), Token: p.accessTokenItem(r, created.AccessToken), MCPURL: p.tokenMCPURL(r),
	}).WithHeader("Cache-Control", "no-store")
}

func (p *panel) revokeAccessToken(r *web.Request) *web.Response {
	return p.revokeToken(r, auth.ID(r))
}

func (p *panel) disconnectClient(r *web.Request) *web.Response {
	return p.disconnect(r, auth.ID(r))
}

func (pg *resourcePages) revokeAccessToken(r *web.Request) *web.Response {
	member, err := pg.member(r)
	if err != nil {
		return web.Fail(err)
	}

	return pg.panel.revokeToken(r, member)
}

func (pg *resourcePages) disconnectClient(r *web.Request) *web.Response {
	member, err := pg.member(r)
	if err != nil {
		return web.Fail(err)
	}

	return pg.panel.disconnect(r, member)
}

// The user whom the request's record is, once its policy lets the viewer view them and revoke their access.
func (pg *resourcePages) member(r *web.Request) (string, error) {
	record, err := pg.resource.find(r, r.PathValue("record"))
	if err != nil {
		return "", err
	}
	if err := pg.resource.authorize(r, schema.RecordAbilityView, record); err != nil {
		return "", err
	}

	return memberID(record), pg.resource.authorizeRevokeAIAccess(r, record)
}

// A token that isn't user's is a 404.
func (p *panel) revokeToken(r *web.Request, user string) *web.Response {
	id := r.PathValue("token")
	revoked, err := p.ai.tokens.Revoke(r, user, id)
	if err != nil {
		return web.Fail(err)
	}
	if !revoked {
		return web.Abort(http.StatusNotFound)
	}
	p.dispatchAI(r, ai.AccessTokenRevoked{Actor: auth.ID(r), User: user, Token: id})
	NewNotification(p.trans(r, "ai.tokens.revoked", nil)).Status(schema.StatusSuccess).send(r)

	return web.Back()
}

// A client that user never let in is a 404.
func (p *panel) disconnect(r *web.Request, user string) *web.Response {
	connection, err := p.ai.oauth.Disconnect(r, user, r.PathValue("client"))
	if err != nil {
		return web.Fail(err)
	}
	if connection == nil {
		return web.Abort(http.StatusNotFound)
	}
	p.dispatchAI(r, ai.ClientRevoked{Actor: auth.ID(r), User: user, Client: connection.ClientID})
	NewNotification(p.trans(r, "ai.clients.revoked", nil)).Status(schema.StatusSuccess).send(r)

	return web.Back()
}
