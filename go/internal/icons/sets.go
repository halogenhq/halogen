package icons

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

	"halogenhq.dev/halogen/internal/names"
	"halogenhq.dev/halogen/schema"
)

// Rule is a rule of an icon set, by the name that
// conformance/vectors/icon-sets.json gives it.
type Rule string

// The rules of an icon set.
const (
	// RuleID asks for an ID in kebab case, outside Halogen's own halogen.
	RuleID Rule = "id"
	// RuleDrawings asks for drawings that are a JSON object of names.
	RuleDrawings Rule = "drawings"
	// RuleName asks for each name in kebab case, under the set's ID.
	RuleName Rule = "name"
	// RuleDrawing asks for each drawing to be the contract's IconElements.
	RuleDrawing Rule = "drawing"
	// RuleUndrawn asks for each custom icon that the set gives an alias to
	// be one that it draws.
	RuleUndrawn Rule = "undrawn"
)

// Problem is a rule that an icon set breaks, with what to write instead.
type Problem struct {
	Rule    Rule
	Message string
}

// Set is an icon set's drawings, by the custom icon that names each.
type Set struct {
	ID       string
	source   []byte
	drawings map[schema.Icon]jsontext.Value
}

// ReadSet reads the drawings of the icon set id, a JSON object from each
// name to its drawing, and returns them with every problem of the set and
// of the icons that it gives the aliases.
func ReadSet(id string, drawings []byte, aliases map[schema.IconAlias]schema.Icon) (*Set, []Problem) {
	set := &Set{ID: id, source: drawings, drawings: map[schema.Icon]jsontext.Value{}}
	var problems []Problem
	if !names.IsKebab(id) {
		problems = append(problems, Problem{RuleID, fmt.Sprintf("its ID %q isn't kebab-case: name it after its module without halogen-, such as phosphor-icons", id)})
	} else if id == "halogen" || strings.HasPrefix(id, "halogen-") {
		problems = append(problems, Problem{RuleID, fmt.Sprintf("its ID %q is Halogen's own: name it after its module without halogen-, such as phosphor-icons", id)})
	}
	var read map[string]jsontext.Value
	if err := json.Unmarshal(drawings, &read); err != nil {
		return set, append(problems, Problem{RuleDrawings, fmt.Sprintf("its drawings aren't a JSON object from a name to its drawing, as lucide-static's icon-nodes.json is: %v", err)})
	}
	for _, name := range slices.Sorted(maps.Keys(read)) {
		if !names.IsKebab(name) || !strings.HasPrefix(name, id+"-") {
			problems = append(problems, Problem{RuleName, fmt.Sprintf("it draws %q, a name that isn't kebab-case under its ID: name it %s-<name>, such as %s-house", name, id, id)})
		}
		if fault := drawingFault(read[name]); fault != "" {
			problems = append(problems, Problem{RuleDrawing, fmt.Sprintf("its drawing of %s %s: draw it with SVG's basic shapes and their geometry and paint attributes as text, which the contract's IconElement lists", name, fault)})
		}
		set.drawings[schema.CustomIcon(name)] = read[name]
	}
	for _, alias := range slices.Sorted(maps.Keys(aliases)) {
		icon := aliases[alias]
		if _, custom := strings.CutPrefix(string(icon), "custom:"); custom && !set.Draws(icon) {
			problems = append(problems, Problem{RuleUndrawn, fmt.Sprintf("it gives %s the icon %s, which it doesn't draw: draw it, or give the alias one that it draws", alias, icon)})
		}
	}

	return set, problems
}

// Draws reports whether the set draws icon.
func (s *Set) Draws(icon schema.Icon) bool {
	_, ok := s.drawings[icon]

	return ok
}

// Uncovered returns the aliases of the contract that aliases gives no icon
// that the set draws, in the contract's order.
func (s *Set) Uncovered(aliases map[schema.IconAlias]schema.Icon) []schema.IconAlias {
	var uncovered []schema.IconAlias
	for _, alias := range contract().aliases {
		if !s.Draws(aliases[alias]) {
			uncovered = append(uncovered, alias)
		}
	}

	return uncovered
}

// What the contract's IconElement allows, and its IconAlias lists.
type contractIcons struct {
	shapes, attributes []string
	aliases            []schema.IconAlias
}

var contract = sync.OnceValue(func() contractIcons {
	file, err := fs.ReadFile(schema.Contract(), "icons.schema.json")
	if err != nil {
		panic(fmt.Sprintf("halogen: the contract has no icons.schema.json: %v", err))
	}
	var icons struct {
		Defs struct {
			IconElement struct {
				PrefixItems []struct {
					Enum          []string `json:"enum"`
					PropertyNames struct {
						Enum []string `json:"enum"`
					} `json:"propertyNames"`
				} `json:"prefixItems"`
			} `json:"IconElement"`
			IconAlias struct {
				OneOf []struct {
					Const schema.IconAlias `json:"const"`
				} `json:"oneOf"`
			} `json:"IconAlias"`
		} `json:"$defs"`
	}
	if err := json.Unmarshal(file, &icons); err != nil || len(icons.Defs.IconElement.PrefixItems) != 2 {
		panic(fmt.Sprintf("halogen: the contract's icons.schema.json has no IconElement: %v", err))
	}
	read := contractIcons{
		shapes:     icons.Defs.IconElement.PrefixItems[0].Enum,
		attributes: icons.Defs.IconElement.PrefixItems[1].PropertyNames.Enum,
	}
	for _, alias := range icons.Defs.IconAlias.OneOf {
		read.aliases = append(read.aliases, alias.Const)
	}

	return read
})

// drawingFault says what keeps drawing from being one or more of the
// contract's IconElements, and "" for nothing.
func drawingFault(drawing jsontext.Value) string {
	var elements []jsontext.Value
	if json.Unmarshal(drawing, &elements) != nil {
		return "isn't a list of elements"
	}
	if len(elements) == 0 {
		return "has no element"
	}
	allowed := contract()
	for _, element := range elements {
		var pair []jsontext.Value
		var tag string
		var attributes map[string]jsontext.Value
		if json.Unmarshal(element, &pair) != nil || len(pair) != 2 || json.Unmarshal(pair[0], &tag) != nil || json.Unmarshal(pair[1], &attributes) != nil {
			return "has an element that isn't a tag and an object of its attributes"
		}
		if !slices.Contains(allowed.shapes, tag) {
			return fmt.Sprintf("has a %q, which isn't one of %s", tag, strings.Join(allowed.shapes, ", "))
		}
		for _, name := range slices.Sorted(maps.Keys(attributes)) {
			if !slices.Contains(allowed.attributes, name) {
				return fmt.Sprintf("gives a %s the attribute %q, which isn't a shape's geometry or paint", tag, name)
			}
			if attributes[name].Kind() != '"' {
				return fmt.Sprintf("gives a %s's %s a value that isn't text", tag, name)
			}
		}
	}

	return ""
}

// The drawings of the icon sets that the application's panels registered, by
// the custom icon that names each, and the set that draws it. A set's names
// start with its ID, so the applications of one process share them safely.
var registered = struct {
	sync.Mutex
	sets     map[string][]byte
	icons    map[string][]schema.Icon
	owners   map[schema.Icon]string
	drawings sync.Map
}{sets: map[string][]byte{}, icons: map[string][]schema.Icon{}, owners: map[schema.Icon]string{}}

// Conflict says what keeps the set from joining those registered: another
// set of its ID with other drawings, or a name that another set draws. It
// returns "" for nothing.
func (s *Set) Conflict() string {
	registered.Lock()
	defer registered.Unlock()

	return s.conflict()
}

func (s *Set) conflict() string {
	if source, ok := registered.sets[s.ID]; ok && !bytes.Equal(source, s.source) {
		return fmt.Sprintf("another icon set has the ID %s and other drawings: give each its own ID", s.ID)
	}
	for _, icon := range slices.Sorted(maps.Keys(s.drawings)) {
		if owner, ok := registered.owners[icon]; ok && owner != s.ID {
			return fmt.Sprintf("the icon set %s draws %s too: give the sets IDs that don't start with each other's", owner, icon)
		}
	}

	return ""
}

// Register adds the set's drawings to those that a response carries beside
// the icons that it names. A set registered again changes nothing.
func (s *Set) Register() error {
	registered.Lock()
	defer registered.Unlock()
	if conflict := s.conflict(); conflict != "" {
		return errors.New(conflict)
	}
	if _, ok := registered.sets[s.ID]; ok {
		return nil
	}
	registered.sets[s.ID] = s.source
	registered.icons[s.ID] = slices.Sorted(maps.Keys(s.drawings))
	for icon, drawing := range s.drawings {
		registered.owners[icon] = s.ID
		registered.drawings.Store(icon, drawing)
	}

	return nil
}

func iconsOf(set string) []schema.Icon {
	registered.Lock()
	defer registered.Unlock()

	return registered.icons[set]
}

func registeredDrawing(icon schema.Icon) (jsontext.Value, bool) {
	drawing, ok := registered.drawings.Load(icon)
	if !ok {
		return nil, false
	}

	return drawing.(jsontext.Value), true
}
