package halogentest

import (
	"bytes"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"fmt"
	"io/fs"
	"maps"
	"slices"
	"strings"
	"sync"

	"github.com/santhosh-tekuri/jsonschema/v6"

	"halogenhq.dev/halogen/schema"
)

// Definitions of the contract that the runners validate against, by their reference from
// [schema.ContractBase].
const (
	DefinitionFlash            = "flash.schema.json#/$defs/Flash"
	DefinitionValidationErrors = "errors.schema.json#/$defs/ValidationErrors"
	DefinitionHostPageProps    = "pages.schema.json#/$defs/HostPageProps"
	DefinitionFormActionResult = "schema.schema.json#/$defs/FormActionResult"
	DefinitionActionModal      = "schema.schema.json#/$defs/ActionModal"
)

// contractValidator compiles the contract's definitions once each, offline, against the files that
// go/schema embeds.
type contractValidator struct {
	mu       sync.Mutex
	compiler *jsonschema.Compiler
	schemas  map[string]contractSchema
	// pages maps each page component of Halogen's to its props' definition, from InertiaPage's
	// branches.
	pages map[string]string
	files map[string]map[string]any
}

// contractSchema is a definition and the schema of every value that it refuses.
type contractSchema struct {
	definition *jsonschema.Schema
	refuses    *jsonschema.Schema
}

var loadContract = sync.OnceValues(func() (*contractValidator, error) {
	compiler := jsonschema.NewCompiler()
	compiler.DefaultDraft(jsonschema.Draft2020)
	compiler.AssertFormat()
	// No loader: a reference outside the contract fails rather than fetching anything.
	compiler.UseLoader(jsonschema.SchemeURLLoader{})
	files := map[string]map[string]any{}
	entries, err := fs.ReadDir(schema.Contract(), ".")
	if err != nil {
		return nil, err
	}
	for _, entry := range entries {
		data, err := fs.ReadFile(schema.Contract(), entry.Name())
		if err != nil {
			return nil, err
		}
		doc, err := jsonschema.UnmarshalJSON(bytes.NewReader(data))
		if err != nil {
			return nil, fmt.Errorf("the contract's %s isn't JSON: %w", entry.Name(), err)
		}
		if err := compiler.AddResource(schema.ContractBase+entry.Name(), doc); err != nil {
			return nil, err
		}
		if object, ok := doc.(map[string]any); ok {
			files[entry.Name()] = object
		}
	}
	pages := map[string]string{}
	branches, _ := dig(files["pages.schema.json"], "$defs", "InertiaPage", "oneOf").([]any)
	for _, branch := range branches {
		component, _ := dig(branch, "properties", "component", "const").(string)
		reference, _ := dig(branch, "properties", "props", "$ref").(string)
		if component != "" && strings.HasPrefix(reference, "#") {
			pages[component] = "pages.schema.json" + reference
		}
	}

	return &contractValidator{
		compiler: compiler,
		schemas:  map[string]contractSchema{},
		pages:    pages,
		files:    files,
	}, nil
})

// dig returns the value at keys in nested objects, or nil.
func dig(value any, keys ...string) any {
	for _, key := range keys {
		object, ok := value.(map[string]any)
		if !ok {
			return nil
		}
		value = object[key]
	}

	return value
}

// Validate reports where value, JSON, isn't what the contract's definition describes, such as
// "pages.schema.json#/$defs/ResourcesIndexProps": nil when it is.
func Validate(definition string, value []byte) error {
	contract, err := loadContract()
	if err != nil {
		return err
	}

	return contract.validate(definition, value, func(c *jsonschema.Compiler) (*jsonschema.Schema, error) {
		return c.Compile(schema.ContractBase + definition)
	})
}

// PageDefinition returns the definition of the props of the Inertia page whose component this is:
// the props that InertiaPage gives a page of Halogen's, and HostPageProps for a host's custom page.
func PageDefinition(component string) (string, error) {
	contract, err := loadContract()
	if err != nil {
		return "", err
	}
	if definition, ok := contract.pages[component]; ok {
		return definition, nil
	}

	return DefinitionHostPageProps, nil
}

// ValidatePage reports where props, JSON, aren't the props of the page whose component this is.
func ValidatePage(component string, props []byte) error {
	definition, err := PageDefinition(component)
	if err != nil {
		return err
	}

	return Validate(definition, props)
}

// ValidatePartialPage reports where props, JSON, aren't the props that a partial reload of the page
// whose component this is carries: each one as the page's props describe it, with none that they
// don't.
func ValidatePartialPage(component string, props []byte) error {
	definition, err := PageDefinition(component)
	if err != nil {
		return err
	}
	contract, err := loadContract()
	if err != nil {
		return err
	}

	return contract.validate(definition+", each prop", props, func(c *jsonschema.Compiler) (*jsonschema.Schema, error) {
		document, err := contract.partial(definition)
		if err != nil {
			return nil, err
		}
		location := "https://halogenhq.dev/halogentest/partial/" + definition[strings.LastIndex(definition, "/")+1:]
		if err := c.AddResource(location, document); err != nil {
			return nil, err
		}

		return c.Compile(location)
	})
}

func (c *contractValidator) validate(
	key string,
	value []byte,
	compile func(*jsonschema.Compiler) (*jsonschema.Schema, error),
) error {
	compiled, err := c.schema(key, compile)
	if err != nil {
		return fmt.Errorf("the contract's %s doesn't compile: %w", key, err)
	}
	instance, err := jsonschema.UnmarshalJSON(bytes.NewReader(value))
	if err != nil {
		return fmt.Errorf("the value isn't JSON: %w", err)
	}
	// The validator leaves a union's branch at its first error only inside a `not`. Outside one it collects every error
	// of every branch, at each level of nested components.
	if compiled.refuses.Validate(instance) != nil {
		return nil
	}
	err = compiled.definition.Validate(instance)
	var invalid *jsonschema.ValidationError
	if !errors.As(err, &invalid) {
		return err
	}
	var problems []string
	collect(invalid.BasicOutput(), &problems)

	return fmt.Errorf("it isn't what Halogen's contract describes as %s:\n%s", key, strings.Join(problems, "\n"))
}

func (c *contractValidator) schema(
	key string,
	compile func(*jsonschema.Compiler) (*jsonschema.Schema, error),
) (contractSchema, error) {
	c.mu.Lock()
	defer c.mu.Unlock()
	if compiled, ok := c.schemas[key]; ok {
		return compiled, nil
	}
	definition, err := compile(c.compiler)
	if err != nil {
		return contractSchema{}, err
	}
	location := fmt.Sprintf("https://halogenhq.dev/halogentest/refuses/%d", len(c.schemas))
	document := map[string]any{"not": map[string]any{"$ref": definition.Location}}
	if err := c.compiler.AddResource(location, document); err != nil {
		return contractSchema{}, err
	}
	refuses, err := c.compiler.Compile(location)
	if err != nil {
		return contractSchema{}, err
	}
	c.schemas[key] = contractSchema{definition: definition, refuses: refuses}

	return c.schemas[key], nil
}

// collect lists each error of the output with the instance's JSON pointer and the schema's rule.
func collect(unit *jsonschema.OutputUnit, problems *[]string) {
	if unit.Error != nil {
		at := unit.InstanceLocation
		if at == "" {
			at = "/"
		}
		*problems = append(*problems, fmt.Sprintf("  at %s: %s (rule %s)", at, unit.Error, unit.KeywordLocation))
	}
	for i := range unit.Errors {
		collect(&unit.Errors[i], problems)
	}
}

// partial returns the schema of a partial reload of the page props at definition: the props that
// every page shares and the page's own, each optional, and no other.
func (c *contractValidator) partial(definition string) (map[string]any, error) {
	name := definition[strings.LastIndex(definition, "/")+1:]
	own, _ := dig(c.files["pages.schema.json"], "$defs", name, "allOf").([]any)
	if len(own) < 2 {
		return nil, fmt.Errorf("the contract's %s has no props of its own", definition)
	}
	properties := map[string]any{}
	for _, part := range []struct {
		props any
		file  string
	}{
		{dig(c.files["shared.schema.json"], "$defs", "SharedProps", "properties"), "shared.schema.json"},
		{dig(own[1], "properties"), "pages.schema.json"},
	} {
		props, _ := part.props.(map[string]any)
		for key, prop := range props {
			properties[key] = absolute(prop, part.file)
		}
	}
	patterns, _ := dig(own[1], "patternProperties").(map[string]any)
	if patterns == nil {
		patterns = map[string]any{}
	}

	return map[string]any{
		"$schema":              "https://json-schema.org/draft/2020-12/schema",
		"type":                 "object",
		"properties":           properties,
		"patternProperties":    absolute(patterns, "pages.schema.json"),
		"additionalProperties": false,
	}, nil
}

// absolute returns a schema of the contract's file, with its references made absolute, so that it
// resolves from anywhere.
func absolute(value any, file string) any {
	switch value := value.(type) {
	case map[string]any:
		out := make(map[string]any, len(value))
		for key, item := range value {
			reference, isReference := item.(string)
			switch {
			case key == "$ref" && isReference && strings.HasPrefix(reference, "#"):
				out[key] = schema.ContractBase + file + reference
			case key == "$ref" && isReference:
				out[key] = schema.ContractBase + strings.TrimPrefix(reference, "./")
			default:
				out[key] = absolute(item, file)
			}
		}
		return out
	case []any:
		out := make([]any, len(value))
		for i, item := range value {
			out[i] = absolute(item, file)
		}
		return out
	default:
		return value
	}
}

// CorpusPart is a part of a case of the schema corpus, with the contract's definition that describes
// it.
type CorpusPart struct {
	// Name is the part's place in the case, such as "form", "records/0" or "props/query".
	Name string
	// Definition is the contract's definition of the part, from [schema.ContractBase].
	Definition string
	// Value is the part, as the contract validates it.
	Value jsontext.Value
	// Prop is the prop that the part is of the page props Page, when the part is one of the case's
	// props: such a part reads into the page props as their prop.
	Prop string
	// Page is the page props that Prop is of, such as "ResourcesIndexProps".
	Page string
}

// CorpusParts returns the parts of a case of the schema corpus that the contract describes, each
// with its definition: its form, infolist, resource, operation, record, records, widgets and the
// props of the page that renders it. A case's paginator is the page's records without them, and its
// query is what it shows over a list's first page with nothing searched, grouped or filtered.
func CorpusParts(corpusCase jsontext.Value) ([]CorpusPart, error) {
	var fields map[string]jsontext.Value
	if err := json.Unmarshal(corpusCase, &fields); err != nil {
		return nil, err
	}
	var parts []CorpusPart
	for _, part := range []struct{ name, definition string }{
		{"form", "schema.schema.json#/$defs/Form"},
		{"dashboard", "schema.schema.json#/$defs/Dashboard"},
		{"infolist", "schema.schema.json#/$defs/Infolist"},
		{"resource", "schema.schema.json#/$defs/Resource"},
		{"operation", "schema.schema.json#/$defs/Operation"},
		{"record", "records.schema.json#/$defs/ResourceRecord"},
	} {
		if value, ok := fields[part.name]; ok {
			parts = append(parts, CorpusPart{Name: part.name, Definition: part.definition, Value: value})
		}
	}
	for _, list := range []struct{ name, definition string }{
		{"records", "records.schema.json#/$defs/ResourceRecord"},
		{"widgets", "schema.schema.json#/$defs/Widget"},
	} {
		var items []jsontext.Value
		if value, ok := fields[list.name]; ok {
			if err := json.Unmarshal(value, &items); err != nil {
				return nil, fmt.Errorf("%s: %w", list.name, err)
			}
		}
		for i, item := range items {
			parts = append(parts, CorpusPart{Name: fmt.Sprintf("%s/%d", list.name, i), Definition: list.definition, Value: item})
		}
	}
	data, err := widgetData(fields)
	if err != nil {
		return nil, err
	}
	parts = append(parts, data...)
	var props map[string]jsontext.Value
	if value, ok := fields["props"]; ok {
		if err := json.Unmarshal(value, &props); err != nil {
			return nil, fmt.Errorf("props: %w", err)
		}
	}
	for _, key := range slices.Sorted(maps.Keys(props)) {
		part, err := scenePart(key, props[key])
		if err != nil {
			return nil, err
		}
		parts = append(parts, part)
	}

	return parts, nil
}

// widgetData returns the parts of a case's widgets' data, each by the
// definition of its widget's component, which the case's widgets, or its
// dashboard's, name.
func widgetData(fields map[string]jsontext.Value) ([]CorpusPart, error) {
	var data map[string]jsontext.Value
	if value, ok := fields["data"]; ok {
		if err := json.Unmarshal(value, &data); err != nil {
			return nil, fmt.Errorf("data: %w", err)
		}
	}
	if len(data) == 0 {
		return nil, nil
	}
	var widgets []schema.Widget
	if value, ok := fields["widgets"]; ok {
		if err := json.Unmarshal(value, &widgets, json.RejectUnknownMembers(false)); err != nil {
			return nil, fmt.Errorf("widgets: %w", err)
		}
	}
	if value, ok := fields["dashboard"]; ok {
		var dashboard struct {
			Widgets []schema.Widget `json:"widgets"`
		}
		if err := json.Unmarshal(value, &dashboard, json.RejectUnknownMembers(false)); err != nil {
			return nil, fmt.Errorf("dashboard: %w", err)
		}
		widgets = append(widgets, dashboard.Widgets...)
	}
	definitions := map[string]string{
		"StatsOverviewWidget": "schema.schema.json#/$defs/StatsOverview",
		"ChartWidget":         "schema.schema.json#/$defs/Chart",
		"TableWidget":         "schema.schema.json#/$defs/TableWidgetData",
	}
	var parts []CorpusPart
	for _, name := range slices.Sorted(maps.Keys(data)) {
		index := slices.IndexFunc(widgets, func(widget schema.Widget) bool { return widget.Name == name })
		if index < 0 {
			return nil, fmt.Errorf("data/%s: no widget of the case is named %s", name, name)
		}
		if definition, ok := definitions[widgets[index].Component]; ok {
			parts = append(parts, CorpusPart{Name: "data/" + name, Definition: definition, Value: data[name]})
		}
	}

	return parts, nil
}

// scenePart returns the part of a scene's prop key: the page's errors, its records, or a prop of a
// resource's or a schema page's props.
func scenePart(key string, value jsontext.Value) (CorpusPart, error) {
	name := "props/" + key
	switch key {
	case "errors":
		return CorpusPart{Name: name, Definition: DefinitionValidationErrors, Value: value}, nil
	case "paginator":
		var records map[string]jsontext.Value
		if err := json.Unmarshal(value, &records); err != nil {
			return CorpusPart{}, fmt.Errorf("%s: %w", name, err)
		}
		records["data"] = jsontext.Value("[]")
		value, err := json.Marshal(records, json.Deterministic(true))
		if err != nil {
			return CorpusPart{}, err
		}
		return CorpusPart{
			Name:       name,
			Definition: "paginator.schema.json#/$defs/Records",
			Value:      value,
			Prop:       "records",
			Page:       "ResourcesIndexProps",
		}, nil
	case "query":
		query := map[string]jsontext.Value{
			"search": jsontext.Value("null"), "searchColumns": jsontext.Value("{}"), "sort": jsontext.Value("[]"),
			"group": jsontext.Value("null"), "page": jsontext.Value("1"), "cursor": jsontext.Value("null"),
			"perPage": jsontext.Value("10"), "filters": jsontext.Value("{}"), "tab": jsontext.Value("null"),
		}
		var shown map[string]jsontext.Value
		if err := json.Unmarshal(value, &shown); err != nil {
			return CorpusPart{}, fmt.Errorf("%s: %w", name, err)
		}
		maps.Copy(query, shown)
		var err error
		if value, err = json.Marshal(query, json.Deterministic(true)); err != nil {
			return CorpusPart{}, err
		}
	}
	page := map[string]string{
		"aiAccess":     "PagesShowProps",
		"entryUrls":    "ResourcesViewProps",
		"optionLabels": "ResourcesEditProps",
		"formActions":  "ResourcesEditProps",
		"query":        "ResourcesIndexProps",
		"groups":       "ResourcesIndexProps",
		"summaries":    "ResourcesIndexProps",
		"lazyStates":   "ResourcesIndexProps",
		"tabCounts":    "ResourcesIndexProps",
		"searchCapped": "ResourcesIndexProps",
		"savedViews":   "ResourcesIndexProps",
	}[key]
	if page == "" {
		return CorpusPart{}, fmt.Errorf("%s is no prop of a resource's pages", name)
	}
	definition, err := propDefinition(page, key)
	if err != nil {
		return CorpusPart{}, err
	}

	return CorpusPart{Name: name, Definition: definition, Value: value, Prop: key, Page: page}, nil
}

// propDefinition returns the definition of the prop key among the own props of the page props page,
// the last part of their allOf.
func propDefinition(page, key string) (string, error) {
	contract, err := loadContract()
	if err != nil {
		return "", err
	}
	parts, _ := dig(contract.files["pages.schema.json"], "$defs", page, "allOf").([]any)
	for i, part := range parts {
		if dig(part, "properties", key) != nil {
			return fmt.Sprintf("pages.schema.json#/$defs/%s/allOf/%d/properties/%s", page, i, key), nil
		}
	}

	return "", fmt.Errorf("the contract's %s has no prop %s", page, key)
}
