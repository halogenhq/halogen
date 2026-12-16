package halogen

import (
	"context"
	"fmt"
	"slices"
	"strings"

	laravel "go.laravel.com"
	"go.laravel.com/auth"

	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/oauth"
	"halogenhq.dev/halogen/internal/registry"
)

// panelAI is what the panel opens to programs that act as its users, and the credentials that they bring.
type panelAI struct {
	tokens   *ai.AccessTokens
	declared *ai.OAuthServer
	oauth    *oauth.Server
	mcp      *bind.MCP

	// What Register sets up.
	endpoints *oauth.Endpoints
}

// MCPServer is the settings of a panel's MCP server, which mcp.New returns.
type MCPServer interface {
	BindMCP() bind.MCP
}

// MCPAccess is what a resource opens to AI clients, which mcp.NewAccess and
// mcp.NewReadAccess return.
type MCPAccess interface {
	BindMCPAccess(probe *bind.Probe) (bind.Exposure, error)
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

// OAuth turns on the panel's OAuth 2.1 authorization server, with which an AI
// client asks the user for access instead of for a token:
//
//	panel.OAuth(ai.NewOAuthServer("halogen_oauth"))
//
// server keeps its clients, consents, codes, tokens and identities in five
// tables, which halogen:install --ai writes. Its tokens reach the panel's MCP
// server alone, so the panel fails to boot without one.
func (p *Panel[U]) OAuth(server *ai.OAuthServer) *Panel[U] {
	p.engine.checks.sets("OAuth")
	p.engine.ai.declared, p.engine.ai.oauth = server, nil
	if server != nil {
		p.engine.ai.oauth = oauth.New(server)
	}

	return p
}

// MCP serves the panel's MCP server at its path and /mcp, with server's
// settings, such as mcp.New(), through which AI clients act as the panel's
// users with a personal access token or an OAuth token, each within its
// scopes. The route has no session and no CSRF token: each request brings its
// credential, and one without gets MCP's 401 challenge rather than the login
// page. Each resource opens what its MCP function returns, its reads unless
// set.
func (p *Panel[U]) MCP(server MCPServer) *Panel[U] {
	p.engine.checks.sets("MCP")
	p.engine.ai.mcp = nil
	if server = storeOrNone(server); server != nil {
		p.engine.ai.mcp = new(server.BindMCP())
	}

	return p
}

// MCP sets what the resource opens to the AI clients of a panel with an MCP
// server, its reads alone unless set:
//
//	resource.MCP(func(p *models.Product) *mcp.Access {
//		return mcp.NewReadAccess().Update().Action[actions.Publish]()
//	})
//
// It only narrows: a call still needs the credential's scope and the policy's
// ability. The panel fails to boot when access opens an action that the
// resource doesn't run.
func (r *Resource[M, U]) MCP[A MCPAccess](access func(p *M) A) *Resource[M, U] {
	r.engine.accesses[bind.InterfaceMCP] = resolvedOver(func(probe *bind.Probe, p *M) (bind.Exposure, error) {
		return access(p).BindMCPAccess(probe)
	})

	return r
}

// The API opens nothing unless it is told to.
func (r *resource) bootExposures(probe *bind.Probe) []error {
	r.exposures = [bind.Interfaces]bind.Exposure{bind.InterfaceMCP: {Reads: true}}
	var problems []error
	for i, access := range r.accesses {
		if access == nil {
			continue
		}
		at := bind.Interface(i)
		exposure, err := access(probe)
		if err != nil {
			problems = append(problems, fmt.Errorf("its %s access: %w", at, err))
			continue
		}
		problems = append(problems, r.exposureProblems(at, &exposure)...)
		r.exposures[at] = exposure
	}

	return problems
}

// An action takes the name that the resource runs it under, which its Definition may set.
func (r *resource) exposureProblems(at bind.Interface, exposure *bind.Exposure) []error {
	var problems []error
	placed := func(runs func(action *bind.Action) bool, places ...actionPlace) []*bind.Action {
		var actions []*bind.Action
		for _, place := range places {
			actions = append(actions, bind.Actions(r.actions.bound[place])...)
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
			refs[i].Name = action.Schema.Name
		}
	}
	single := func(action *bind.Action) bool {
		return action.Kind == bind.ActionRecord || action.Kind == bind.ActionPage
	}
	bulk := func(action *bind.Action) bool { return action.Kind == bind.ActionBulk }
	exposure.Actions, exposure.BulkActions = slices.Clone(exposure.Actions), slices.Clone(exposure.BulkActions)
	resolve(exposure.Actions, placed(single, placeRecord, placeIndexHeader, placeCreateHeader, placeEditHeader, placeViewHeader, placeToolbar),
		"its %s access opens the %s action, which the resource doesn't run: show it in its RecordActions, a page's header actions or its ToolbarActions")
	resolve(exposure.BulkActions, placed(bulk, placeToolbar),
		"its %s access opens the %s bulk action, which the resource doesn't run: show it in its ToolbarActions")
	if exposure.Deletes {
		deletes := bind.ActionRef{Name: string(bind.BuiltinDelete)}
		if _, ok := deletes.Find(placed(single, placeRecord, placeEditHeader, placeViewHeader)); !ok {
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

func (p *panel) aiProblems() []error {
	var problems []error
	problem := func(format string, values ...any) {
		problems = append(problems, fmt.Errorf("halogen: the %s panel: "+format, append([]any{p.id}, values...)...))
	}
	if p.ai.mcp != nil && p.ai.tokens == nil && p.ai.oauth == nil {
		problem(`its MCP server accepts no credential: keep personal access tokens with AccessTokens(ai.NewAccessTokens("halogen_access_tokens")), or let clients ask for access with OAuth(ai.NewOAuthServer("halogen_oauth"))`)
	}
	if p.ai.mcp == nil && p.ai.oauth != nil {
		problem("its OAuth server issues tokens for an MCP server, which the panel has none of: add MCP(mcp.New()), or drop OAuth")
	}
	if p.ai.mcp != nil {
		p.ai.mcp.Actions = slices.Clone(p.ai.mcp.Actions)
		for _, unresolved := range p.pageActionProblems("its MCP server opens", p.ai.mcp.Actions) {
			problem("%w", unresolved)
		}
	}

	return problems
}

func (p *panel) pageActionProblems(opens string, refs []bind.ActionRef) []error {
	var problems []error
	for i, ref := range refs {
		var pages []string
		for _, page := range p.pages {
			if action, ok := ref.Find(bind.Actions(page.boundHeader)); ok && action.Kind == bind.ActionPage {
				pages = append(pages, page.path())
				refs[i].Name = action.Schema.Name
			}
		}
		switch len(pages) {
		case 0:
			problems = append(problems, fmt.Errorf("%s the %s action, which no page of the panel runs: add it to a page's HeaderActions, or drop Action", opens, ref.Name))
		case 1:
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
		tables = append(tables, p.ai.tokens.Table())
	}
	if p.ai.declared != nil {
		tables = append(tables, p.ai.declared.TablePrefix())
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

func (p *panel) credentialFindings(ctx context.Context) []string {
	var findings []string
	if p.ai.tokens != nil {
		findings = append(findings, tableFinding(ctx, p.ai.tokens.HasTable, "personal access tokens", "the MCP server checks")...)
	}
	if p.ai.oauth != nil {
		findings = append(findings, tableFinding(ctx, p.ai.oauth.HasTables, "the OAuth server", "keeps its clients, consents, codes, tokens and identities")...)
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
	if p.ai.oauth == nil {
		return nil
	}
	provider, err := oauth.ReadIdentityProvider(app.Env())
	if err != nil {
		return fmt.Errorf("halogen: the %s panel's OAuth server: %w", p.id, err)
	}
	if _, ok := p.users.New().(auth.MustVerifyEmail); provider != nil && !ok {
		return fmt.Errorf("halogen: the %s panel's OAuth server trusts an identity provider, whose users it finds by their verified email address: implement auth.MustVerifyEmail on %s", p.id, p.users.Type())
	}
	p.ai.endpoints = &oauth.Endpoints{
		Server: p.ai.oauth, Provider: provider, Users: p.users,
		Issuer: p.rootURL, Resource: p.mcpURL,
		Admit: p.admits, Dispatch: p.dispatchAI,
	}

	return nil
}
