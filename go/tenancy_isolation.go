package halogen

import (
	"reflect"

	"halogenhq.dev/halogen/internal/testhook"
)

// isolationTargets returns what reaches resource's records in the panel, as
// halogentest.AssertTenantIsolation reads it.
func (p *Panel[U]) isolationTargets(resource anyResource) testhook.IsolationTargets {
	var targets testhook.IsolationTargets
	model := resource.modelType()
	for _, other := range p.resources {
		if other.isNested() {
			continue
		}
		fields, filters := other.relationshipsTo(model)
		slug := other.Labels().Slug
		for _, field := range fields {
			targets.Options = append(targets.Options, "/"+slug+"/fields/"+field+"/options")
		}
		for _, filter := range filters {
			targets.Options = append(targets.Options, "/"+slug+"/filters/"+filter+"/options")
		}
	}
	targets.Upload = resource.firstUpload()
	for _, entry := range resource.relationManagers() {
		targets.Relations = append(targets.Relations, entry.manager.name())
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
