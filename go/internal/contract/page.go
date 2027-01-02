package contract

import (
	"encoding/json/jsontext"
	"encoding/json/v2"
	"fmt"
	"maps"
	"regexp"
	"slices"

	"go.laravel.com/webtest"
)

// PageScript finds the script that holds a first load's page, as the Inertia
// client does, by its data-page attribute.
var PageScript = regexp.MustCompile(`(?is)<script\s(?:[^>]*\s)?data-page(?:[\s=][^>]*)?>(.*?)</script>`)

// Page is an Inertia page as a response carries it.
type Page struct {
	Component   string                    `json:"component"`
	Props       map[string]jsontext.Value `json:"props"`
	Version     string                    `json:"version"`
	Flash       jsontext.Value            `json:"flash"`
	OnceProps   map[string]jsontext.Value `json:"onceProps"`
	SharedProps []string                  `json:"sharedProps"`
}

// ReadPage reads the page of response, a visit's or a first load's.
func ReadPage(response *webtest.Response) (*Page, error) {
	body := response.Body
	if response.Header.Get("X-Inertia") == "" {
		found := PageScript.FindStringSubmatch(body)
		if found == nil {
			return nil, fmt.Errorf("the response isn't an Inertia page")
		}
		body = found[1]
	}
	var p Page
	if err := json.Unmarshal([]byte(body), &p); err != nil {
		return nil, fmt.Errorf("the response's Inertia page isn't JSON: %w", err)
	}
	if p.Props == nil {
		p.Props = map[string]jsontext.Value{}
	}

	return &p, nil
}

// FrameworkProps are the props that Laravel's Inertia middleware adds. The
// contract describes the errors on their own.
var FrameworkProps = []string{"errors", "head"}

// HostProps returns the names of the props of p that Inertia lists as shared
// and the contract doesn't name, which the host shares. A shared prop that
// takes a name of the contract's isn't among them.
func HostProps(p *Page) ([]string, error) {
	definition, err := PageDefinition(p.Component)
	if err != nil {
		return nil, err
	}
	contract, err := loadContract()
	if err != nil {
		return nil, err
	}
	parts, err := contract.pageParts(definition)
	if err != nil {
		return nil, err
	}
	var names []string
	for _, name := range p.SharedProps {
		isNamed := slices.ContainsFunc(parts, func(part pagePart) bool { return Dig(part.props, "properties", name) != nil })
		if !isNamed && !slices.Contains(FrameworkProps, name) {
			names = append(names, name)
		}
	}

	return names, nil
}

// CheckPage returns where the props, the flash and the errors of p aren't
// what the contract describes, or a partial reload's props. It leaves out
// the HostProps.
func CheckPage(p *Page, isPartial bool) []string {
	var problems []string
	host, err := HostProps(p)
	if err != nil {
		return []string{err.Error()}
	}
	own := maps.Clone(p.Props)
	for _, name := range slices.Concat(FrameworkProps, host) {
		delete(own, name)
	}
	props, err := json.Marshal(own, json.Deterministic(true))
	if err != nil {
		return []string{err.Error()}
	}
	validate := ValidatePage
	if isPartial {
		validate = ValidatePartialPage
	}
	if err := validate(p.Component, props); err != nil {
		problems = append(problems, fmt.Sprintf("the props of the page %s: %v", p.Component, err))
	}
	if p.Flash != nil && string(p.Flash) != "null" {
		if err := Validate(DefinitionFlash, p.Flash); err != nil {
			problems = append(problems, fmt.Sprintf("the flash of the page %s: %v", p.Component, err))
		}
	}
	if errors, ok := p.Props["errors"]; ok {
		if err := Validate(DefinitionValidationErrors, errors); err != nil {
			problems = append(problems, fmt.Sprintf("the errors of the page %s: %v", p.Component, err))
		}
	}

	return problems
}
