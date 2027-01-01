package halogen

import (
	"context"
	"errors"
	"net/http"

	"go.laravel.com/rate"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// What the MCP server and the HTTP API ask of an operation before they run it, each answering a refusal in its own way.

type verdictKind int

const (
	allowed verdictKind = iota
	// The resource's exposure doesn't open the operation, whatever the grant.
	closed
	// The credential's grant lacks the scope that the operation needs.
	insufficientScope
	// The policy that the panel asks for the same operation denies it, or the tenant lacks the subscription.
	denied
)

type verdict struct {
	kind   verdictKind
	scope  ai.ResourceScope
	denial error
}

func scopeOf(operation bind.OperationKind) ai.Scope {
	switch operation {
	case bind.OperationCreate, bind.OperationUpdate, bind.OperationRelationship:
		return ai.ScopeWrite
	case bind.OperationDelete:
		return ai.ScopeDelete
	case bind.OperationAction, bind.OperationBulkAction:
		return ai.ScopeActions
	default:
		return ai.ScopeRead
	}
}

// can is the intersection that D49 sets, which no credential widens: the resource's exposure, then the grant's scope
// on the resource, then the tenant's subscription, where it needs one, then the policy that the panel's pages ask.
// Without a record, an operation that the panel checks per record asks ViewAny, as the list that leads to those
// records does, and the record's own check comes once the panel reads it. An action's record asks View, since a
// program reaches a record only by reading it, and the action's own Authorize runs where the panel runs the action.
func can(r *web.Request, c *caller, res *resource, operation interfaceOperation, record any) (verdict, error) {
	panel, _ := r.Context().Value(panelKey{}).(*panel)
	if !res.exposure(panel, operation.Interface).Allows(operation.Operation) {
		return verdict{kind: closed}, nil
	}
	scope, slug := scopeOf(operation.Kind), res.ownSlug()
	if !c.grant.Allows(scope, slug) {
		return verdict{kind: insufficientScope, scope: c.grant.Needed(scope, slug)}, nil
	}
	if panel != nil {
		if err := panel.refusesUnsubscribed(r, res, operation.Operation); web.StatusOf(err) == http.StatusPaymentRequired {
			return verdict{kind: denied, denial: err}, nil
		} else if err != nil {
			return verdict{}, err
		}
	}
	var err error
	switch kind := operation.Kind; {
	case kind == bind.OperationCreate:
		err = res.authorizeCreate(r)
	case record == nil, kind == bind.OperationDescribe, kind == bind.OperationList, kind == bind.OperationSearch:
		err = res.authorizeViewAny(r)
	default:
		ability := schema.RecordAbilityView
		switch kind {
		// A record's relation changes on its edit page, as the panel's manager changes it.
		case bind.OperationUpdate, bind.OperationRelationship:
			ability = schema.RecordAbilityUpdate
		case bind.OperationDelete:
			ability = schema.RecordAbilityDelete
		}
		err = res.authorize(r, ability, record)
	}
	if allowedByPolicy, failed := isAllowed(err); failed != nil || allowedByPolicy {
		return verdict{}, failed
	}

	return verdict{kind: denied, denial: err}, nil
}

// interfaceOperation is an operation through one interface.
type interfaceOperation struct {
	bind.Operation
	Interface bind.Interface
}

func through(at bind.Interface, kind bind.OperationKind, action string) interfaceOperation {
	return interfaceOperation{Operation: bind.Operation{Kind: kind, Action: action}, Interface: at}
}

// countCall counts a call against the limit of its user, across the credentials that act as them, and a write against
// the limit of writes as well. A client that many users connect has one ID, so its own count would be the whole team's.
// It checks every limit, then takes the call from each with the limiter's atomic attempt, so that calls at the same
// moment never pass one together. A refusal reports the longest wait.
func (p *panel) countCall(ctx context.Context, c *caller, writes bool, calls, written int, prefix string) error {
	type counted struct {
		key   string
		limit rate.Limit
	}
	key := func(counter string) string {
		return prefix + "|" + p.channelPath() + "|" + counter + "|user:" + c.user.AuthIdentifier()
	}
	all := []counted{{key("calls"), rate.PerMinute(calls)}}
	if writes {
		all = append(all, counted{key("writes"), rate.PerMinute(written)})
	}
	var refused *rate.TooManyAttemptsError
	for _, count := range all {
		_, err := rate.Check(ctx, count.key, count.limit)
		tooMany, over := errors.AsType[*rate.TooManyAttemptsError](err)
		switch {
		case over && (refused == nil || tooMany.RetryAfter > refused.RetryAfter):
			refused = tooMany
		case err != nil && !over:
			return err
		}
	}
	if refused != nil {
		return refused
	}
	for _, count := range all {
		if _, err := rate.Attempt(ctx, count.key, count.limit); err != nil {
			return err
		}
	}

	return nil
}

// A scope narrows to a resource by its own slug, which a nested resource bound under its parent's record keeps.
func (r *resource) ownSlug() string {
	if r.nested != nil && r.nested.slug != "" {
		return r.nested.slug
	}

	return r.labels.Slug
}
