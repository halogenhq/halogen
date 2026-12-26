package pages_test

import (
	"encoding/json/jsontext"
	"encoding/json/v2"
	"io/fs"
	"maps"
	"reflect"
	"slices"
	"strings"
	"testing"

	"go.laravel.com/inertia"

	"halogenhq.dev/halogen/internal/pages"
	"halogenhq.dev/halogen/schema"
)

const hostComponent = "Reports/Show"

var rendered = []inertia.Page{
	pages.ActivityIndex{},
	pages.AuthConfirmPassword{},
	pages.AuthEmailVerificationPrompt{},
	pages.AuthLogin{},
	pages.AuthMultiFactorChallenge{},
	pages.AuthRegister{},
	pages.AuthRequestPasswordReset{},
	pages.AuthResetPassword{},
	pages.AuthSetUpRequiredMultiFactorAuthentication{},
	pages.Dashboard{},
	pages.Error{},
	pages.NewHostPage(hostComponent),
	pages.OAuthAuthorize{},
	pages.PagesShow{},
	pages.ResourcesCreate{},
	pages.ResourcesEdit{},
	pages.ResourcesIndex{},
	pages.ResourcesRelated{},
	pages.ResourcesView{},
}

type contract struct {
	Defs map[string]struct {
		Properties map[string]jsontext.Value `json:"properties"`
		AllOf      []struct {
			Ref        string                    `json:"$ref"`
			Properties map[string]jsontext.Value `json:"properties"`
		} `json:"allOf"`
		OneOf []struct {
			Properties struct {
				Component struct {
					Const string `json:"const"`
				} `json:"component"`
				Props struct {
					Ref string `json:"$ref"`
				} `json:"props"`
			} `json:"properties"`
		} `json:"oneOf"`
	} `json:"$defs"`
}

func readContract(t *testing.T) contract {
	t.Helper()
	data, err := fs.ReadFile(schema.Contract(), "pages.schema.json")
	if err != nil {
		t.Fatal(err)
	}
	var read contract
	if err := json.Unmarshal(data, &read); err != nil {
		t.Fatal(err)
	}

	return read
}

func TestEachPageIsAPageOfTheContractWithItsOwnPropsAlone(t *testing.T) {
	read := readContract(t)
	definitions := map[string]string{}
	for _, branch := range read.Defs["InertiaPage"].OneOf {
		definitions[branch.Properties.Component.Const] = strings.TrimPrefix(branch.Properties.Props.Ref, "#/$defs/")
	}
	for _, page := range rendered {
		component := page.Component()
		definition, ok := definitions[component]
		switch {
		case component == hostComponent:
			definition = "HostPageProps"
		case !ok || !slices.Contains(schema.PageComponents(), schema.PageComponent(component)):
			t.Errorf("%T renders %s, which isn't a page of the contract", page, component)
			continue
		}
		all := read.Defs[definition].AllOf
		if len(all) != 2 {
			t.Errorf("%s isn't all of the shared props and its own", definition)
			continue
		}
		properties := all[1].Properties
		if ref := all[1].Ref; ref != "" {
			properties = read.Defs[strings.TrimPrefix(ref, "#/$defs/")].Properties
		}
		own := slices.Sorted(maps.Keys(properties))
		if names := propNames(reflect.Indirect(reflect.ValueOf(page)).Type()); !slices.Equal(names, own) {
			t.Errorf("%T has the props %v, not those of %s, %v", page, names, definition, own)
		}
	}
}

func TestALazyPropIsLeftOutWhenNil(t *testing.T) {
	prop := reflect.TypeFor[*inertia.Prop]()
	for _, page := range rendered {
		for field := range reflect.Indirect(reflect.ValueOf(page)).Type().Fields() {
			if field.Type == prop && !strings.Contains(field.Tag.Get("json"), ",omitzero") {
				t.Errorf("%T's %s is an *inertia.Prop without omitzero, which panics when nil", page, field.Name)
			}
		}
	}
}

func propNames(t reflect.Type) []string {
	var names []string
	for field := range t.Fields() {
		if field.Anonymous {
			names = append(names, propNames(field.Type)...)
			continue
		}
		name, _, _ := strings.Cut(field.Tag.Get("json"), ",")
		// A shared prop of the contract that each page fills with its own icons.
		if field.IsExported() && name != "-" && name != "iconNodes" {
			names = append(names, name)
		}
	}
	slices.Sort(names)

	return names
}
