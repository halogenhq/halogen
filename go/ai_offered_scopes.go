package halogen

import (
	"context"
	"slices"

	laravel "go.laravel.com"
	"go.laravel.com/db"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/tenant"
	"halogenhq.dev/halogen/schema"
)

// A policy decides per record, so the offer asks it about this many at most.
const sampledRecords = 100

// undecidedScopes are the scopes of a resource whose user creates none of its records, so that the policy's answers
// about the existing ones decide them.
type undecidedScopes struct {
	resource  *resource
	exposures []bind.Exposure
	scopes    []ai.Scope
}

// offerByRecords adds to offered the scopes that the policies let the user use on a record of one of their tenants, or
// of a panel without any.
func (p *panel) offerByRecords(r *web.Request, tenants []tenant.Current, undecided []undecidedScopes, offered map[ai.Scope]bool) error {
	if p.tenancy == nil {
		return p.offerHere(r, undecided, offered)
	}
	for _, current := range tenants {
		if !slices.ContainsFunc(undecided, func(u undecidedScopes) bool { return len(u.left(offered)) > 0 }) {
			return nil
		}
		// The list of a user's tenants may hold one that they can't open.
		member, ok, err := p.tenancy.membership(r, p.users.Current(r), tenant.KeyText(current.Key))
		if err != nil {
			return err
		}
		if !ok {
			continue
		}
		if err := p.offerHere(r.WithContext(p.withTenant(r.Context(), member)), undecided, offered); err != nil {
			return err
		}
	}

	return nil
}

func (p *panel) offerHere(r *web.Request, undecided []undecidedScopes, offered map[ai.Scope]bool) error {
	for _, u := range undecided {
		if err := u.offer(r, exposed{panel: p, resource: u.resource}, offered); err != nil {
			return err
		}
	}

	return nil
}

func (u undecidedScopes) left(offered map[ai.Scope]bool) []ai.Scope {
	return slices.DeleteFunc(slices.Clone(u.scopes), func(scope ai.Scope) bool { return offered[scope] })
}

func (u undecidedScopes) offer(r *web.Request, e exposed, offered map[ai.Scope]bool) error {
	pg := e.pages()
	if slices.Contains(u.left(offered), ai.ScopeActions) {
		for _, action := range u.actions(e, runsOnResource) {
			ok, err := isAllowed(pg.authorizeAction(r, action, nil))
			if err != nil {
				return err
			}
			offered[ai.ScopeActions] = offered[ai.ScopeActions] || ok
		}
	}
	if len(u.left(offered)) == 0 {
		return nil
	}
	records, err := u.resource.sampled(r)
	if err != nil {
		return err
	}
	actions := append(u.actions(e, runsOnRecord), u.actions(e, runsOnRecords)...)
	for _, record := range records {
		left := u.left(offered)
		if len(left) == 0 {
			break
		}
		for _, scope := range left {
			if offered[scope], err = uses(r, pg, scope, actions, record); err != nil {
				return err
			}
		}
	}

	return nil
}

func (u undecidedScopes) actions(e exposed, target runTarget) []*bind.Action {
	var actions []*bind.Action
	for _, exposure := range u.exposures {
		refs := exposure.Actions
		if target == runsOnRecords {
			refs = exposure.BulkActions
		}
		for _, ref := range refs {
			if action, err := e.action(ref.Name, target); err == nil {
				actions = append(actions, action)
			}
		}
	}

	return actions
}

// uses asks the policy as can and the action's own run ask it.
func uses(r *web.Request, pg *resourcePages, scope ai.Scope, actions []*bind.Action, record any) (bool, error) {
	ability := map[ai.Scope]schema.RecordAbility{
		ai.ScopeWrite:   schema.RecordAbilityUpdate,
		ai.ScopeDelete:  schema.RecordAbilityDelete,
		ai.ScopeActions: schema.RecordAbilityView,
	}[scope]
	ok, err := isAllowed(pg.authorize(r, ability, record))
	if !ok || err != nil || scope != ai.ScopeActions {
		return ok, err
	}
	for _, action := range actions {
		if ok, err := isAllowed(pg.authorizeAction(r, action, record)); ok || err != nil {
			return ok, err
		}
	}

	return false, nil
}

func (r *resource) sampled(req *web.Request) ([]any, error) {
	store := r.stored()
	if store == nil {
		return r.latest(req)
	}
	asked := store.table.query(&store.table.list, nil, schema.TableQuery{})
	asked.Page, asked.PerPage = 1, sampledRecords
	records, _, err := store.table.records(req, asked)
	if err != nil {
		// A store that is down offers no scope, and leaves the profile page up.
		laravel.Report(req, err)
		return nil, nil
	}

	return records[:min(len(records), sampledRecords)], nil
}

func (r *resource) latest(ctx context.Context) ([]any, error) {
	return r.includingTrash(ctx).Reorder().OrderByDirection(r.resolved.keyColumn, db.Desc).Limit(sampledRecords).Get(ctx)
}
