package halogen

import (
	"context"
	"fmt"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/internal/bind"
)

type parentScope[M any] struct {
	problem error
	narrow  func(context.Context, *model.Builder[M]) *model.Builder[M]
}

func (r *Resource[M, U]) parentProblem() error {
	if r.through == nil {
		return nil
	}
	if r.shared || r.owner != nil {
		return fmt.Errorf("TenantOwnershipThrough already scopes the records to their parent's tenant: remove TenantOwnershipRelationship or WithoutTenantScope")
	}
	return r.through.problem
}

// TenantOwnershipThrough scopes records to the tenant of their belongs-to parent.
func (r *Resource[M, U]) TenantOwnershipThrough[P, K any](parent func(*M) **P, owner func(*P) *K) *Resource[M, U] {
	r.through = &parentScope[M]{}
	probe, m := bind.NewProbe[M]()
	relation, err := probe.Relation(parent(m))
	parents, p := bind.NewProbe[P]()
	tenant, ownerErr := parents.Resolve(owner(p))
	switch {
	case err != nil:
		r.through.problem = fmt.Errorf("its tenant parent: %w", err)
		return r
	case ownerErr != nil:
		r.through.problem = fmt.Errorf("its parent's tenant column: %w", ownerErr)
		return r
	case relation.Kind != "belongs_to":
		r.through.problem = fmt.Errorf("its tenant parent %s must be a belongs_to relationship", relation.Name)
		return r
	}
	r.through.narrow = func(ctx context.Context, query *model.Builder[M]) *model.Builder[M] {
		current, ok := tenantOf(ctx)
		if !ok {
			return query.WhereRaw("1 = 0")
		}
		return query.WhereIn(relation.ForeignKey, model.Query[P]().WhereEq(tenant.Column, current.key).Select(relation.OwnerKey))
	}
	return r
}
