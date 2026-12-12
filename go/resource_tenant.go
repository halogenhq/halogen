package halogen

import (
	"errors"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/internal/bind"
)

// TenantOwnershipThrough scopes a resource through the tenant column of its belongs-to record.
func (r *Resource[M, U]) TenantOwnershipThrough[P, K any](parent func(*M) **P, tenant func(*P) *K) *Resource[M, U] {
	r.tenantThrough = func(probe *bind.Probe, m *M) (func(*model.Builder[M], any) *model.Builder[M], error) {
		relation, err := probe.Relation(parent(m))
		if err != nil {
			return nil, err
		}
		if relation.Kind != "belongs_to" {
			return nil, errors.New("TenantOwnershipThrough needs a belongs-to relation")
		}
		related, p := bind.NewProbe[P]()
		field, err := related.Resolve(tenant(p))
		if err != nil {
			return nil, err
		}
		return func(q *model.Builder[M], key any) *model.Builder[M] {
			return q.WhereIn(relation.ForeignKey, model.Query[P]().WhereEq(field.Column, key).Select(relation.OwnerKey))
		}, nil
	}
	return r
}
