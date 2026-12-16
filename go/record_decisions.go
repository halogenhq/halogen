package halogen

import (
	"context"
	"sync"

	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/accountflows"
	"halogenhq.dev/halogen/schema"
)

// recordDecisions keeps what the policy answers about each record while a
// page is read, since the record's abilities and its actions' states ask the
// same. A write asks the policy again each time, as its record may change.
type recordDecisions struct {
	mu      sync.Mutex
	answers map[recordDecision]error
}

// recordDecision is an ability over a record, a pointer, or over none.
type recordDecision struct {
	record  any
	ability string
}

func (d *recordDecisions) of(record any, ability string, decide func() error) error {
	if d == nil {
		return decide()
	}
	asked := recordDecision{record, ability}
	d.mu.Lock()
	answer, known := d.answers[asked]
	d.mu.Unlock()
	if known {
		return answer
	}
	answer = decide()
	d.mu.Lock()
	defer d.mu.Unlock()
	d.answers[asked] = answer

	return answer
}

// reading returns the pages for one page's read, which asks the policy once about each record and ability.
func (pg *resourcePages) reading() *resourcePages {
	read := *pg
	read.decisions = &recordDecisions{answers: map[recordDecision]error{}}

	return &read
}

func (pg *resourcePages) authorize(r *web.Request, ability schema.RecordAbility, record any) error {
	if ability == schema.RecordAbilityView && pg.resource.viewsByUpdate(r) {
		ability = schema.RecordAbilityUpdate
	}

	return pg.decisions.of(record, string(ability), func() error { return pg.resource.authorize(r, ability, record) })
}

// authorizeReading asks the policy alone whether the user may view record. A
// record's own pages, its relations' and the resources nested under it are
// there without a View page too.
func (pg *resourcePages) authorizeReading(r *web.Request, record any) error {
	if !pg.resource.withoutView {
		return pg.authorize(r, schema.RecordAbilityView, record)
	}

	return pg.decisions.of(record, "read", func() error { return pg.resource.decide(r, schema.RecordAbilityView, record) })
}

// viewsByUpdate reports whether the policy's Update answers for View, as it
// does for a user when the policy has no View of its own.
func (r *resource) viewsByUpdate(ctx context.Context) bool {
	return r.policy.view == nil && r.policy.guestView == nil && !r.withoutView && !accountflows.IsGuest(ctx)
}
