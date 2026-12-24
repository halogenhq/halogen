package halogen

import (
	"bytes"
	"cmp"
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
	"halogenhq.dev/halogen/internal/registry"
	"halogenhq.dev/halogen/internal/tenant"
	"halogenhq.dev/halogen/internal/validate"
	"halogenhq.dev/halogen/schema"
)

const (
	accessTokensPath = "/access-tokens"
	aiClientsPath    = "/ai-clients"
	// What reopens the modal once the user has confirmed their password.
	newTokenQuery = "new_token=1"
)

// The MCP server that a token connects to: the current tenant's in a panel with tenants, where a call runs under one,
// and none in a panel that serves its HTTP API alone.
func (p *panel) tokenMCPURL(ctx context.Context) (*string, error) {
	if p.ai.mcp == nil {
		return nil, nil
	}
	url := p.mcpURL(ctx)
	if current, ok := tenantOf(ctx); ok && p.tenancy != nil {
		var err error
		if url, err = p.tenantServerURL(ctx, tokenServerMCP, current.Segment); err != nil {
			return nil, err
		}
	}

	return &url, nil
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
	// The user's, or nil in a panel without tenants.
	tenants   []tenant.Current
	lifetimes []int
}

func (p *panel) tokenOffer(r *web.Request, tenants []tenant.Current) (tokenOffer, error) {
	offer, err := p.aiOffer(r, tenants, true, true)
	if err != nil {
		return tokenOffer{}, err
	}
	offer.lifetimes = tokenLifetimes(p.ai.tokens.BindAccessTokens().MaxLifetime)

	return offer, nil
}

// A client's token is for one server alone (RFC 8707), so its consent offers what that server opens.
func (p *panel) clientOffer(r *web.Request, server tokenServer) (tokenOffer, error) {
	tenants, err := p.tenantsOf(r, p.users.Current(r))
	if err != nil {
		return tokenOffer{}, err
	}

	return p.aiOffer(r, tenants, server == tokenServerMCP, server == tokenServerAPI)
}

// withMCP and withAPI say whether the offer reaches what the MCP server opens and what the API opens.
func (p *panel) aiOffer(r *web.Request, tenants []tenant.Current, withMCP, withAPI bool) (tokenOffer, error) {
	offer := tokenOffer{resources: []schema.AIResourceOption{}, tenants: tenants}
	offered := map[ai.Scope]bool{}
	var undecided []undecidedScopes
	for _, resource := range p.resources {
		exposures := p.openExposures(resource, withMCP, withAPI)
		if resource.isNested() || len(exposures) == 0 {
			continue
		}
		lists, err := isAllowed(resource.authorizeViewAny(r))
		if err != nil {
			return tokenOffer{}, err
		}
		if !lists {
			continue
		}
		offer.resources = append(offer.resources, schema.AIResourceOption{Value: resource.labels.Slug, Label: resource.labels.In(r).NavigationLabel})
		opensCreate := false
		var onRecords []ai.Scope
		for _, exposure := range exposures {
			offered[ai.ScopeRead] = offered[ai.ScopeRead] || exposure.Reads
			opensCreate = opensCreate || exposure.Creates
			if exposure.Updates || len(exposure.RelationManagers) > 0 {
				onRecords = append(onRecords, ai.ScopeWrite)
			}
			if exposure.Deletes {
				onRecords = append(onRecords, ai.ScopeDelete)
			}
			if exposure.HasActions() {
				onRecords = append(onRecords, ai.ScopeActions)
			}
		}
		if !opensCreate && len(onRecords) == 0 {
			continue
		}
		creates, err := isAllowed(resource.authorizeCreate(r))
		if err != nil {
			return tokenOffer{}, err
		}
		if !creates {
			undecided = append(undecided, undecidedScopes{resource, exposures, onRecords})
			continue
		}
		// The records that they have yet to create are theirs to work on.
		for _, scope := range onRecords {
			offered[scope] = true
		}
		offered[ai.ScopeWrite] = offered[ai.ScopeWrite] || opensCreate
	}
	if err := p.offerByRecords(r, tenants, undecided, offered); err != nil {
		return tokenOffer{}, err
	}
	for _, scope := range ai.Scopes() {
		if offered[scope] {
			offer.scopes = append(offer.scopes, scope)
		}
	}

	return offer, nil
}

func (p *panel) tenantsOf(ctx context.Context, user auth.Authenticatable) ([]tenant.Current, error) {
	if p.tenancy == nil {
		return nil, nil
	}

	return p.tenancy.memberships(ctx, user)
}

func (o tokenOffer) tenantOptions() []schema.AITenantOption {
	if o.tenants == nil {
		return nil
	}
	options := make([]schema.AITenantOption, len(o.tenants))
	for i, offered := range o.tenants {
		options[i] = schema.AITenantOption{Value: tenant.KeyText(offered.Key), Label: offered.Name}
	}

	return options
}

// The IDs of those of the user's tenants whose keys are keys.
func (o tokenOffer) tenantIDs(keys []string) []string {
	ids := []string{}
	for _, offered := range o.tenants {
		if slices.Contains(keys, tenant.KeyText(offered.Key)) {
			ids = append(ids, offered.ID())
		}
	}

	return ids
}

// The keys of the tenants that the user let the client work in before, or nil for wherever they work.
func (o tokenOffer) selectedTenants(consent ai.Grant) []string {
	allowed, limited := consent.Tenants()
	if !limited {
		return nil
	}
	selected := []string{}
	for _, offered := range o.tenants {
		if slices.Contains(allowed, offered.ID()) {
			selected = append(selected, tenant.KeyText(offered.Key))
		}
	}

	return selected
}

// What the resource opens to the MCP server with withMCP, and to the HTTP API with withAPI, that the panel serves.
func (p *panel) openExposures(resource *resource, withMCP, withAPI bool) []bind.Exposure {
	var open []bind.Exposure
	if exposure := resource.resolved.exposures[bind.InterfaceAI]; withMCP && p.ai.mcp != nil && exposure.IsOpen() {
		open = append(open, exposure)
	}
	if exposure := resource.resolved.exposures[bind.InterfaceAPI]; withAPI && p.ai.api != nil && exposure.IsOpen() {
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
	tenants := o.tenantIDs(asked.Tenants)
	if len(tenants) != len(slices.Compact(slices.Sorted(slices.Values(asked.Tenants)))) {
		return ai.Grant{}, "tenants", "ai.tokens.invalid_tenants"
	}
	if !slices.Contains(o.lifetimes, asked.ExpiresInDays) {
		return ai.Grant{}, "expiresInDays", "ai.tokens.invalid_expiry"
	}
	if grant = ai.NewGrant(scopes...); len(asked.Resources) > 0 {
		grant = grant.Only(asked.Resources...)
	}
	if len(tenants) > 0 {
		grant = grant.OnlyTenantIDs(tenants...)
	}

	return grant, "", ""
}

func (o tokenOffer) options(confirmURL string) *schema.NewAccessTokenOptions {
	const usual = 30
	options := &schema.NewAccessTokenOptions{
		ConfirmURL: confirmURL, ExpiresInDays: o.lifetimes, Resources: o.resources, Scopes: scopeNames(o.scopes),
		Tenants: o.tenantOptions(),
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
func (p *panel) aiAccess(r *web.Request, user auth.Authenticatable, record string) (*schema.AIAccessState, error) {
	tenants, err := p.tenantsOf(r, user)
	if err != nil {
		return nil, err
	}
	id := user.AuthIdentifier()
	mcpURL, err := p.tokenMCPURL(r)
	if err != nil {
		return nil, err
	}
	state := &schema.AIAccessState{
		IsOwn: record == "", MCPURL: mcpURL, Clients: []schema.AIClientItem{}, Tokens: []schema.AccessTokenItem{},
	}
	if p.ai.tokens != nil {
		tokens, err := p.ai.tokens.List(r, p.channelPath(), id)
		if err != nil {
			return nil, err
		}
		for _, token := range tokens {
			state.Tokens = append(state.Tokens, p.accessTokenItem(r, token, tenants))
		}
		location, err := p.urlHere(r, record+accessTokensPath)
		if err != nil {
			return nil, err
		}
		state.TokensURL = &location
		if state.IsOwn {
			offer, err := p.tokenOffer(r, tenants)
			if err != nil {
				return nil, err
			}
			state.NewToken = offer.options(p.rootURL(r) + "/confirm-password")
		}
	}
	if p.ai.oauth != nil {
		connections, err := p.ai.oauth.Connections(r, id)
		if err != nil {
			return nil, err
		}
		state.Clients = p.aiClientItems(r, connections, tenants)
		location, err := p.urlHere(r, record+aiClientsPath)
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

func (p *panel) accessTokenItem(ctx context.Context, token ai.AccessToken, tenants []tenant.Current) schema.AccessTokenItem {
	item := schema.AccessTokenItem{
		ID: token.ID, Name: token.Name, Grant: p.grantSummary(ctx, token.Grant, tenants),
		CreatedAt: instant(token.CreatedAt), ExpiresAt: instant(token.ExpiresAt), IsExpired: !token.ExpiresAt.After(date.Now(ctx)),
	}
	if token.LastUsedAt != nil {
		item.LastUsedAt = new(instant(*token.LastUsedAt))
	}

	return item
}

// One item for each client, in the order of its newest consent, with what it may do at each server, the MCP server
// before the API. It was connected when the earliest of its consents was given.
func (p *panel) aiClientItems(ctx context.Context, connections []oauth.Connection, tenants []tenant.Current) []schema.AIClientItem {
	type ranked struct {
		rank   int
		server schema.AIClientServer
	}
	items := []schema.AIClientItem{}
	servers := map[string][]ranked{}
	connectedAt := map[string]time.Time{}
	for _, connection := range connections {
		// A server that the panel doesn't name keeps its URL, after those that it does.
		consent := ranked{rank: len(tokenServers), server: schema.AIClientServer{Label: connection.Resource, Grant: p.grantSummary(ctx, connection.Grant, tenants)}}
		if server, ok := tokenServerOf(connection.Resource); ok {
			consent.rank, consent.server.Label = int(server), p.trans(ctx, server.label(false), nil)
		}
		if connection.Issuer != "" {
			consent.server.Issuer = &connection.Issuer
		}
		if _, seen := servers[connection.ID]; !seen {
			item := schema.AIClientItem{ID: connection.ID, Name: connection.Name, LogoURL: connection.LogoURI}
			if host := connection.Host(); host != "" {
				item.Host = &host
			}
			items = append(items, item)
		}
		servers[connection.ID] = append(servers[connection.ID], consent)
		if at, seen := connectedAt[connection.ID]; !seen || connection.ConnectedAt.Before(at) {
			connectedAt[connection.ID] = connection.ConnectedAt
		}
	}
	for i, item := range items {
		consents := servers[item.ID]
		slices.SortStableFunc(consents, func(a, b ranked) int { return cmp.Compare(a.rank, b.rank) })
		for _, consent := range consents {
			items[i].Servers = append(items[i].Servers, consent.server)
		}
		items[i].ConnectedAt = instant(connectedAt[item.ID])
	}

	return items
}

// A resource that the panel lacks keeps its slug, and a tenant that the user left its key.
func (p *panel) grantSummary(ctx context.Context, grant ai.Grant, tenants []tenant.Current) schema.AIGrantSummary {
	var scopes []ai.Scope
	var slugs []string
	everywhere := false
	for _, granted := range grant.Scopes() {
		scopes = append(scopes, granted.Scope)
		slugs = append(slugs, granted.Resource)
		everywhere = everywhere || granted.Resource == ""
	}
	summary := schema.AIGrantSummary{Scopes: scopeNames(slices.DeleteFunc(ai.Scopes(), func(scope ai.Scope) bool { return !slices.Contains(scopes, scope) }))}
	if ids, limited := grant.Tenants(); limited {
		summary.Tenants = tenantNames(ids, tenants)
	}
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

// In the order of the user's tenants.
func tenantNames(ids []string, tenants []tenant.Current) []string {
	names := []string{}
	for _, current := range tenants {
		if i := slices.Index(ids, current.ID()); i >= 0 {
			names, ids = append(names, current.Name), slices.Delete(slices.Clone(ids), i, i+1)
		}
	}
	for _, left := range ids {
		_, key, _ := strings.Cut(left, ":")
		names = append(names, key)
	}

	return names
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

	return inertia.Lazy(func(context.Context) (*schema.AIAccessState, error) { return p.aiAccess(r, p.users.Current(r), "") }), nil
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

		return pg.panel.aiAccess(r, record.(auth.Authenticatable), "/"+pg.resource.labels.Slug+"/"+url.PathEscape(key))
	})
}

func (r *resource) authorizeRevokeAIAccess(ctx context.Context, record any) error {
	if r.policy.revokeAIAccess == nil {
		return auth.Allow(false)
	}

	return r.asks(ctx, "revoke_ai_access", r.policy.revokeAIAccess, record)
}

// The record of the users' resource is one of the panel's users.
func memberID(record any) string {
	return record.(auth.Authenticatable).AuthIdentifier()
}

type newAccessToken struct {
	Name          string   `json:"name"`
	Scopes        []string `json:"scopes"`
	Resources     []string `json:"resources"`
	Tenants       []string `json:"tenants"`
	ExpiresInDays int      `json:"expiresInDays"`
}

// The answer alone holds the token's plain text, with Cache-Control: no-store, so that no page's props, browser history
// or cache ever holds it.
func (p *panel) storeAccessToken(r *web.Request) *web.Response {
	var asked newAccessToken
	if err := r.ValidateInto(&asked, validate.Worded(rule.Field(&asked.Name, rule.Required, rule.Max(255)))...); err != nil {
		return web.Fail(err)
	}
	tenants, err := p.tenantsOf(r, p.users.Current(r))
	if err != nil {
		return web.Fail(err)
	}
	offer, err := p.tokenOffer(r, tenants)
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
	created, err := p.ai.tokens.Create(r, p.channelPath(), user, ai.TokenOptions{
		Name: strings.TrimSpace(asked.Name), Grant: grant, ExpiresIn: time.Duration(asked.ExpiresInDays) * day,
	})
	if err != nil {
		return web.Fail(err)
	}
	mcpURL, err := p.tokenMCPURL(r)
	if err != nil {
		return web.Fail(err)
	}

	return web.JSON(schema.CreatedAccessToken{
		PlainText: created.PlainText(), Token: p.accessTokenItem(r, created.AccessToken, tenants), MCPURL: mcpURL,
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
	revoked, err := p.ai.tokens.Revoke(r, p.channelPath(), auth.ID(r), user, id)
	if err != nil {
		return web.Fail(err)
	}
	if !revoked {
		return web.Abort(http.StatusNotFound)
	}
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
	p.dispatchAI(r, ai.ClientRevoked{Actor: auth.ID(r), User: user, Client: connection.ClientID, Name: connection.Name})
	NewNotification(p.trans(r, "ai.clients.revoked", nil)).Status(schema.StatusSuccess).send(r)

	return web.Back()
}

// Those of panels that keep access tokens or connected clients of p's users.
func (p *panel) accessKeepers(panels *registry.Panels) []*panel {
	var keepers []*panel
	for _, registered := range panels.All() {
		if keeper, ok := registered.(*panel); ok && keeper.users.Type() == p.users.Type() && keeper.keepsAIAccess() {
			keepers = append(keepers, keeper)
		}
	}

	return keepers
}

// endAccessOf ends the user's access tokens and connected clients in p, and reports whether they had any.
func (p *panel) endAccessOf(r *web.Request, user string) (bool, error) {
	// For p's activity log, whichever panel serves the request.
	r = r.WithContext(context.WithValue(r.Context(), panelKey{}, p))
	ended := false
	if p.ai.tokens != nil {
		tokens, err := p.ai.tokens.List(r, p.channelPath(), user)
		if err != nil {
			return false, err
		}
		for _, token := range tokens {
			if !token.ExpiresAt.After(date.Now(r)) {
				continue
			}
			revoked, err := p.ai.tokens.Revoke(r, p.channelPath(), user, user, token.ID)
			if err != nil {
				return false, err
			}
			ended = ended || revoked
		}
	}
	if p.ai.oauth != nil {
		connections, err := p.ai.oauth.Connections(r, user)
		if err != nil {
			return false, err
		}
		for _, connection := range connections {
			// A client connected to both servers is listed twice, and gone at its second.
			disconnected, err := p.ai.oauth.Disconnect(r, user, connection.ID)
			if err != nil {
				return false, err
			}
			if disconnected != nil {
				p.dispatchAI(r, ai.ClientRevoked{Actor: user, User: user, Client: disconnected.ClientID, Name: disconnected.Name})
				ended = true
			}
		}
	}

	return ended, nil
}
