package halogen

import (
	"context"
	"reflect"

	"go.laravel.com/auth"
)

// IsolationTargets is what reaches a resource's records in its panel
// besides its own pages, which halogentest.AssertTenantIsolation sends
// under a tenant with a record of another.
type IsolationTargets struct {
	// Options are the paths, under the panel's resources, of the options
	// endpoints of the relationship fields and filters that choose the
	// resource's records, such as /posts/fields/category_id/options.
	Options []string
	// Upload is the first file field of the resource's form, or "".
	Upload string
	// Relations are the names of the resource's relation managers.
	Relations []string
}

// TenantIsolationTargets returns what reaches resource's records in the
// panel whose ID is panel, as halogentest.AssertTenantIsolation reads it.
func TenantIsolationTargets[U auth.Authenticatable](ctx context.Context, panel string, resource AnyResource) (IsolationTargets, error) {
	p, err := panelFor[U](ctx, panel)
	if err != nil {
		return IsolationTargets{}, err
	}
	var targets IsolationTargets
	if scoped, ok := resource.(scopedResource); ok {
		model := scoped.modelType()
		for _, other := range p.resources {
			relating, ok := other.(interface {
				relationshipsTo(model reflect.Type) (fields, filters []string)
			})
			if !ok || parentOf(other) != nil {
				continue
			}
			fields, filters := relating.relationshipsTo(model)
			slug := other.Labels().Slug
			for _, field := range fields {
				targets.Options = append(targets.Options, "/"+slug+"/fields/"+field+"/options")
			}
			for _, filter := range filters {
				targets.Options = append(targets.Options, "/"+slug+"/filters/"+filter+"/options")
			}
		}
	}
	if uploading, ok := resource.(interface{ firstUpload() string }); ok {
		targets.Upload = uploading.firstUpload()
	}
	if managed, ok := resource.(interface{ relationManagers() []registeredManager }); ok {
		for _, entry := range managed.relationManagers() {
			targets.Relations = append(targets.Relations, entry.manager.name())
		}
	}

	return targets, nil
}

// relationshipsTo returns the resource's relationship fields and filters
// that choose records of model, by name.
func (r *Resource[M, U]) relationshipsTo(model reflect.Type) (fields, filters []string) {
	for _, input := range r.inputs {
		if input.Related == model && input.Options != nil {
			fields = append(fields, input.Field.Column)
		}
	}
	for _, filter := range r.list.Filters {
		if filter.Related == model {
			filters = append(filters, filter.Name)
		}
	}

	return fields, filters
}

// firstUpload returns the column of the first file field of the
// resource's form, or "".
func (r *Resource[M, U]) firstUpload() string {
	for _, input := range r.inputs {
		if input.Upload != nil {
			return input.Field.Column
		}
	}

	return ""
}
