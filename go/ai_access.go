package halogen

import (
	"cmp"
	"context"
	"encoding/json/jsontext"
	"errors"
	"fmt"
	"reflect"
	"slices"
	"strings"
	"sync"

	laravel "go.laravel.com"
	"go.laravel.com/auth"

	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/assistant"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/callsite"
	"halogenhq.dev/halogen/internal/doctor"
	"halogenhq.dev/halogen/internal/oauth"
	"halogenhq.dev/halogen/internal/providers"
	"halogenhq.dev/halogen/internal/registry"
)

// panelAI is what the panel opens to programs that act as its users, and the credentials that they bring.
type panelAI struct {
	assistant     *bind.Assistant
	conversations ConversationStore
	// provider is the environment's, which serves an assistant that names
	// none, and providerProblem why the environment's can't serve it.
	provider        assistant.TextProvider
	providerProblem error
	screens         ScreenStore
	// The assistant's widgets, which its screens show.
	widgets  []bind.Widget
	tokens   *ai.AccessTokens
	declared *ai.OAuthServer
	oauth    *oauth.Server
	mcp      *bind.MCP
	// What the panel opens to AI of the resources whose own access doesn't say it.
	exposures map[*resource]bind.Exposure
	api       *bind.API
	// The panel's own actions, which no menu and no page shows.
	actions []PanelAction

	// What Register sets up.
	endpoints    *oauth.Endpoints
	boundActions []*bind.Action
	// The API's OpenAPI document, built once.
	document struct {
		once sync.Once
		json jsontext.Value
		err  error
	}
}

// MCPServer is the settings of a panel's MCP server, which mcp.New returns.
type MCPServer interface {
	mcpBinder
}

// AIAccess is what a resource opens to AI, which ai.NewAccess and
// ai.NewReadAccess return.
type AIAccess interface {
	aiAccessBinder
}

// APIServer is the settings of a panel's HTTP API, which api.New returns.
type APIServer interface {
	apiBinder
}

// APIAccess is what a resource opens to scripts through the HTTP API, which
// api.NewAccess and api.NewReadAccess return.
type APIAccess interface {
	apiAccessBinder
}

// PanelAction is an action of the panel, which runs for the user on no record
// and no page, as action.NewPanelAction returns it.
type PanelAction interface {
	panelActionBinder
}

// Actions adds actions to the panel that no menu and no page shows, for its
// HTTP API, its MCP server and its assistant to run on no record:
//
//	panel.Actions(action.NewPanelAction(RebuildIndex{})).API(api.New().Action[RebuildIndex]())
//
// A panel WithoutUI has no other action than its resources'. One with pages
// opens a page's header action the same way, without adding it here. The
// panel fails to boot when none of the three opens one of actions, and when
// it adds one twice.
func (p *Panel[U]) Actions(actions ...PanelAction) *Panel[U] {
	p.engine.ai.actions = append(p.engine.ai.actions, actions...)

	return p
}

// AssistantSettings is the settings of a panel's assistant, which
// assistant.New returns.
type AssistantSettings interface {
	assistantBinder
}

// Their own names keep the binders' types out of the documentation.
type (
	mcpBinder         = bind.MCPBinder
	aiAccessBinder    = bind.AIAccessBinder
	apiBinder         = bind.APIBinder
	apiAccessBinder   = bind.APIAccessBinder
	panelActionBinder = bind.PanelActionBinder
	assistantBinder   = bind.AssistantBinder
)

// Assistant turns the panel's assistant on, with settings' settings, for the
// users whom it admits. It acts as the signed-in user, through the panel's
// own reads, writes and actions, under each resource's AI function and its
// policies, and asks before each write. Only the host turns it on: a plugin
// that does fails the boot. The panel fails to boot without Conversations.
func (p *Panel[U]) Assistant(settings AssistantSettings) *Panel[U] {
	p.engine.checks.sets("Assistant")
	p.engine.checks.hostOnly("Assistant")
	p.engine.ai.assistant = nil
	if settings = storeOrNone(settings); settings != nil {
		p.engine.ai.assistant = new(settings.BindAssistant())
	}

	return p
}

// Conversations keeps the users' conversations with the panel's assistant in
// store.
func (p *Panel[U]) Conversations(store ConversationStore) *Panel[U] {
	p.engine.checks.sets("Conversations")
	p.engine.ai.conversations = storeOrNone(store)

	return p
}

// Screens keeps the screens that the panel's assistant composed and the
// users saved in store. The panel fails to boot without an assistant.
func (p *Panel[U]) Screens(store ScreenStore) *Panel[U] {
	p.engine.checks.sets("Screens")
	p.engine.ai.screens = storeOrNone(store)

	return p
}

// AccessTokens keeps the users' personal access tokens in tokens' table,
// which halogen:install --ai writes, with which AI clients act as them:
//
//	panel.AccessTokens(ai.NewAccessTokens("halogen_access_tokens").Prefix("shop_"))
//
// A user creates and revokes their own where a page places form.NewAIAccess,
// and an admin revokes them on the user's View page, which the resource's
// policy's RevokeAIAccess allows. halogen:prune deletes the tokens that
// expired or were revoked more than a day ago.
func (p *Panel[U]) AccessTokens(tokens *ai.AccessTokens) *Panel[U] {
	p.engine.checks.sets("AccessTokens")
	p.engine.ai.tokens = tokens

	return p
}

// OAuth turns on the panel's OAuth 2.1 authorization server, with which a
// client such as Claude, or a script, asks the user for access to the panel's
// MCP server or its HTTP API instead of for a token:
//
//	panel.OAuth(ai.NewOAuthServer("halogen_oauth"))
//
// server keeps its clients, consents, codes, tokens and identities in five
// tables, which halogen:install --ai writes. A token works at the URL of the
// server that the client asked for alone, and the user's consent to one
// server never opens the other. The panel fails to boot when it serves
// neither an MCP server nor an HTTP API.
func (p *Panel[U]) OAuth(server *ai.OAuthServer) *Panel[U] {
	p.engine.checks.sets("OAuth")
	p.engine.ai.declared, p.engine.ai.oauth = server, nil
	if server != nil {
		p.engine.ai.oauth = oauth.New(server)
	}

	return p
}

// MCP serves the panel's MCP server at its path and /mcp, and in a panel with
// tenants under each tenant at /{tenant}/mcp too, with server's settings, such
// as mcp.New(), through which AI clients act as the panel's users with a
// personal access token or an OAuth token, each within its scopes. The route
// has no session and no CSRF token: each request brings its credential, and
// one without gets MCP's 401 challenge rather than the login page. Each
// resource opens what its AI function returns, its reads unless set.
func (p *Panel[U]) MCP(server MCPServer) *Panel[U] {
	p.engine.checks.sets("MCP")
	p.engine.ai.mcp = nil
	if server = storeOrNone(server); server != nil {
		p.engine.ai.mcp = new(server.BindMCP())
	}

	return p
}

// API serves the panel's HTTP API at its path and /api, or under each tenant
// at /{tenant}/api, with server's settings, such as api.New(), through which
// scripts act as the panel's users with a personal access token or, with
// OAuth, an OAuth token, each within its scopes. The routes have no session
// and no CSRF token: each request brings its token, and one without gets a
// 401 challenge as a problem document rather than the login page. A resource
// opens nothing to the API until its API function opens it. The panel fails
// to boot when it takes neither personal access tokens nor OAuth tokens.
func (p *Panel[U]) API(server APIServer) *Panel[U] {
	p.engine.checks.sets("API")
	p.engine.ai.api = nil
	if server = storeOrNone(server); server != nil {
		p.engine.ai.api = new(server.BindAPI())
	}

	return p
}

// API sets what the resource opens to the scripts of a panel with an HTTP
// API, nothing unless set:
//
//	resource.API(func(p *models.Post) *api.Access {
//		return api.NewReadAccess().Update().WithoutFields(&p.Fee)
//	})
//
// It only narrows: a call still needs the token's scope and the policy's
// ability. The panel fails to boot when access opens an action or a relation
// manager that the resource doesn't have.
func (r *Resource[M, U]) API[A APIAccess](access func(p *M) A) *Resource[M, U] {
	r.engine.accesses[bind.InterfaceAPI] = resolvedOver(func(probe *bind.Probe, p *M) (bind.Exposure, error) {
		opened := access(p)
		if isNil(opened) {
			return bind.Exposure{}, errors.New("its function returns no access: return api.NewAccess() to open nothing")
		}
		return opened.BindAPIAccess(probe)
	})

	return r
}

// AI sets what the resource opens to AI, the panel's assistant and the clients
// of its MCP server, nothing unless set:
//
//	resource.AI(func(p *models.Product) *ai.Access {
//		return ai.NewReadAccess().Update().Action[actions.Publish]()
//	})
//
// It only narrows: a call still needs the credential's scope and the policy's
// ability. A plugin's resource opens nothing until the host opens it with
// ResourceAdditions.OpenToAI, which opens the reads of a resource that
// declares no access. The panel fails to boot when access opens an action that the
// resource doesn't run, or a relation manager that it doesn't have.
func (r *Resource[M, U]) AI[A AIAccess](access func(p *M) A) *Resource[M, U] {
	r.engine.accesses[bind.InterfaceAI] = resolvedOver(func(probe *bind.Probe, p *M) (bind.Exposure, error) {
		opened := access(p)
		if isNil(opened) {
			return bind.Exposure{}, errors.New("its function returns no access: return ai.NewAccess() to open nothing")
		}
		return opened.BindAIAccess(probe)
	})

	return r
}

func (r *resource) bootExposures(probe *bind.Probe) []error {
	r.resolved.exposures = [bind.Interfaces]bind.Exposure{}
	var problems []error
	for i, access := range r.accesses {
		if access == nil {
			continue
		}
		at := bind.Interface(i)
		exposure, err := access(probe)
		if err != nil {
			problems = append(problems, callsite.Within(fmt.Sprintf("its %s access", at), err))
			continue
		}
		problems = append(problems, r.exposureProblems(at, &exposure)...)
		r.resolved.exposures[at] = exposure
	}
	for at := range r.resolved.exposures {
		problems = append(problems, r.pagelessExposure(bind.Interface(at), &r.resolved.exposures[at])...)
	}

	return problems
}

// What the panel p opens of the resource to the interface.
func (r *resource) exposure(p *panel, at bind.Interface) bind.Exposure {
	if at != bind.InterfaceAI {
		return r.resolved.exposures[at]
	}
	own := cmp.Or(r.resolved.lensOf, r.resolved.self, r)
	if p != nil {
		if decided, ok := p.ai.exposures[own]; ok {
			return decided
		}
	}

	return own.resolved.exposures[at]
}

// openToAI opens to AI the resources that the host's ResourcesFunc opens, whose access is its reads where the resource
// declares none, and closes the others of a plugin.
func (p *panel) openToAI(resource *resource, opened, offered bool) []error {
	declared := resource.accesses[bind.InterfaceAI] != nil
	switch {
	case opened && !declared:
		exposure := bind.Exposure{Reads: true}
		problems := resource.pagelessExposure(bind.InterfaceAI, &exposure)
		p.ai.exposures[resource] = exposure

		return problems
	case offered && !opened && declared:
		p.ai.exposures[resource] = bind.Exposure{}
	}

	return nil
}

// An action takes the name that the resource runs it under, which its Definition may set.
func (r *resource) exposureProblems(at bind.Interface, exposure *bind.Exposure) []error {
	var problems []error
	placed := func(runs func(action *bind.Action) bool, places ...actionPlace) []*bind.Action {
		var actions []*bind.Action
		for _, place := range places {
			actions = append(actions, bind.Actions(r.resolved.actions.bound[place])...)
		}

		return slices.DeleteFunc(actions, func(action *bind.Action) bool { return !runs(action) })
	}
	resolve := func(refs []bind.ActionRef, actions []*bind.Action, problem string) {
		for i, ref := range refs {
			action, ok := ref.Find(actions)
			if !ok {
				problems = append(problems, fmt.Errorf(problem, at, ref.Name))
				continue
			}
			if action.Builtin == bind.BuiltinReplicate {
				problems = append(problems, fmt.Errorf("its %s access opens the %s action, which only the panel's pages run: open creating a record, which takes the values of the copy", at, action.Schema.Name))
			}
			refs[i].Name = action.Schema.Name
		}
	}
	single := func(action *bind.Action) bool {
		return action.Kind == bind.ActionRecord || action.Kind == bind.ActionPage
	}
	bulk := func(action *bind.Action) bool { return action.Kind == bind.ActionBulk }
	exposure.Actions, exposure.BulkActions = slices.Clone(exposure.Actions), slices.Clone(exposure.BulkActions)
	singles := placed(single, placeRecord, placeIndexHeader, placeCreateHeader, placeEditHeader, placeViewHeader, placePageHeaders, placeManagerHeaders, placeToolbar)
	resolve(exposure.Actions, singles,
		"its %s access opens the %s action, which the resource doesn't run: show it in its RecordActions, a page's header actions or its ToolbarActions")
	exposure.ActionTools = slices.Clone(exposure.ActionTools)
	for i, tool := range exposure.ActionTools {
		action, ok := tool.Action.Find(singles)
		if !ok {
			continue
		}
		exposure.ActionTools[i].Action.Name = action.Schema.Name
		var modal reflect.Type
		takes := "no input"
		if action.NewInput != nil {
			modal = reflect.TypeOf(action.NewInput()).Elem()
			takes = modal.String()
		}
		if tool.Input != nil && tool.Input.Modal != modal {
			problems = append(problems, fmt.Errorf("its %s access gives the %s action a tool whose Input turns %s into %s, where the action's modal takes %s: return the modal's input from the function", at, action.Schema.Name, tool.Input.Type, tool.Input.Modal, takes))
		}
	}
	resolve(exposure.BulkActions, placed(bulk, placeToolbar),
		"its %s access opens the %s bulk action, which the resource doesn't run: show it in its ToolbarActions")
	if exposure.Deletes {
		deletes := bind.ActionRef{Name: string(bind.BuiltinDelete)}
		if _, ok := deletes.Find(placed(single, placesOnRecord...)); !ok {
			problems = append(problems, fmt.Errorf("its %s access opens deleting a record, which the resource doesn't run: show action.NewDeleteAction in its RecordActions or a record page's header actions", at))
		}
	}
	for _, relation := range exposure.RelationManagers {
		if !slices.ContainsFunc(r.relationManagers(), func(entry registeredManager) bool { return entry.manager.name() == relation }) {
			problems = append(problems, fmt.Errorf("its %s access opens the relation manager of %s, which the resource doesn't have: list it in its RelationManagers or its RecordSubNavigation", at, relation))
		}
	}

	return problems
}

// WithoutUI serves the panel without pages: no login, no renderer, no assets, no root view and no Inertia, only its
// HTTP API, its MCP server or both, for a panel that scripts and AI clients call alone. Its resources keep their
// policies and scopes, and declare what they answer and take with api.Access's Representation and Input.
//
//	halogen.NewPanel("api", policies.ViewPanel).
//		WithoutUI().
//		AccessTokens(ai.NewAccessTokens("halogen_access_tokens")).
//		API(api.New())
//
// The panel fails to boot when it serves neither, and with a renderer, a page, a dashboard, a widget, a navigation
// item or group, user menu items, or another of the parts that only a browser opens.
func (p *Panel[U]) WithoutUI() *Panel[U] {
	p.engine.checks.sets("WithoutUI")
	p.engine.withoutUI = true
	p.engine.account.withoutLogin = true

	return p
}

func (p *panel) uiProblems() []error {
	if !p.withoutUI {
		return nil
	}
	var problems []error
	problem := func(format string, values ...any) {
		problems = append(problems, fmt.Errorf("halogen: the %s panel: "+format, append([]any{p.id}, values...)...))
	}
	if p.renderer != nil {
		problem("it has no UI, so no renderer draws it: drop Renderer, or drop WithoutUI")
	}
	if p.ai.api == nil && p.ai.mcp == nil {
		problem("it has no UI and serves neither an API nor an MCP server: add API(api.New()) or MCP(mcp.New()), or drop WithoutUI")
	}
	var pages []string
	for _, page := range p.pages {
		pages = append(pages, page.path())
	}
	for _, page := range p.customPages {
		pages = append(pages, page.slug)
	}
	for _, dashboard := range p.dashboards {
		if !dashboard.isHome() {
			pages = append(pages, dashboard.slug)
		}
	}
	if len(pages) > 0 {
		problem("it has no UI, where its pages %s would show: drop them, or drop WithoutUI", strings.Join(pages, ", "))
	}
	for _, part := range []struct {
		has  bool
		name string
	}{
		{len(p.widgets) > 0, "widgets"},
		{len(p.shell.items) > 0 || len(p.shell.groups) > 0 || p.shell.build != nil, "a navigation"},
		{len(p.shell.menu) > 0, "user menu items"},
		{p.account.guard != nil, "a guard"},
		{p.passwordReset, "a password reset"},
		{p.accounts.Registration != nil, "a sign-up page"},
		{len(p.accounts.SocialProviders) > 0, "a social login"},
		{p.account.emailVerification, "an email verification"},
		{p.accounts.EmailChangeVerification, "an email change verification"},
		{p.accounts.Impersonation, "an impersonation"},
		{p.mfa != nil, "a multi-factor authentication"},
		{p.accounts.GuestAccess, "guest access"},
		{p.broadcasting.enabled, "broadcasting to the browser"},
	} {
		if part.has {
			problem("it has no UI, but has %s, which only a browser opens: drop it, or drop WithoutUI", part.name)
		}
	}

	return problems
}

// The framework has no limit under 1.
func (p *panel) limitProblems(server string, calls, writes int) []error {
	var problems []error
	if calls < 1 {
		problems = append(problems, fmt.Errorf("halogen: the %s panel: %s takes %d calls a minute from a user: let it take 1 or more", p.id, server, calls))
	}
	if writes < 1 {
		problems = append(problems, fmt.Errorf("halogen: the %s panel: %s takes %d writes a minute from a user: let it take 1 or more", p.id, server, writes))
	}

	return problems
}

func (p *panel) aiProblems() []error {
	var problems []error
	problem := func(format string, values ...any) {
		problems = append(problems, fmt.Errorf("halogen: the %s panel: "+format, append([]any{p.id}, values...)...))
	}
	problems = append(problems, p.assistantProblems()...)
	if p.ai.mcp != nil && p.ai.tokens == nil && p.ai.oauth == nil {
		problem(`its MCP server accepts no credential: keep personal access tokens with AccessTokens(ai.NewAccessTokens("halogen_access_tokens")), or let clients ask for access with OAuth(ai.NewOAuthServer("halogen_oauth"))`)
	}
	if p.ai.mcp == nil && p.ai.api == nil && p.ai.oauth != nil {
		problem("its OAuth server issues tokens for an MCP server or an HTTP API, which the panel has neither of: add MCP(mcp.New()) or API(api.New()), or drop OAuth")
	}
	for _, unbound := range p.bindActions() {
		problem("%w", unbound)
	}
	problems = append(problems, p.modalProblems(p.owner("own actions", ""), p.ai.boundActions)...)
	if p.ai.mcp != nil {
		problems = append(problems, p.limitProblems("its MCP server", p.ai.mcp.RateLimit, p.ai.mcp.WriteRateLimit)...)
		p.ai.mcp.Actions = slices.Clone(p.ai.mcp.Actions)
		for _, unresolved := range p.openActionProblems("its MCP server opens", p.ai.mcp.Actions) {
			problem("%w", unresolved)
		}
	}
	if p.ai.assistant != nil {
		p.ai.assistant.Actions = slices.Clone(p.ai.assistant.Actions)
		for _, unresolved := range p.openActionProblems("its assistant opens", p.ai.assistant.Actions) {
			problem("%w", unresolved)
		}
	}
	if p.ai.api == nil {
		return problems
	}
	problems = append(problems, p.limitProblems("its API", p.ai.api.RateLimit, p.ai.api.WriteRateLimit)...)
	if p.ai.tokens == nil && p.ai.oauth == nil {
		problem(`its API accepts no credential: keep personal access tokens with AccessTokens(ai.NewAccessTokens("halogen_access_tokens")), or let clients ask for access with OAuth(ai.NewOAuthServer("halogen_oauth"))`)
	}
	for _, resource := range p.resources {
		if parent := resource.parent(); parent != nil && resource.labels.Slug == apiFiles && resource.resolved.exposures[bind.InterfaceAPI].IsOpen() && len(parent.filePlaces()) > 0 {
			problem("the %s resource opens to the API under %s, whose records serve their files at /%s: give it another Slug", resource.labels.Slug, parent.labels.Slug, apiFiles)
		}
		if resource.resolved.exposures[bind.InterfaceAPI].IsOpen() && slices.Contains(apiSegments, resource.labels.Slug) {
			problem("the %s resource opens to the API, whose own /%s path would shadow it: give it another Slug", resource.labels.Slug, resource.labels.Slug)
		}
	}
	p.ai.api.Actions = slices.Clone(p.ai.api.Actions)
	for _, unresolved := range p.openActionProblems("its API serves", p.ai.api.Actions) {
		problem("%w", unresolved)
	}
	if p.ai.api.Search && p.withoutUI {
		problem("its API searches the records with the global search, whose results lead to pages that a panel without UI has none of: drop Search")
	}

	return problems
}

// Only a program runs the panel's own actions, so one that neither interface opens runs for nobody.
func (p *panel) bindActions() []error {
	var problems []error
	var opened []bind.ActionRef
	if p.ai.mcp != nil {
		opened = append(opened, p.ai.mcp.Actions...)
	}
	if p.ai.api != nil {
		opened = append(opened, p.ai.api.Actions...)
	}
	if p.ai.assistant != nil {
		opened = append(opened, p.ai.assistant.Actions...)
	}
	p.ai.boundActions = nil
	for _, declared := range p.ai.actions {
		action, err := declared.BindPanelAction(bind.ActionTarget{User: p.users.Type()})
		if err != nil {
			problems = append(problems, err)
			continue
		}
		name := action.Schema.Name
		if _, ok := p.ownAction(name); ok {
			problems = append(problems, fmt.Errorf("it adds the action %s twice, or two actions of that name: add each once", name))
			continue
		}
		p.ai.boundActions = append(p.ai.boundActions, action)
		if !slices.ContainsFunc(opened, func(ref bind.ActionRef) bool { return ref.Type == action.Type }) {
			problems = append(problems, fmt.Errorf("it adds the action %s, which none of its API, its MCP server and its assistant opens: open it with Action on one of them, or show it in the user menu with navigation.NewActionMenuItem", name))
		}
	}

	return problems
}

func (p *panel) ownAction(name string) (*bind.Action, bool) {
	index := slices.IndexFunc(p.ai.boundActions, func(action *bind.Action) bool { return action.Schema.Name == name })
	if index < 0 {
		return nil, false
	}

	return p.ai.boundActions[index], true
}

func (p *panel) openActionProblems(opens string, refs []bind.ActionRef) []error {
	var problems []error
	for i, ref := range refs {
		var pages []string
		for _, page := range p.pages {
			if action, ok := ref.Find(bind.Actions(page.boundHeader)); ok && action.Kind == bind.ActionPage {
				pages = append(pages, page.path())
				refs[i].Name = action.Schema.Name
			}
		}
		own, isOwn := ref.Find(p.ai.boundActions)
		if isOwn {
			refs[i].Name = own.Schema.Name
		}
		switch {
		case isOwn && len(pages) > 0:
			problems = append(problems, fmt.Errorf("%s the %s action, which the page %s runs and the panel adds: keep it in one of them", opens, ref.Name, pages[0]))
		case isOwn, len(pages) == 1:
		case len(pages) == 0:
			problems = append(problems, fmt.Errorf("%s the %s action, which no page of the panel runs and the panel doesn't add: add it to a page's HeaderActions, or to the panel with Actions", opens, ref.Name))
		default:
			problems = append(problems, fmt.Errorf("%s the %s action, which the pages %s all run: keep it in one page's header", opens, ref.Name, strings.Join(pages, ", ")))
		}
	}

	return problems
}

// A credential names its user by the key alone, which a panel of another user type would read as one of its own users'.
func (p *panel) credentialTables() []string {
	var tables []string
	if p.ai.tokens != nil {
		tables = append(tables, p.ai.tokens.BindAccessTokens().Table)
	}
	if p.ai.declared != nil {
		tables = append(tables, p.ai.declared.BindOAuthServer().TablePrefix)
	}

	return tables
}

func (p *panel) pruneCredentials(ctx context.Context) error {
	if p.ai.tokens != nil {
		if _, err := p.ai.tokens.Prune(ctx); err != nil {
			return err
		}
	}
	if p.ai.oauth != nil {
		if _, err := p.ai.oauth.Prune(ctx); err != nil {
			return err
		}
	}

	return nil
}

func (p *panel) credentialFindings(ctx context.Context) []doctor.Finding {
	var findings []doctor.Finding
	if p.ai.tokens != nil {
		findings = append(findings, tableFinding(ctx, p.ai.tokens.BindAccessTokens().HasTable, "personal access tokens", "the MCP server checks", "ai")...)
	}
	if p.ai.oauth != nil {
		findings = append(findings, tableFinding(ctx, p.ai.oauth.HasTables, "the OAuth server", "keeps its clients, consents, codes, tokens and identities", "ai")...)
	}

	return findings
}

// The identity provider is the environment's, so one that is misconfigured stops the boot.
func (p *panel) registerAI(app *laravel.Registrar) error {
	for _, table := range p.credentialTables() {
		if err := registry.For(app).Credentials("the "+p.id+" panel", table, p.users.Type()); err != nil {
			return err
		}
	}
	// An environment's provider that can't serve leaves the assistant off, as an unset one does: the doctor names it. A
	// provider set in code serves in its place, and may read it through assistant.EnvironmentProvider.
	if p.ai.assistant != nil {
		provider, problem := providers.FromEnv(app.Env())
		p.ai.provider = provider
		if p.ai.assistant.Provider == nil {
			p.ai.providerProblem = problem
		}
	}
	if p.ai.oauth == nil {
		return nil
	}
	p.ai.oauth.Among(p.isServedElsewhere)
	provider, err := oauth.ReadIdentityProvider(app.Env())
	if err != nil {
		return fmt.Errorf("halogen: the %s panel's OAuth server: %w", p.id, err)
	}
	// An identity provider's grant is for the MCP server alone.
	if p.ai.mcp == nil {
		provider = nil
	}
	if _, ok := p.users.New().(auth.MustVerifyEmail); provider != nil && !ok {
		return fmt.Errorf("halogen: the %s panel's OAuth server trusts an identity provider, whose users it finds by their verified email address: implement auth.MustVerifyEmail on %s", p.id, p.users.Type())
	}
	p.ai.endpoints = &oauth.Endpoints{
		Server: p.ai.oauth, Provider: provider, Users: p.users,
		Issuer: p.rootURL, Canonical: p.canonicalURL, MCP: tokenServerMCP.path(), ConsentOf: p.consentURLOf,
		Admit: p.admits, Dispatch: p.dispatchAI,
	}

	return nil
}
