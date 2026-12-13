package halogen

import (
	"context"
	"fmt"
	"reflect"
	"slices"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/internal/bind"
)

// ownedBy is what holds the tenant of a tenant-owned record.
type ownedBy int

const (
	// ownedByColumn is a column of the tenant's key, such as publication_id.
	ownedByColumn ownedBy = iota + 1
	// ownedByParent is a belongs-to relationship, such as post, to a record
	// that a tenant owns.
	ownedByParent
	// ownedByPivot is a belongs-to-many relationship to the tenants, such
	// as publications, whose join table links the record to each tenant
	// that shares it.
	ownedByPivot
)

// tenantOwner is how a resource's records belong to the tenants, which
// TenantOwnershipRelationship declares and Boot resolves.
type tenantOwner struct {
	by ownedBy
	// field is the column of ownedByColumn.
	field bind.Field
	// relation is the relationship of ownedByParent and ownedByPivot.
	relation bind.Relation
	// key is the type of the tenant's key that the column holds, or the
	// relationship's field's type.
	key reflect.Type
}

// describe names what holds the tenant in a problem.
func (o tenantOwner) describe() string {
	switch o.by {
	case ownedByParent:
		return "its parent " + o.relation.Name
	case ownedByPivot:
		return "the join table of " + o.relation.Name
	}

	return "the column " + o.field.Column
}

// owning returns the names that write or filter what holds the tenant: the
// column, or the relationship.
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
	r.owner = func(probe *bind.Probe, p *M) (tenantOwner, error) {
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
	}

	return r
}

// isRelationField reports whether a field of type t is a relationship's: a
// pointer to a struct, or a list of structs.
func isRelationField(t reflect.Type) bool {
	return (t.Kind() == reflect.Pointer || t.Kind() == reflect.Slice) && t.Elem().Kind() == reflect.Struct
}

// WithoutTenantScope shares the resource's records across the tenants of a
// panel with tenants, such as the staff who work for every title.
func (r *Resource[M, U]) WithoutTenantScope() *Resource[M, U] {
	r.shared = true

	return r
}

// RequiresTenantSubscription requires the tenant's subscription before the
// resource's pages and writes, in a panel with a billing provider, whatever
// the panel's RequiresTenantSubscription.
func (r *Resource[M, U]) RequiresTenantSubscription() *Resource[M, U] {
	r.subscription = new(true)

	return r
}

// WithoutTenantSubscription keeps the resource's pages and writes open to a
// tenant that isn't subscribed, in a panel that RequiresTenantSubscription.
func (r *Resource[M, U]) WithoutTenantSubscription() *Resource[M, U] {
	r.subscription = new(false)

	return r
}

func (r *Resource[M, U]) tenantSubscription() *bool { return r.subscription }

// HasTenantOwnership reports whether the resource declares what holds its
// records' tenant, shares its records across tenants, or keeps them in a
// store, which scopes them itself.
func (r *Resource[M, U]) HasTenantOwnership() bool {
	return r.records != nil || r.owner != nil || r.shared
}

// bootOwnership resolves what holds the resource's records' tenant over
// the probe p, and returns its problems: two declarations, and a unique
// field of a resource owned through a parent, whose table holds no tenant
// to keep the check within.
func (r *Resource[M, U]) bootOwnership(probe *bind.Probe, p *M) []error {
	r.ownedBy, r.ownerField = nil, nil
	if r.owner == nil {
		return nil
	}
	if r.shared {
		return []error{fmt.Errorf("it both names what holds its tenant and shares its records across tenants: keep TenantOwnershipRelationship or WithoutTenantScope")}
	}
	owner, err := r.owner(probe, p)
	if err != nil {
		return []error{fmt.Errorf("its TenantOwnershipRelationship: %w", err)}
	}
	r.ownedBy = &owner
	if owner.by == ownedByColumn {
		r.ownerField = &owner.field
	}
	var problems []error
	if owner.by == ownedByParent {
		for _, input := range r.inputs {
			if input.Unique && input.UniqueWhere == nil {
				problems = append(problems, fmt.Errorf("it checks that %s is unique across every tenant, since its records are owned through %s: own them by a column of the tenant's key, or narrow the check with UniqueWhere", input.Field.Column, owner.relation.Name))
			}
		}
	}

	return problems
}

// tenantScope returns builder narrowed to the records of the tenant whose
// key is key: by the column that holds it, by the records of the parent
// that the tenant owns, or by the join table's link to the tenant.
func (r *Resource[M, U]) tenantScope(builder *model.Builder[M], key any) *model.Builder[M] {
	owner := r.ownedBy
	switch {
	case owner == nil:
		return builder
	case owner.by == ownedByParent && r.parentKeys != nil:
		return builder.WhereIn(owner.relation.ForeignKey, r.parentKeys(key))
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

// ownedKeys returns the query of column, of the records that the tenant
// whose key is key owns, which a resource owned through this one's records
// keeps its own to.
func (r *Resource[M, U]) ownedKeys(key any, column string) *db.Query {
	return r.tenantScope(model.Query[M](), key).Select(column)
}

// ownership returns what holds the tenant of the resource's records, once
// it booted, and false when it declares none.
func (r *Resource[M, U]) ownership() (tenantOwner, bool) {
	if r.ownedBy == nil {
		return tenantOwner{}, false
	}

	return *r.ownedBy, true
}

// ownThrough keeps the resource's records, owned through their parent, to
// the parent records that parent keys, the panel's resource of the parent's
// model.
func (r *Resource[M, U]) ownThrough(parent ownedResource) {
	column := r.ownedBy.relation.OwnerKey
	r.parentKeys = func(key any) *db.Query { return parent.ownedKeys(key, column) }
}

// attachTenant links record, which a create wrote, to the request's tenant
// when a join table holds its tenants.
func (r *Resource[M, U]) attachTenant(ctx context.Context, record *M) error {
	current, ok := tenantOf(ctx)
	if !ok || r.ownedBy == nil || r.ownedBy.by != ownedByPivot {
		return nil
	}

	return model.Attach(ctx, record, r.ownedBy.relation.Name, current.Key)
}

// relatedModels returns the models whose records the resource's form's
// relationship fields choose, which their options and option forms read
// and write.
func (r *Resource[M, U]) relatedModels() []reflect.Type {
	var related []reflect.Type
	for _, input := range optionFields(r.inputs, "") {
		if input.Related != nil && !slices.Contains(related, input.Related) {
			related = append(related, input.Related)
		}
	}

	return related
}

// ownershipFieldProblems returns the fields, columns and filters of the
// resource that write or filter what holds its records' tenant, of the
// model tenants, which the panel writes from the request's tenant and never
// lets a user choose.
func (r *Resource[M, U]) ownershipFieldProblems(tenants reflect.Type) []error {
	owner := r.ownedBy
	if owner == nil || owner.by == ownedByParent {
		return nil
	}
	owning := owner.owning()
	var problems []error
	for _, input := range r.inputs {
		if input.Field.Column == owning || input.Related == tenants {
			problems = append(problems, fmt.Errorf("its form field %s writes %s, which holds the record's tenant: the panel writes it from the request's tenant, so remove the field", input.Field.Column, owner.describe()))
		}
	}
	if _, ok := r.list.Editable[owning]; ok {
		problems = append(problems, fmt.Errorf("its column %s writes %s, which holds the record's tenant: the list already keeps to the request's tenant, so drop the column's editing", owning, owner.describe()))
	}
	searched := slices.Contains(r.list.Searchable, owning)
	for name, individual := range r.list.Individual {
		if name == owning || slices.Contains(individual.Columns, owning) {
			searched = true
		}
	}
	if searched {
		problems = append(problems, fmt.Errorf("its column %s searches %s, which holds the record's tenant: the list already keeps to the request's tenant, so drop the column's search", owning, owner.describe()))
	}
	for _, filter := range r.list.Filters {
		if filter.Name == owning || filter.Column == owning || filter.Related == tenants {
			problems = append(problems, fmt.Errorf("its filter %s filters by %s, which holds the record's tenant: the list already keeps to the request's tenant, so remove the filter", filter.Name, owner.describe()))
		}
	}

	return problems
}

// ownedResource is a resource whose records belong to the tenants, as the
// panel's ownership checks see it.
type ownedResource interface {
	AnyResource
	modelType() reflect.Type
	ownership() (tenantOwner, bool)
	ownedKeys(key any, column string) *db.Query
	ownThrough(parent ownedResource)
	ownershipFieldProblems(tenants reflect.Type) []error
}

// ownershipProblems returns the problems of resource's ownership in the
// panel, which owner names: in a panel with tenants, a resource that says
// nothing of them, a key of another type than the tenants', and what writes
// or filters the tenant; in a panel without tenants, a resource that
// tenants own.
func (p *Panel[U]) ownershipProblems(resource AnyResource, owner string) []error {
	declared, ok := resource.(ResourceTenancy)
	if p.tenancy == nil {
		if owned, ok := resource.(ownedResource); ok {
			if _, isOwned := owned.ownership(); isOwned {
				return []error{fmt.Errorf("halogen: %s's records belong to tenants, and the %s panel has none: name them with Tenant, or remove its TenantOwnershipRelationship", owner, p.id)}
			}
		}
		return nil
	}
	if !ok || !declared.HasTenantOwnership() {
		return []error{fmt.Errorf("halogen: %s doesn't say which tenant owns its records: name what holds it with TenantOwnershipRelationship, or share them across tenants with WithoutTenantScope", owner)}
	}
	owned, ok := resource.(ownedResource)
	if !ok {
		return nil
	}
	ownership, isOwned := owned.ownership()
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
			problems = append(problems, fmt.Errorf("halogen: %s is owned through %s, which links %s, and the panel's tenants are %s", owner, ownership.relation.Name, ownership.relation.Related.Name(), tenants.Name()))
		}
	}
	for _, problem := range owned.ownershipFieldProblems(tenants) {
		problems = append(problems, fmt.Errorf("halogen: %s: %w", owner, problem))
	}

	return problems
}

// wireParentOwners keeps the records of each resource owned through a
// parent to the parents that the request's tenant owns, through the panel's
// resource of the parent's model, and refuses a parent whose model no
// tenant-owned resource of the panel holds, or a chain of parents that
// comes back to itself.
func (p *Panel[U]) wireParentOwners(booted map[AnyResource]bool) []error {
	if p.tenancy == nil {
		return nil
	}
	var problems []error
	parentOf := func(resource ownedResource) (ownedResource, bool) {
		ownership, ok := resource.ownership()
		if !ok || ownership.by != ownedByParent {
			return nil, false
		}
		for _, candidate := range p.resources {
			owned, ok := candidate.(ownedResource)
			if !ok || !booted[candidate] || owned.modelType() != ownership.relation.Related {
				continue
			}
			if _, isOwned := owned.ownership(); isOwned {
				return owned, true
			}
		}
		return nil, true
	}
	for _, resource := range p.resources {
		owned, ok := resource.(ownedResource)
		if !ok || !booted[resource] {
			continue
		}
		ownership, _ := owned.ownership()
		parent, isChild := parentOf(owned)
		if !isChild {
			continue
		}
		slug := resource.Labels().Slug
		if parent == nil {
			problems = append(problems, fmt.Errorf("halogen: the %s panel's %s resource is owned through %s, and no resource of the panel owns %s's records for a tenant: give its %s resource TenantOwnershipRelationship", p.id, slug, ownership.relation.Name, ownership.relation.Related.Name(), ownership.relation.Related.Name()))
			continue
		}
		seen := []ownedResource{owned}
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

// tenantUnique returns the narrowing of a unique rule over a column of the
// model model to the tenant of ctx's request, which a field's UniqueIn
// takes, as the panel's resource that keeps model's records owns them, or
// nil outside a tenant and for a model that no tenant owns.
func (p *Panel[U]) tenantUnique(ctx context.Context, model reflect.Type) any {
	if _, ok := tenantOf(ctx); !ok {
		return nil
	}
	resource, ok := p.resourceOf(model)
	if !ok {
		return nil
	}
	if owned, ok := resource.(interface{ uniqueTenantScope(ctx context.Context) any }); ok {
		return owned.uniqueTenantScope(ctx)
	}

	return nil
}

// uniqueTenantScope returns the narrowing of the model's query to the
// records of ctx's tenant, a func(*model.Builder[M]) *model.Builder[M], or
// nil for a resource whose records no tenant owns.
func (r *Resource[M, U]) uniqueTenantScope(ctx context.Context) any {
	tenant, ok := tenantOf(ctx)
	if !ok || r.ownedBy == nil {
		return nil
	}

	return func(builder *model.Builder[M]) *model.Builder[M] { return r.tenantScope(builder, tenant.Key) }
}
