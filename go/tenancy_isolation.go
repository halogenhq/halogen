package halogen

import (
	"reflect"

	"halogenhq.dev/halogen/internal/testhook"
)

func (p *panel) isolationTargets(resource *resource) testhook.IsolationTargets {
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
		for _, input := range other.resolved.inputs {
			if input.Morph == nil {
				continue
			}
			for _, of := range input.Morph.Types {
				if of.Related == model {
					targets.Options = append(targets.Options, "/"+slug+"/fields/"+input.Field.Column+"/options?parent="+of.Name)
				}
			}
		}
		for _, filter := range filters {
			targets.Options = append(targets.Options, "/"+slug+"/filters/"+filter+"/options")
		}
		for _, list := range other.resolved.lensLists {
			_, filters := list.relationshipsTo(model)
			for _, filter := range filters {
				targets.Options = append(targets.Options, "/"+list.listPath()+"/filters/"+filter+"/options")
			}
		}
		for _, list := range other.everyList() {
			for _, filter := range list.resolved.list.Filters {
				for path, input := range optionFields(filter.Inputs) {
					if input.Related == model {
						targets.Options = append(targets.Options, "/"+list.listPath()+"/filters/"+filter.Name+"/fields/"+path+"/options")
					}
				}
			}
		}
	}
	for _, list := range resource.resolved.lensLists {
		targets.Lenses = append(targets.Lenses, list.lens.name)
	}
	targets.Upload = resource.firstUpload()
	for _, entry := range resource.relationManagers() {
		targets.Relations = append(targets.Relations, entry.manager.name())
	}

	return targets
}

func (r *resource) relationshipsTo(model reflect.Type) (fields, filters []string) {
	for path, input := range optionFields(r.resolved.inputs) {
		if input.Related == model {
			fields = append(fields, path)
		}
	}
	for _, filter := range r.resolved.list.Filters {
		if filter.Related == model {
			filters = append(filters, filter.Name)
		}
	}

	return fields, filters
}

func (r *resource) firstUpload() string {
	for _, input := range r.resolved.inputs {
		if input.Upload != nil {
			return input.Field.Column
		}
	}

	return ""
}
