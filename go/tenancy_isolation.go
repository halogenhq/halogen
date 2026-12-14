package halogen

import (
	"reflect"

	"halogenhq.dev/halogen/internal/testhook"
)

// isolationTargets returns what reaches resource's records in the panel, as
// halogentest.AssertTenantIsolation reads it.
func (p *Panel[U]) isolationTargets(resource AnyResource) testhook.IsolationTargets {
	var targets testhook.IsolationTargets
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

	return targets
}

// relationshipsTo returns the resource's relationship fields and filters
// that choose records of model, by name.
func (r *Resource[M, U]) relationshipsTo(model reflect.Type) (fields, filters []string) {
	for path, input := range optionFields(r.inputs, "") {
		if input.Related == model {
			fields = append(fields, path)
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
