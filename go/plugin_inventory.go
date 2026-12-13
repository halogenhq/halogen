package halogen

import (
	"encoding/json/jsontext"
	"encoding/json/v2"
	"reflect"
	"slices"

	"halogenhq.dev/halogen/schema"
)

// InstalledPlugin is what a panel holds of one of its plugins, as
// halogentest.AssertPluginConforms and halogen:doctor read it.
type InstalledPlugin struct {
	ID string
	// Type is the plugin's type, whose PkgPath names its module.
	Type reflect.Type
	// Schema is the schema version that the plugin's bundle was built for.
	Schema int
	// Modules are the plugin's asset modules.
	Modules []InstalledModule
	// Resources are the resources that the plugin added, and their schemas
	// as JSON, before any user's narrowing.
	Resources       []AnyResource
	ResourceSchemas []jsontext.Value
	// RenderHooks are the render hooks that the plugin added.
	RenderHooks []schema.RenderHookComponent
	// Props are the props that the plugin's components receive, set once,
	// by the resources' schemas and the render hooks that it added.
	Props []ComponentProps
}

// InstalledModule is an asset module of a plugin.
type InstalledModule struct {
	// Name is the module's URL, or its namespace and path in its bundle.
	Name string
	// Renderer is the ID of the renderer that it is written for, "" for
	// custom elements.
	Renderer   string
	Components []string
	Pages      []string
}

// ComponentProps is the props that a component receives, set once.
type ComponentProps struct {
	Component string
	// Owner says what renders it, such as the bodyEnd render hook.
	Owner string
	Props jsontext.Value
}

// InstalledPlugins returns what the panel holds of each of its plugins, in
// the order they were added, once Check has bound its resources.
func (p *Panel[U]) InstalledPlugins() []InstalledPlugin {
	installed := make([]InstalledPlugin, 0, len(p.checks.plugins))
	for _, plugin := range p.checks.plugins {
		info := InstalledPlugin{ID: plugin.id, Type: reflect.TypeOf(plugin.value), Schema: plugin.schema}
		for _, module := range p.look.modules {
			if module.plugin == plugin.id {
				renderer := ""
				if !module.isCustomElements() {
					renderer = module.target.ID()
				}
				info.Modules = append(info.Modules, InstalledModule{Name: module.name(), Renderer: renderer, Components: slices.Clone(module.components), Pages: slices.Clone(module.pages)})
			}
		}
		for i := plugin.resources[0]; i < plugin.resources[1]; i++ {
			resource := p.resources[i]
			info.Resources = append(info.Resources, resource)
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
				info.Props = append(info.Props, ComponentProps{Component: hook.Component, Owner: string(hook.Hook) + " render hook", Props: hook.Props})
			}
		}
		installed = append(installed, info)
	}

	return installed
}

// componentProps returns the props of each host's component that declared,
// a schema, renders with them, by owner.
func componentProps(owner string, declared any) []ComponentProps {
	encoded, err := json.Marshal(declared)
	if err != nil {
		return nil
	}
	var decoded any
	if err := json.Unmarshal(encoded, &decoded); err != nil {
		return nil
	}
	var found []ComponentProps
	var walk func(value any)
	walk = func(value any) {
		switch value := value.(type) {
		case map[string]any:
			component, isComponent := value["component"].(string)
			if _, isCustom := value["custom"].(string); isComponent && isCustom && value["props"] != nil {
				if props, err := json.Marshal(value["props"]); err == nil {
					found = append(found, ComponentProps{Component: component, Owner: owner, Props: props})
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
