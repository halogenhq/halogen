package halogen

import (
	"context"
	"fmt"
	"reflect"
	"slices"

	"go.laravel.com/db"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/callsite"
	"halogenhq.dev/halogen/internal/rows"
)

type ownedBy int

const (
	ownedByColumn ownedBy = iota + 1
	// A belongs-to relationship, such as post, to a record that a tenant owns.
	ownedByParent
	// A belongs-to-many relationship to the tenants, whose join table links the record to each that shares it.
	ownedByPivot
)

type tenantOwner struct {
	by       ownedBy
	field    bind.Field
	relation bind.Relation
	key      reflect.Type
}

func (o tenantOwner) describe() string {
	switch o.by {
	case ownedByParent:
		return "its parent " + o.relation.Name
	case ownedByPivot:
		return "the join table of " + o.relation.Name
	}

	return "the column " + o.field.Column
}

func (o tenantOwner) owning() string {
	if o.by == ownedByColumn {
		return o.field.Column
	}

	return o.relation.Name
}

// TenantOwnershipRelationship names what holds the tenant of each record,
// in a panel with tenants, by a pointer into p, a probe of the model: a
// column of the tenant's key, such as
//
//	func(p *models.Post) *int64 { return &p.PublicationID }
//
// a belongs-to relationship to a record that a tenant owns, such as a
// comment's post,
//
//	func(c *models.Comment) **models.Post { return &c.Post }
//
// or a belongs-to-many relationship to the tenants, whose join table links
// a record to each tenant that shares it, such as a venue's publications,
//
//	func(v *models.Venue) *[]models.Publication { return &v.Publications }
//
// The resource lists and finds the records of the request's tenant alone,
// and a record that it creates belongs to that tenant: its column holds the
// tenant's key, or the join table links it to the tenant. A record owned
// through a parent belongs to its parent's tenant, which the panel's
// resource of the parent's model owns. A unique field of a resource whose
// tenant is in a column or a join table is unique within the tenant.
func (r *Resource[M, U]) TenantOwnershipRelationship[K any](field func(p *M) *K) *Resource[M, U] {
	r.engine.owner = resolvedOver(func(probe *bind.Probe, p *M) (tenantOwner, error) {
		ptr := field(p)
		key := reflect.TypeFor[K]()
		if !isRelationField(key) {
			column, err := probe.Resolve(ptr)
			return tenantOwner{by: ownedByColumn, field: column, key: key}, err
		}
		relation, err := probe.Relation(ptr)
		if err != nil {
			return tenantOwner{}, err
		}
		switch relation.Kind {
		case "belongs_to":
			return tenantOwner{by: ownedByParent, relation: relation, key: key}, nil
		case "belongs_to_many":
			return tenantOwner{by: ownedByPivot, relation: relation, key: key}, nil
		}
		return tenantOwner{}, fmt.Errorf("it's owned through %s, a %s relationship: a record is owned through the one parent record that a belongs_to relationship names, or the tenants that a belongs_to_many relationship links", relation.Name, relation.Kind)
	})

	return r
}

func isRelationField(t reflect.Type) bool {
	return (t.Kind() == reflect.Pointer || t.Kind() == reflect.Slice) && t.Elem().Kind() == reflect.Struct
}

// WithoutTenantScope shares the resource's records across the tenants of a
// panel with tenants, such as the staff who work for every title.
func (r *Resource[M, U]) WithoutTenantScope() *Resource[M, U] {
	r.engine.shared = true

	return r
}

// RequiresTenantSubscription requires the tenant's subscription before the
// resource's pages and writes, in a panel with a billing provider, whatever
// the panel's RequiresTenantSubscription.
func (r *Resource[M, U]) RequiresTenantSubscription() *Resource[M, U] {
	r.engine.subscription = new(true)

	return r
}

// WithoutTenantSubscription keeps the resource's pages and writes open to a
// tenant that isn't subscribed, in a panel that RequiresTenantSubscription.
func (r *Resource[M, U]) WithoutTenantSubscription() *Resource[M, U] {
	r.engine.subscription = new(false)

	return r
}

func (r *resource) tenantSubscription() *bool { return r.subscription }

// A store scopes its records to the tenant itself.
func (r *resource) hasTenantOwnership() bool {
	return r.isStored() || r.owner != nil || r.shared
}

// A unique field of a resource owned through a parent has no tenant in its table to keep the check within.
func (r *resource) bootOwnership(probe *bind.Probe) []error {
	r.resolved.ownedBy, r.resolved.ownerField = nil, nil
	if r.owner == nil {
		return nil
	}
	if r.shared {
		return []error{fmt.Errorf("it both names what holds its tenant and shares its records across tenants: keep TenantOwnershipRelationship or WithoutTenantScope")}
	}
	owner, err := r.owner(probe)
	if err != nil {
		return []error{callsite.Within("its TenantOwnershipRelationship", err)}
	}
	r.resolved.ownedBy = &owner
	if owner.by == ownedByColumn {
		r.resolved.ownerField = &owner.field
	}
	var problems []error
	if owner.by == ownedByParent {
		for _, input := range r.resolved.inputs {
			if input.Unique && input.UniqueWhere == nil {
				problems = append(problems, input.Site.At(fmt.Errorf("it checks that %s is unique across every tenant, since its records are owned through %s: own them by a column of the tenant's key, or narrow the check with UniqueWhere", input.Field.Column, owner.relation.Name)))
			}
		}
	}

	return problems
}

func (r *resource) tenantScope(builder rows.Rows, key any) rows.Rows {
	owner := r.resolved.ownedBy
	switch {
	case owner == nil:
		return builder
	case owner.by == ownedByParent && r.resolved.parentKeys != nil:
		table, parents := bind.TableOf(r.model.Type()), bind.TableOf(owner.relation.Related)
		if table == parents {
			return builder.WhereIn(owner.relation.ForeignKey, r.resolved.parentKeys(key))
		}
		// SQLite lists every key of an in before the first record, where an exists looks up each record's parent.
		return builder.WhereExists(r.resolved.parentKeys(key).WhereColumn(parents+"."+owner.relation.OwnerKey, "=", table+"."+owner.relation.ForeignKey))
	case owner.by == ownedByParent:
		// The panel's boot refuses a parent that no resource owns, so only a
		// resource outside a panel gets here, and it reaches nothing.
		return builder.WhereRaw("1 = 0")
	case owner.by == ownedByPivot:
		column, err := bind.KeyColumn(owner.relation.Related)
		if err != nil {
			return builder.WhereRaw("1 = 0")
		}
		return builder.WhereRelation(owner.relation.Name, column, "=", key)
	}

	return builder.Where(owner.field.Column, "=", key)
}

// Whether more than one tenant may reach a record of the resource. A store alone knows whose its records are.
func (r *resource) spansTenants() bool {
	owner := r.resolved.ownedBy
	switch {
	case owner == nil || owner.by == ownedByPivot:
		return true
	case owner.by == ownedByParent && r.resolved.ownerParent != nil:
		return r.resolved.ownerParent.spansTenants()
	}

	return false
}

func (r *resource) ownedKeys(key any, column string) *db.Query {
	return r.tenantScope(r.model.Query(), key).Select(column)
}

func (r *resource) ownership() (tenantOwner, bool) {
	if r.resolved.ownedBy == nil {
		return tenantOwner{}, false
	}

	return *r.resolved.ownedBy, true
}

func (r *resource) ownThrough(parent *resource) {
	column := r.resolved.ownedBy.relation.OwnerKey
	r.resolved.ownerParent = parent
	r.resolved.parentKeys = func(key any) *db.Query { return parent.ownedKeys(key, column) }
	for _, list := range r.resolved.lensLists {
		list.resolved.parentKeys = r.resolved.parentKeys
	}
}

func (r *resource) attachTenant(ctx context.Context, record any) error {
	current, ok := tenantOf(ctx)
	if !ok || r.resolved.ownedBy == nil || r.resolved.ownedBy.by != ownedByPivot {
		return nil
	}

	// A replaced create may have linked its record to the tenant itself.
	if r.lifecycle.createRecord != nil {
		return r.model.AttachMissingTo(ctx, record, r.resolved.ownedBy.relation.Name, current.Key)
	}

	return r.model.AttachTo(ctx, record, r.resolved.ownedBy.relation.Name, current.Key)
}

func (r *resource) relatedModels() []reflect.Type {
	var related []reflect.Type
	for _, input := range optionFields(r.resolved.inputs) {
		for _, input := range input.Selects() {
			if !slices.Contains(related, input.Related) {
				related = append(related, input.Related)
			}
		}
	}

	return related
}

// The panel writes the tenant from the request, so no user may choose it.
func (r *resource) ownershipFieldProblems(tenants reflect.Type) []error {
	owner := r.resolved.ownedBy
	if owner == nil || owner.by == ownedByParent {
		return nil
	}
	owning := owner.owning()
	var problems []error
	inputs := r.resolved.inputs
	if r.lens != nil {
		// The resource's own, which reports them.
		inputs = nil
	}
	for _, input := range inputs {
		choosesTenant := slices.ContainsFunc(input.Selects(), func(input bind.Input) bool { return input.Related == tenants })
		if input.Field.Column == owning || choosesTenant {
			problems = append(problems, input.Site.At(fmt.Errorf("its form field %s writes %s, which holds the record's tenant: the panel writes it from the request's tenant, so remove the field", input.Field.Column, owner.describe())))
		}
	}
	if _, ok := r.resolved.list.Editable[owning]; ok {
		problems = append(problems, fmt.Errorf("its column %s writes %s, which holds the record's tenant: the list already keeps to the request's tenant, so drop the column's editing", owning, owner.describe()))
	}
	if board := r.resolved.list.Board; board != nil && board.Column == owning {
		problems = append(problems, fmt.Errorf("its table's Board moves records by %s, %s, which holds the record's tenant: group it by another column", owning, owner.describe()))
	}
	if planner := r.resolved.list.Planner; planner != nil && planner.Rows.Column == owning {
		problems = append(problems, fmt.Errorf("its table's Planner has a row for each %s, %s, which holds the record's tenant: give it the rows of another relationship", owning, owner.describe()))
	}
	searched := slices.Contains(r.resolved.list.Searchable, owning)
	for name, individual := range r.resolved.list.Individual {
		if name == owning || slices.Contains(individual.Columns, owning) {
			searched = true
		}
	}
	if searched {
		problems = append(problems, fmt.Errorf("its column %s searches %s, which holds the record's tenant: the list already keeps to the request's tenant, so drop the column's search", owning, owner.describe()))
	}
	for _, filter := range r.resolved.list.Filters {
		if filter.Name == owning || filter.Column == owning || filter.Related == tenants {
			problems = append(problems, filter.Site.At(fmt.Errorf("its filter %s filters by %s, which holds the record's tenant: the list already keeps to the request's tenant, so remove the filter", filter.Name, owner.describe())))
		}
	}

	return problems
}

func (p *panel) ownershipProblems(resource *resource, owner string) []error {
	if p.tenancy == nil {
		if _, isOwned := resource.ownership(); isOwned {
			return []error{fmt.Errorf("halogen: %s's records belong to tenants, and the %s panel has none: name them with Tenant, or remove its TenantOwnershipRelationship", owner, p.id)}
		}
		return nil
	}
	if !resource.hasTenantOwnership() {
		return []error{fmt.Errorf("halogen: %s doesn't say which tenant owns its records: name what holds it with TenantOwnershipRelationship, or share them across tenants with WithoutTenantScope", owner)}
	}
	ownership, isOwned := resource.ownership()
	if !isOwned {
		return nil
	}
	var problems []error
	tenants := p.tenancy.model()
	switch ownership.by {
	case ownedByColumn:
		if key := p.tenancy.keyType(); key != nil && ownership.key != key {
			problems = append(problems, fmt.Errorf("halogen: %s's tenant column %s holds a %s, and the key of its tenants, %s, is a %s", owner, ownership.field.Column, ownership.key, tenants.Name(), key))
		}
	case ownedByPivot:
		if ownership.relation.Related != tenants {
			problems = append(problems, fmt.Errorf("halogen: %s is owned through %s, which links %s, and the panel's tenants are %s: name one model in both", owner, ownership.relation.Name, ownership.relation.Related.Name(), tenants.Name()))
		}
	}
	for _, problem := range resource.ownershipFieldProblems(tenants) {
		problems = append(problems, callsite.Within("halogen: "+owner, problem))
	}

	return problems
}

func (p *panel) wireParentOwners(booted map[*resource]bool) []error {
	if p.tenancy == nil {
		return nil
	}
	var problems []error
	parentOf := func(owned *resource) (*resource, bool) {
		ownership, ok := owned.ownership()
		if !ok || ownership.by != ownedByParent {
			return nil, false
		}
		for _, candidate := range p.resources {
			if !booted[candidate] || candidate.modelType() != ownership.relation.Related {
				continue
			}
			if _, isOwned := candidate.ownership(); isOwned {
				return candidate, true
			}
		}
		return nil, true
	}
	for _, owned := range p.resources {
		if !booted[owned] {
			continue
		}
		ownership, _ := owned.ownership()
		parent, isChild := parentOf(owned)
		if !isChild {
			continue
		}
		slug := owned.Labels().Slug
		if parent == nil {
			problems = append(problems, fmt.Errorf("halogen: the %s panel's %s resource is owned through %s, and no resource of the panel owns %s's records for a tenant: give its %s resource TenantOwnershipRelationship", p.id, slug, ownership.relation.Name, ownership.relation.Related.Name(), ownership.relation.Related.Name()))
			continue
		}
		seen := []*resource{owned}
		for next := parent; next != nil; {
			if slices.Contains(seen, next) {
				problems = append(problems, fmt.Errorf("halogen: the %s panel's %s resource is owned through parents that come back to it: own one of them by a column of the tenant's key", p.id, slug))
				parent = nil
				break
			}
			seen = append(seen, next)
			next, _ = parentOf(next)
		}
		if parent != nil {
			owned.ownThrough(parent)
		}
	}

	return problems
}

func (p *panel) tenantUnique(ctx context.Context, model reflect.Type) func(query rows.Rows) rows.Rows {
	if _, ok := tenantOf(ctx); !ok {
		return nil
	}
	resource, ok := p.resourceOf(model)
	if !ok {
		return nil
	}
	return resource.uniqueTenantScope(ctx)
}

func (r *resource) uniqueTenantScope(ctx context.Context) func(query rows.Rows) rows.Rows {
	tenant, ok := tenantOf(ctx)
	if !ok || r.resolved.ownedBy == nil {
		return nil
	}

	return func(builder rows.Rows) rows.Rows { return r.tenantScope(builder, tenant.Key) }
}
