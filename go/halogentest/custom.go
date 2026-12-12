package halogentest

import (
	"bytes"
	"encoding/json/v2"
	"errors"
	"fmt"
	"strconv"
	"strings"
	"testing"

	"github.com/santhosh-tekuri/jsonschema/v6"
)

// AssertCustomProps checks that the props that props, parts of a page such
// as its resource prop and its panel's render hooks, give each component
// named component, a custom field, column or entry, or a render hook whose
// props are set once, are what schema describes: the component's
// <name>.schema.json, which its renderer's types are generated from. A prop
// renamed in Go while its schema stays fails, and so does a page that
// renders no such component:
//
//	page := editor.Get("/admin/forge/posts/1/edit")
//	halogentest.AssertCustomProps(t, "forge-map-picker", schema, page.Prop[any]("resource"), page.Prop[any]("panel"))
func AssertCustomProps(t testing.TB, component string, schema []byte, props ...any) {
	t.Helper()
	compiled := compileProps(t, component, schema)
	owners := 0
	var problems []string
	var walk func(value any, at string)
	walk = func(value any, at string) {
		switch value := value.(type) {
		case map[string]any:
			if found, ok := value["props"]; ok && value["component"] == component && found != nil {
				owners++
				problems = append(problems, violations(compiled, found, at)...)
			}
			for key, child := range value {
				walk(child, at+"/"+key)
			}
		case []any:
			for i, child := range value {
				walk(child, at+"/"+strconv.Itoa(i))
			}
		}
	}
	for i, part := range props {
		encoded, err := json.Marshal(part)
		if err != nil {
			t.Fatal(err)
		}
		var decoded any
		if err := json.Unmarshal(encoded, &decoded); err != nil {
			t.Fatal(err)
		}
		walk(decoded, "/"+strconv.Itoa(i))
	}
	if owners == 0 {
		t.Fatalf("the page renders no %s whose props are set once: no custom field, column or entry, and no render hook's Props", component)
	}
	if len(problems) > 0 {
		t.Fatalf("the props of %s aren't what its schema describes:\n%s", component, strings.Join(problems, "\n"))
	}
}

// compileProps compiles schema, the <name>.schema.json of component's props.
func compileProps(t testing.TB, component string, schema []byte) *jsonschema.Schema {
	t.Helper()
	document, err := jsonschema.UnmarshalJSON(bytes.NewReader(schema))
	if err != nil {
		t.Fatalf("the schema of %s's props isn't JSON: %v", component, err)
	}
	compiler := jsonschema.NewCompiler()
	compiler.DefaultDraft(jsonschema.Draft2020)
	if err := compiler.AddResource("props.schema.json", document); err != nil {
		t.Fatalf("the schema of %s's props isn't a JSON Schema: %v", component, err)
	}
	compiled, err := compiler.Compile("props.schema.json")
	if err != nil {
		t.Fatalf("the schema of %s's props isn't a JSON Schema: %v", component, err)
	}

	return compiled
}

// violations returns what compiled refuses of the props of the component at
// owner, each with its JSON pointer and the schema's rule.
func violations(compiled *jsonschema.Schema, props any, owner string) []string {
	encoded, err := json.Marshal(props)
	if err != nil {
		return []string{fmt.Sprintf("- %s: %v", owner, err)}
	}
	instance, err := jsonschema.UnmarshalJSON(bytes.NewReader(encoded))
	if err != nil {
		return []string{fmt.Sprintf("- %s: %v", owner, err)}
	}
	err = compiled.Validate(instance)
	var invalid *jsonschema.ValidationError
	if !errors.As(err, &invalid) {
		if err != nil {
			return []string{fmt.Sprintf("- %s: %v", owner, err)}
		}
		return nil
	}
	var found []string
	collect(invalid.BasicOutput(), &found)
	for i, problem := range found {
		found[i] = "- " + owner + strings.TrimPrefix(problem, " ")
	}

	return found
}
