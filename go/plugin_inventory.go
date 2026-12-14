package halogen

import (
	"encoding/json/v2"
	"reflect"
	"slices"

	"halogenhq.dev/halogen/internal/testhook"
)

// installedPlugins returns what the panel holds of each of its plugins, in
// the order they were added, once Check has bound its resources.
func (p *Panel[U]) installedPlugins() []testhook.InstalledPlugin {
	installed := make([]testhook.InstalledPlugin, 0, len(p.checks.plugins))
	for _, plugin := range p.checks.plugins {
		info := testhook.InstalledPlugin{ID: plugin.id, Type: reflect.TypeOf(plugin.value), Schema: plugin.schema}
		for _, module := range p.look.modules {
			if module.plugin == plugin.id {
				renderer := ""
				if !module.isCustomElements() {
					renderer = module.target.ID()
				}
				info.Modules = append(info.Modules, testhook.InstalledModule{Name: module.name(), Renderer: renderer, Components: slices.Clone(module.components), Pages: slices.Clone(module.pages)})
			}
		}
		for i := plugin.resources[0]; i < plugin.resources[1]; i++ {
			resource := p.resources[i]
			info.Resources = append(info.Resources, resource.Labels().Slug)
			if declared, ok := resource.(interface{ declaredSchema() any }); ok {
				if encoded, err := json.Marshal(declared.declaredSchema()); err == nil {
					info.ResourceSchemas = append(info.ResourceSchemas, encoded)
				}
				info.Props = append(info.Props, componentProps(resource.Labels().Slug+" resource", declared.declaredSchema())...)
			}
		}
		for i := plugin.hooks[0]; i < plugin.hooks[1]; i++ {
			hook := p.renderHooks[i].item
			info.RenderHooks = append(info.RenderHooks, hook)
			if hook.Props != nil && string(hook.Props) != "null" {
				info.Props = append(info.Props, testhook.ComponentProps{Component: hook.Component, Owner: string(hook.Hook) + " render hook", Props: hook.Props})
			}
		}
		installed = append(installed, info)
	}

	return installed
}

// componentProps returns the props of each host's component that declared,
// a schema, renders with them, by owner.
func componentProps(owner string, declared any) []testhook.ComponentProps {
	encoded, err := json.Marshal(declared)
	if err != nil {
		return nil
	}
	var decoded any
	if err := json.Unmarshal(encoded, &decoded); err != nil {
		return nil
	}
	var found []testhook.ComponentProps
	var walk func(value any)
	walk = func(value any) {
		switch value := value.(type) {
		case map[string]any:
			component, isComponent := value["component"].(string)
			if _, isCustom := value["custom"].(string); isComponent && isCustom && value["props"] != nil {
				if props, err := json.Marshal(value["props"]); err == nil {
					found = append(found, testhook.ComponentProps{Component: component, Owner: owner, Props: props})
				}
			}
			for _, nested := range value {
				walk(nested)
			}
		case []any:
			for _, nested := range value {
				walk(nested)
			}
		}
	}
	walk(decoded)

	return found
}
