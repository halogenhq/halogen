// Package contract checks JSON against the definitions of the wire's contract
// that go/schema embeds, offline: for the test kit, and for the screens that
// the assistant composes.
package contract

import (
	"bytes"
	"errors"
	"fmt"
	"io/fs"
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
	DefinitionSelectTable      = "schema.schema.json#/$defs/SelectTable"
	DefinitionScreen           = "screens.schema.json#/$defs/Screen"
	DefinitionScreenPart       = "screens.schema.json#/$defs/ScreenPart"
)

// Each definition compiles once, offline, against the files that go/schema embeds.
type contractValidator struct {
	mu       sync.Mutex
	compiler *jsonschema.Compiler
	schemas  map[string]contractSchema
	pages    map[string]string
	files    map[string]map[string]any
}

type contractSchema struct {
	definition *jsonschema.Schema
	// refuses accepts the values that definition refuses.
	refuses *jsonschema.Schema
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
	branches, _ := Dig(files["pages.schema.json"], "$defs", "InertiaPage", "oneOf").([]any)
	for _, branch := range branches {
		component, _ := Dig(branch, "properties", "component", "const").(string)
		reference, _ := Dig(branch, "properties", "props", "$ref").(string)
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

// Dig returns the value at keys, each the member of the object before it, or
// nil.
func Dig(value any, keys ...string) any {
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

// Check returns where value, JSON, isn't what the contract's definition
// describes, as the validator's errors, which name each place and keyword:
// nil when it is.
func Check(definition string, value []byte) (*jsonschema.ValidationError, error) {
	contract, err := loadContract()
	if err != nil {
		return nil, err
	}
	compiled, err := contract.schema(definition, func(c *jsonschema.Compiler) (*jsonschema.Schema, error) {
		return c.Compile(schema.ContractBase + definition)
	})
	if err != nil {
		return nil, fmt.Errorf("the contract's %s doesn't compile: %w", definition, err)
	}
	instance, err := jsonschema.UnmarshalJSON(bytes.NewReader(value))
	if err != nil {
		return nil, fmt.Errorf("the value isn't JSON: %w", err)
	}
	var invalid *jsonschema.ValidationError
	if err := compiled.definition.Validate(instance); !errors.As(err, &invalid) {
		return nil, err
	}

	return invalid, nil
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
		location := "https://halogenhq.dev/contract/partial/" + definition[strings.LastIndex(definition, "/")+1:]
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
	Collect(invalid.BasicOutput(), &problems)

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

// Collect appends the problems of unit and of what it holds to problems, each
// with its place in the value.
func Collect(unit *jsonschema.OutputUnit, problems *[]string) {
	if unit.Error != nil {
		at := unit.InstanceLocation
		if at == "" {
			at = "/"
		}
		*problems = append(*problems, fmt.Sprintf("  at %s: %s (rule %s)", at, unit.Error, unit.KeywordLocation))
	}
	for i := range unit.Errors {
		Collect(&unit.Errors[i], problems)
	}
}

type pagePart struct {
	props any
	file  string
}

// The shared props and the page's own, each with the file that it's in.
func (c *contractValidator) pageParts(definition string) ([]pagePart, error) {
	name := definition[strings.LastIndex(definition, "/")+1:]
	own, _ := Dig(c.files["pages.schema.json"], "$defs", name, "allOf").([]any)
	if len(own) < 2 {
		return nil, fmt.Errorf("the contract's %s has no props of its own", definition)
	}
	props := own[1]
	if reference, ok := Dig(props, "$ref").(string); ok {
		props = Dig(c.files["pages.schema.json"], "$defs", strings.TrimPrefix(reference, "#/$defs/"))
	}

	return []pagePart{
		{Dig(c.files["shared.schema.json"], "$defs", "SharedProps"), "shared.schema.json"},
		{props, "pages.schema.json"},
	}, nil
}

func (c *contractValidator) partial(definition string) (map[string]any, error) {
	parts, err := c.pageParts(definition)
	if err != nil {
		return nil, err
	}
	properties, patterns := map[string]any{}, map[string]any{}
	for _, part := range parts {
		props, _ := Dig(part.props, "properties").(map[string]any)
		for key, prop := range props {
			properties[key] = absolute(prop, part.file)
		}
		keyed, _ := Dig(part.props, "patternProperties").(map[string]any)
		for pattern, prop := range keyed {
			patterns[pattern] = absolute(prop, part.file)
		}
	}

	return map[string]any{
		"$schema":              "https://json-schema.org/draft/2020-12/schema",
		"type":                 "object",
		"properties":           properties,
		"patternProperties":    patterns,
		"additionalProperties": false,
	}, nil
}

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

// DefinitionFormStatePatch is the contract's definition of what a live field's hook changed in
// its form.
const DefinitionFormStatePatch = "schema.schema.json#/$defs/FormStatePatch"

// PropDefinition returns the definition of the prop key of the page props page,
// such as ResourcesIndexProps.
func PropDefinition(page, key string) (string, error) {
	contract, err := loadContract()
	if err != nil {
		return "", err
	}
	parts, _ := Dig(contract.files["pages.schema.json"], "$defs", page, "allOf").([]any)
	for i, part := range parts {
		if Dig(part, "properties", key) != nil {
			return fmt.Sprintf("pages.schema.json#/$defs/%s/allOf/%d/properties/%s", page, i, key), nil
		}
	}

	return "", fmt.Errorf("the contract's %s has no prop %s", page, key)
}
