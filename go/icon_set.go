package halogen

import (
	"bytes"
	"fmt"
	"maps"
	"slices"

	"halogenhq.dev/halogen/internal/icons"
	"halogenhq.dev/halogen/schema"
)

// IconSet is a set of icons that a Go module ships: the drawings of its
// custom icons, which every response that names one of them carries as it
// does a Lucide icon's, so that an application draws them with no Node, and
// the icon that it gives each place where a panel shows an icon of its own,
// which a panel takes with IconSet:
//
//	//go:embed icons.json
//	var drawings []byte
//
//	func New() *halogen.IconSet {
//		return halogen.NewIconSet("phosphor-icons", drawings).Icons(map[schema.IconAlias]schema.Icon{
//			schema.IconAliasDashboardNavigationItem: schema.CustomIcon("phosphor-icons-house"),
//		})
//	}
type IconSet struct {
	id       string
	drawings []byte
	icons    map[schema.IconAlias]schema.Icon
}

// NewIconSet returns the icon set id, in kebab case, the module's name
// without halogen-, such as phosphor-icons, whose drawings are a JSON object
// from each icon's name to its SVG elements on a grid of 24 by 24, in the
// format of lucide-static's icon-nodes.json:
//
//	{"phosphor-icons-house": [["path", {"d": "M3 10.5 12 3l9 7.5V21H3z"}]]}
//
// Every name starts with the set's ID and a hyphen, and an element is one of
// SVG's basic shapes with its geometry and paint attributes as text, over
// Lucide's defaults: no fill, a stroke of the text's color 2 wide, round caps
// and joins. A name goes wherever an icon goes as schema.CustomIcon(name).
// The panel's Register refuses a set that breaks these rules, and two sets
// of one ID with other drawings.
func NewIconSet(id string, drawings []byte) *IconSet {
	return &IconSet{id: id, drawings: drawings, icons: map[schema.IconAlias]schema.Icon{}}
}

// Icons gives the places where a panel shows an icon of its own the set's
// icons, by alias. A later call adds to the earlier ones, and replaces an
// alias that they set. A set that a module publishes gives every alias an
// icon that it draws, which halogentest.AssertIconSetConforms checks.
func (s *IconSet) Icons(icons map[schema.IconAlias]schema.Icon) *IconSet {
	maps.Copy(s.icons, icons)

	return s
}

func (s *IconSet) same(other *IconSet) bool {
	return s == other || s.id == other.id && bytes.Equal(s.drawings, other.drawings)
}

// IconSet adds set's icons to the panel: each response draws them, and the
// places that the panel's own Icons leave out show the set's. Sets layer in
// the order the panel adds them, a later one's icon of a place replacing an
// earlier one's, and a set added twice layers once.
func (p *Panel[U]) IconSet(set *IconSet) *Panel[U] {
	if !slices.ContainsFunc(p.engine.look.iconSets, set.same) {
		p.engine.look.iconSets = append(p.engine.look.iconSets, set)
	}

	return p
}

func (p *panel) icons() map[schema.IconAlias]schema.Icon {
	if len(p.look.iconSets) == 0 {
		return p.shell.brand.Icons
	}
	merged := map[schema.IconAlias]schema.Icon{}
	for _, set := range p.look.iconSets {
		maps.Copy(merged, set.icons)
	}
	maps.Copy(merged, p.shell.brand.Icons)

	return merged
}

func (p *panel) iconSetProblems() []error {
	var problems []error
	for i, set := range p.look.iconSets {
		read, own := icons.ReadSet(set.id, set.drawings, set.icons)
		for _, problem := range own {
			problems = append(problems, fmt.Errorf("halogen: the %s panel's icon set %s: %s", p.id, set.id, problem.Message))
		}
		if slices.ContainsFunc(p.look.iconSets[:i], func(other *IconSet) bool { return other.id == set.id }) {
			problems = append(problems, fmt.Errorf("halogen: the %s panel has two icon sets of the ID %s with other drawings: give each its own ID", p.id, set.id))
			continue
		}
		if len(own) > 0 {
			continue
		}
		if conflict := read.Conflict(); conflict != "" {
			problems = append(problems, fmt.Errorf("halogen: the %s panel's icon set %s: %s", p.id, set.id, conflict))
		}
	}

	return problems
}

// A set's drawings are the process's, as Lucide's are, which its ID keeps apart from another set's.
func (p *panel) registerIconSets() error {
	for _, set := range p.look.iconSets {
		read, _ := icons.ReadSet(set.id, set.drawings, set.icons)
		if err := read.Register(); err != nil {
			return fmt.Errorf("halogen: the %s panel's icon set %s: %w", p.id, set.id, err)
		}
	}

	return nil
}
