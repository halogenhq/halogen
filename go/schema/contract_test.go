// The contract's suite in Go (D62): santhosh-tekuri/jsonschema validates every case of the schema
// corpus and every presence case against the contract that this package embeds, offline, and each
// one reads into its Go type and writes back as the same JSON, so that the types and the contract
// describe one wire.
package schema_test

import (
	"cmp"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"fmt"
	"io/fs"
	"maps"
	"os"
	"path/filepath"
	"reflect"
	"slices"
	"strings"
	"testing"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"
)

// conformance is the repository's conformance directory, which the tests read in place.
const conformance = "../../conformance"

// roundTrip reads value into a T and writes it back, which must give value again.
func roundTrip[T any](value jsontext.Value) error {
	var read T
	if err := json.Unmarshal(value, &read); err != nil {
		return fmt.Errorf("doesn't read: %w", err)
	}
	written, err := json.Marshal(read)
	if err != nil {
		return fmt.Errorf("doesn't write: %w", err)
	}

	return same(value, written)
}

// propRoundTrip reads value, the prop key of the page props T, into a T alone and writes it back,
// which must give value again as the prop.
func propRoundTrip[T any](key string, value jsontext.Value) error {
	document, err := json.Marshal(map[string]jsontext.Value{key: value})
	if err != nil {
		return err
	}
	var read T
	if err := json.Unmarshal(document, &read); err != nil {
		return fmt.Errorf("doesn't read: %w", err)
	}
	written, err := json.Marshal(read)
	if err != nil {
		return fmt.Errorf("doesn't write: %w", err)
	}
	var props map[string]jsontext.Value
	if err := json.Unmarshal(written, &props); err != nil {
		return err
	}
	prop, ok := props[key]
	if !ok {
		return fmt.Errorf("is dropped")
	}

	return same(value, prop)
}

// same reports where written differs from read, as JSON.
func same(read, written []byte) error {
	var want, got any
	if err := json.Unmarshal(read, &want); err != nil {
		return err
	}
	if err := json.Unmarshal(written, &got); err != nil {
		return err
	}
	var differences []string
	differ("", want, got, &differences)
	if len(differences) > 0 {
		return fmt.Errorf("writes back otherwise: %s", strings.Join(differences, ", "))
	}

	return nil
}

func differ(at string, read, written any, differences *[]string) {
	readObject, isObject := read.(map[string]any)
	writtenObject, bothObjects := written.(map[string]any)
	if isObject && bothObjects {
		keys := slices.Sorted(maps.Keys(readObject))
		for _, key := range slices.Sorted(maps.Keys(writtenObject)) {
			if _, ok := readObject[key]; !ok {
				keys = append(keys, key)
			}
		}
		for _, key := range keys {
			r, inRead := readObject[key]
			w, inWritten := writtenObject[key]
			switch {
			case inRead && inWritten:
				differ(at+"/"+key, r, w, differences)
			case inRead:
				*differences = append(*differences, at+"/"+key+" is dropped")
			default:
				*differences = append(*differences, fmt.Sprintf("%s/%s is added as %v", at, key, w))
			}
		}
		return
	}
	readList, isList := read.([]any)
	writtenList, bothLists := written.([]any)
	if isList && bothLists && len(readList) == len(writtenList) {
		for i := range readList {
			differ(fmt.Sprintf("%s/%d", at, i), readList[i], writtenList[i], differences)
		}
		return
	}
	if !reflect.DeepEqual(read, written) {
		*differences = append(*differences, fmt.Sprintf("%s %v becomes %v", at, read, written))
	}
}

// partReader returns how a part of the corpus reads into its Go type and writes back.
func partReader(part halogentest.CorpusPart) (func(jsontext.Value) error, error) {
	if part.Prop != "" {
		read, ok := map[string]func(string, jsontext.Value) error{
			"PagesShowProps":      propRoundTrip[schema.PagesShowProps],
			"ResourcesViewProps":  propRoundTrip[schema.ResourcesViewProps],
			"ResourcesEditProps":  propRoundTrip[schema.ResourcesEditProps],
			"ResourcesIndexProps": propRoundTrip[schema.ResourcesIndexProps],
		}[part.Page]
		if !ok {
			return nil, fmt.Errorf("%s has no Go type", part.Page)
		}
		return func(value jsontext.Value) error { return read(part.Prop, value) }, nil
	}
	read, ok := map[string]func(jsontext.Value) error{
		"schema.schema.json#/$defs/Form":            roundTrip[schema.Form],
		"schema.schema.json#/$defs/Dashboard":       roundTrip[schema.Dashboard],
		"schema.schema.json#/$defs/StatsOverview":   roundTrip[schema.StatsOverview],
		"schema.schema.json#/$defs/Chart":           roundTrip[schema.Chart],
		"schema.schema.json#/$defs/TableWidgetData": roundTrip[schema.TableWidgetData],
		"schema.schema.json#/$defs/Infolist":        roundTrip[schema.Infolist],
		"schema.schema.json#/$defs/Resource":        roundTrip[schema.Resource],
		"schema.schema.json#/$defs/Operation":       roundTrip[schema.Operation],
		"schema.schema.json#/$defs/Widget":          roundTrip[schema.Widget],
		"records.schema.json#/$defs/ResourceRecord": roundTrip[schema.ResourceRecord],
		halogentest.DefinitionValidationErrors:      roundTrip[schema.ValidationErrors],
	}[part.Definition]
	if !ok {
		return nil, fmt.Errorf("%s has no Go type", part.Definition)
	}

	return read, nil
}

func jsonFiles(t *testing.T, directory string) map[string][]byte {
	t.Helper()
	paths, err := filepath.Glob(filepath.Join(directory, "*.json"))
	if err != nil {
		t.Fatal(err)
	}
	files := map[string][]byte{}
	for _, path := range paths {
		data, err := os.ReadFile(path)
		if err != nil {
			t.Fatal(err)
		}
		files[filepath.Base(path)] = data
	}

	return files
}

func TestEveryCorpusCaseIsWhatTheContractDescribesAndWhatTheTypesReadAndWrite(t *testing.T) {
	files := jsonFiles(t, filepath.Join(conformance, "corpus", "v1"))
	var failures []string
	for _, file := range slices.Sorted(maps.Keys(files)) {
		var corpus struct {
			Cases []jsontext.Value `json:"cases"`
		}
		if err := json.Unmarshal(files[file], &corpus); err != nil {
			t.Fatalf("%s: %v", file, err)
		}
		for _, value := range corpus.Cases {
			var named struct {
				Name string `json:"name"`
			}
			_ = json.Unmarshal(value, &named)
			name := file + ": " + named.Name
			parts, err := halogentest.CorpusParts(value)
			if err != nil {
				failures = append(failures, fmt.Sprintf("%s: %v", name, err))
				continue
			}
			for _, part := range parts {
				if err := halogentest.Validate(part.Definition, part.Value); err != nil {
					failures = append(failures, fmt.Sprintf("%s: %s %v", name, part.Name, err))
				}
				read, err := partReader(part)
				if err != nil {
					failures = append(failures, fmt.Sprintf("%s: %s %v", name, part.Name, err))
					continue
				}
				if err := read(part.Value); err != nil {
					failures = append(failures, fmt.Sprintf("%s: %s %v", name, part.Name, err))
				}
			}
		}
	}
	if len(failures) > 0 {
		t.Fatal(strings.Join(failures, "\n"))
	}
}

// presenceReader returns how the presence cases of the definition name read into its Go type and
// write back.
func presenceReader(t *testing.T, name string) func(jsontext.Value) error {
	t.Helper()
	read, ok := map[string]func(jsontext.Value) error{
		"AuthConfirmPasswordProps":                        roundTrip[schema.AuthConfirmPasswordProps],
		"AuthLoginProps":                                  roundTrip[schema.AuthLoginProps],
		"AuthMultiFactorChallengeProps":                   roundTrip[schema.AuthMultiFactorChallengeProps],
		"AuthSetUpRequiredMultiFactorAuthenticationProps": roundTrip[schema.AuthSetUpRequiredMultiFactorAuthenticationProps],
		"DashboardProps":                                  roundTrip[schema.DashboardProps],
		"PagesShowProps":                                  roundTrip[schema.PagesShowProps],
		"ResourcesEditProps":                              roundTrip[schema.ResourcesEditProps],
		"ResourcesIndexProps":                             roundTrip[schema.ResourcesIndexProps],
		"ResourcesViewProps":                              roundTrip[schema.ResourcesViewProps],
		"SharedProps":                                     roundTrip[schema.SharedProps],
		"Panel":                                           roundTrip[schema.Panel],
		"OptionForm":                                      roundTrip[schema.OptionForm],
		"BuiltinComponent":                                roundTrip[schema.BuiltinComponent],
		"BuiltinColumn":                                   roundTrip[schema.BuiltinColumn],
		"HostPageProps":                                   roundTrip[schema.HostPageProps],
		"SavedViewWrite":                                  roundTrip[schema.SavedViewWrite],
		"DiscussionMessageWrite":                          roundTrip[schema.DiscussionMessageWrite],
	}[name]
	if !ok {
		t.Fatalf("the presence cases of %s have no Go type", name)
	}

	return read
}

func TestEveryPresenceCaseKeepsAbsentNullAndAValueApart(t *testing.T) {
	files := jsonFiles(t, filepath.Join(conformance, "contract", "v1"))
	var failures []string
	for _, file := range slices.Sorted(maps.Keys(files)) {
		var presence struct {
			Ref      string                    `json:"ref"`
			Document map[string]jsontext.Value `json:"document"`
			Cases    []struct {
				Field string         `json:"field"`
				State string         `json:"state"`
				Value jsontext.Value `json:"value"`
			} `json:"cases"`
		}
		if err := json.Unmarshal(files[file], &presence); err != nil {
			t.Fatalf("%s: %v", file, err)
		}
		read := presenceReader(t, presence.Ref[strings.LastIndex(presence.Ref, "/")+1:])
		for _, c := range presence.Cases {
			document := maps.Clone(presence.Document)
			switch c.State {
			case "absent":
				delete(document, c.Field)
			case "null":
				document[c.Field] = jsontext.Value("null")
			default:
				document[c.Field] = c.Value
			}
			value, err := json.Marshal(document, json.Deterministic(true))
			if err != nil {
				t.Fatal(err)
			}
			name := fmt.Sprintf("%s: %s %s", file, c.Field, c.State)
			if err := halogentest.Validate(presence.Ref, value); err != nil {
				failures = append(failures, fmt.Sprintf("%s: %v", name, err))
			}
			if err := read(value); err != nil {
				failures = append(failures, fmt.Sprintf("%s: %v", name, err))
			}
		}
	}
	if len(failures) > 0 {
		t.Fatal(strings.Join(failures, "\n"))
	}
}

// pageProps is the Go type of each page's props that the contract defines, by its definition.
var pageProps = map[string]reflect.Type{
	"ActivityIndexProps":                              reflect.TypeFor[schema.ActivityIndexProps](),
	"AuthConfirmPasswordProps":                        reflect.TypeFor[schema.AuthConfirmPasswordProps](),
	"AuthEmailVerificationPromptProps":                reflect.TypeFor[schema.AuthEmailVerificationPromptProps](),
	"AuthLoginProps":                                  reflect.TypeFor[schema.AuthLoginProps](),
	"AuthMultiFactorChallengeProps":                   reflect.TypeFor[schema.AuthMultiFactorChallengeProps](),
	"AuthRegisterProps":                               reflect.TypeFor[schema.AuthRegisterProps](),
	"AuthRequestPasswordResetProps":                   reflect.TypeFor[schema.AuthRequestPasswordResetProps](),
	"AuthResetPasswordProps":                          reflect.TypeFor[schema.AuthResetPasswordProps](),
	"AuthSetUpRequiredMultiFactorAuthenticationProps": reflect.TypeFor[schema.AuthSetUpRequiredMultiFactorAuthenticationProps](),
	"DashboardProps":                                  reflect.TypeFor[schema.DashboardProps](),
	"ErrorProps":                                      reflect.TypeFor[schema.ErrorProps](),
	"HostPageProps":                                   reflect.TypeFor[schema.HostPageProps](),
	"OauthAuthorizeProps":                             reflect.TypeFor[schema.OAuthAuthorizeProps](),
	"PagesShowProps":                                  reflect.TypeFor[schema.PagesShowProps](),
	"ResourcesCreateProps":                            reflect.TypeFor[schema.ResourcesCreateProps](),
	"ResourcesEditProps":                              reflect.TypeFor[schema.ResourcesEditProps](),
	"ResourcesIndexProps":                             reflect.TypeFor[schema.ResourcesIndexProps](),
	"ResourcesRelatedProps":                           reflect.TypeFor[schema.ResourcesRelatedProps](),
	"ResourcesViewProps":                              reflect.TypeFor[schema.ResourcesViewProps](),
}

// definition is what the tests read of a contract's definition: its properties, and those of each
// schema that it is all of.
type definition struct {
	Properties map[string]jsontext.Value `json:"properties"`
	AllOf      []definition              `json:"allOf"`
}

// definitions returns the definitions of the contract's file name, by their names.
func definitions(t *testing.T, name string) map[string]definition {
	t.Helper()
	data, err := fs.ReadFile(schema.Contract(), name)
	if err != nil {
		t.Fatal(err)
	}
	var file struct {
		Defs map[string]definition `json:"$defs"`
	}
	if err := json.Unmarshal(data, &file); err != nil {
		t.Fatalf("%s: %v", name, err)
	}

	return file.Defs
}

// jsonNames returns the names that encoding/json/v2 gives the fields of the struct t, in order,
// without those of an embedded struct or of an embedded fallback.
func jsonNames(t reflect.Type) []string {
	var names []string
	for field := range t.Fields() {
		name, options, _ := strings.Cut(field.Tag.Get("json"), ",")
		if field.Anonymous || options == "embed" || name == "-" {
			continue
		}
		names = append(names, cmp.Or(name, field.Name))
	}
	slices.Sort(names)

	return names
}

func TestEveryPagesPropsHasAGoTypeWithTheSharedPropsAndItsOwn(t *testing.T) {
	var failures []string
	pages := definitions(t, "pages.schema.json")
	for _, name := range slices.Sorted(maps.Keys(pages)) {
		if !strings.HasSuffix(name, "Props") {
			continue
		}
		props, ok := pageProps[name]
		if !ok {
			failures = append(failures, name+" has no Go type")
			continue
		}
		if shared := props.Field(0); !shared.Anonymous || shared.Type != reflect.TypeFor[schema.SharedProps]() {
			failures = append(failures, fmt.Sprintf("%s doesn't embed the shared props", props))
		}
		if all := pages[name].AllOf; len(all) != 2 {
			failures = append(failures, name+" isn't all of the shared props and its own")
		} else if own := slices.Sorted(maps.Keys(all[1].Properties)); !slices.Equal(jsonNames(props), own) {
			failures = append(failures, fmt.Sprintf("%s has the props %v, not %v", props, jsonNames(props), own))
		}
	}
	shared := slices.Sorted(maps.Keys(definitions(t, "shared.schema.json")["SharedProps"].Properties))
	if names := jsonNames(reflect.TypeFor[schema.SharedProps]()); !slices.Equal(names, shared) {
		failures = append(failures, fmt.Sprintf("SharedProps has the props %v, not %v", names, shared))
	}
	if len(failures) > 0 {
		t.Fatal(strings.Join(failures, "\n"))
	}
}

func TestTheContractRefusesWhatItDoesNotDescribe(t *testing.T) {
	form := func(component string) []byte {
		return []byte(`{"columns": {"default": 1}, "components": [` + component + `]}`)
	}
	const definition = "schema.schema.json#/$defs/Form"
	textInput := `{"component": "TextInput", "name": "title", "label": "Title", "required": false`
	if err := halogentest.Validate(definition, form(textInput+`}`)); err != nil {
		t.Errorf("a text input: %v", err)
	}
	if err := halogentest.Validate(definition, form(textInput+`, "placeholderText": "A headline"}`)); err == nil {
		t.Error("a text input passes with a prop that it doesn't have")
	}
	if err := halogentest.Validate(definition, form(textInput+`, "helperText": null}`)); err == nil {
		t.Error("a text input passes with null for a prop that may only be absent")
	}
	if err := halogentest.Validate(definition, form(`{"component": "MapPicker", "zoom": 13}`)); err != nil {
		t.Errorf("a plugin's component: %v", err)
	}
}

func TestNullableKeepsAbsentNullAndAValueApart(t *testing.T) {
	type panel struct {
		HomeURL schema.Nullable[string] `json:"homeUrl,omitzero"`
	}
	for _, c := range []struct {
		panel panel
		json  string
	}{
		{panel{}, `{}`},
		{panel{HomeURL: schema.Null[string]()}, `{"homeUrl":null}`},
		{panel{HomeURL: schema.NewNullable("/admin/reports")}, `{"homeUrl":"/admin/reports"}`},
	} {
		written, err := json.Marshal(c.panel)
		if err != nil {
			t.Fatal(err)
		}
		if string(written) != c.json {
			t.Errorf("got %s, want %s", written, c.json)
		}
		var read panel
		if err := json.Unmarshal(written, &read); err != nil {
			t.Fatal(err)
		}
		if read != c.panel {
			t.Errorf("%s reads as %+v, want %+v", c.json, read, c.panel)
		}
	}
}

func TestARecordKeyPastJSONsExactRangeIsAString(t *testing.T) {
	for _, c := range []struct {
		key  schema.RecordKey
		json string
	}{
		{schema.IntKey(42), `42`},
		{schema.IntKey(1 << 53), `"9007199254740992"`},
		{schema.StringKey("01J9Z3"), `"01J9Z3"`},
	} {
		written, err := json.Marshal(c.key)
		if err != nil {
			t.Fatal(err)
		}
		if string(written) != c.json {
			t.Errorf("got %s, want %s", written, c.json)
		}
		var read schema.RecordKey
		if err := json.Unmarshal(written, &read); err != nil {
			t.Fatal(err)
		}
		if read != c.key {
			t.Errorf("%s reads as %v, want %v", c.json, read, c.key)
		}
	}
}
