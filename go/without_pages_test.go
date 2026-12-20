package halogen_test

import (
	"strings"
	"testing"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/api"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"
)

// What a script reads of a post.
type postSummary struct {
	Title string `json:"title"`
}

// A resource without pages needs its representation, writes from its input alone, and has a form and a table both or
// neither.
func TestAResourceWithoutPagesIsRefusedWhatItCantServe(t *testing.T) {
	represented := func(p *post) postSummary { return postSummary{Title: p.Title} }
	for name, c := range map[string]struct {
		resource *halogen.Resource[post, user]
		want     string
	}{
		"a form without a table": {
			panels.NewResource[post]().Policy(open[post]()).Form(func(p *post) *form.Form { return form.New(form.NewTextInput(&p.Title)) }),
			"it has a form and no table: give it one with Table, or neither for a resource without pages",
		},
		"a representation beside a table": {
			panels.NewResource[post]().Policy(open[post]()).Table(func(p *post) *table.Table { return table.New(table.NewTextColumn(&p.Title)) }).Representation(represented),
			"its Representation is the shape of a resource without pages",
		},
		"a create without an input": {
			panels.NewResource[post]().Policy(open[post]()).Representation(represented).API(func(*post) *api.Access { return api.NewReadAccess().Create() }),
			"its API access opens creating or updating a record, which a resource without pages writes from its Input alone",
		},
		"a page's part": {
			panels.NewResource[post]().Policy(open[post]()).Representation(represented).Simple(),
			"it has no pages, so nothing for its Simple to build or word: remove it",
		},
	} {
		t.Run(name, func(t *testing.T) {
			message := boot(t, halogen.NewPanel("admin", everyone).Resources(c.resource))
			if !strings.Contains(message, c.want) {
				t.Errorf("the boot error doesn't say %q:\n%s", c.want, message)
			}
		})
	}
}
